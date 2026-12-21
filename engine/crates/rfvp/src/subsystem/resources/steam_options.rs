//! Build 18442840. All positions are local to the original HD textures.
use super::Canvas;
use crate::script::parser::steam_memoria::setting;

const WHITE: [u8;3] = [255;3];
const ICE: [u8;3] = [187,237,255];
const EDGE: [u8;3] = [12,65,86];

// Straight BGRA samples from the HD control atlas. The field and popup
// have different alpha from either state of the buttons.
const NORMAL: [u8;4] = [160,127,48,102];
const ACTIVE: [u8;4] = [255,232,184,153];
const FIELD: [u8;4] = [160,127,48,153];
const POPUP: [u8;4] = [160,127,48,204];

pub(super) const TITLES: [&str; 37] = [
    "", "显示模式", "右键功能", "自动移动鼠标指针", "自动隐藏鼠标指针", "指针样式",
    "切换到其他窗口时", "显示确认对话框", "主音量", "背景音乐", "角色语音", "音效",
    "环境音", "系统音效", "手动翻页时停止语音", "语音播放时的背景音乐", "音乐版本",
    "文字显示速度", "自动播放速度 · 独白", "自动播放速度 · 对话", "快进范围",
    "Ctrl 键快进范围", "出现选项后取消快进和自动播放", "文字字体", "对话框不透明度",
    "对话框特效", "立绘特效", "事件 CG 与背景特效", "场景视角切换", "画面缩放特效",
    "推进文字时跳过特效", "已读文字演出", "背景虚化", "时段滤镜",
    "所选角色的文字颜色", "所选角色的语音音量", "千波的语音版本",
];

impl Canvas<'_> {
    pub(super) fn fill_rect(&mut self, x:i32, y:i32, w:i32, h:i32, bgra:[u8;4]) {
        for row in y..y+h {
            let start = ((row*self.w+x)*4) as usize;
            for px in self.pixels[start..start + w as usize*4].chunks_exact_mut(4) {
                px.copy_from_slice(&bgra);
            }
        }
    }

    pub(super) fn fit(&self, text:&str, max:i32, size:f32) -> (f32, i32) {
        self.fit_box(text,max,(size*1.03).round() as i32,size,0)
    }

    pub(super) fn left(&mut self, text:&str, x:i32, y:i32, max:i32, size:f32, color:[u8;3]) {
        if text.is_empty() { return; }
        let (size,width) = self.fit(text,max,size);
        self.label(text,x+width/2,y,size,0,color,EDGE,1);
    }

    // Limit reconstruction to the white lettering and its antialiased edge.
    // The two sheets share a few labels, so neither has a clean source there.
    pub(super) fn clear_type(&mut self, x:i32, y:i32, w:i32, h:i32) {
        self.clear_masked(x,y,w,h,|p| p[0] > 180 && p[1] > 172 && p[2] > 125);
    }
    pub(super) fn clear_masked(&mut self, x:i32, y:i32, w:i32, h:i32, ink:impl Fn(&[u8])->bool) {
        let mut mask = vec![false; (w*h) as usize];
        let mut region = Vec::new();
        let stride = self.w as usize * 4;
        for j in 2..h-2 {
            for i in 2..w-2 {
                let off = (((y+j)*self.w+x+i)*4) as usize;
                let p = &self.pixels[off..off+3];
                if ink(p) {
                    for v in j-2..=j+2 {
                        mask[(v*w+i-2) as usize..(v*w+i+3) as usize].fill(true);
                    }
                }
            }
        }
        for i in 0..w {
            let mut j = 0;
            while j < h {
                if !mask[(j*w+i) as usize] { j+=1; continue; }
                let start = j;
                while j<h && mask[(j*w+i) as usize] { j+=1; }
                let first = (((y+start-1)*self.w+x+i)*4) as usize;
                let length = (j-start+1) as usize;
                for k in 1..length {
                    let off = first+k*stride;
                    region.push(off);
                    for ch in 0..3 {
                        let a = self.pixels[first+ch] as usize;
                        let b = self.pixels[first+length*stride+ch] as usize;
                        self.pixels[off+ch] = ((a*(length-k)+b*k)/length) as u8;
                    }
                }
            }
        }
        for _ in 0..6 {
            for &off in &region {
                for p in off..off+3 {
                    let buf = &self.pixels;
                    self.pixels[p] = ((buf[p-stride] as u16 + buf[p+stride] as u16
                        + buf[p-4] as u16 + buf[p+4] as u16 + 2)/4) as u8;
                }
            }
        }
    }
}

// Both pages use the same art. The second also has an intact 380x80
// background for the text preview. Read it without re-entering the decoder.
#[cfg(feature="zlib-flate2")]
fn restore_art(c:&mut Canvas<'_>, columns:bool) -> Option<()> {
    use std::io::Read;
    let base = crate::utils::file::app_base_path();
    let mut file = std::fs::File::open(base.get_path().join("graph/opt_sheet2")).ok()?;
    let mut hdr = [0;44];
    file.read_exact(&mut hdr).ok()?;
    if &hdr[..4]!=b"hzc1" || &hdr[12..16]!=b"NVSG" || hdr[18..24]!=[1,0,128,7,56,4] ||
       u32::from_le_bytes(hdr[8..12].try_into().ok()?)!=32 { return None; }
    let mut clean = vec![0; 1920*4*890];
    flate2::read::ZlibDecoder::new(file).read_exact(&mut clean).ok()?;
    if columns {
        let band = 1920*4*128..1920*4*754;
        c.pixels[band.clone()].copy_from_slice(&clean[band]);
    }
    for row in 0..80 {
        let src = ((810+row)*1920+535)*4;
        let dst = ((765+row)*1920+980)*4;
        c.pixels[dst..dst+380*4].copy_from_slice(&clean[src..src+380*4]);
    }
    Some(())
}

fn frame(c:&mut Canvas<'_>, x:i32, y:i32, w:i32, h:i32, line:i32) {
    for (left,top,width,height) in [(x,y,w,line),(x,y+h-line,w,line),
                                     (x,y,line,h),(x+w-line,y,line,h)] {
        c.fill_rect(left,top,width,height,[255;4]);
    }
}

fn font_preview(c:&mut Canvas<'_>, columns:bool) -> bool {
    #[cfg(feature="zlib-flate2")]
    let restored = restore_art(c,columns).is_some();
    #[cfg(not(feature="zlib-flate2"))]
    let restored = false;
    if !restored {
        frame(c,980,765,380,80,2);
    }
    // The script draws only the filled fraction of the opacity bar.
    frame(c,980,735,325,15,1);
    restored
}

// Steam EH retains the original HD list and preview. Restore only the
// empty input fields and the three missing states of the font button.
pub(super) fn eh_font_controls(c: &mut Canvas<'_>, id: &str) {
    match (id, c.w, c.h) {
        ("opt_sheet1", 1920, 1080) => c.left("Text Font", 980, 630, 350, 25., WHITE),
        ("opt_parts", 1500, 855) => font_picker(c, "Select font"),
        _ => {}
    }
}

pub(super) fn english_font_controls(c:&mut Canvas<'_>, id:&str) {
    match (id,c.w,c.h) {
        ("opt_sheet1",1920,1080) => {
            font_preview(c,false);
            c.left("Text Font",980,630,350,25.0,WHITE);
        },
        ("opt_parts",1500,885) => font_picker(c,"Select font"),
        _ => {}
    }
}

// The Steam atlas has transparent holes where the HD script still samples
// its font controls. Keep the normal and highlighted UVs and the list hit
// areas. The engine supplies the installed font names and scroll buttons.
fn font_picker(c:&mut Canvas<'_>, label:&str) {
    let eh = c.h == 855;
    let (field, normal, active, ink) = if eh {
        ([103,140,0,153], [103,140,0,102], [254,255,184,153], [3,79,74])
    } else {
        (FIELD, NORMAL, ACTIVE, EDGE)
    };
    for x in [0,380] {
        c.fill_rect(x,558,265,30,field);
        frame(c,x,558,265,30,1);
    }
    for (state,x) in [270,650,760].into_iter().enumerate() {
        // Reuse only the left and right borders of a local 120-pixel button.
        let sample = state as i32*120;
        for row in 0..30 {
            for (from,to) in [(sample,x),(sample+111,x+101)] {
                let src = (((60+row)*c.w+from)*4) as usize;
                let dst = (((558+row)*c.w+to)*4) as usize;
                c.pixels.copy_within(src..src+9*4,dst);
            }
        }
        let bg = if state==0 { normal } else { active };
        c.fill_rect(x+9,558,92,30,bg);
        frame(c,x+8,558,94,30,1);
        if label=="选择字体" {
            c.button_text(label,x+55,573,88,22.,state!=0,WHITE);
        } else {
            let (size,_) = c.fit(label,88,22.0);
            c.label(label,x+55,573,size,0,if state==0 {WHITE} else {ink},ink,0);
        }
    }
    if eh { return; } // EH ships the complete dropdown and scrollbar.
    // List and scrollbar are adjacent to the existing arrow sprites at x=300.
    for (x,width) in [(0,265),(270,30)] {
        c.fill_rect(x,588,width,237,POPUP);
        frame(c,x,588,width,237,1);
    }
}

fn sheet(c:&mut Canvas<'_>, main:bool) {
    if (c.w,c.h)!=(1920,1080) { return; }
    let restored = main && font_preview(c,true);
    // The top tabs start at x=520. Fade the title strip out before that.
    for y in 0..70 {
        for x in 0..475 {
            let a = ((475-x)*255/68).min(255) as u8;
            c.dot(x,y,[9,42+y as u8/3,76+y as u8/3],a);
        }
    }
    for x in 0..475 {
        if !(65..=275).contains(&x) {
            for y in 33..36 { c.dot(x,y,ICE,228); }
        }
    }
    c.label("游戏设置",170,35,50.0,6,WHITE,EDGE,1);
    for x in 60..515 {
        let alpha = ((515-x)*255/90).min(255) as u8;
        for y in 79..118 { c.dot(x,y,[9,76,105],alpha); }
    }
    if main {
        for (i,title) in ["系统设置","声音设置","文字设置","演出设置"].iter().enumerate() {
            c.left(title,90+i as i32*445,99,270,29.0,ICE);
        }
    } else {
        c.left("角色语音与文字颜色",90,99,335,29.0,ICE);
    }
    c.fill_rect(70,925,75,30,[156,125,42,255]);
    c.label("说明",107,940,23.0,1,WHITE,EDGE,0);
    if main {
        for (column,first,last) in [(0,1,7),(1,8,16),(2,17,24),(3,25,33)] {
            let x = 90 + column*445;
            for index in first..=last {
                let y = 150 + (index-first) as i32*80;
                if !restored || y>750 { c.clear_type(x-5,y-15,424,32); }
                c.left(TITLES[index],x,y,408,26.0,WHITE);
            }
        }
        for (i,s) in ["快速读档","覆盖存档","删除存档","返回上一选择","恢复默认设置","返回标题画面","退出游戏"].iter().enumerate() {
            let y = 665+i as i32*35;
            if !restored || y>750 { c.clear_type(183,y-15,258,31); }
            c.left(s,190,y,254,25.0,WHITE);
        }
    } else {
        for (x,index) in [(90,34),(980,35),(1425,36)] {
            c.clear_type(x-5,776,337,30);
            c.left(TITLES[index],x,790,330,25.0,WHITE);
        }
    }
}

// Source rectangles from the HD button table. Each control is a strip
// containing the normal, hover and selected states in that order.
pub(super) fn button(c: &mut Canvas<'_>, x: i32, y: i32, width: i32, state: i32, text: &str) {
    let margin = if y==30 && x>=1140 {9} else if y<60 {16} else {9};
    let bg = if state==0 { NORMAL } else { ACTIVE };
    c.fill_rect(x+margin,y+2,width-2*margin,26,bg);
    c.button_text(text,x+width/2,y+15,width-2*margin-4,22.,state!=0,WHITE);
}

fn buttons(c:&mut Canvas<'_>) {
    if (c.w,c.h)!=(1500,885) { return; }
    font_picker(c,"选择字体");
    for (y,start,width,labels) in [
        (0,0,135,"常规设置"),(0,405,225,"角色语音设置"),
        (30,0,125,"保存|读取"),(30,750,130,"退出"),(30,1140,120,"恢复默认"),
        (60,0,120,"窗口|全屏|固定全屏"),(90,0,185,"隐藏对话框|打开菜单"),
        (120,0,185,"是|否"),(150,0,86,"不隐藏|5 秒|10 秒|20 秒"),
        (180,0,120,"系统|样式一|样式二"),(210,0,185,"暂停|继续播放"),
        (240,0,185,"降低音量|保持音量"),(270,0,185,"高清版|原版"),
        (300,0,185,"仅已读|全部文字"),(330,0,185,"取消|不取消"),
        (360,0,120,"标准|快速|关闭"),(390,0,86,"全部|事件|特别|关闭"),
        (420,0,120,"空格跳过|全部跳过|不跳过"),(450,0,185,"不缩短|缩短"),
        (855,0,185,"本篇|永恒之心"),
    ] {
        for (i,text) in labels.split('|').enumerate() {
            for state in 0..3 {
                let x = start+(3*i as i32+state)*width;
                button(c, x, y, width, state, text);
            }
        }
    }
    for (x,y,text) in [(1080,0,"读取"),(1205,0,"保存")] {
        let width = 125;
        c.fill_rect(x+16,y+2,width-32,26,[102;4]);
        c.label(text,x+width/2,y+15,22.0,0,WHITE,EDGE,0);
    }
    c.fill_rect(325,523,320,30,[0;4]);
    c.left("音量无法调节",336,539,274,24.0,WHITE);
}

fn portraits(c:&mut Canvas<'_>, id:&str) {
    // Keep the unknown-name art in locked states, even if a portrait is visible.
    let Some((kind,number)) = id.strip_prefix("opt_").and_then(|s| s.split_once("_pts")) else { return };
    if !matches!(kind,"m"|"s"|"v"|"o") { return; }
    let offsets:&[usize] = match number {
        "1" => &[128,308,471,633,760,887],
        "2" => &[1177,1014,1558,1304,1431,1712],
        "3" => &[1812,1975,2464,2301,2696,2906],
        "4" => &[2102,3166,0,1,1152],
        _ => return,
    };
    if c.h!=580 || c.w!=offsets.len() as i32*300 { return; }
    for (i,&offset) in offsets.iter().enumerate() {
        let name = match offset {
            0 => "其他女性",
            1 => "其他男性",
            _ if matches!(kind,"v"|"o") => continue,
            _ => match setting(offset) { Some(s) => s, None => continue },
        };
        let x = i as i32*300;
        for j in 0..3 {
            let x = x + (j%2)*150;
            let y = if j==2 {550} else {260};
            let bg = if j==2 {[255,232,184,255]} else {[255;4]};
            c.fill_rect(x,y+2,150,26,bg);
            c.label(name,x+75,y+15,22.0,0,EDGE,WHITE,0);
        }
    }
}

// One HD hover tile can describe several SD buttons. Reuse the corresponding
// local strings when the controls have the same meaning. HD-specific modes
// and controls whose meaning differs from SD need their own descriptions.
fn help(c:&mut Canvas<'_>, index:usize) {
    let sd = |offset| setting(offset).unwrap_or("");
    let lines:&[&str] = match index {
        1 => &[sd(226438),"全屏显示，或在切换窗口时也保持全屏。"],
        2 => &[sd(228526),sd(228599)],
        3 => &[sd(228671),sd(228739)],
        4 => &[sd(229025),sd(229093),sd(229172),sd(229253)],
        5 => &[sd(228807),sd(228882),sd(228953)],
        6 => &[sd(229333),sd(229405)],
        7 => &["勾选需要再次确认的操作。","取消勾选后，该操作将直接执行。"],
        8 => &[sd(231472)], 9 => &[sd(231539)], 10 => &[sd(231672)],
        11 => &[sd(231934)], 12 => &[sd(232069)], 13 => &[sd(231803)],
        14 => &[sd(232361),sd(232288)],
        15 => &[sd(232136),sd(232211)],
        16 => &["高清版采用重新编曲的背景音乐。","原版使用最初的背景音乐。"],
        17 => &[sd(230451)], 18 => &[sd(230666)], 19 => &[sd(230581)],
        20 => &["仅已读会在未读文字处停下。","全部文字也会跳过未读内容。"],
        21 => &["按住 Ctrl 键时，可选择仅跳过已读文字，","也可以跳过全部文字。"],
        22 => &["选择后停止快进和自动播放，","或保留之前的播放模式。"],
        23 => &["从字体列表中选择正文使用的字体。"],
        24 => &[sd(232733)],
        25 => &[sd(226801),sd(226877),sd(226952)],
        26 => &["选择立绘切换的速度。","关闭后将直接切换立绘。"],
        27 => &[sd(227237),sd(227317),"关闭背景和事件特效。"],
        28 => &["调整场景中视角移动的速度。","关闭后将直接切换视角。"],
        29 => &["在所有场景或仅在事件中使用缩放。","选择关闭可停用缩放特效。"],
        30 => &["选择仅按空格时跳过、推进时总是跳过，","或完整播放特效。"],
        31 => &["可缩短已读文字的显示时间。"],
        32 => &[sd(228249),sd(228316)],
        33 => &[sd(228383),sd(228455)],
        34 => &["分别拖动红、绿、蓝三个滑块，","为所选角色调整文字颜色。"],
        35 => &[sd(235059)],
        36 => &[sd(231316),sd(231388)],
        _ => return,
    };
    c.pixels.fill(0);
    let step = c.h/(lines.len()as i32+1);
    let size = ((step-2) as f32*1.13).min(24.0);
    c.left(TITLES[index],2,step/2,c.w-4,size,ICE);
    for (i,line) in lines.iter().enumerate() {
        c.left(line,2,(i as i32+1)*step+step/2,c.w-4,size,WHITE);
    }
}

pub(super) fn draw(c:&mut Canvas<'_>, id:&str) {
    match id {
        "opt_sheet1" => sheet(c,true),
        "opt_sheet2" => sheet(c,false),
        "opt_parts" => buttons(c),
        _ if id.contains("_pts") => portraits(c,id),
        _ => match id.strip_prefix("opt_").and_then(|s| s.parse::<usize>().ok()) {
            Some(i @ 1..=33) => help(c,i),
            Some(i @ 101..=103) => help(c,i-67),
            _ => {},
        }
    }
}
