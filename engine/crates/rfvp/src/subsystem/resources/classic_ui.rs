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

fn profile() -> Option<Game> {
    static GAME: OnceLock<Option<Game>> = OnceLock::new();
    *GAME.get_or_init(|| {
        if std::env::var_os("FAVORITE_HD_STEAM_SAVE").is_some() {
            return None;
        }
        Game::select(&std::env::var("FAVORITE_HD_UI_CN").ok()?)
    })
}

pub(super) fn interface_tab(c: &mut Canvas<'_>, text: &str) -> Option<()> {
    let game = profile()?;
    if !matches!((game.stars(), c.w), (true, 405 | 675) | (false, 750 | 990)) {
        return None;
    }
    settings::interface_tab(c, game, text);
    Some(())
}

// Day, sunset and night use separate sheets. Keep the complete suffix so
// the display pass can distinguish normal buttons from hover frames and rays.
fn title_key(id: &str) -> Option<&str> {
    let (prefix, key) = id.split_once('_')?;
    matches!(prefix, "title" | "title2" | "title3").then_some(key)
}

// Alpha 3 white forms a clickable surface even in empty corners. Linear
// blending makes it visible at night. Clean only the GPU copy.
pub(crate) fn title_for_display(
    path: &str,
    image: &image::DynamicImage,
) -> Option<image::DynamicImage> {
    if !matches!(image.height(), 40 | 68..=71) || (profile() != Some(Game::Memoria)
        && !crate::script::parser::steam_memoria::chinese())
    {
        return None;
    }
    let id = path.rsplit(['/', '\\']).next()?;
    title_without_matte(id, image.as_rgba8()?).map(image::DynamicImage::ImageRgba8)
}

fn title_without_matte(id: &str, image: &image::RgbaImage) -> Option<image::RgbaImage> {
    const MATTE: [u8; 4] = [255, 255, 255, 3];
    // The same 40px hit surface sits below the glow's top padding in
    // hover sprites. GAME START sometimes has one extra column of padding.
    let id = id.to_ascii_lowercase();
    let key = title_key(&id)?;
    let (action, hover) = key.strip_suffix('2').map_or((key, false), |k| (k, true));
    let (width, height, top) = match action {
        "start" => (275, 71, 4),
        "continue" => (230, 71, 4),
        "album" => (160, 69, 3),
        "option" => (170, 68, 4),
        "end" => (110, 70, 3),
        _ => return None,
    };
    let (height, top) = if hover { (height, top) } else { (40, 0) };
    if image.dimensions() != (width, height)
        && !(hover && action == "start" && image.dimensions() == (276, height))
    {
        return None;
    }
    // The localized caption can already have faded the last two rows.
    let caption = if hover { title_caption_top(height) } else { 40 };
    let last = (top + 39).min(caption - 1);
    if ![(0, top), (width - 1, top), (0, last), (width - 1, last)]
        .iter()
        .all(|&(x, y)| image.get_pixel(x, y).0 == MATTE)
    {
        return None;
    }

    let mut display = image.clone();
    for (x, y, pixel) in display.enumerate_pixels_mut() {
        let hit = x < width && (top..top + 40).contains(&y) && pixel.0 == MATTE;
        // fade_caption carries alpha 3 into four rows as 2, 1, 1, 1.
        let tail = (caption..caption + 4).contains(&y)
            && matches!(pixel.0, [255, 255, 255, 1..=2])
            && image.get_pixel(x, caption - 1).0 == MATTE;
        if hit || tail {
            pixel[3] = 0;
        }
        // Linear filtering mixes RGB even at zero alpha. Match the Chinese
        // caption's dark glow so transparent white cannot outline each glyph.
        if y >= caption && pixel[3] == 0 {
            pixel.0[..3].copy_from_slice(&DARK);
        }
    }
    Some(display)
}

pub(super) fn selected() -> bool {
    profile().is_some()
}
pub(super) fn album_control(id: &str) -> bool {
    album::handles(id)
}

fn preview(g: Game, sample: &str) -> Option<&'static str> {
    match (g, sample) {
        (
            Game::Memoria,
            "恋でもなんでもない想い出なのだけど、俺はたしかに彼女のことが好きだった。",
        ) => Some("这段回忆与恋爱无关，可那时的我，的确喜欢过她。"),
        (
            Game::World | Game::Light | Game::Red,
            "それは例えば、今にも真冬の雪のように真っ白な羽根が、降ってきそうな―",
        ) => Some("仿佛下一秒，就会有洁白如冬雪的羽毛飘落下来——"),
        _ => None,
    }
}

pub(crate) fn preview_text(sample: &str, following: &[u8]) -> Option<&'static str> {
    // Restrict the two UI literals to the print/wait pair in the options loop.
    // Keep the original animated text slot, font picker and opacity control.
    if !following.starts_with(&[3, 123, 0, 3, 133, 0]) {
        return None;
    }
    preview(profile()?, sample)
}

// File Load/Save are separate from the options sheet. Preserve the English
// title, horizontal rule, and all slot metadata. The strip is a row gradient.
fn file_caption(id: &str, w: u16, h: u16, depth: usize, pixels: &mut [u8]) {
    if (w, h) != (1920, 1080) || !matches!(depth, 3 | 4) || pixels.len() < 1920 * 1080 * depth {
        return;
    }
    let text = match id {
        "slf_load_bg" => "读取存档",
        "slf_save_bg" => "保存存档",
        _ => return,
    };
    let Some(font) = face() else { return };
    const W: usize = 152;
    const H: usize = 31;
    let mut strip = vec![0; W * H * 4];
    let mut c = Canvas {
        w: W as i32,
        h: H as i32,
        pixels: &mut strip,
        font,
    };
    let (size, _) = c.fit_box(text, 128, 22, 26., 5);
    c.glow(text, 73, 15, size, 5, WHITE, [114, 213, 255]);
    for row in 0..H {
        let start = ((37 + row) * 1920 + 377) * depth;
        let sample = start + W * depth;
        let bg = [pixels[sample], pixels[sample + 1], pixels[sample + 2]];
        for x in 0..W {
            let src = (row * W + x) * 4;
            let a = strip[src + 3] as u32;
            for i in 0..3 {
                pixels[start + x * depth + i] =
                    ((a * strip[src + i] as u32 + (255 - a) * bg[i] as u32 + 127) / 255) as u8;
            }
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
    let game = profile();
    let steam = crate::script::parser::steam_memoria::chinese();
    if game.is_none() && !steam {
        return;
    }
    let key = name.replace('\\', "/").to_ascii_lowercase();
    let Some(id) = key.trim_start_matches("./").strip_prefix("graph/") else {
        return;
    };
    if matches!(id, "slf_load_bg" | "slf_save_bg") && (steam || game.is_some_and(Game::stars)) {
        file_caption(id, width, height, depth, pixels);
        return;
    }
    let Some(g) = game else { return };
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
    pub(super) fn glow(
        &mut self,
        s: &str,
        cx: i32,
        cy: i32,
        size: f32,
        gap: i32,
        ink: Color,
        light: Color,
    ) {
        let px = size * super::prefs::style().scale();
        let w = (px.ceil() as i32 + gap + 2) * s.chars().count() as i32 + 20;
        let h = px.ceil() as i32 + 16;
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

fn title_caption_top(height: u32) -> u32 {
    (height - 28).max(42)
}

fn title(c: &mut Canvas<'_>, g: Game, id: &str) {
    let Some(key) = title_key(id) else {
        return;
    };
    let star = g.stars();
    let hover = key.ends_with(if star { '2' } else { '1' });
    let action = key.trim_end_matches(|c: char| c.is_ascii_digit());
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
    if !super::prefs::style().settings.keep_art {
        if (star && matches!(c.h,40..=45|68..=72)) || (!star && (60..=100).contains(&c.h)) {
            let cy = if star { 20 } else { c.h / 2 - 6 };
            let (size, _) = c.fit_box(
                label,
                c.w - 14,
                if star { 35 } else { 49 },
                if star { 40. } else { 53. },
                3,
            );
            c.pixels.fill(0);
            if hover {
                c.glow(label, c.w / 2, cy, size, 3, WHITE, g.accent());
            } else {
                c.label(label, c.w / 2, cy, size, 3, g.dark(), WHITE, 2);
            }
        }
        return;
    }
    if !hover {
        return;
    }
    if star && (68..=72).contains(&c.h) {
        let y = title_caption_top(c.h as u32) as i32;
        fade_caption(c, y, false);
        let gap = ((c.w - 52 - label.chars().count() as i32 * 16)
            / (label.chars().count() as i32 - 1))
            .clamp(6, 36);
        let (size, _) = c.fit_box(label, c.w - 12, 20, 19., gap);
        c.glow(label, c.w / 2, y + 11, size, gap, WHITE, g.dark());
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
            let (size, _) = c.fit_box(label, c.w - 10, 20, 19., gap);
            c.glow(label, c.w / 2, 73, size, gap, WHITE, hue);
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
        let (size, _) = c.fit_box(s, c.w - 8, 20, 23., 2);
        c.label(s, c.w / 2, 11, size, 2, WHITE, g.dark(), 1);
    } else if !g.stars() && (c.w, c.h) == (210, 30) {
        c.strip(39, 8, 132, 15, 7);
        let (size, _) = c.fit_box(s, 130, 20, 17., 1);
        c.label(s, 105, 15, size, 1, WHITE, g.dark(), 0);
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
        let (size, width) = c.fit_box(s, end - 606, 29, 29., 2);
        c.label(s, end - 10 - width / 2, 45, size, 2, WHITE, g.dark(), 1);
    } else if !g.stars() && state == "m" && matches!((c.w, c.h), (874, 42..=43) | (879, 51..=52)) {
        let y = if c.w == 874 { 16 } else { 20 };
        c.fill_rect(360, 0, 385, y + 15, [0; 4]);
        c.glow(s, anchor, y, 27., 2, WHITE, g.accent());
    }
}

pub(crate) fn star_profile() -> bool {
    profile().is_some_and(Game::stars) || crate::script::parser::steam_memoria::chinese()
}

pub(crate) fn question(id: &str) -> Option<&'static str> {
    Some(match id {
        "menu_exit_mes" => "要退出游戏吗？",
        "menu_title_mes" => "要返回标题画面吗？",
        "menu_del_mes" => "要删除这个存档吗？",
        "menu_init_mes" => "要恢复默认设置吗？",
        "menu_ow_mes" => "要覆盖这个存档吗？",
        "menu_qload_mes" => "要快速读档吗？",
        "menu_undo_mes" => "要返回上一个选项吗？",
        _ => return None,
    })
}

pub(super) fn steam_title(c: &mut Canvas<'_>, id: &str) {
    title(c, Game::Memoria, id);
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
    let Some(s) = question(id) else { return };
    if (250..=540).contains(&c.w) && (30..=52).contains(&c.h) {
        let target = if star {
            c.h as f32 * 1.23
        } else {
            (c.h as f32).min(40.)
        };
        let (size, _) = c.fit_box(s, c.w - 16, c.h - 2, target, 2);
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
    fn only_known_preview_literals_in_their_own_profiles() {
        let star = "恋でもなんでもない想い出なのだけど、俺はたしかに彼女のことが好きだった。";
        let snow = "それは例えば、今にも真冬の雪のように真っ白な羽根が、降ってきそうな―";
        for g in [Game::World, Game::Light, Game::Red] {
            let s = preview(g, snow).unwrap();
            assert!(s.contains("冬雪") && s.chars().count() <= 28);
            assert!(preview(g, star).is_none());
        }
        assert!(preview(Game::Eh, star).is_none());
        assert!(preview(Game::Memoria, star).unwrap().contains("回忆"));
        assert!(preview(Game::Memoria, snow).is_none());
        assert!(preview_text(star, &[3, 123, 0]).is_none());
    }
    #[test]
    fn file_caption_preserves_rule_letters_and_alpha() {
        if face().is_none() {
            return;
        }
        for (depth, key) in [(3, "slf_load_bg"), (4, "slf_save_bg")] {
            let mut pixels = vec![35; 1920 * 1080 * depth];
            file_caption(key, 1920, 1080, depth, &mut pixels);
            let mut touched = 0;
            for (i, p) in pixels.chunks_exact(depth).enumerate() {
                if depth == 4 {
                    assert_eq!(p[3], 35)
                }
                if p[..3] != [35; 3] {
                    assert!((377..529).contains(&(i % 1920)) && (37..68).contains(&(i / 1920)));
                    touched += 1;
                }
            }
            assert!(touched > 100);
        }
    }
    #[test]
    fn active_memoria_ink_is_white_and_bounded() {
        let Some(font) = face() else { return };
        let mut buf = vec![0; 110 * 30 * 4];
        Canvas {
            pixels: &mut buf,
            w: 110,
            h: 30,
            font,
        }
        .button_text("选择字体", 55, 15, 88, 22., true, WHITE);
        assert!(buf
            .chunks_exact(4)
            .any(|p| p[0] > 245 && p[1] > 245 && p[2] > 245 && p[3] > 230));
        for (i, px) in buf.chunks_exact(4).enumerate() {
            if !(11..99).contains(&(i % 110)) || !(2..28).contains(&(i / 110)) {
                assert_eq!(px, [0; 4])
            }
        }
    }
    #[test]
    fn title_matte_is_display_only_and_exact() {
        for (action, width) in [
            ("start", 275), ("continue", 230), ("album", 160),
            ("option", 170), ("end", 110),
        ] {
            let mut source = image::RgbaImage::from_pixel(width, 40, image::Rgba([255, 255, 255, 3]));
            source.put_pixel(3, 2, image::Rgba([255, 255, 255, 4]));
            source.put_pixel(4, 2, image::Rgba([180, 235, 255, 3]));
            for theme in ["title", "title2", "title3", "TITLE3"] {
                let key = format!("{theme}_{action}");
                let display = title_without_matte(&key, &source).unwrap();
                assert_eq!(display.get_pixel(0, 0)[3], 0);
                assert_eq!(source.get_pixel(0, 0)[3], 3);
                assert_eq!(display.get_pixel(3, 2), source.get_pixel(3, 2));
                assert_eq!(display.get_pixel(4, 2), source.get_pixel(4, 2));
                assert!(title_without_matte(&format!("{key}2"), &source).is_none());
                assert!(title_without_matte(&format!("{key}_ray"), &source).is_none());
            }
            assert!(title_without_matte(&format!("title4_{action}"), &source).is_none());
            assert!(title_without_matte("title_back", &source).is_none());
            source.get_pixel_mut(0, 0)[3] = 0;
            assert!(title_without_matte(&format!("title3_{action}"), &source).is_none());
        }
    }

    #[test]
    fn memoria_hover_has_an_inset_hit_area_and_a_separate_caption() {
        let matte = image::Rgba([255, 255, 255, 3]);
        for (action, w, h, top) in [
            ("start", 276, 71, 4), ("start", 275, 71, 4), ("continue", 230, 71, 4),
            ("album", 160, 69, 3), ("option", 170, 68, 4), ("end", 110, 70, 3),
        ] {
            let mut src = image::RgbaImage::new(w, h);
            for y in top..top + 40 {
                for x in 0..w.min(275) {
                    src.put_pixel(x, y, matte);
                }
            }
            let caption = title_caption_top(h);
            for (dy, alpha) in [2, 1, 1, 1].into_iter().enumerate() {
                src.put_pixel(0, caption + dy as u32, image::Rgba([255, 255, 255, alpha]));
            }
            src.put_pixel(1, 0, matte);
            src.put_pixel(4, top + 5, image::Rgba([255, 255, 255, 4]));
            src.put_pixel(5, caption + 1, image::Rgba([10, 48, 74, 2]));
            src.put_pixel(6, h - 1, matte);
            for theme in ["title", "title2", "title3"] {
                let key = format!("{theme}_{action}2");
                let display = title_without_matte(&key, &src).unwrap();
                assert_eq!(src.get_pixel(0, top), &matte);
                assert_eq!(display.get_pixel(0, caption).0[..3], DARK);
                assert_eq!(display.get_pixel(0, h - 1)[3], 0);
                assert!((top..caption + 4).all(|y| display.get_pixel(0, y)[3] == 0));
                for (x, y) in [(1, 0), (4, top + 5), (5, caption + 1), (6, h - 1)] {
                    assert_eq!(display.get_pixel(x, y), src.get_pixel(x, y));
                }
                assert!(title_without_matte(&format!("{theme}_{action}"), &src).is_none());
            }
            src.get_pixel_mut(0, top)[3] = 0;
            assert!(title_without_matte(&format!("title3_{action}2"), &src).is_none());
        }
    }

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
