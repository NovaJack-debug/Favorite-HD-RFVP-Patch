//! Cached high-resolution text for the settings page and animated questions.
use super::*;

// Match the fine dark outline on native labels, even against the bright
// lawn, clouds and sunlit backgrounds. Cache the outline with the glyph.
fn outlined(mask: image::RgbaImage) -> image::RgbaImage {
    let (w, h) = mask.dimensions();
    let mut dst = image::RgbaImage::new(w + 6, h + 6);
    for (x, y, p) in mask.enumerate_pixels() {
        if p[3] == 0 {
            continue;
        }
        for j in 0..=6u32 {
            for i in 0..=6u32 {
                let d = i.abs_diff(3).pow(2) + j.abs_diff(3).pow(2);
                if d > 9 {
                    continue;
                }
                let a = if d <= 6 { p[3] } else { p[3] / 2 };
                let q = dst.get_pixel_mut(x + i, y + j);
                *q = image::Rgba([10, 55, 76, q[3].max(a)]);
            }
        }
    }
    image::imageops::overlay(&mut dst, &mask, 3, 3);
    dst
}

// A compact, independent 2x alpha atlas. Positions, hover and backgrounds are
// GPU quads. Cursor motion never runs the font rasterizer or uploads an image.
pub(super) struct Atlas {
    pub(super) texture: GpuTexture,
    pub(super) epoch: u64,
    pub(super) full: bool,
    pub(super) labels: HashMap<&'static str, Rect>,
}
impl Atlas {
    pub(super) const NATIVE_Y: u32 = 34;
    pub(super) fn build(
        resources: &GpuCommonResources,
        style: &Style,
        full: bool,
        layout: Layout,
        title: Option<&[u8]>,
        controls: &skin::Controls,
    ) -> Option<Self> {
        use crate::subsystem::resources::texture::steam_ui::interface_tab;
        let strip = interface_tab(&controls.tab, "界面设置")?;
        let mut image = if full {
            let mut sheet = image::RgbaImage::new(2048, 2048);
            image::imageops::replace(&mut sheet, &strip, 0, 0);
            // Preview all three tabs in the same font while native reloads
            // are deferred until this page closes.
            let general = interface_tab(&controls.tab, "常规设置")?;
            let voice = interface_tab(&controls.voice, "角色语音设置")?;
            let y = i64::from(Self::NATIVE_Y);
            image::imageops::replace(&mut sheet, &general, 0, y);
            image::imageops::replace(&mut sheet, &voice, general.width().into(), y);
            sheet
        } else {
            strip
        };
        let mut labels = HashMap::new();
        let (mut x, mut y, mut row) = (2, Self::NATIVE_Y + 34, 0);
        let mut put = |key: &'static str, s: &str, w: i32, h, size, preview| -> Option<()> {
            let mask = if key == "sample_title" {
                title.and_then(|b| skin::title_preview(layout, b))
            } else {
                None
            };
            let mask = match mask {
                Some(m) => m,
                None => {
                    let m = style.mask(s, w.min(1000), h, size, preview)?;
                    if matches!(
                        key,
                        "是" | "否"
                            | "返回"
                            | "−"
                            | "+"
                            | "读取存档"
                            | "保存存档"
                            | "返回上一个选项"
                            | "返回标题画面"
                    ) {
                        m
                    } else {
                        outlined(m)
                    }
                }
            };
            let (mw, mh) = mask.dimensions();
            if x + mw + 2 > image.width() {
                x = 2;
                y += row + 4;
                row = 0
            }
            if x + mw + 2 > image.width() || y + mh + 2 > image.height() {
                return None;
            }
            image::imageops::replace(&mut image, &mask, i64::from(x), i64::from(y));
            labels.insert(key, Rect(x as i32, y as i32, mw as i32, mh as i32));
            x += mw + 4;
            row = row.max(mh);
            Some(())
        };
        if full {
            for (i, spec) in ROWS.iter().enumerate() {
                put(spec.label, spec.label, 378, 27, 24., false)?;
                for hint in spec.hint {
                    put(hint, hint, 374, 25, 21., false)?;
                }
                put(HELP_KEYS[i], HELP[i], 988, 28, 23., false)?;
            }
            for col in COLUMNS {
                put(col.label(), col.label(), 266, 28, 27., false)?;
            }
            for s in [
                "当前字体",
                "字号预览",
                "标题预览",
                "按钮文字",
                "长文字预览",
                "文字预览",
            ] {
                put(s, s, 348, 27, 24., false)?;
            }
            for s in ["是", "否", "返回", "−", "+"] {
                put(s, s, 78, 22, 22., false)?;
            }
            for s in ["读取存档", "保存存档", "返回上一个选项", "返回标题画面"]
            {
                put(
                    s,
                    s,
                    if style.settings.fit { 150 } else { 180 },
                    22,
                    22.,
                    true,
                )?;
            }
            put(
                "font_hint",
                "在「常规设置」中更改正文字体。",
                376,
                25,
                21.,
                false,
            )?;
            put(
                "preview_hint",
                "界面文字将使用当前字体和字号。",
                376,
                25,
                21.,
                false,
            )?;
            put(
                "sample_hint",
                "这里仅预览按钮的显示效果，点击不会存档、读档或切换画面。",
                985,
                28,
                23.,
                false,
            )?;
            put("help", "界面设置已自动保存。", 1120, 28, 23., false)?;
            put(
                "write_error",
                "无法写入设置文件，本次更改仅在游戏关闭前有效。",
                1120,
                28,
                23.,
                false,
            )?;
            put(
                "reset_question",
                "要恢复本页默认设置吗？",
                450,
                40,
                43.,
                false,
            )?;
            put("reset_scope", "仅影响本页", 200, 19, 16., false)?;
            put("reset_hint", "仅恢复本页的默认设置。", 1120, 28, 23., false)?;
            put(
                "back_hint",
                "单击右键或按 Esc 返回上一页。",
                1120,
                28,
                23.,
                false,
            )?;
            let name = if !style.settings.follow_font {
                "系统中文字体"
            } else if style.name.trim().is_empty() {
                "游戏默认字体"
            } else {
                style.name.trim()
            };
            put("name", name, 218, 23, 21., false)?;
            put(
                "percent",
                &format!("{}%", style.settings.scale(style.body)),
                148,
                28,
                26.,
                false,
            )?;
            put("font_sample", "星空  Aa  123", 366, 74, 42., true)?;
            put("sample_1", "星光洒落，夜色渐深。", 355, 31, 26., true)?;
            put("sample_2", "抬头望去，繁星满天。", 355, 31, 26., true)?;
            put(
                "sample_title",
                if style.settings.keep_art {
                    "CONTINUE"
                } else {
                    "继续游戏"
                },
                350,
                50,
                38.,
                true,
            )?;
        }
        if full {
            let mut height = y + row + 2;
            image.put_pixel(2046, 1, image::Rgba([255; 4]));
            if let Some(panel) = &controls.panel {
                if height + panel.height() <= image.height() {
                    image::imageops::replace(&mut image, panel, 0, i64::from(height));
                    labels.insert(
                        "panel",
                        Rect(
                            0,
                            height as i32,
                            panel.width() as i32,
                            panel.height() as i32,
                        ),
                    );
                    height += panel.height();
                }
            }
            image = image::imageops::crop_imm(&image, 0, 0, image.width(), height).to_image();
        }
        debug_assert!(
            image.width() >= controls.tab.width() && image.height() >= controls.tab.height()
        );
        let texture = GpuTexture::new(
            resources,
            &DynamicImage::ImageRgba8(image),
            Some("Interface glyphs"),
        );
        Some(Self {
            texture,
            epoch: style.epoch,
            full,
            labels,
        })
    }
}

// The original question images are just 32–39 px tall. Keep the script's
// pivot, transform, fade, z-order and input, but let the ink extend equally
// past both edges of that box. Native textures remain the fallback.
pub(super) struct Question {
    text: &'static str,
    epoch: u64,
    pub(super) texture: GpuTexture,
}
impl Question {
    fn new(res: &GpuCommonResources, text: &'static str, style: &Style) -> Option<Self> {
        let mask = style.mask(text, 422, 38, 46., true)?;
        let (w, h) = mask.dimensions();
        let mut image = image::RgbaImage::new(w + 20, h + 20);
        for (x, y, p) in mask.enumerate_pixels() {
            let a = p[3];
            if a == 0 {
                continue;
            }
            for j in -4i32..=4 {
                for i in -4i32..=4 {
                    let amount = match i * i + j * j {
                        0..=4 => 210,
                        5..=10 => 126,
                        11..=16 => 47,
                        _ => continue,
                    };
                    let q =
                        image.get_pixel_mut((x as i32 + 10 + i) as u32, (y as i32 + 11 + j) as u32);
                    *q = image::Rgba([9, 46, 69, q[3].max(((a as u32 * amount) / 255) as u8)]);
                }
            }
        }
        image::imageops::overlay(&mut image, &mask, 10, 10);
        let texture = GpuTexture::new(
            res,
            &DynamicImage::ImageRgba8(image),
            Some("Confirmation text"),
        );
        Some(Self {
            text,
            epoch: style.epoch,
            texture,
        })
    }
}
impl GpuPrimRenderer {
    pub(super) fn confirmation_layer(&mut self, res: &GpuCommonResources, motion: &MotionManager) {
        use crate::subsystem::resources::texture::steam_ui::classic;
        if !classic::star_profile() {
            return;
        }
        let graphs = motion.graphs();
        for item in self.draws.iter_mut().rev() {
            let DrawTextureKey::Graph(id) = item.tex else {
                continue;
            };
            let graph = &graphs[id as usize];
            if !(30..=41).contains(&graph.get_height()) || !(158..=500).contains(&graph.get_width())
            {
                continue;
            }
            let name = graph
                .get_texture_path()
                .rsplit(['/', '\\'])
                .next()
                .unwrap_or("");
            if !name
                .get(..5)
                .is_some_and(|s| s.eq_ignore_ascii_case("menu_"))
            {
                continue;
            }
            let Some(text) = classic::question(&name.to_ascii_lowercase()) else {
                continue;
            };
            let range = &item.vertex_range;
            let v = &mut self.vertices[range.start as usize..range.end as usize];
            if v.len() != 6
                || v[1].texture_coordinate != Vec2::ZERO
                || v[2].texture_coordinate != Vec2::ONE
            {
                continue;
            }
            let style = prefs::style();
            if !self
                .ui_tab
                .question
                .as_ref()
                .is_some_and(|q| q.text == text && q.epoch == style.epoch)
            {
                self.ui_tab.question = Question::new(res, text, &style)
            }
            let Some(q) = &self.ui_tab.question else {
                return;
            };
            let (w, h) = q.texture.size();
            let center = (v[1].position + v[2].position) * 0.5;
            let dx = (v[5].position - v[1].position) * (w as f32 / (2. * graph.get_width() as f32));
            let dy =
                (v[0].position - v[1].position) * (h as f32 / (2. * graph.get_height() as f32));
            for vertex in v {
                let uv = vertex.texture_coordinate;
                vertex.position = center + dx * (uv.x - 0.5) + dy * (uv.y - 0.5);
            }
            item.tex = DrawTextureKey::InterfaceQuestion;
            return;
        }
    }
}
