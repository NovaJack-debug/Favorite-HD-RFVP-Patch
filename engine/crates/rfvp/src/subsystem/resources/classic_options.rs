//! Layout tables for the two 1920x1080 retail option screens.
use super::{Canvas, Game, DARK, TITLES, WHITE};
const CONFIRM: [&str; 7] = [
    "快速读档",
    "覆盖存档",
    "删除存档",
    "返回上一个选项",
    "恢复默认设置",
    "返回标题画面",
    "退出游戏",
];

// The voice page shares the background, without the main page's lettering.
// Read just that one UI entry with the engine's pack reader, without loading
// a second texture or modifying the game's VFS.
#[cfg(feature = "zlib-flate2")]
fn paired_sheet() -> Option<Vec<u8>> {
    use crate::host_api::std_fs::StdFile;
    use crate::script::parser::Nls;
    use crate::subsystem::resources::vfs::{HostPackFile, VfsFile};
    use std::{fs::File, io::Read, sync::Arc};
    let root = crate::utils::file::app_base_path();
    let base = root.get_path();
    let mut reader: Box<dyn Read> = if let Ok(f) = File::open(base.join("graph/opt_sheet2")) {
        Box::new(f)
    } else {
        let src = HostPackFile::new(StdFile(File::open(base.join("graph.bin")).ok()?)).ok()?;
        let pack =
            VfsFile::from_pack_source("graph".to_owned(), Arc::new(src), Nls::ShiftJIS).ok()?;
        Box::new(pack.open_stream("opt_sheet2").ok()?)
    };
    let mut hdr = [0; 44];
    reader.read_exact(&mut hdr).ok()?;
    if &hdr[0..4] != b"hzc1"
        || &hdr[12..16] != b"NVSG"
        || hdr[8..12] != [32, 0, 0, 0]
        || hdr[18..24] != [0, 0, 128, 7, 56, 4]
    {
        return None;
    }
    let mut data = vec![0; 1920 * 1080 * 3];
    flate2::read::ZlibDecoder::new(reader)
        .read_exact(&mut data)
        .ok()?;
    Some(data)
}

pub(super) fn sheet(c: &mut Canvas<'_>, g: Game, main: bool) {
    if (c.w, c.h) != (1920, 1080) {
        return;
    }
    let star = g.stars();
    #[cfg(feature = "zlib-flate2")]
    let clean = if main { paired_sheet() } else { None };
    #[cfg(not(feature = "zlib-flate2"))]
    let clean: Option<Vec<u8>> = None;
    // Do not overwrite the rules, percentages, sliders or either preview.
    let line = |c: &mut Canvas<'_>, x: i32, y: i32, width: i32, text: &str, size: f32| {
        let half = if !star && y == 95 { 13 } else { 14 };
        let use_pair = main
            && if star {
                (133..=750).contains(&y)
            } else {
                (124..=740).contains(&y)
            };
        if let Some(src) = clean.as_ref().filter(|_| use_pair) {
            for row in y - half..y + half {
                let off = (row * 1920 + x - 3) as usize;
                for i in off..off + width as usize {
                    c.pixels[i * 4..i * 4 + 3].copy_from_slice(&src[i * 3..i * 3 + 3]);
                }
            }
        } else {
            c.clear_type(x - 3, y - half, width, half * 2);
        }
        c.left(text, x, y, width - 7, size + 2., WHITE);
    };
    if star {
        line(c, 296, 49, 104, "环境设置", 22.);
        if main {
            // EH reuses the character-page heading on the first sheet.
            for (col, (first, last, heading)) in [
                (1, 7, "系统设置"),
                (8, 16, "声音设置"),
                (17, 24, "文字设置"),
                (25, 33, "演出设置"),
            ]
            .into_iter()
            .enumerate()
            {
                let x = 90 + 445 * col as i32;
                line(
                    c,
                    x - 10,
                    99,
                    if col == 0 { 348 } else { 198 },
                    heading,
                    25.,
                );
                for index in first..=last {
                    let y = 150 + (index - first) as i32 * 80;
                    line(c, x, y, 391, TITLES[index], 22.);
                }
            }
            for (i, s) in CONFIRM.iter().enumerate() {
                line(c, 190, 665 + i as i32 * 35, 230, s, 21.);
            }
        } else {
            line(c, 80, 99, 344, "角色语音与文字颜色", 25.);
            for (x, i) in [(90, 34), (980, 35), (1425, 36)] {
                if i != 36 || g == Game::Memoria {
                    line(c, x, 790, 340, TITLES[i], 22.);
                }
            }
        }
    } else if main {
        for (col, (first, last, heading)) in [
            (1, 7, "系统设置"),
            (25, 33, "演出设置"),
            (8, 16, "声音设置"),
            (17, 24, "文字设置"),
        ]
        .into_iter()
        .enumerate()
        {
            let x = 135 + 440 * col as i32;
            line(c, x + 24, 95, 190, heading, 23.);
            for i in first..=last {
                line(c, x, 130 + (i - first) as i32 * 90, 420, TITLES[i], 23.);
            }
        }
        for (i, s) in CONFIRM.iter().enumerate() {
            line(c, 250, 710 + 30 * i as i32, 223, s, 20.);
        }
    } else {
        line(c, 159, 95, 334, "角色语音与文字颜色", 23.);
        line(c, 145, 800, 414, "所选角色的语音音量与文字颜色", 22.);
    }
}

fn button(c: &mut Canvas<'_>, x: i32, y: i32, w: i32, state: i32, text: &str) {
    let m = if y == 0 { 16 } else { 9 };
    let p = ((y + 1) * c.w + x + w / 2) as usize * 4;
    let bg = c.pixels[p..p + 4].try_into().unwrap();
    c.fill_rect(x + m, y + 3, w - 2 * m, 24, bg);
    c.button_text(
        text,
        x + w / 2,
        y + 15,
        w - 2 * m - 2,
        22.,
        state != 0,
        WHITE,
    );
}

pub(super) fn interface_tab(c: &mut Canvas<'_>, g: Game, text: &str) {
    let width = c.w / 3;
    for state in 0..3 {
        let x = state * width;
        if g.stars() {
            button(c, x, 0, width, state, text);
        } else {
            diamond(c, g, x, 0, width, state, text);
        }
    }
}

fn stars(c: &mut Canvas<'_>, _g: Game) {
    if c.w != 1500 || !matches!(c.h, 855 | 885) {
        return;
    }
    for (y, start, w, labels) in [
        (0, 0, 135, "常规设置"),
        (0, 405, 225, "角色语音设置"),
        (30, 1140, 120, "恢复默认"),
        (60, 0, 120, "窗口|全屏|固定全屏"),
        (90, 0, 185, "隐藏对话框|打开菜单"),
        (120, 0, 185, "是|否"),
        (150, 0, 86, "不隐藏|5 秒|10 秒|20 秒"),
        (180, 0, 120, "系统|样式一|样式二"),
        (210, 0, 185, "暂停|继续播放"),
        (240, 0, 185, "降低音量|保持音量"),
        (270, 0, 185, "高清版|原版"),
        (300, 0, 185, "仅已读|全部文字"),
        (330, 0, 185, "不取消|取消"),
        (360, 0, 120, "标准|快速|关闭"),
        (390, 0, 86, "全部|事件|特别|关闭"),
        (420, 0, 120, "空格跳过|全部跳过|不跳过"),
        (450, 0, 185, "不缩短|缩短"),
        (855, 0, 185, "本篇|永恒之心"),
    ] {
        if y >= c.h {
            continue;
        }
        for (n, s) in labels.split('|').enumerate() {
            for state in 0..3 {
                button(c, start + (3 * n as i32 + state) * w, y, w, state, s);
            }
        }
    }
    for (state, x) in [270, 650, 760].into_iter().enumerate() {
        button(c, x, 558, 110, state as i32, "选择字体");
    }
}

// Sample along the original horizontal gradient. Keep the decorative ends,
// selected-state diamonds, translucent fills and the active hit regions.
fn diamond(c: &mut Canvas<'_>, g: Game, x: i32, y: i32, w: i32, state: i32, s: &str) {
    let top = y < 90;
    let (half, margin, center) = if top { (10, 44, 15) } else { (14, 17, 20) };
    let sample = y + center - half;
    for j in 1..half * 2 {
        let distance = (j - half).abs();
        let inset = if top {
            margin
        } else {
            (17 - distance).max(4 + distance)
        };
        for col in inset..w - inset {
            let sample_col = if top { col } else { col.clamp(18, w - 19) };
            let src = ((sample * c.w + x + sample_col) * 4) as usize;
            let dst = (((sample + j) * c.w + x + col) * 4) as usize;
            c.pixels.copy_within(src..src + 4, dst);
        }
    }
    c.button_text(
        s,
        x + w / 2,
        y + center,
        w - 2 * margin - 2,
        if top { 20. } else { 21. },
        false,
        if state == 2 { g.dark() } else { WHITE },
    );
}

fn trilogy(c: &mut Canvas<'_>, g: Game) {
    if (c.w, c.h) != (1740, 1128) {
        return;
    }
    for (y, start, w, labels) in [
        (0, 0, 250, "常规设置"),
        (0, 750, 330, "角色语音设置"),
        (30, 0, 250, "恢复默认"),
        (90, 0, 130, "窗口|全屏|固定全屏"),
        (130, 0, 200, "隐藏对话框|打开菜单"),
        (170, 0, 200, "是|否"),
        (210, 0, 90, "不隐藏|5 秒|10 秒|20 秒"),
        (250, 0, 130, "系统|样式一|样式二"),
        (290, 0, 200, "暂停|继续播放"),
        (330, 0, 130, "标准|快速|关闭"),
        (370, 0, 90, "全部|事件|特别|关闭"),
        (410, 0, 130, "空格跳过|全部跳过|不跳过"),
        (450, 0, 200, "不缩短|缩短"),
        (490, 0, 200, "降低音量|保持音量"),
        (530, 0, 200, "高清版|原版"),
        (570, 0, 200, "仅已读|全部文字"),
        (610, 0, 200, "不取消|取消"),
    ] {
        for (n, s) in labels.split('|').enumerate() {
            for state in 0..3 {
                diamond(c, g, start + (3 * n as i32 + state) * w, y, w, state, s);
            }
        }
    }
    for (state, x) in [270, 690, 840].into_iter().enumerate() {
        diamond(c, g, x, 728, 150, state as i32, "选择字体");
    }
}

// Both families share the setting semantics, but use different hover IDs.
fn setting_index(star: bool, n: usize) -> Option<usize> {
    Some(if star {
        match n {
            1..=33 => n,
            101..=103 => n - 67,
            _ => return None,
        }
    } else {
        match n {
            1..=7 => n,
            8..=16 => n + 17,
            17 => 8,
            18 | 19 => 9,
            20 => 10,
            21 | 22 => 11,
            23..=31 => n - 11,
            32..=36 => n - 12,
            37 => 37,
            _ => return None,
        }
    })
}

#[test]
fn classic_ui_help_ids() {
    for n in (1..=33).chain(101..=103) {
        assert!(setting_index(true, n).is_some());
    }
    for n in 1..=37 {
        assert!(setting_index(false, n).is_some());
    }
    assert_eq!(setting_index(false, 12), Some(29));
    assert_eq!(setting_index(false, 27), Some(16));
    assert_eq!(setting_index(false, 31), Some(20));
    assert_eq!(setting_index(false, 32), Some(20));
    assert_eq!(setting_index(false, 35), Some(23));
    assert_eq!(setting_index(false, 36), Some(24));
    assert_eq!(setting_index(false, 103), None);
    assert_eq!(setting_index(true, 37), None);
}

fn help(c: &mut Canvas<'_>, g: Game, n: usize) {
    let Some(i) = setting_index(g.stars(), n) else {
        return;
    };
    if c.h < 40 || c.w < 180 {
        return;
    }
    let text = match i {
        1 => "窗口模式可调整窗口大小。全屏模式铺满屏幕，固定全屏在切换窗口时保持全屏显示。",
        2 => "选择单击鼠标右键时隐藏对话框，或打开游戏菜单。",
        3 => "打开选项或确认对话框时，自动将鼠标指针移到按钮上。",
        4 => "鼠标静止一段时间后自动隐藏指针。移动鼠标即可重新显示。",
        5 => "使用系统默认指针，或选择游戏内的指针样式。",
        6 => "切换到其他窗口时，暂停游戏或让游戏继续播放。",
        7 => "勾选需要再次确认的操作。取消勾选后将直接执行该操作。",
        8 => "调节游戏的整体音量。",
        9 => "调节背景音乐的音量。",
        10 => "调节角色语音的音量。",
        11 => "调节场景音效的音量。",
        12 => "调节环境音的音量。",
        13 => "调节按钮、菜单等系统音效的音量。",
        14 => "手动推进文字时，停止当前语音或让语音继续播放。",
        15 => "播放角色语音时，降低背景音乐的音量或保持原有音量。",
        16 => "高清版使用重新编曲的背景音乐，原版使用最初的背景音乐。",
        17 => "调整对话和独白中文字逐字显示的速度。",
        18 => "调整自动播放时独白的翻页速度。",
        19 => "调整自动播放时对话的翻页速度。",
        20 => "仅已读会在未读文字处停下。全部文字也会跳过未读内容。",
        21 => "按住 Ctrl 键时，仅跳过已读文字或跳过全部文字。",
        22 => "出现选项时，选择是否停止快进和自动播放。",
        23 => "从字体列表中选择正文使用的字体。",
        24 => "数值越大，对话框越不透明。调至 0 时完全透明。",
        25 => "调整对话框出现和消失的速度。关闭后直接显示或隐藏。",
        26 => "调整立绘切换的速度。关闭后直接切换立绘。",
        27 => "调整事件 CG 和背景切换的速度。关闭后直接切换画面。",
        28 => "调整场景内视角移动的速度。关闭后直接切换视角。",
        29 => "选择应用缩放特效的场景范围。关闭后不使用缩放特效。",
        30 => "选择仅按空格时跳过特效、推进文字时总是跳过，或完整播放特效。",
        31 => "阅读已读文字时，可缩短演出时间。",
        32 => "根据画面焦点自动虚化背景。",
        33 => "根据场景中的时间变化，调整画面的色调。",
        34 => "拖动红、绿、蓝三个滑块，调整所选角色的文字颜色。",
        35 => "单独调整所选角色的语音音量。",
        36 => "选择使用本篇或《永恒之心》中的千波语音。",
        37 => "调整所选角色的语音音量。拖动红、绿、蓝滑块可改变台词的文字颜色。",
        _ => return,
    };
    let title = if i == 37 {
        "角色语音与文字颜色"
    } else {
        TITLES[i]
    };
    c.pixels.fill(0);
    let title_size = if c.h < 48 { 18. } else { 21. };
    c.left(title, 2, 11, c.w - 4, title_size, WHITE);
    let size = if c.h < 48 { 18. } else { 21. };
    let mut lines = vec![text];
    if c.h >= 68 && c.fit(text, c.w - 6, size).0 < size {
        if let Some(pos) = text
            .char_indices()
            .filter(|(_, ch)| matches!(ch, '。' | '，' | '、'))
            .map(|(i, ch)| i + ch.len_utf8())
            .filter(|&p| p < text.len())
            .min_by_key(|p| p.abs_diff(text.len() / 2))
        {
            lines = vec![&text[..pos], &text[pos..]];
        }
    }
    let step = ((c.h - 22) / lines.len() as i32).min(26);
    for (j, part) in lines.iter().enumerate() {
        c.left(
            part,
            3,
            22 + j as i32 * step + step / 2,
            c.w - 6,
            size,
            WHITE,
        );
    }
}

pub(super) fn draw(c: &mut Canvas<'_>, g: Game, id: &str) {
    match id {
        "opt_sheet1" | "opt_sheet2" => sheet(c, g, id == "opt_sheet1"),
        "opt_parts" => {
            if g.stars() {
                stars(c, g)
            } else {
                trilogy(c, g)
            }
        }
        _ if id.starts_with("opt_m_pts")
            || id.starts_with("opt_s_pts")
            || id.starts_with("opt_o_pts")
            || id.starts_with("opt_v_pts") =>
        {
            portraits(c, g, id)
        }
        _ => {
            if let Some(n) = id
                .strip_prefix("opt_")
                .and_then(|s| s.parse::<usize>().ok())
            {
                help(c, g, n)
            }
        }
    }
}

// Only paint the name strips in known states. The ? tiles are deliberately
// distinct, even where the face itself has already been unlocked.
fn portraits(c: &mut Canvas<'_>, g: Game, id: &str) {
    let Some((kind, page)) = id.split_once("_pts") else {
        return;
    };
    let visible = matches!(kind, "opt_m" | "opt_s");
    if g.stars() {
        let names: &[&str] = match (g, page) {
            (_, "1") => &[
                "梅娅",
                "南星明日步",
                "姬榊小桃",
                "姬榊小雨",
                "苍衣铃",
                "小河坂千波",
            ],
            (_, "2") => &[
                "乙津梦",
                "诹访雪菜",
                "苍铃叶",
                "小河坂诗乃",
                "姬榊万夜花",
                "飞鸟未来",
            ],
            (Game::Memoria, "3") => &[
                "冈泉温土",
                "南星总一郎",
                "三岛大河",
                "莲",
                "飞鸟伊麻",
                "护士",
            ],
            (Game::Eh, "3") => &["南星总一郎", "大河", "莲", "飞鸟伊麻", "护士", "小卡"],
            (Game::Memoria, "4") => &["小卡", "小河坂洋", "其他女性", "其他男性", "女孩"],
            (Game::Eh, "4") => &["小河坂洋", "其他女性", "其他男性"],
            _ => return,
        };
        if c.h != 580 || c.w != 300 * names.len() as i32 {
            return;
        }
        for (i, s) in names.iter().enumerate() {
            if !visible && !s.starts_with("其他") {
                continue;
            }
            for (dx, y) in [(0, 260), (150, 260), (0, 550)] {
                let x = i as i32 * 300 + dx;
                c.repeat_column(x + 5, y + 2, 140, 26, x + 5);
                let (px, _) = c.fit_box(s, 138, 24, 21., 0);
                c.label(s, x + 75, y + 15, px, 0, g.dark(), WHITE, 0);
            }
        }
        return;
    }
    if !visible {
        return;
    }
    let names: &[&str] = match (g, page) {
        (Game::World, "1") => &[
            "二阶堂真红",
            "观波加奈",
            "如月澪",
            "敷岛镜",
            "东峰司",
            "莲",
            "白",
            "夏目铃",
        ],
        (Game::World, "2") => &[
            "一之濑步",
            "雾岛时雨",
            "神埼彻",
            "鹿野上悠马",
            "其他男性",
            "其他女性",
        ],
        (Game::Light, "1") => &[
            "二阶堂真红",
            "观波加奈",
            "如月澪",
            "敷岛镜",
            "东峰司",
            "二阶堂蓝",
            "莲",
            "白",
            "夏目铃",
            "一之濑步",
            "雾岛时雨",
        ],
        (Game::Light, "2") => &[
            "神埼彻",
            "敷岛莲也",
            "九重静",
            "九重纱夏",
            "二阶堂青空",
            "鹿野上悠马",
            "其他男性",
            "其他女性",
        ],
        (Game::Red, "1") => &[
            "二阶堂真红",
            "二阶堂青空",
            "观波加奈",
            "如月澪",
            "敷岛镜",
            "东峰司",
            "二阶堂蓝",
            "莲",
        ],
        (Game::Red, "2") => &[
            "敷岛莓",
            "夏目铃",
            "雾岛时雨",
            "鹿野上悠马",
            "其他男性",
            "其他女性",
        ],
        (Game::Light, "3") => &["时雨", "彻", "莲也", "静", "纱夏"],
        (Game::Light, "4") => &["青空", "悠马", "其他"],
        (Game::Red, "3") => &["莓", "铃", "时雨", "悠马"],
        _ => return,
    };
    if c.h == 1240 {
        let w = if g == Game::Light { 165 } else { 230 };
        if c.w % w != 0 || c.w / w > names.len() as i32 {
            return;
        }
        for (i, s) in names.iter().take((c.w / w) as usize).enumerate() {
            let x = i as i32 * w + w / 2;
            for y in [270, 580, 890] {
                // Interpolate clean rows at the centre of the diamond's vertical gradient.
                let sample = |dy: i32| {
                    let p = (((y + dy) * c.w + x) * 4) as usize;
                    <[u8; 4]>::try_from(&c.pixels[p..p + 4]).unwrap()
                };
                let (a, b) = (sample(-15), sample(15));
                for dy in -13..=13 {
                    let bg = std::array::from_fn(|i| {
                        ((a[i] as i32 * (15 - dy) + b[i] as i32 * (15 + dy) + 15) / 30) as u8
                    });
                    c.fill_rect(x - 71, y + dy, 142, 1, bg);
                }
                c.label(
                    s,
                    x,
                    y,
                    24.,
                    0,
                    if y == 890 { g.dark() } else { WHITE },
                    DARK,
                    0,
                );
            }
        }
    } else if matches!((g, c.h), (Game::Light, 370) | (Game::Red, 368)) {
        let w = if g == Game::Light { 67 } else { 82 };
        if c.w % (w * 2) != 0 || c.w / (w * 2) > names.len() as i32 {
            return;
        }
        for (i, s) in names.iter().take((c.w / (w * 2)) as usize).enumerate() {
            for (dx, base) in [(0, 0), (w, 0), (0, c.h / 2)] {
                let x = 2 * i as i32 * w + dx;
                let bottom = base + c.h / 2 - 1;
                let tall = *s == "其他";
                let [r, green, b] = g.dark();
                let h = if tall { 38 } else { 21 };
                c.fill_rect(x + 1, bottom - h, w - 2, h, [b, green, r, 255]);
                let (px, _) = c.fit_box(s, w - 4, 18, 19., 0);
                c.label(s, x + w / 2, bottom - h + 10, px, 0, WHITE, DARK, 0);
                if tall {
                    let (px, _) = c.fit_box("男女", w - 4, 17, 18., 0);
                    c.label("男女", x + w / 2, bottom - 9, px, 0, WHITE, DARK, 0);
                }
            }
        }
    }
}
