//! Retail HD Chinese profiles. Change only ink in the original NVSG frame.
//! UVs, offsets, animation frames, alpha controls and script state stay native.
use super::{face, options::TITLES, Canvas};
use std::sync::OnceLock;
#[path = "classic_album.rs"]
mod album;
#[path = "classic_options.rs"]
mod settings;
type Color = [u8; 3];
const WHITE: Color = [255; 3];
const DARK: Color = [21, 57, 83];

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Game {
    Memoria,
    Eh,
    World,
    Light,
    Red,
}
impl Game {
    fn select(id: &str) -> Option<Self> {
        match id {
            "Hoshimemo_HD" => Some(Self::Memoria),
            "HoshimemoEH_HD" => Some(Self::Eh),
            "iroseka" => Some(Self::World),
            "irohika" => Some(Self::Light),
            "akaseka" => Some(Self::Red),
            _ => None,
        }
    }
    fn stars(self) -> bool {
        matches!(self, Self::Memoria | Self::Eh)
    }
    fn accent(self) -> Color {
        match self {
            Self::Memoria => [30, 191, 224],
            Self::Eh => [17, 207, 166],
            Self::World => [0, 192, 224],
            Self::Light => [28, 207, 167],
            Self::Red => [244, 82, 143],
        }
    }
    fn dark(self) -> Color {
        match self {
            Self::Light | Self::Eh => [3, 79, 74],
            Self::Red => [145, 44, 82],
            _ => DARK,
        }
    }
}

pub(in crate::subsystem::resources::texture) fn localize(
    name: &str,
    width: u16,
    height: u16,
    depth: usize,
    pixels: &mut [u8],
) {
    static GAME: OnceLock<Option<Game>> = OnceLock::new();
    let Some(g) = *GAME.get_or_init(|| {
        if std::env::var_os("FAVORITE_HD_STEAM_SAVE").is_some() {
            return None;
        }
        Game::select(&std::env::var("FAVORITE_HD_UI_CN").ok()?)
    }) else {
        return;
    };
    let key = name.replace('\\', "/").to_ascii_lowercase();
    let Some(id) = key.trim_start_matches("./").strip_prefix("graph/") else {
        return;
    };
    if !["opt_", "title", "sys_", "menu_", "fc_"]
        .iter()
        .any(|s| id.starts_with(s))
        && !album::handles(id)
    {
        return;
    }
    let (w, h) = (i32::from(width), i32::from(height));
    if depth == 3 && (!matches!(id, "opt_sheet1" | "opt_sheet2") || (w, h) != (1920, 1080)) {
        return;
    }
    let Some(font) = face() else { return };
    if depth == 3 {
        let mut tmp = vec![255u8; 1920 * 1080 * 4];
        for (bgr, bgra) in pixels.chunks_exact(3).zip(tmp.chunks_exact_mut(4)) {
            bgra[..3].copy_from_slice(bgr);
        }
        settings::sheet(
            &mut Canvas {
                pixels: &mut tmp,
                w,
                h,
                font,
            },
            g,
            id == "opt_sheet1",
        );
        for (bgr, bgra) in pixels.chunks_exact_mut(3).zip(tmp.chunks_exact(4)) {
            bgr.copy_from_slice(&bgra[..3]);
        }
    } else if depth == 4 {
        let c = &mut Canvas { pixels, w, h, font };
        if id.starts_with("opt_") {
            settings::draw(c, g, id)
        } else if id.starts_with("title") {
            title(c, g, id)
        } else if id.starts_with("fc_") {
            quick(c, g, id)
        } else if id.starts_with("sys_") {
            escape(c, g, id)
        } else if album::handles(id) {
            album::draw(c, g, id)
        } else {
            confirm(c, g, id)
        }
    }
}

impl Canvas<'_> {
    // Sample a clean scanline in the same gradient, preserving straight alpha.
    fn strip(&mut self, x: i32, y: i32, w: i32, h: i32, src_y: i32) {
        let start = ((src_y * self.w + x) * 4) as usize;
        for j in y..y + h {
            self.pixels.copy_within(
                start..start + w as usize * 4,
                ((j * self.w + x) * 4) as usize,
            );
        }
    }
    fn repeat_column(&mut self, x: i32, y: i32, w: i32, h: i32, src_x: i32) {
        for j in y..y + h {
            let src = ((j * self.w + src_x) * 4) as usize;
            for i in x..x + w {
                self.pixels
                    .copy_within(src..src + 4, ((j * self.w + i) * 4) as usize);
            }
        }
    }
    // Blur the new glyph mask only, never the surrounding art.
    fn glow(&mut self, s: &str, cx: i32, cy: i32, size: f32, gap: i32, ink: Color, light: Color) {
        let w = (size.ceil() as i32 + gap + 2) * s.chars().count() as i32 + 20;
        let h = size.ceil() as i32 + 16;
        let mut mask = vec![0; (w * h * 4) as usize];
        Canvas {
            pixels: &mut mask,
            w,
            h,
            font: self.font,
        }
        .label(s, w / 2, h / 2, size, gap, WHITE, DARK, 0);
        let mut a: Vec<u16> = mask.chunks_exact(4).map(|p| p[3] as u16).collect();
        let mut b = vec![0; a.len()];
        let stride = w as usize;
        for _ in 0..3 {
            for (i, row) in a.chunks_exact(stride).enumerate() {
                for (j, slice) in row.windows(5).enumerate() {
                    b[i * stride + j + 2] = slice.iter().sum::<u16>() / 5;
                }
            }
            for i in 2 * stride..a.len() - 2 * stride {
                a[i] =
                    (b[i - 2 * stride] + b[i - stride] + b[i] + b[i + stride] + b[i + 2 * stride])
                        / 5;
            }
        }
        for (i, &v) in a.iter().enumerate() {
            self.dot(
                cx - w / 2 + (i % stride) as i32,
                cy - h / 2 + (i / stride) as i32,
                light,
                (v * 3).min(240) as u8,
            );
        }
        self.label(s, cx, cy, size, gap, ink, light, 0);
    }
}

fn title(c: &mut Canvas<'_>, g: Game, id: &str) {
    let Some((prefix, key)) = id.split_once('_') else {
        return;
    };
    if !matches!(prefix, "title" | "title2" | "title3") {
        return;
    }
    let star = g.stars();
    let Some(action) = key.strip_suffix(if star { '2' } else { '1' }) else {
        return;
    };
    let label = match action {
        "start" => "开始游戏",
        "continue" => "继续游戏",
        "album" => "鉴赏模式",
        "option" => "游戏设置",
        "end" => "退出",
        _ => return,
    };
    if !(105..=350).contains(&c.w) || (!star && action == "option" && c.w != 225) {
        return;
    }
    if star && (68..=72).contains(&c.h) {
        let y = (c.h - 28).max(42);
        fade_caption(c, y, false);
        let gap = ((c.w - 52 - label.chars().count() as i32 * 16)
            / (label.chars().count() as i32 - 1))
            .clamp(6, 36);
        c.glow(label, c.w / 2, y + 11, 19., gap, WHITE, g.dark());
    } else if !star && (91..=92).contains(&c.h) {
        // The 'p' of Option descends between the two halves of the subtitle.
        let hue = match g {
            Game::Light => [255, 151, 8],
            Game::Red => [255, 79, 156],
            _ => [0, 213, 231],
        };
        fade_caption(c, 61, action == "option");
        if action == "option" {
            for (x, s) in [(34, "游"), (100, "戏"), (149, "设"), (199, "置")] {
                c.glow(s, x, 73, 19., 0, WHITE, hue)
            }
        } else {
            let gap = ((c.w - 55 - label.chars().count() as i32 * 16)
                / (label.chars().count() as i32 - 1))
                .clamp(8, 50);
            c.glow(label, c.w / 2, 73, 19., gap, WHITE, hue);
        }
    }
}

// Let the lower edge of the original English glow taper off, including
// the descender in Option. Do not leave any Japanese strokes underneath.
fn fade_caption(c: &mut Canvas<'_>, top: i32, descender: bool) {
    for x in 0..c.w {
        let y = if descender && (55..=76).contains(&x) {
            78
        } else {
            top
        };
        let p = (((y - 1) * c.w + x) * 4) as usize;
        for row in y..c.h {
            let to = ((row * c.w + x) * 4) as usize;
            c.pixels.copy_within(p..p + 4, to);
            let t = (9 - (row - y)).max(0) as u32;
            c.pixels[to + 3] = (c.pixels[p + 3] as u32 * t * t / 100) as u8;
        }
    }
}

fn quick(c: &mut Canvas<'_>, g: Game, id: &str) {
    let s = match id {
        "fc_back_help" => "查看历史记录",
        "fc_load_help" => "读取存档",
        "fc_lock_help" => "锁定工具栏",
        "fc_play_help" => "自动播放",
        "fc_qload_help" => "快速读档",
        "fc_qsave_help" => "快速存档",
        "fc_save_help" => "保存游戏",
        "fc_skip_help" => "快进",
        "fc_system_help" => "打开菜单",
        "fc_voice_help" => "重播语音",
        "fc_wincls_help" => "隐藏对话框",
        _ => return,
    };
    if g.stars() && (217..=220).contains(&c.w) && (25..=27).contains(&c.h) {
        c.fill_rect(0, 0, c.w, c.h - 3, [0; 4]);
        c.label(s, c.w / 2, 11, 23., 2, WHITE, g.dark(), 1);
    } else if !g.stars() && (c.w, c.h) == (210, 30) {
        c.strip(39, 8, 132, 15, 7);
        c.label(s, 105, 15, 17., 1, WHITE, g.dark(), 0);
    }
}

fn escape(c: &mut Canvas<'_>, g: Game, id: &str) {
    let Some((key, state)) = id.rsplit_once('_') else {
        return;
    };
    let (s, center, anchor) = match key {
        "sys_save" => ("保存游戏进度", 1015, 570),
        "sys_load" => ("读取游戏存档", 1025, 586),
        "sys_hidewin" => ("隐藏对话框", 1022, 557),
        "sys_undo" => ("返回上一个选项", 1013, 531),
        "sys_config" => ("打开游戏设置", 1016, 518),
        "sys_title" => ("返回标题画面", 1016, 563),
        "sys_exit" => ("退出游戏", 1026, 586),
        "sys_return" => ("返回游戏", 1025, 497),
        _ => return,
    };
    if g.stars() && state == "2" && matches!(c.w, 1137 | 1138) && c.h == 125 {
        let end = center - 63;
        c.fill_rect(590, 29, end - 590, 32, [0; 4]);
        c.label(
            s,
            end - 10 - 14 * s.chars().count() as i32,
            45,
            29.,
            2,
            WHITE,
            g.dark(),
            1,
        );
    } else if !g.stars() && state == "m" && matches!((c.w, c.h), (874, 42..=43) | (879, 51..=52)) {
        let y = if c.w == 874 { 16 } else { 20 };
        c.fill_rect(360, 0, 385, y + 15, [0; 4]);
        c.glow(s, anchor, y, 27., 2, WHITE, g.accent());
    }
}

fn confirm(c: &mut Canvas<'_>, g: Game, id: &str) {
    let star = g.stars();
    if id == "menu_bg" {
        if star && (c.w, c.h) == (550, 180) {
            c.repeat_column(170, 151, 232, 24, 406);
            c.label("下次仍显示确认对话框", 285, 163, 17., 2, WHITE, g.dark(), 1);
        } else if !star && (c.w, c.h) == (783, 200) {
            c.repeat_column(304, 166, 205, 23, 518);
            c.label("下次仍显示确认对话框", 406, 177, 16., 1, WHITE, g.dark(), 1);
        }
        return;
    }
    if matches!(id, "menu_yes_1" | "menu_yes_2" | "menu_no_1" | "menu_no_2") {
        let hover = id.ends_with('2');
        let s = if id.starts_with("menu_yes") {
            "是"
        } else {
            "否"
        };
        if star && (160..=190).contains(&c.w) && (60..=66).contains(&c.h) {
            c.fill_rect(0, 0, c.w, 51, [0; 4]);
            c.glow(
                s,
                c.w / 2,
                27,
                if hover { 40. } else { 34. },
                0,
                WHITE,
                if hover { g.accent() } else { g.dark() },
            );
        } else if !star && matches!((c.w, c.h), (160, 50 | 52 | 71) | (205, 76)) {
            c.pixels.fill(0);
            c.glow(
                s,
                c.w / 2,
                c.h / 2,
                if hover { 48. } else { 36. },
                0,
                WHITE,
                g.accent(),
            );
        }
        return;
    }
    let s = match id {
        "menu_exit_mes" => "要退出游戏吗？",
        "menu_title_mes" => "要返回标题画面吗？",
        "menu_del_mes" => "要删除这个存档吗？",
        "menu_init_mes" => "要恢复默认设置吗？",
        "menu_ow_mes" => "要覆盖这个存档吗？",
        "menu_qload_mes" => "要快速读档吗？",
        "menu_undo_mes" => "要返回上一个选项吗？",
        _ => return,
    };
    if (250..=540).contains(&c.w) && (30..=52).contains(&c.h) {
        let (size, _) = c.fit(s, c.w - 24, (c.h as f32).min(40.));
        c.pixels.fill(0);
        c.glow(
            s,
            c.w / 2,
            c.h / 2,
            size,
            2,
            WHITE,
            if star { g.dark() } else { g.accent() },
        );
    }
}

#[cfg(test)]
mod classic_ui_tests {
    use super::*;
    #[test]
    fn profile_scope() {
        for id in [
            "Hoshimemo_HD",
            "HoshimemoEH_HD",
            "iroseka",
            "irohika",
            "akaseka",
        ] {
            assert!(Game::select(id).is_some());
        }
        for id in ["", "Memoria", "WhiteEternity", "AstralAirFinale"] {
            assert!(Game::select(id).is_none());
        }
    }
    #[test]
    fn original_regions_survive() {
        let Some(font) = face() else { return };
        for (g, id, w, h) in [
            (Game::Memoria, "title_continue2", 230, 71),
            (Game::Light, "title_option1", 225, 92),
            (Game::Eh, "sys_hidewin_2", 1137, 125),
            (Game::Red, "fc_qload_help", 210, 30),
            (Game::World, "menu_bg", 783, 200),
            (Game::Eh, "opt_parts", 1500, 855),
            (Game::Light, "opt_parts", 1740, 1128),
        ] {
            let mut pixels = vec![52u8; (w * h * 4) as usize];
            let c = &mut Canvas {
                pixels: &mut pixels,
                w,
                h,
                font,
            };
            match id {
                "opt_parts" => settings::draw(c, g, id),
                "menu_bg" => confirm(c, g, id),
                "fc_qload_help" => quick(c, g, id),
                "sys_hidewin_2" => escape(c, g, id),
                _ => title(c, g, id),
            }
            assert!(pixels.iter().any(|&b| b != 52), "{id}");
            for (i, px) in pixels.chunks_exact(4).enumerate() {
                let (x, y) = (i as i32 % w, i as i32 / w);
                let fixed = match id {
                    "opt_parts" => {
                        if g.stars() {
                            y >= 588
                        } else {
                            y >= 768
                        }
                    }
                    "sys_hidewin_2" => x >= 959 || y >= 61,
                    "menu_bg" => x < 304 || y < 166,
                    "fc_qload_help" => x < 39 || x >= 171,
                    _ => y < 39,
                };
                if fixed {
                    assert_eq!(px, [52; 4], "{id} {x} {y}");
                }
            }
        }
    }
}
