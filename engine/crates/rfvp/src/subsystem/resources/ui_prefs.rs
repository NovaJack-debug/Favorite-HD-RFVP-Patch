//! Local UI preferences live outside VM globals, rewind snapshots and game saves.
//! Decoders can run off the render thread. Publish immutable font snapshots and
//! never hold the lock across graph loading, glyph rendering or disk I/O.
use super::{classic, Font};
use crate::subsystem::{
    resources::text_manager::{reading, FontFallbackSet, FONTFACE_CURRENT},
    world::GameData,
};
use std::sync::{Arc, OnceLock, RwLock};

const FILE: &str = "Favorite-HD-Data/interface.txt";
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) struct Settings {
    pub follow_font: bool,
    pub follow_size: bool,
    pub percent: u8,
    pub fit: bool,
    pub fallback: bool,
    pub keep_art: bool,
}
impl Default for Settings {
    fn default() -> Self {
        Self {
            follow_font: true,
            follow_size: false,
            percent: 100,
            fit: true,
            fallback: true,
            keep_art: true,
        }
    }
}
impl Settings {
    fn parse(data: &str) -> Self {
        let mut p = Self::default();
        for line in data.lines() {
            let Some((key, value)) = line.trim().split_once('=') else {
                continue;
            };
            match key {
                "follow_font" => p.follow_font = value.parse().unwrap_or(p.follow_font),
                "follow_size" => p.follow_size = value.parse().unwrap_or(p.follow_size),
                "percent" => {
                    if let Ok(n @ 70..=150) = value.parse() {
                        p.percent = n
                    }
                }
                "fit" => p.fit = value.parse().unwrap_or(p.fit),
                "fallback" => p.fallback = value.parse().unwrap_or(p.fallback),
                "keep_art" => p.keep_art = value.parse().unwrap_or(p.keep_art),
                _ => (),
            }
        }
        p
    }
    fn encode(self) -> String {
        format!(
            "follow_font={}\nfollow_size={}\npercent={}\nfit={}\nfallback={}\nkeep_art={}\n",
            self.follow_font,
            self.follow_size,
            self.percent,
            self.fit,
            self.fallback,
            self.keep_art
        )
    }
    pub fn scale(self, body: u8) -> u8 {
        if self.follow_size {
            body
        } else {
            self.percent
        }
    }
}

#[derive(Clone, Default)]
pub(crate) struct Style {
    pub settings: Settings,
    pub name: String,
    pub body: u8,
    pub epoch: u64,
    fonts: Option<Arc<FontFallbackSet>>,
}
impl Style {
    pub fn scale(&self) -> f32 {
        self.settings.scale(self.body) as f32 / 100.
    }
    pub fn glyph<'a>(&'a self, fixed: &'a Font, ch: char) -> &'a Font {
        if let Some(set) = self.fonts.as_ref().filter(|_| self.settings.follow_font) {
            if !self.settings.fallback {
                return set.primary();
            }
            let f = set.for_char(ch);
            if f.has_glyph(ch) {
                return f;
            }
        }
        fixed
    }
}
struct State {
    desired: Settings,
    current: Arc<Style>,
}
fn state() -> &'static RwLock<State> {
    static STATE: OnceLock<RwLock<State>> = OnceLock::new();
    STATE.get_or_init(|| {
        let desired = std::fs::read_to_string(FILE)
            .map(|s| Settings::parse(&s))
            .unwrap_or_default();
        RwLock::new(State {
            desired,
            current: Arc::new(Style {
                body: 100,
                ..Default::default()
            }),
        })
    })
}
pub(crate) fn enabled() -> bool {
    classic::selected() || crate::script::parser::steam_memoria::chinese()
}
pub(crate) fn style() -> Arc<Style> {
    state().read().unwrap().current.clone()
}
pub(crate) fn desired() -> Settings {
    state().read().unwrap().desired
}

pub(crate) fn apply(settings: Settings) -> bool {
    state().write().unwrap().desired = settings;
    let result = std::fs::create_dir_all("Favorite-HD-Data")
        .and_then(|_| std::fs::write(FILE, settings.encode()));
    if let Err(e) = result {
        log::warn!("Cannot persist interface settings: {e}");
        return false;
    }
    true
}

// Called on the game thread after the script's TextFontSet / load operations.
// Skip graph reads entirely during unchanged frames and while English is active.
pub(crate) fn sync(game: &mut GameData) -> bool {
    let active = enabled();
    let (settings, old) = {
        let lock = state().read().unwrap();
        (
            if active {
                lock.desired
            } else {
                Settings::default()
            },
            lock.current.clone(),
        )
    };
    let name = if active {
        game.fontface_manager.get_current_font_name()
    } else {
        ""
    };
    let body = if active { reading().0 } else { 100 };
    let changed = active != old.fonts.is_some() || name != old.name;
    if !changed && body == old.body && settings == old.settings {
        return false;
    }
    let redraw = settings != old.settings
        || (settings.follow_font && changed)
        || (settings.follow_size && body != old.body);
    let fonts = if changed {
        active.then(|| {
            Arc::new(
                game.fontface_manager
                    .get_font_fallback_set(FONTFACE_CURRENT),
            )
        })
    } else {
        old.fonts.clone()
    };
    let next = Style {
        settings,
        name: name.to_owned(),
        body,
        epoch: old.epoch.wrapping_add(1),
        fonts,
    };
    state().write().unwrap().current = Arc::new(next);
    active && redraw
}

// Build one tight 2x glyph mask per run for the separate GPU layer. Navigation
// stays legible even if the player disables fallback with a Latin-only font.
impl Style {
    pub fn mask(
        &self,
        text: &str,
        width: i32,
        height: i32,
        size: f32,
        preview: bool,
    ) -> Option<image::RgbaImage> {
        let fixed = super::face()?;
        let mut safe = self.clone();
        if !preview {
            safe.settings.fallback = true
        }
        let scale = if preview {
            self.scale()
        } else {
            self.scale().clamp(0.90, 1.12)
        };
        let mut px = size * 2. * scale;
        let (mut left, mut top, mut right, mut bottom);
        let mut runs = Vec::new();
        loop {
            (left, top, right, bottom) = (i32::MAX, i32::MAX, i32::MIN, i32::MIN);
            let mut pen = 0;
            runs.clear();
            for ch in text.chars() {
                let font = safe.glyph(fixed, ch);
                let m = font.metrics(ch, px);
                if m.width > 0 && m.height > 0 {
                    let (x, y) = (pen + m.xmin, -m.ymin - m.height as i32);
                    left = left.min(x);
                    right = right.max(x + m.width as i32);
                    top = top.min(y);
                    bottom = bottom.max(y + m.height as i32);
                    runs.push((pen, ch, font));
                }
                pen += m.advance_width.round() as i32;
            }
            if runs.is_empty() {
                return preview.then(|| image::RgbaImage::new(1, 1));
            }
            let limit = (2 * width) as f32 / (right - left) as f32;
            let factor = limit.min((2 * height) as f32 / (bottom - top) as f32);
            if factor >= 1. || px <= 8. {
                break;
            }
            px = (factor * px - 0.5).max(8.);
        }
        let mut image = image::RgbaImage::from_pixel(
            (right - left) as u32,
            (bottom - top) as u32,
            image::Rgba([255, 255, 255, 0]),
        );
        for (pen, ch, font) in runs {
            let (m, data) = font.rasterize(ch, px);
            for (i, value) in data.into_iter().enumerate() {
                let x = (pen + m.xmin - left + (i % m.width) as i32) as u32;
                let y = (-m.ymin - m.height as i32 - top + (i / m.width) as i32) as u32;
                if let Some(p) = image.get_pixel_mut_checked(x, y) {
                    p[3] = p[3].max(value)
                }
            }
        }
        Some(image)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn independent_scale_and_preferences_roundtrip() {
        let p = Settings {
            percent: 135,
            follow_font: false,
            keep_art: false,
            ..Default::default()
        };
        assert_eq!(Settings::parse(&p.encode()), p);
        assert_eq!(p.scale(85), 135);
        assert_eq!(
            Settings {
                follow_size: true,
                ..p
            }
            .scale(85),
            85
        );
        assert_eq!(
            Settings::parse("percent=0\nfallback=bad\nunknown=1"),
            Settings::default()
        );
    }
}
