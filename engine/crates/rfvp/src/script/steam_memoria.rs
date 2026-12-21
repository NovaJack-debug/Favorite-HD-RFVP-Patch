//! Steam 715580, build 18442840. The launcher verifies both SHA-256 hashes.
//! Only map display strings. Keep the HD bytecode, VM string IDs and resource
//! paths in their original encoding, including when the user toggles language.
use super::Nls;
use anyhow::{ensure, Context, Result};
use std::collections::HashMap;
use std::sync::atomic::{AtomicBool, Ordering};

static CHINESE: AtomicBool = AtomicBool::new(false);
static AVAILABLE: AtomicBool = AtomicBool::new(false);

#[path = "memoria_bilingual.rs"]
mod bilingual;
pub(super) use bilingual::{ExtraEnglish, install_extra};

// Only retain the small set of strings shared by SD and HD settings.
static SETTINGS: std::sync::OnceLock<HashMap<usize, String>> = std::sync::OnceLock::new();
pub(crate) fn setting(offset: usize) -> Option<&'static str> {
    SETTINGS.get()?.get(&offset).map(String::as_str)
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn rejects_bad_inputs() {
        assert!(slots(&[0,0,0,0,14,255],6,0).is_err());
        assert!(translate(&[],&[]).is_err());
        assert!(read_sd(&[14,3,1],2).is_err());
    }
    #[test]
    fn only_message_arguments_are_selected() {
        let code=[0,0,0,0,14,2,65,0,8,8,8,2,4,0,0,0,14,2,66,0,4];
        assert_eq!(slots(&code,code.len(),4).unwrap(),vec![6]);
        assert!(slots(&code,code.len(),5).unwrap().is_empty());
    }
    #[test]
    #[ignore = "requires a local Steam English install and SD script"]
    fn local_build_18442840() {
        let root=std::path::PathBuf::from(std::env::var_os("TEST_STEAM_ROOT").unwrap());
        crate::utils::file::set_base_path(root.to_str().unwrap());
        let path=std::env::var_os("TEST_STEAM_PREPARED").map(std::path::PathBuf::from)
            .unwrap_or_else(|| root.join("Hoshimemo_HD.hcb"));
        let script=std::fs::read(path).unwrap();
        let mut p=super::super::Parser::from_bytes(script,Nls::ShiftJIS).unwrap();
        assert!(crate::hd_rewind::detect(&p));
        assert_eq!(p.get_screen_size(),(1920,1080));
        let map=p.translated_strings.as_ref().unwrap();
        assert_eq!(map.len(),102688);
        assert!(setting(231472).is_some());
        assert_eq!(p.read_cstring(562417,19).unwrap(), map[&562417]);
        let (&key,_) = map.iter().filter(|(k,_)| **k>600000).min_by_key(|(k,_)| **k).unwrap();
        let len=p.buffer[key-1] as usize;
        assert!(p.read_cstring(key,len).unwrap().chars().any(|c| c>'\u{3000}'));
        assert!(toggle().is_some());
        assert!(!chinese());
        assert!(p.read_cstring(key,len).unwrap().is_ascii());
        assert!(toggle().is_some());
        let mut ctx=crate::script::context::Context::new((key-2) as u32,0);
        ctx.push_string(&mut p).unwrap();
        assert_eq!(ctx.get_pc(),key+len);
        assert!(ctx.capture_snapshot_v1().stack.iter().any(|v| matches!(v,
            crate::script::Variant::ConstString(t,a) if *a as usize==key && t==&p.translated_strings.as_ref().unwrap()[&key]
        )));
        let vfs=crate::subsystem::resources::vfs::Vfs::from_dir(Nls::ShiftJIS,std::sync::Arc::new(crate::host_api::std_fs::StdDir::new(root))).unwrap();
        for name in ["graph_bg/BG019_000b","graph_bg/BG020_010b","graph_bs/CHR_夢_幼少","graph_vis/ASUHO_e01a"] {
            let raw=vfs.read_file(name).unwrap();
            let mut tex=crate::subsystem::resources::texture::NvsgTexture::new(name);
            tex.read_texture(&raw, |_|true).unwrap();
            assert!(tex.get_width()>=1100);
            if name.starts_with("graph_vis/") {
                assert_eq!((tex.get_width(),tex.get_height()),(3840,2160));
            }
        }
        // Require an empty, dedicated fixture directory. Never touch live saves.
        let saves=std::path::PathBuf::from(std::env::var_os("FAVORITE_HD_STEAM_SAVE").unwrap());
        assert!(saves.is_absolute() && saves.ends_with("steam-test-saves"));
        assert!(std::env::var_os("FAVORITE_HD_DIRECT").is_some());
        std::fs::create_dir(&saves).unwrap();
        use crate::rfvp_audio::{AudioManager, CommandBackend};
        use crate::subsystem::{global_savedata,resources::thread_manager::ThreadManager,world::GameData};
        let audio=AudioManager::with_backend(Box::new(CommandBackend::new()));
        let mut game=GameData::with_audio_manager(std::sync::Arc::new(audio));
        game.vfs=vfs;
        game.set_window(crate::subsystem::resources::window::Window::new(p.get_screen_size(),1.0));
        game.video_manager.set_scene_size(p.get_screen_size());
        game.save_manager.hd_text_jump=true;
        game.save_manager.set_storage(Some(crate::utils::file::desktop_storage()));
        if std::env::var_os("TEST_STEAM_PREPARED").is_some() {
            // Dispatch the actual transition after the first line. Check that
            // it pushes the second line without entering the credits routine.
            for cn in [true, false] {
                CHINESE.store(cn, Ordering::Relaxed);
                let mut intro = crate::script::context::Context::new(629121,0);
                for _ in 0..7 {
                    intro.dispatch_opcode(&mut game, &mut p).unwrap();
                }
                assert_eq!(intro.get_pc(),629179);
                assert!(intro.capture_snapshot_v1().stack.iter().any(|item| matches!(item,
                    crate::script::Variant::ConstString(text,629129) if !text.is_empty() && text.is_ascii()!=cn
                )));
                assert_eq!(&p.buffer[4697894..4697900], &[8,2,61,102,7,0]);
            }
            CHINESE.store(true, Ordering::Relaxed);
            let mut textures: Vec<String> = ["menu_bg", "menu_exit_mes", "sys_save_1", "sys_save_2",
                "opt_sheet1","opt_sheet2","opt_parts","slf_load_bg","slf_save_bg"].iter().map(|s| s.to_string()).collect();
            for button in ["start","continue","album","option","end"] {
                textures.push(format!("title_{button}"));
                textures.push(format!("title_{button}2"));
            }
            textures.extend((1..=33).chain(101..=103).map(|i| format!("opt_{i:03}")));
            for k in ["m","o","s","v"] {
                textures.extend((1..=4).map(|i| format!("opt_{k}_pts{i}")));
            }
            for name in textures {
                let path = format!("graph/{name}");
                let raw = game.vfs.read_file(&path).unwrap();
                let mut tex = crate::subsystem::resources::texture::NvsgTexture::new(&path);
                tex.read_texture(&raw, |_|true).unwrap();
                let localized = tex.get_texture(0).unwrap().to_rgba8();
                CHINESE.store(false, Ordering::Relaxed);
                tex.read_texture(&raw, |_|true).unwrap();
                let original = tex.get_texture(0).unwrap().to_rgba8();
                assert_eq!(localized.dimensions(), original.dimensions());
                if name=="opt_sheet1" {
                    let other = game.vfs.read_file("graph/opt_sheet2").unwrap();
                    let mut sheet = crate::subsystem::resources::texture::NvsgTexture::new("graph/opt_sheet2");
                    sheet.read_texture(&other, |_|true).unwrap();
                    let source = sheet.get_texture(0).unwrap().to_rgba8();
                    for image in [&localized,&original] {
                        for y in 0..80 {
                            for x in 0..380 {
                                assert_eq!(image.get_pixel(980+x,765+y),source.get_pixel(535+x,810+y));
                            }
                        }
                        assert_eq!(image.get_pixel(1304,741).0,[255;4]);
                    }
                }
                if name=="opt_parts" {
                    for image in [&localized,&original] {
                        for u in [0,380] {
                            assert_eq!(image.get_pixel(u+130,573).0, [48,127,160,153]);
                            let letters = (u+280..u+370).flat_map(|x| (561..585).map(move |y| (x,y)))
                                .filter(|&(x,y)| image.get_pixel(x,y) != image.get_pixel(u+280,562)).count();
                            assert!(letters>100,"font picker label missing");
                        }
                        for x in [135, 280] {
                            assert_eq!(image.get_pixel(x,700).0, [48,127,160,204]);
                        }
                        for (x,alpha) in [(282,102),(662,153),(772,153)] {
                            assert_eq!(image.get_pixel(x,560)[3],alpha);
                        }
                    }
                    assert_eq!(localized.get_pixel(12,64)[3],102);
                    assert_eq!(localized.get_pixel(132,64)[3],153);
                    assert_eq!(localized.get_pixel(252,64)[3],153);
                }
                if name.starts_with("title_") {
                    // The default preserves every pixel of the normal artwork.
                    // Hover carries the translation, below the English title.
                    let split = 39 * original.width() as usize * 4;
                    assert_eq!(&localized.as_raw()[..split], &original.as_raw()[..split]);
                    assert_eq!(localized != original, name.ends_with('2'), "art/caption for {name}");
                } else if (name.starts_with("opt_v_") || name.starts_with("opt_o_")) && !name.ends_with('4') {
                    assert!(localized == original, "locked character names changed");
                } else {
                    assert!(localized != original, "missing localized texture {name}");
                }
                if name.starts_with("opt_") && name.contains("_pts") {
                    for y in 0..580 {
                        if y%290 < 260 {
                            let start = (y * original.width() * 4) as usize;
                            let end = start + original.width() as usize * 4;
                            assert!(localized.as_raw()[start..end] == original.as_raw()[start..end]);
                        }
                    }
                }
                assert!(localized.pixels().any(|pixel| pixel[3] != 0));
                if let Some(dir) = std::env::var_os("TEST_STEAM_PREVIEW") {
                    localized.save(std::path::PathBuf::from(dir).join(format!("{name}.png"))).unwrap();
                }
                if name=="opt_sheet1" || name=="opt_parts" {
                    use crate::subsystem::resources::texture::steam_ui;
                    game.motion_manager.load_graph(2500, &path, raw).unwrap();
                    assert!(!chinese());
                    for expected in [&localized,&original] {
                        toggle().unwrap();
                        steam_ui::refresh(&mut game);
                        let graph = &game.motion_manager.graphs()[2500];
                        assert_eq!(graph.get_texture_path(),path);
                        assert!(&graph.get_texture().as_ref().unwrap().to_rgba8()==expected);
                    }
                    game.motion_manager.unload_graph(2500);
                }
                CHINESE.store(true, Ordering::Relaxed);
            }
        }
        crate::script::global::GLOBAL.lock().unwrap().init_with(
            p.get_non_volatile_global_count(),p.get_volatile_global_count());
        let mut runner=crate::vm_runner::VmRunner::new(ThreadManager::new());
        runner.start_main(p.get_entry_point());
        for _ in 0..30 {
            runner.tick(&mut game,&mut p,16).unwrap();
        }
        assert_ne!(runner.thread_manager().contexts[0].get_pc(),p.get_entry_point() as usize);
        global_savedata::save_global_savedata_v1(&game).unwrap();
        assert!(saves.join("save/rfvp_global.bin").is_file());
        assert!(global_savedata::try_load_global_savedata_v1(&mut game).unwrap());
        std::fs::remove_file(saves.join("save/rfvp_global.bin")).unwrap();
        std::fs::remove_dir(saves.join("save")).unwrap();
        std::fs::remove_dir(saves).unwrap();
        if std::env::var_os("TEST_STEAM_PREPARED").is_none() { return; }
        game.fontface_manager.init_fontface().unwrap();
        let count = game.fontface_manager.get_font_count();
        assert!(count >= 11, "set FAVORITE_HD_FONTS to the launcher manifest");
        game.motion_manager.text_manager.set_render_scale(2.0);
        // Run the Steam HD font button handler through creation of its list.
        use crate::subsystem::resources::input_manager::KeyCode;
        let atlas = game.vfs.read_file("graph/opt_parts").unwrap();
        game.motion_manager.load_graph(2501, "graph/opt_parts", atlas).unwrap();
        // The parent groups are normally initialized when options opens.
        let groups = game.motion_manager.prim_manager();
        groups.get_prim(0).set_draw_flag(true);
        for id in [2500, 2560, 2561] {
            let mut group = groups.get_prim(id);
            group.set_type(crate::subsystem::resources::prim::PrimType::PrimTypeGroup);
            group.set_draw_flag(true);
        }
        groups.get_prim(2500).set_parent(0);
        game.inputs_manager.notify_mouse_move(1305, 669);
        game.inputs_manager.notify_mouse_down(KeyCode::MouseLeft);
        game.inputs_manager.begin_frame();
        assert_ne!(game.inputs_manager.get_input_down() & 4, 0);
        let mut picker = crate::script::context::Context::new(562956, 0);
        for _ in 0..20000 {
            if picker.get_pc() == 564220 { break; }
            picker.dispatch_opcode(&mut game, &mut p).unwrap();
        }
        assert_eq!(picker.get_pc(), 564220);
        let prim = game.motion_manager.prim_manager().get_prim(2520);
        assert_eq!((prim.get_x(), prim.get_y()), (980, 690));
        drop(prim);
        let motion = &mut game.motion_manager;
        motion.text_manager.tick(32, 0, false);
        let snapshot = motion.text_manager.capture_snapshot_v1();
        let mut preview = image::RgbaImage::from_pixel(530, 474, image::Rgba([27,88,118,255]));
        for row in 0..10 {
            let slot = 21 + row;
            let prim = motion.prim_manager().get_prim(2535 + row);
            let (x, y) = (prim.get_x(), prim.get_y());
            assert_eq!((x,y), (986,695+23*row));
            assert!(prim.get_draw_flag());
            drop(prim);
            let item = &snapshot.items[slot as usize];
            assert_eq!(item.text_font_idx1, i32::from(row));
            let name = game.fontface_manager.get_font_name(item.text_font_idx1).unwrap();
            assert!(!name.is_empty() && (item.content_text == name || item.text_content == name));
            let Some(crate::subsystem::resources::text_manager::TextSlotSurfaceUpdate::Pixels(info)) =
                motion.text_manager.rasterize_slot_if_needed(slot as i32, &game.fontface_manager, &motion.gaiji_manager, true).unwrap()
                else { panic!("missing surface for row {row}") };
            let bytes = motion.text_manager.slot_rgba_bytes(slot as i32).unwrap();
            assert!(bytes.chunks_exact(4).filter(|p| p[3] > 64).count() > 40, "empty row {row}");
            let line = image::RgbaImage::from_raw(info.width, info.height, bytes.to_vec()).unwrap();
            assert_eq!(info.raster_scale, 2.0);
            image::imageops::overlay(&mut preview, &line, (x as i64-980)*2-info.origin_x_px as i64,
                (y as i64-690)*2-info.origin_y_px as i64);
        }
        if let Some(dir) = std::env::var_os("TEST_STEAM_PREVIEW") {
            preview.save(std::path::PathBuf::from(dir).join("font-glyphs.png")).unwrap();
        }
        // Scroll one notch. The script recycles its text slots, so check
        // the row under the pointer by Y rather than assuming slot order.
        game.inputs_manager.set_mouse_in(true);
        game.inputs_manager.notify_mouse_up(KeyCode::MouseLeft);
        game.inputs_manager.notify_mouse_wheel(-120);
        game.inputs_manager.begin_frame();
        let mut run = |game: &mut GameData, start, stop| {
            let mut ctx = crate::script::context::Context::new(start, 0);
            for _ in 0..20000 {
                if ctx.get_pc() == stop { return; }
                let pc = ctx.get_pc();
                ctx.dispatch_opcode(game, &mut p).unwrap_or_else(|e| panic!("handler {start} at {pc}: {e}"));
            }
            panic!("handler {start} did not reach {stop}");
        };
        run(&mut game, 564431, 564602);
        let slots = game.motion_manager.text_manager.capture_snapshot_v1();
        for row in 0..10 {
            let slot = (0..10).find(|i| game.motion_manager.prim_manager()
                .get_prim(2535 + i).get_y() == 695 + 23 * row).unwrap();
            let item = &slots.items[21 + slot as usize];
            let expected = i32::from(row) + 1;
            assert_eq!(item.text_font_idx1, expected);
            assert_eq!(item.content_text, game.fontface_manager.get_font_name(expected).unwrap());
        }
        game.inputs_manager.notify_mouse_move(1040, 910);
        assert!(game.motion_manager.prim_hit(2534, true, true, 1040, 910));
        game.inputs_manager.notify_mouse_down(KeyCode::MouseLeft);
        game.inputs_manager.begin_frame();
        run(&mut game, 565100, 565433);
        run(&mut game, 565435, 566087);
        assert_eq!(game.fontface_manager.get_system_fontface_id(), 10);
        for selected in [1, count - 1] {
            game.fontface_manager.set_system_fontface_id(selected);
            run(&mut game, 562956, 564220);
            let slots = game.motion_manager.text_manager.capture_snapshot_v1();
            assert_eq!(slots.items[21].text_font_idx1, selected.min(count - 10));
        }
    }
}
pub(crate) fn chinese() -> bool { CHINESE.load(Ordering::Relaxed) }

pub(crate) fn toggle() -> Option<&'static str> {
    if !AVAILABLE.load(Ordering::Acquire) { return None; }
    let cn = !chinese();
    let lang = if cn { "zh" } else { "en" };
    let path = std::env::var_os("FAVORITE_HD_LANGUAGE_FILE")?;
    if std::fs::write(path, lang).is_err() { return Some("Language setting could not be saved"); }
    CHINESE.store(cn, Ordering::Relaxed);
    Some(if cn { "简体中文 · 下一句生效" } else { "English · from next line" })
}

pub(super) fn install(hd: &[u8]) -> Result<Option<std::sync::Arc<HashMap<usize, String>>>> {
    let Some(path) = std::env::var_os("FAVORITE_HD_MEMORIA_CN") else { return Ok(None) };
    let sd = std::fs::read(path).context("Steam Memoria.hcb")?;
    let mut map = translate(hd, &sd)?;
    ensure!(hd.get(562415)==Some(&14),"speed sample mismatch");
    map.insert(562417,read_sd(&sd,503259+2)?);
    load_settings(&sd)?;
    CHINESE.store(std::env::var_os("FAVORITE_HD_ENGLISH").is_none(), Ordering::Relaxed);
    AVAILABLE.store(true, Ordering::Release);
    log::info!("Steam 715580: {} bilingual slots, chinese={}",map.len(),chinese());
    Ok(Some(std::sync::Arc::new(map)))
}

// VFS setup may run before or after Parser::from_bytes. Never reset an
// already active bilingual session when mounting the gallery resources.
pub(crate) fn install_extra_ui(path: &std::path::Path) -> Result<()> {
    load_settings(&std::fs::read(path)?)?;
    if !AVAILABLE.load(Ordering::Acquire) {
        CHINESE.store(true, Ordering::Relaxed);
    }
    Ok(())
}

fn load_settings(sd: &[u8]) -> Result<()> {
    let mut settings = HashMap::new();
    for offset in [
        128,308,471,633,760,887,1177,1014,1558,1304,1431,1712,1812,1975,2464,
        2301,2696,2906,2102,3166,1152,226438,226801,226877,226952,227237,
        227317,228249,228316,228383,228455,228526,228599,228671,228739,
        228807,228882,228953,229025,229093,229172,229253,229333,229405,
        230451,230581,230666,231316,231388,231472,231539,231672,231803,
        231934,232069,232136,232211,232288,232361,232733,235059,
    ] {
        let text = read_sd(sd,offset+2)?;
        settings.insert(offset,text.trim().to_string());
    }
    let _ = SETTINGS.set(settings);
    Ok(())
}

// Match actual PushString instructions passed to the line routines. The two
// HD strings are the unbroken and explicitly wrapped renderings of one line.
fn slots(b: &[u8], end: usize, target: u32) -> Result<Vec<usize>> {
    ensure!(end <= b.len(),"short HCB");
    let code=&b[..end];
    let mut p=4;
    let mut result=Vec::new();
    while p<end {
        let op=code[p];
        p+=1;
        p+=match op {
            2|6|7|10|13=>4,
            1|3|11|15|17|21|23=>2,
            12|16|18|22|24=>1,
            14=>{
                let width=1+*code.get(p).context("short string")? as usize;
                let mut next=p+width;
                while next < p+width+9 {
                    match code.get(next) {
                        Some(8|9|25)=>next+=1,
                        Some(12)=>next+=2,
                        _=>break,
                    }
                }
                if code.get(next)==Some(&2) && code.get(next+1..next+5)==Some(target.to_le_bytes().as_slice()) {
                    result.push(p+1);
                }
                width
            },
            0..=39=>0,
            _=>anyhow::bail!("invalid HCB instruction at {}",p-1),
        };
    }
    ensure!(p==end,"incomplete HCB instruction");
    Ok(result)
}

fn read_sd(b: &[u8], pos: usize) -> Result<String> {
    ensure!(pos>=2 && b.get(pos-2)==Some(&14),"invalid SD slot {pos}");
    let bytes=b.get(pos..pos+b[pos-1] as usize).context("truncated SD text")?;
    let (text,errors)=crate::text_codec::decode(Nls::GBK,bytes.split(|&x|x==0).next().unwrap_or_default());
    ensure!(!errors,"bad GBK at {pos}");
    Ok(text)
}

fn translate(hd: &[u8], sd: &[u8]) -> Result<HashMap<usize,String>> {
    ensure!(matches!(hd.len(),8621065|8621080) && sd.len()==3871026,"unknown Steam script pair");
    let plain=slots(hd,8618982,314657)?;
    let mut wrapped=slots(hd,8618982,315746)?;
    // Choices use this routine too. Only accept a slot immediately following
    // the main text call, not the choice routine's 35 extra strings.
    wrapped.retain(|&p| p>=7 && hd[p-7]==2 && hd[p-6..p-2]==314657u32.to_le_bytes());
    let source=slots(sd,3868998,287996)?;
    // The first 44 entries are test lines shared by both games.
    ensure!(plain.len()==51336 && wrapped.len()==51292 && source.len()==51354,"Steam script layout changed");
    let mut out=HashMap::with_capacity(103000);
    let mut j=44;
    for (index,(&first,&second)) in plain[44..].iter().zip(&wrapped).enumerate(){
        let line=index+1;
        // Parts omitted in the English edition have no HD event to attach to.
        j+=match line {7272=>1,38521=>2,50833=>7,_=>0};
        let mut text=read_sd(sd,*source.get(j).context("SD alignment overflow")?)?;
        j+=1;
        match line {
            180|222|365|690|3409|3506|3545|3571|4792|6533|13746|19922|50563=>{
                text+=&read_sd(sd,*source.get(j).context("missing continuation")?)?;
                j+=1;
            },
            // English splits these SD lines in two. Keep the voice trigger
            // and advance on each original HD event without repeating the line.
            2296|5095|6075|27555|50634=>{
                let tail=match line {2296=>8,5095=>7,6075=>9,27555=>11,_=>9};
                let cut=text.char_indices().rev().nth(tail-1).context("SD line too short")?.0;
                text.truncate(cut);
                j-=1;
            },
            2297|5096|6076|27556|50635=>{
                let tail=match line {2297=>8,5096=>7,6076=>9,27556=>11,_=>9};
                text=text.chars().skip(text.chars().count().saturating_sub(tail)).collect();
            },
            _=>{}
        }
        out.insert(first,text.clone());
        out.insert(second,text);
    }
    ensure!(j==source.len(),"SD alignment incomplete");
    // Speaker and choice slots are not part of the message stream.
    for &(to,from) in SPEAKERS {
        ensure!(hd.get(to)==Some(&14),"speaker mismatch");
        out.insert(to+2,read_sd(sd,from+2)?.trim().to_string());
    }
    for &(a,b,from) in CHOICES {
        ensure!(hd.get(a)==Some(&14)&&hd.get(b)==Some(&14),"choice mismatch");
        let text=read_sd(sd,from+2)?;
        out.insert(a+2,text.clone());
        out.insert(b+2,text);
    }
    Ok(out)
}

// PushString opcode offsets, never game text.
const SPEAKERS:&[(usize,usize)]=&[
 (108,67),(150,128),(353,283),(375,308),(564,446),(585,471),(775,609),(796,633),
 (973,760),(1151,887),(1331,1014),(1519,1152),(1537,1177),(1712,1304),(1890,1431),
 (2067,1558),(2244,1712),(2424,1812),(2616,1950),(2634,1975),(2819,2102),
 (3006,2240),(3040,2276),(3059,2301),(3244,2439),(3266,2464),(3442,2591),
 (3584,2696),(3722,2801),(3865,2906),(3964,2997),(4024,3061),(4120,3166)
];
const CHOICES:&[(usize,usize,usize)]=&[
 (1391590,1391619,841943),(1391654,1391682,841969),(1391711,1391747,841989),
 (1732230,1732250,979907),(1732276,1732295,979929),(1732315,1732340,979945),
 (1898846,1898877,1047522),(1898914,1898944,1047542),(1898975,1898995,1047556),
 (2267369,2267389,1199095),(2267421,2267442,1199122),(2267469,2267489,1199144),
 (2416907,2416942,1261296),(2416983,2417017,1261318),(2417052,2417088,1261334),
 (2634113,2634140,1346268),(2634173,2634199,1346294),(2634226,2634255,1346314),
 (2907733,2907759,1465784),(2907791,2907816,1465808),(2907842,2907877,1465826),
 (3021613,3021646,1513153),(3021685,3021717,1513175),(3021750,3021792,1513191),
 (3292064,3292080,1628867),(3292108,3292129,1628896),(3292156,3292176,1628922),
 (3581193,3581214,1747821),(3581247,3581270,1747858),(3581299,3581321,1747880),
 (4568672,4568725,2155297),(4568779,4568795,2155325),
 (4595478,4595512,2167245),(4595552,4595585,2167269),(4595619,4595642,2167287)
];
