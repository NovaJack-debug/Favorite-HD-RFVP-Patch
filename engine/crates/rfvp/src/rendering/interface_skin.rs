//! Assemble a clean option sheet once per visit, from the game's own resources.
//! These are precomposited scenes. Preserve the original resolution, scenery,
//! baked translucency, dividers, help badge, sample window and border pixels.
use super::*;
use crate::subsystem::resources::texture::{NvsgTexture, TextureType};
use crate::subsystem::world::GameData;
use image::RgbaImage;

fn decode(name: &str, bytes: &[u8]) -> Option<RgbaImage> {
    let mut source = NvsgTexture::new(name);
    source.read_texture(bytes, TextureType::is_picture).ok()?;
    Some(source.get_texture(0).ok()?.into_rgba8())
}

fn sheet(game: &GameData, path: &str) -> Option<RgbaImage> {
    let bytes = game.vfs.read_file(path).ok()?;
    if bytes.get(12..16)? != b"NVSG" || bytes.get(20..24)? != [128, 7, 56, 4] {
        return None;
    }
    // Do not run the Chinese label pass on this unlettered layer.
    let image = decode("", &bytes)?;
    (image.dimensions() == (1920, 1080)).then_some(image)
}

pub(super) fn title(game: &GameData, layout: Layout) -> Option<Vec<u8>> {
    let path = title_path(layout);
    let bytes = game.vfs.read_file(path).ok()?;
    let w = u16::from_le_bytes(bytes.get(20..22)?.try_into().ok()?);
    let h = u16::from_le_bytes(bytes.get(22..24)?.try_into().ok()?);
    ((105..=350).contains(&w) && (60..=100).contains(&h)).then_some(bytes)
}
fn title_path(layout: Layout) -> &'static str {
    if layout == Layout::Stars {
        "graph/title_continue2"
    } else {
        "graph/title_continue1"
    }
}
pub(super) fn title_preview(layout: Layout, bytes: &[u8]) -> Option<RgbaImage> {
    // The real menu localizer handles the original artwork, glow and subtitle.
    let img = decode(title_path(layout), bytes)?;
    Some(image::imageops::resize(
        &img,
        img.width() * 2,
        img.height() * 2,
        image::imageops::FilterType::Triangle,
    ))
}

// Coordinates in the two sheets share the same scene. Take unlettered
// regions from the voice page, leaving the heading ornaments, rules and
// sample window of the system page in place.
fn combine(main: &mut RgbaImage, voice: &RgbaImage, layout: Layout, steam: bool) {
    let mut copy = |x: usize, y: usize, right: usize, bottom: usize| {
        for row in y..bottom {
            let band = (row * 1920 + x) * 4..(row * 1920 + right) * 4;
            main.as_mut()[band.clone()].copy_from_slice(&voice.as_raw()[band]);
        }
    };
    if layout == Layout::Stars {
        copy(510, 78, 1810, 118);
        for (x, end) in [(65, 514), (516, 959), (961, 1404), (1406, 1855)] {
            copy(x, 126, end, 758);
        }
        copy(523, 773, 864, 808);
        // The English main sheet omits the sample. Use the original one
        // from the voice page, exactly as in the localized general tab.
        if steam {
            for row in 0..80 {
                let src = ((810 + row) * 1920 + 535) * 4;
                let dst = ((765 + row) * 1920 + 980) * 4;
                main.as_mut()[dst..dst + 380 * 4]
                    .copy_from_slice(&voice.as_raw()[src..src + 380 * 4]);
            }
        }
    } else {
        // The bottom tips of the three diamond rules extend down to y=122.
        for x in [135, 575, 1015, 1455] {
            copy(x - 6, 115, x + 330, 124);
            if x > 135 {
                copy(x + 22, 77, x + 303, 109);
            }
        }
        // Leave the end ornament of the voice-page divider and its
        // RGB labels out of the clean bands.
        copy(115, 124, 1885, 745);
        copy(115, 745, 1778, 758);
        copy(240, 761, 500, 785);
        copy(240, 812, 500, 873);
        copy(240, 893, 500, 907);
        copy(610, 827, 945, 871);
    }
}

// Uploaded graphs can drop all CPU pixels before the first click. Read the
// original atlas once per visit and keep just the tab strip and button caps.
// This also prevents painting new text on top of previously rendered labels.
pub(super) struct Controls {
    pub(super) tab: RgbaImage,
    pub(super) voice: RgbaImage,
    buttons: RgbaImage,
    pub(super) panel: Option<RgbaImage>,
}
impl Controls {
    pub(super) fn load(game: &GameData, layout: Layout) -> Option<Self> {
        let bytes = game.vfs.read_file("graph/opt_parts").ok()?;
        let mut controls = Self::extract(layout, &decode("", &bytes)?)?;
        controls.panel = game
            .vfs
            .read_file("graph/menu_bg")
            .ok()
            .and_then(|bytes| decode("", &bytes))
            .and_then(|panel| Self::reset_panel(layout, panel));
        Some(controls)
    }

    // Keep the native frame but remove the script's "show again" caption.
    // Interface reset is always confirmed and has no checkbox.
    fn reset_panel(layout: Layout, mut panel: RgbaImage) -> Option<RgbaImage> {
        let (dims, x, y, w, h) = match layout {
            Layout::Stars => ((550, 180), 144, 151, 258, 24),
            Layout::Trilogy => ((783, 200), 273, 166, 236, 23),
        };
        if panel.dimensions() != dims {
            return None;
        }
        for j in y..y + h {
            let pixel = *panel.get_pixel(x + w + 4, j);
            for i in x..x + w {
                panel.put_pixel(i, j, pixel);
            }
        }
        Some(panel)
    }

    fn extract(layout: Layout, controls: &RgbaImage) -> Option<Self> {
        if Layout::identify(controls.width() as u16, controls.height() as u16) != Some(layout) {
            return None;
        }
        let stars = layout == Layout::Stars;
        let [general, voice, _] = layout.tabs();
        let w = (general.2 * 3) as u32;
        let tab = image::imageops::crop_imm(controls, 0, 0, w, 30).to_image();
        let voice = image::imageops::crop_imm(controls, w, 0, (voice.2 * 3) as u32, 30).to_image();
        let mut buttons = RgbaImage::new(870, layout.button_height() as u32);
        for (origin, top, bw) in if stars {
            [(0, 120, 185), (600, 150, 86)]
        } else {
            [(0, 170, 200), (600, 210, 90)]
        } {
            for state in 0..3 {
                for j in 0..layout.button_height() {
                    for i in 0..bw {
                        let inner = if stars {
                            (10..bw - 10).contains(&i) && (3..27).contains(&j)
                        } else {
                            let dx = (j - 20i32).abs();
                            let edge = (17 - dx).max(4 + dx);
                            dx < 14 && (edge..bw - edge).contains(&i)
                        };
                        let (u, v) = if inner && stars {
                            (13, 4)
                        } else if inner {
                            (i.clamp(18, bw - 19), 6)
                        } else {
                            (i, j)
                        };
                        let pixel = controls.get_pixel((state * bw + u) as u32, (top + v) as u32);
                        buttons.put_pixel((origin + state * bw + i) as u32, j as u32, *pixel);
                    }
                }
            }
        }
        Some(Self {
            tab,
            voice,
            buttons,
            panel: None,
        })
    }
}

pub(super) fn backdrop(
    game: &GameData,
    res: &GpuCommonResources,
    layout: Layout,
    controls: &Controls,
) -> Option<GpuTexture> {
    let mut main = sheet(game, "graph/opt_sheet1")?;
    let voice = sheet(game, "graph/opt_sheet2")?;
    let stars = layout == Layout::Stars;
    combine(
        &mut main,
        &voice,
        layout,
        crate::script::parser::steam_memoria::chinese(),
    );
    drop(voice);
    crate::subsystem::resources::texture::steam_ui::clear_interface_labels(main.as_mut(), stars)?;
    // Reuse the same translucent preview fill that the script places inside
    // the printed frame. It must never darken the rest of the screen.
    let path = if stars {
        "graph/opt_parts_w"
    } else {
        "graph/opt_parts_w1"
    };
    let Rect(x, y, w, h) = layout.preview();
    if let Some(mut tint) = game.vfs.read_file(path).ok().and_then(|b| decode("", &b)) {
        if tint.dimensions() == ((w - 4) as u32, (h - 4) as u32) {
            for p in tint.pixels_mut() {
                p[3] = ((p[3] as u16 * 128 + 127) / 255) as u8;
            }
            image::imageops::overlay(&mut main, &tint, (x + 2).into(), (y + 2).into());
            // Both sources are now composited over the opaque art. Avoid
            // rounding down to 254 and leaking labels from the prior tab.
            for j in y + 2..y + h - 2 {
                for i in x + 2..x + w - 2 {
                    main.get_pixel_mut(i as u32, j as u32)[3] = 255;
                }
            }
        }
    }
    // The top 70 pixels are drawn by the game's live navigation strip.
    // Cache blank native buttons there, preserving the exact three original
    // states, alpha, colored end caps and horizontal gradients.
    image::imageops::replace(&mut main, &controls.buttons, 0, 0);
    Some(GpuTexture::new(
        res,
        &DynamicImage::ImageRgba8(main),
        Some("Native interface sheet"),
    ))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn tab_and_controls_survive_source_eviction() {
        for (layout, width, height) in [
            (Layout::Stars, 1500, 855),
            (Layout::Stars, 1500, 885),
            (Layout::Trilogy, 1740, 1128),
        ] {
            let pixel = image::Rgba([8, 79, 222, 102]);
            let source = RgbaImage::from_pixel(width, height, pixel);
            let frames = Controls::extract(layout, &source).unwrap();
            drop(source);
            let w = layout.tabs()[2].2 as u32;
            assert_eq!(frames.tab.dimensions(), (3 * w, 30));
            for state in 0..3 {
                assert_eq!(*frames.tab.get_pixel(state * w, 15), pixel);
                assert_eq!(*frames.buttons.get_pixel(600 + state * 90, 10), pixel);
            }
            assert_eq!(
                frames.voice.dimensions(),
                (3 * layout.tabs()[1].2 as u32, 30)
            );
            assert!(frames.tab.len() + frames.voice.len() + frames.buttons.len() < 350_000);
            assert!(Controls::extract(layout, &frames.tab).is_none());
        }
    }

    #[test]
    fn native_sheet_keeps_original_pixels_and_ornaments() {
        let base = image::Rgba([20, 40, 60, 255]);
        let scene =
            RgbaImage::from_fn(1920, 1080, |x, y| image::Rgba([x as u8, y as u8, 136, 255]));
        for layout in [Layout::Stars, Layout::Trilogy] {
            let mut result = RgbaImage::from_pixel(1920, 1080, base);
            combine(&mut result, &scene, layout, false);
            for col in COLUMNS {
                let x = layout.x(col) as u32 + 100;
                for y in [153, 360, 605, 722] {
                    assert_eq!(result.get_pixel(x, y), scene.get_pixel(x, y));
                }
            }
            for (x, y) in [(60, 50), (144, 960), (1245, 1050)] {
                assert_eq!(result.get_pixel(x, y), &base);
            }
            if layout == Layout::Stars {
                assert_eq!(result.get_pixel(960, 500), &base);
                combine(&mut result, &scene, layout, true);
                assert_eq!(result.get_pixel(981, 767), scene.get_pixel(536, 812));
            } else {
                for (x, y) in [(495, 117), (592, 839), (1851, 754), (1490, 828)] {
                    assert_eq!(result.get_pixel(x, y), &base);
                }
            }
        }
    }
}
