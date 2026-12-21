//! The gallery uses packed sprites, separate from the title screen buttons.
use super::{Canvas, Game, WHITE};

pub(super) fn handles(id: &str) -> bool {
    matches!(id, "a_top_p1" | "a_top_p2" | "a_bu_cp1" | "a_bus_s1" | "a_mas_p1")
}

pub(super) fn draw(c: &mut Canvas<'_>, g: Game, id: &str) {
    use Game::*;
    match (g, id, c.w, c.h) {
        (Memoria, "a_top_p1", 1920, 585) | (Eh, "a_top_p1", 1920, 509) => star_menu(c, g),
        (World | Light | Red, "a_top_p1", 1760, 632) => color_menu(c, g, false),
        (World | Light | Red, "a_top_p2", 775, 632) => color_menu(c, g, true),
        (Memoria, "a_bu_cp1", 1800, 880)
        | (World, "a_bu_cp1", 1760, 660)
        | (Light, "a_bu_cp1", 1760, 720)
        | (Red, "a_bu_cp1", 1760, 600) => costumes(c, g),
        (Memoria, "a_bus_s1", 1920, 789)
        | (World | Light | Red, "a_bus_s1", 1850, 1080) => categories(c, g),
        (Memoria, "a_mas_p1", 1520, 1040)
        | (Eh, "a_mas_p1", 1400, 1040)
        | (World, "a_mas_p1", 1200, 1020)
        | (Light, "a_mas_p1", 1800, 1040)
        | (Red, "a_mas_p1", 1120, 1020) => music(c, g),
        _ => {}
    }
}

// The two glows overlap. Keep the English baseline and taper its alpha
// into the cleared subtitle band without touching the next sprite.
fn caption_band<'a>(
    c: &'a mut Canvas<'_>, x: i32, w: i32, top: i32, end: i32, fade: i32,
) -> Canvas<'a> {
    c.strip(x, top, w, end - top, top - 1);
    for y in top..end {
        let row = ((y * c.w + x) * 4) as usize;
        let weight = (fade - (y - top) - 1).max(0);
        for px in c.pixels[row..row + w as usize * 4].chunks_exact_mut(4) {
            px[3] = (px[3] as i32 * weight / fade) as u8;
        }
    }
    // Clip the blur too, so a glyph halo never covers the English ink.
    let start = (top * c.w * 4) as usize;
    let stop = (end * c.w * 4) as usize;
    Canvas {
        pixels: &mut c.pixels[start..stop],
        w: c.w,
        h: end - top,
        font: c.font,
    }
}

fn star_menu(c: &mut Canvas<'_>, g: Game) {
    // The four columns are normal, hover, selected and locked. Each row
    // has its own cell width. EH puts BACK directly after SOUND.
    let mut row = |y, width, gap, text| {
        let mut band = caption_band(c, width, width * 2, y + 43, y + 72, 5);
        for x in [width * 3 / 2, width * 5 / 2] {
            let (px, _) = band.fit_box(text, width-12, 23, 20., gap);
            band.glow(text, x, 13, px, gap, WHITE, g.dark());
        }
    };
    row(0, 214, 26, "CG鉴赏");
    row(76, 324, 34, "场景回忆");
    row(152, 284, 34, "影片鉴赏");
    row(228, 294, 34, "音乐鉴赏");
    if g == Game::Memoria {
        row(304, 364, 38, "立绘鉴赏");
        row(380, 170, 18, "返回标题");
    } else {
        row(304, 170, 18, "返回标题");
    }
}

fn color_menu(c: &mut Canvas<'_>, g: Game, second: bool) {
    let light = match g {
        Game::Light => [243, 160, 12],
        Game::Red => [255, 46, 139],
        _ => [57, 99, 255],
    };
    // Only the last animation frame carries a subtitle. BACK sits five
    // pixels higher. Red aligns the small text to the opposite edge.
    if second {
        caption_band(c, 0, 570, 522, 554, 9)
            .glow("立绘鉴赏", 286, 10, 19., 44, WHITE, light);
        caption_band(c, 570, 205, 517, 549, 9)
            .glow("返回标题", 673, 10, 19., 24, WHITE, light);
    } else {
        let mut band = caption_band(c, 0, c.w, 522, 554, 9);
        let centers = if g == Game::Red {
            [115, 442, 961, 1482]
        } else {
            [212, 732, 1199, 1598]
        };
        for (x, s) in centers.into_iter().zip(["CG鉴赏", "场景回忆", "音乐鉴赏", "影片鉴赏"]) {
            band.glow(s, x, 10, 19., 34, WHITE, light);
        }
    }
}

fn costumes(c: &mut Canvas<'_>, g: Game) {
    let labels: &[&str] = match g {
        Game::Memoria => &[
            "夏季校服", "冬季校服", "夏季便服", "冬季便服", "泳装", "睡衣", "睡衣＋",
            "不带镰刀", "带镰刀", "女仆装", "巫女服", "便服", "神官服", "围裙", "幼年",
        ],
        Game::World => &[
            "校服", "便服", "便服＋", "泳装", "泳装＋", "浴衣", "浴衣＋", "女仆装",
        ],
        Game::Light => &[
            "校服", "校服＋", "便服", "便服＋", "便服2", "泳装", "泳装＋", "女仆装",
            "浴衣", "浴衣＋", "和服", "和服＋",
        ],
        Game::Red => &[
            "校服", "校服＋", "便服", "便服＋", "便服2", "便服2＋", "便服2＋＋", "泳装",
            "女仆装", "和服",
        ],
        Game::Eh => return,
    };
    for (i, s) in labels.iter().enumerate() {
        let i = i as i32;
        if g.stars() {
            let (x, y) = (100 + 200 * (i % 9), 280 + 80 * (i / 9));
            c.strip(x - 95, y - 25, 190, 50, y - 30);
            let (px, _) = c.fit_box(s, 182, 42, 38., 3);
            c.label(s, x, y, px, 3, WHITE, [33, 117, 151], 3);
        } else {
            let (x, y) = (110 + 220 * (i % 8), 210 + 60 * (i / 8));
            c.strip(x - 80, y - 21, 160, 42, y - 24);
            let gap = if s.chars().count() == 2 { 12 } else { 0 };
            let (px, _) = c.fit_box(s, 158, 40, 33., gap);
            c.label(s, x, y, px, gap, WHITE, WHITE, 0);
        }
    }
}

fn categories(c: &mut Canvas<'_>, g: Game) {
    if g.stars() {
        // The longest English title overlaps the right star. Use the
        // costume row as a template for the transparent inner band.
        c.repeat_column(1601, 342, 190, 24, 1595);
        for y in [214, 494, 634, 774] {
            for dy in -12..12 {
                let at = |row| ((row * c.w + 1591) * 4) as usize;
                c.pixels.copy_within(at(354 + dy)..at(354 + dy) + 220 * 4, at(y + dy));
            }
        }
        for (n, s) in ["选择角色", "选择服装", "选择表情", "选择背景", "选择时段"]
            .into_iter().enumerate()
        {
            let (px, _) = c.fit_box(s, 174, 26, 23., 8);
            c.label(s, 1700, 214 + 140 * n as i32, px, 8, WHITE, WHITE, 0);
        }
    } else {
        for (n, s) in ["选择角色", "选择服装", "选择姿势", "选择表情", "选择背景", "选择时段"]
            .into_iter().enumerate()
        {
            let y = 265 + 110 * n as i32;
            c.strip(1624, y - 10, 172, 20, y - 12);
            let (px, _) = c.fit_box(s, 170, 20, 21., 7);
            c.label(s, 1710, y, px, 7, WHITE, WHITE, 0);
        }
    }
}

fn music(c: &mut Canvas<'_>, g: Game) {
    for (i, label) in ["高清版", "原版"].into_iter().enumerate() {
        for state in 0..3 {
            if g.stars() {
                let x = 92 + (3 * i as i32 + state) * 185;
                c.strip(x - 73, 1015, 146, 20, 1013);
                let (px, _) = c.fit_box(label, 144, 20, 20., 6);
                c.label(label, x, 1025, px, 6, WHITE, WHITE, 0);
            } else {
                let (x, y) = (94 + 189 * state, 975 + 30 * i as i32);
                c.strip(x - 78, y - 10, 156, 20, y - 12);
                let ink = if state == 2 { g.dark() } else { WHITE };
                let (px, _) = c.fit_box(label, 154, 20, 20., 6);
                c.label(label, x, y, px, 6, ink, ink, 0);
            }
        }
    }
}

#[cfg(test)]
mod classic_ui_album_tests {
    use super::*;

    #[test]
    fn captions_in_both_states_and_back_on_both_layouts() {
        let Some(font) = super::super::face() else { return };
        for (g, id, w, h) in [
            (Game::Memoria, "a_top_p1", 1920, 585),
            (Game::Eh, "a_top_p1", 1920, 509),
            (Game::World, "a_top_p1", 1760, 632),
            (Game::Light, "a_top_p2", 775, 632),
            (Game::Red, "a_top_p2", 775, 632),
        ] {
            let mut rgba = vec![0; (w * h * 4) as usize];
            let c = &mut Canvas { pixels: &mut rgba, w, h, font };
            draw(c, g, id);
            let ink = |x1, x2, y1, y2| {
                (y1..y2).any(|y| {
                    let at = |x| ((y * w + x) * 4) as usize;
                    rgba[at(x1)..at(x2)].iter().any(|&v| v != 0)
                })
            };
            if g.stars() {
                let y = h - 205;
                for x in [170, 340] {
                    assert!(ink(x, x + 170, y + 45, y + 69));
                }
                assert!(!ink(0, w, y + 76, h));
                assert!(!ink(0, 170, y, y + 76));
                assert!(!ink(510, w, y, y + 76));
            } else {
                assert!(ink(0, 570, 522, 552));
                assert!(ink(570, w, 517, 552));
                assert!(!ink(0, w, 0, 517));
                assert!(!ink(0, w, 554, h));
            }
        }
    }

    #[test]
    fn skip_unknown_layouts_and_eh_marker() {
        let Some(font) = super::super::face() else { return };
        for (g, id) in [(Game::Eh, "a_bus_s1"), (Game::Red, "a_bu_cp1"), (Game::World, "a_top_p2")] {
            let mut pixels = [23; 4];
            draw(&mut Canvas { pixels: &mut pixels, w: 1, h: 1, font }, g, id);
            assert_eq!(pixels, [23; 4]);
        }
    }
}
