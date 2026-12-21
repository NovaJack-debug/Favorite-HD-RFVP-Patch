//! Localized Steam controls. Keep the original NVSG extents, placement and
//! animation frames. Work in the decoder's straight-alpha BGRA color order.
use crate::font::Font;
use std::sync::OnceLock;

#[path = "steam_options.rs"]
mod options;

#[path = "classic_ui.rs"]
pub(crate) mod classic;
#[path = "ui_prefs.rs"]
pub(crate) mod prefs;

pub(crate) fn refresh(game: &mut crate::subsystem::world::GameData) {
    // Reload only visible UI resources through their normal graph loader.
    // Graph IDs, source rectangles, script state and input remain untouched.
    let slots: Vec<_> = game.motion_manager.graphs().iter().enumerate().filter_map(|(i, graph)| {
        let path = graph.get_texture_path();
        if path.is_empty() || !graph.get_texture_ready() { return None; }
        let key = path.replace('\\', "/").to_ascii_lowercase();
        let id = key.trim_start_matches("./").strip_prefix("graph/")?;
        is_ui(id).then(|| (i as u16, path.to_owned()))
    }).collect();
    for (i, path) in slots {
        if let Ok(bytes) = game.vfs.read_file(&path) {
            if let Err(err) = game.motion_manager.load_graph(i, &path, bytes) {
                log::warn!("Steam UI refresh {path}: {err}");
            }
        }
    }
}

fn is_ui(id: &str) -> bool {
    matches!(id,"opt_sheet1"|"opt_sheet2"|"opt_parts") ||
        (id.starts_with("opt_") && (id.contains("_pts") || id[4..].parse::<usize>().is_ok())) ||
        id.starts_with("menu_") || id.starts_with("sys_") ||
        (id.starts_with("fc_") && id.ends_with("_help")) || classic::album_control(id) ||
        matches!(id,"slf_load_bg" | "slf_save_bg") ||
        id.split_once('_').is_some_and(|(prefix,key)| matches!(prefix,"title"|"title2"|"title3") &&
            matches!(key.trim_end_matches(|c:char| c.is_ascii_digit()),"start"|"continue"|"album"|"option"|"end"))
}

pub(in crate::subsystem::resources) fn face() -> Option<&'static Font> {
    static FONT: OnceLock<Option<Font>> = OnceLock::new();
    FONT.get_or_init(|| {
        let dir = std::path::PathBuf::from(std::env::var_os("WINDIR")?).join("Fonts");
        ["msyhbd.ttc", "msyh.ttc", "simhei.ttf", "simsun.ttc"].iter()
            .filter_map(|file| Font::from_vec(std::fs::read(dir.join(file)).ok()?).ok())
            .find(|f| f.has_glyph('读') && f.has_glyph('档'))
    }).as_ref()
}

struct Canvas<'a> {
    pixels: &'a mut [u8],
    w: i32,
    h: i32,
    font: &'static Font,
}

impl Canvas<'_> {
    fn dot(&mut self, x: i32, y: i32, rgb: [u8; 3], a: u8) {
        if a == 0 || x < 0 || x >= self.w || y < 0 || y >= self.h { return; }
        let pos = ((y * self.w + x) * 4) as usize;
        let pixel = &mut self.pixels[pos..pos+4];
        let a = a as u32;
        let old = pixel[3] as u32 * (255 - a) / 255;
        for i in 0..3 {
            pixel[i] = ((rgb[2-i] as u32 * a + pixel[i] as u32 * old) / (a + old)) as u8;
        }
        pixel[3] = (a + old) as u8;
    }

    // Size is specified in logical pixels. Keep the measured size paired with
    // the same face used to rasterize each character, including missing glyphs.
    fn fit_box(&self, text: &str, max_w: i32, max_h: i32, size:f32, gap:i32) -> (f32,i32) {
        let style=prefs::style();
        let factor=style.scale();
        let mut px=size*factor;
        for _ in 0..6 {
            let mut width=-gap;
            let (mut top, mut bottom)=(0,0);
            for ch in text.chars() {
                let m=style.glyph(self.font,ch).metrics(ch,px);
                width+=m.advance_width.round() as i32+gap;
                top=top.max(m.ymin+m.height as i32);
                bottom=bottom.min(m.ymin);
            }
            let scale=(max_w as f32/width.max(1) as f32).min(max_h as f32/(top-bottom).max(1) as f32);
            if scale>=1.0 || px<=5. {return (px/factor,width.max(0))}
            px=(px*scale-0.25).max(5.);
        }
        (px/factor,max_w)
    }

    // Auto-fit preserves full labels. Manual size clips ink to the interior
    // of a single control so adjacent states in the atlas cannot be damaged.
    fn button_text(&mut self, text:&str, cx:i32, cy:i32, width:i32, size:f32, lit:bool, color:[u8;3]) {
        let width=width.max(1);
        let height=26;
        let mut buf=vec![0;(width*height*4) as usize];
        let mut c=Canvas {pixels:&mut buf,w:width,h:height,font:self.font};
        let (size,_) = c.fit_box(text, if prefs::style().settings.fit {width-2} else {i32::MAX}, height-4,size,0);
        if lit {
            c.glow(text,width/2,height/2,size,0,color,[180,235,255]);
        } else {
            c.label(text,width/2,height/2,size,0,color,color,0);
        }
        for (i,p) in buf.chunks_exact(4).enumerate() {
            self.dot(cx-width/2+i as i32%width, cy-height/2+i as i32/width,[p[2],p[1],p[0]],p[3]);
        }
    }

    // Use actual ink bounds so all CJK faces share the same visual center.
    fn label(&mut self, text: &str, cx: i32, cy: i32, size: f32, gap: i32,
             ink: [u8; 3], outline: [u8; 3], radius: i32) {
        let style=prefs::style();
        let size=size*style.scale();
        let mut points = Vec::new();
        let (mut left, mut top, mut right, mut bottom) = (i32::MAX, i32::MAX, i32::MIN, i32::MIN);
        let mut pen = 0;
        for ch in text.chars() {
            let (m, alpha) = style.glyph(self.font,ch).rasterize(ch, size);
            let x = pen + m.xmin;
            let y = -m.ymin - m.height as i32;
            left = left.min(x);
            right = right.max(x + m.width as i32);
            top = top.min(y);
            bottom = bottom.max(y + m.height as i32);
            for (i, &v) in alpha.iter().enumerate() {
                if v != 0 {
                    points.push((x + (i % m.width) as i32, y + (i / m.width) as i32, v));
                }
            }
            pen += m.advance_width.round() as i32 + gap;
        }
        let dx = cx - (left + right) / 2;
        let dy = cy - (top + bottom) / 2;
        if radius > 0 {
            for &(x, y, a) in &points {
                for j in -radius..=radius {
                    for i in -radius..=radius {
                        if i*i + j*j <= radius*radius + 1 {
                            self.dot(x + dx + i, y + dy + j, outline, a);
                        }
                    }
                }
            }
        }
        for (x, y, a) in points { self.dot(x + dx, y + dy, ink, a); }
    }
}

// Start each redraw with the original source frames of the appropriate tab.
// Canvas works in NVSG's BGRA order; the render atlas uses RGBA.
pub(crate) fn interface_tab(source: &image::RgbaImage, text: &str) -> Option<image::RgbaImage> {
    let (w, h) = source.dimensions();
    if h != 30 || !matches!(w, 405 | 675 | 750 | 990) {
        return None;
    }
    let mut strip = source.clone();
    for pixel in strip.pixels_mut() {
        pixel.0.swap(0, 2);
    }
    let mut c = Canvas { pixels: strip.as_mut(), w: w as i32, h: 30, font: face()? };
    if crate::script::parser::steam_memoria::chinese() && matches!(w, 405 | 675) {
        let width = w as i32 / 3;
        for state in 0..3 {
            options::button(&mut c, state * width, 0, width, state, text);
        }
    } else {
        classic::interface_tab(&mut c, text)?;
    }
    for pixel in strip.pixels_mut() {
        pixel.0.swap(0, 2);
    }
    Some(strip)
}

// The GPU sheet is RGBA. Reuse the UI lettering mask only where both
// native sheets contain ink. Require a white core to spare sunlit grass.
pub(crate) fn clear_interface_labels(pixels: &mut [u8], stars: bool) -> Option<()> {
    if pixels.len() != 1920 * 1080 * 4 {
        return None;
    }
    let mut c = Canvas { pixels, w: 1920, h: 1080, font: face()? };
    let mut erase = |x, y, w, h| {
        c.clear_masked(x, y, w, h, |p| p[0] > 190 && p[1] > 193 && p[2] > 193);
    };
    if stars {
        erase(73, 78, 363, 40);
        for y in [770, 805, 840, 875] {
            erase(181, y - 16, 270, 32);
        }
        erase(1418, 773, 316, 34);
    } else {
        erase(157, 79, 246, 31);
        erase(242, 782, 265, 34);
        erase(242, 870, 265, 39);
        for x in [575, 1015, 1455] {
            erase(x - 6, 744, 400, 33);
        }
        erase(569, 833, 50, 34);
        erase(1009, 833, 320, 34);
    }
    Some(())
}

pub(super) fn localize(name: &str, width: u16, height: u16, pixels: &mut [u8]) {
    let chinese = crate::script::parser::steam_memoria::chinese();
    // The HD Port and EH translations already ship Chinese controls.
    if std::env::var_os("FAVORITE_HD_STEAM_PORT").is_some() { return; }
    let eh = match std::env::var("FAVORITE_HD_STEAM_EH").as_deref() {
        Ok("cn" | "bili") => return,
        Ok("patched" | "1") => true,
        _ => false,
    };
    if !eh && !chinese && std::env::var_os("FAVORITE_HD_STEAM_SAVE").is_none() { return; }
    let key = name.replace('\\', "/").to_ascii_lowercase();
    let Some(id) = key.trim_start_matches("./").strip_prefix("graph/") else { return };
    if !is_ui(id) { return; }
    if !chinese && !matches!(id, "opt_sheet1" | "opt_parts") { return; }
    let font = if eh {
        static LATIN: OnceLock<Option<Font>> = OnceLock::new();
        LATIN.get_or_init(|| {
            let dir = std::path::PathBuf::from(std::env::var_os("WINDIR")?).join("Fonts");
            ["segoeui.ttf", "arial.ttf"].iter()
                .find_map(|name| Font::from_vec(std::fs::read(dir.join(name)).ok()?).ok())
        }).as_ref().or_else(face)
    } else { face() };
    let Some(font) = font else { return };
    let (w,h) = (width as i32, height as i32);
    let mut c = Canvas { pixels, w, h, font };
    if eh {
        options::eh_font_controls(&mut c,id);
        return;
    }
    if id.starts_with("opt_") {
        if chinese { options::draw(&mut c,id); }
        else { options::english_font_controls(&mut c,id); }
        return;
    }
    let white = [255; 3];
    let dark = [29, 77, 98];
    let aqua = [19, 175, 198];
    if id.starts_with("title") {
        classic::steam_title(&mut c,id);
        return;
    }
    if let Some(question)=classic::question(id) {
        c.pixels.fill(0);
        let (size,_) = c.fit_box(question,w-14,h-2,42.,2);
        c.glow(question,w/2,h/2,size,2,white,dark);
        return;
    }
    if id == "menu_bg" && (w,h) == (1161,1064) {
        // Keep the checkbox, frame and translucency around the label.
        for y in 585..615 {
            let src = ((y*w+585)*4) as usize;
            for x in 297..575 {
                c.pixels.copy_within(src..src+4, ((y*w+x)*4) as usize);
            }
        }
        c.label("显示确认对话框", 400, 598, 25.0, 2, white, dark, 0);
        return;
    }
    if matches!(id, "menu_yes_1" | "menu_yes_2" | "menu_no_1" | "menu_no_2") {
        if prefs::style().settings.keep_art {return}
        let hover = id.ends_with('2');
        c.pixels.fill(0);
        c.label(if id.starts_with("menu_yes") { "是" } else { "否" },
                w/2, 30, if hover { 53.0 } else { 44.0 }, 0, white, if hover { aqua } else { dark }, 2);
        for x in 9..w-9 { c.dot(x, h-10, if hover { aqua } else { white }, 235); }
        return;
    }
    // The hover sprite contains a horizontal guide and a displaced circle.
    let (short, long, center) = match id.trim_end_matches(['1','2']) {
        "sys_save_" => ("存档", "保存游戏进度", 1015),
        "sys_load_" => ("读档", "读取游戏存档", 1025),
        "sys_hidewin_" => ("隐藏", "隐藏对话框", 1022),
        "sys_undo_" => ("回退", "返回上一选择", 1013),
        "sys_config_" => ("设置", "调整游戏设置", 1016),
        "sys_title_" => ("标题", "返回标题画面", 1016),
        "sys_exit_" => ("退出", "退出游戏", 1026),
        "sys_return_" => ("返回", "继续游戏", 1025),
        _ => return,
    };
    if h != 125 || !matches!(w,125|1137|1138) { return; }
    let hover = w > 125;
    let cx = if hover { center } else { 62 };
    c.pixels.fill(0);
    if hover {
        for x in 0..w { c.dot(x,62,white,225); c.dot(x,63,white,170); }
        let (size,width)=c.fit_box(long,320,31,32.,1);
        c.label(long,cx-77-width/2,44,size,1,white,dark,1);
    }
    for y in 0i32..125 {
        for x in cx-62..=cx+62 {
            let r = (((x-cx).pow(2) + (y-62).pow(2)) as f32).sqrt();
            let color = if r >= 59.0 { [185,227,236] } else if hover {
                [28, 158, 185]
            } else {
                [29, 77+(125-y) as u8/4, 97+(125-y) as u8/4]
            };
            c.dot(x,y,color,((62.5-r).clamp(0.0,1.0)*250.0) as u8);
        }
    }
    let (size,_)=c.fit_box(short,105,66,43.,2);
    c.label(short, cx, 62, size, 2, white, dark, 0);
}
