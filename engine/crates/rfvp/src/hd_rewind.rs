use crate::script::parser::Parser;
use std::sync::OnceLock;

#[cfg(not(feature = "old_school"))]
#[path = "rewind_compat.rs"]
pub(crate) mod compat;
#[cfg(not(feature = "old_school"))]
#[path = "rewind_layout.rs"]
mod layout;

#[derive(Debug, Default, Clone, PartialEq)]
pub(crate) struct Hd {
    pub rows: [usize; 2],
    pub commit: usize,
    pub capture: [usize; 2],
    pub hits: [usize; 5],
    pub click: usize,
    pub join: usize,
    pub selected: u16,
    pub slots: u16,
    pub ages: u16,
    pub skip: u16,
}
static GAME: OnceLock<Hd> = OnceLock::new();
pub(crate) fn game() -> Option<&'static Hd> {
    GAME.get()
}
const FIXED: [([usize; 2], usize, [usize; 2], usize, usize, u16, u16); 11] = [
    // Steam 2138000 (Eternal Heart English HD, build 18442878).
    (
        [337693, 338104],
        338989,
        [339564, 339789],
        547131,
        547924,
        980,
        119,
    ),
    // Same English build with the official EH patch. History and LOG
    // handlers moved independently, so verify both sets of opcodes.
    (
        [345901, 346312],
        347197,
        [347772, 347997],
        548905,
        549698,
        980,
        119,
    ),
    // Steam 715580 (English HD bytecode, both display languages).
    (
        [314921, 315332],
        316551,
        [317126, 317351],
        522831,
        523624,
        978,
        119,
    ),
    // Separately selected local GBK script (16b5d4f7).
    (
        [324917, 325318],
        326188,
        [326763, 326988],
        525776,
        526569,
        976,
        119,
    ),
    (
        [0x5c3f7, 0x5c588],
        0x5c930,
        [0x5cb76, 0x5cc52],
        0x9f6c8,
        0x9f9e1,
        0x4d3,
        125,
    ),
    (
        [0x728ad, 0x72a3e],
        0x72de6,
        [0x7302c, 0x73108],
        0xbd8bf,
        0xbdbd8,
        0x517,
        125,
    ),
    // Retail HD and Steam HD Port 0.1.2.
    (
        [0x4f531, 0x4f6c2],
        0x4fa28,
        [0x4fc67, 0x4fd48],
        0x805cc,
        0x808e5,
        976,
        119,
    ),
    (
        [0x549ab, 0x54b3c],
        0x54ea2,
        [0x550e1, 0x551c2],
        0x8614d,
        0x86466,
        977,
        119,
    ),
    (
        [0x3a3f6, 0x3a587],
        0x3a8ed,
        [0x3ab33, 0x3ac14],
        0x69162,
        0x6947b,
        918,
        124,
    ),
    (
        [0x44555, 0x446e6],
        0x44a67,
        [0x44cad, 0x44d8e],
        0x7976a,
        0x79a83,
        1030,
        124,
    ),
    (
        [0x4955f, 0x496f0],
        0x49ae4,
        [0x49f42, 0x49e06],
        0x79fb8,
        0x7a2d1,
        1059,
        124,
    ),
];

#[cfg(feature = "old_school")]
pub(crate) fn detect(parser: &Parser) -> bool {
    // The streaming parser has no contiguous code buffer. Preserve its
    // verified legacy path without loading an entire HCB into memory.
    for (rows, commit, capture, first, click, selected, skip) in FIXED {
        let matches = |pc: usize, bytes: &[u8]| {
            bytes
                .iter()
                .enumerate()
                .all(|(i, b)| parser.read_u8(pc + i).ok() == Some(*b))
        };
        let hits = std::array::from_fn(|i| first + i * 40);
        if rows.iter().all(|&r| matches(r, &[12, 2, 15]))
            && matches(commit, &[8, 8, 3, 26, 0])
            && matches(capture[1], &[8, 22, 15])
            && matches(click, &[20, 12, 2, 31])
            && hits.iter().all(|&pc| matches(pc, &[20, 9, 34]))
        {
            return GAME
                .set(Hd {
                    rows,
                    commit,
                    capture,
                    hits,
                    click,
                    selected,
                    skip,
                    join: click + 50,
                    slots: selected + 11,
                    ages: selected + 8,
                })
                .is_ok();
        }
    }
    false
}

#[cfg(not(feature = "old_school"))]
pub(crate) fn detect(parser: &Parser) -> bool {
    let Some(code) = parser.buffer.get(..parser.sys_desc_offset as usize) else {
        return false;
    };
    let view = parser
        .rewind_overlay
        .as_ref()
        .map(|plan| plan.visible_code(code));
    let code = view.as_deref().unwrap_or(code);
    let globals = parser.non_volatile_global_count as usize + parser.volatile_global_count as usize;
    let (route, binding) = layout::resolve(code, globals);
    let detail = match route {
        layout::Route::Dynamic => "dynamic | LOG + F7",
        layout::Route::Fixed => "fixed | LOG + F7",
        layout::Route::F7 => "F7 only | LOG handler ambiguous or incomplete",
        layout::Route::Disabled => "disabled | capture or skip handler ambiguous or incomplete",
    };
    log::info!("RFVP rewind: {detail}");
    if let Some(path) = std::env::var_os("FAVORITE_HD_LOG") {
        use std::io::Write;
        if let Ok(mut out) = std::fs::OpenOptions::new().append(true).open(path) {
            let _ = writeln!(out, "[RFVP] rewind | {detail}");
        }
    }
    binding.is_some_and(|g| GAME.set(g).is_ok())
}

#[cfg(all(test, windows, feature = "gpu-render", not(feature = "old_school")))]
#[test]
#[ignore = "requires a local Steam EH installation and launcher-prepared script"]
fn steam_eh_title() {
    steam_title("TEST_EH_ROOT", "TEST_EH_PREPARED", false);
}

#[cfg(all(test, windows, feature = "gpu-render", not(feature = "old_school")))]
#[test]
#[ignore = "requires a local Steam HD Port installation and launcher-prepared script"]
fn steam_port_title() {
    assert!(std::env::var_os("FAVORITE_HD_STEAM_PORT").is_some());
    steam_title("TEST_PORT_ROOT", "TEST_PORT_PREPARED", true);
}

#[cfg(all(test, windows, feature = "gpu-render", not(feature = "old_school")))]
fn steam_title(root_var: &str, script_var: &str, port: bool) {
    use crate::rfvp_audio::{AudioManager, CommandBackend};
    use crate::script::parser::Nls;
    use crate::subsystem::{resources::thread_manager::ThreadManager, world::GameData};
    use crate::utils::file;
    use std::{env, fs, sync::Arc};

    let root = env::var(root_var).unwrap();
    let script = fs::read(env::var_os(script_var).unwrap()).unwrap();
    let edition = env::var("FAVORITE_HD_STEAM_EH").unwrap_or_default();
    let cn = port || matches!(edition.as_str(), "cn" | "bili");
    let nls = if cn { Nls::GBK } else { Nls::ShiftJIS };
    let mut p = Parser::from_bytes(script, nls).unwrap();
    p.test_rewind_overlay();
    assert_eq!(p.get_screen_size(), (1920, 1080));
    assert_eq!(
        p.get_entry_point(),
        if port {
            223891
        } else if cn {
            268235
        } else {
            267832
        }
    );
    assert!(detect(&p));
    assert_eq!(
        game().unwrap().selected,
        if port {
            976
        } else if cn {
            977
        } else {
            980
        }
    );
    file::set_base_path(&root);
    let vfs = file::desktop_vfs(nls).unwrap();
    if edition == "bili" {
        use std::io::Read;
        let mut counts = [0; 4];
        for item in include_str!("utils/eh_bili.csv").lines().skip(1) {
            let (path, bytes) = item.split_once(',').unwrap();
            let (mut file, size) = vfs.open_stream_with_len(path).unwrap();
            assert_eq!(size, Some(bytes.parse().unwrap()), "wrong asset length: {path}");
            let mut head = [0; 4];
            file.read_exact(&mut head).unwrap();
            let group = match path.split_once('/').unwrap().0 {
                "graph" => 0,
                "graph_vis" => 1,
                "graph_vis1" => 2,
                "voice" => 3,
                _ => panic!("unexpected overlay directory"),
            };
            assert_eq!(&head, if group == 3 { b"OggS" } else { b"hzc1" }, "{path}");
            counts[group] += 1;
        }
        assert_eq!(counts, [182, 197, 11, 1801]);
        // This sheet comes only from the base game.
        assert!(vfs.open_stream("graph/a_mas_p").is_ok());
        // Check every stock portrait in both filename encodings, including
        // installations already renamed by the third-party utility.
        let mut checked = 0;
        for entry in fs::read_dir(std::path::Path::new(&root).join("graph_bs")).unwrap() {
            let entry = entry.unwrap();
            let filename = entry.file_name().into_string().unwrap();
            if !filename.to_ascii_lowercase().starts_with("chr_") {
                continue;
            }
            let size = entry.metadata().unwrap().len();
            let mut matched = false;
            for (from, to) in [
                (encoding_rs::SHIFT_JIS, encoding_rs::GBK),
                (encoding_rs::GBK, encoding_rs::SHIFT_JIS),
            ] {
                let (bytes, _, invalid) = from.encode(&filename);
                let (alias, _, lossy) = to.decode(&bytes);
                if invalid || lossy || alias == filename {
                    continue;
                }
                let key = format!("graph_bs/{alias}");
                if let Ok((_, Some(n))) = vfs.open_stream_with_len(&key) {
                    matched |= n == size;
                }
            }
            assert!(matched, "unresolved portrait: {filename}");
            checked += 1;
        }
        assert_eq!(checked, 502);
    }
    if cn {
        for path in [
            "graph_bs/CHR_大河_基_私服",
            "graph_bs/CHR_大河_基_私服_表情",
            "graph/x禁止",
        ] {
            let raw = encoding_rs::SHIFT_JIS.encode(path).0;
            let key = crate::text_codec::decode(nls, &raw).0;
            assert_eq!(vfs.read_file(&key).unwrap(), vfs.read_file(path).unwrap());
        }
    }
    // Keep all test writes away from the installation.
    let temp = env::temp_dir().join(format!("eh-title-{}", std::process::id()));
    fs::create_dir(&temp).unwrap();
    file::set_base_path(temp.to_str().unwrap());
    let (commit, folder) = if port {
        (326184, "Steam-715580-Port")
    } else if edition == "bili" {
        (347810, "Steam-2138000-Bili")
    } else if cn {
        (347810, "Steam-2138000-CN")
    } else if edition == "patched" {
        (347197, "Steam-2138000-Patched")
    } else {
        (338989, "Steam-2138000")
    };
    assert_eq!(game().unwrap().commit, commit);
    assert_eq!(
        file::desktop_save_root(),
        temp.join("Favorite-HD-Data").join(folder)
    );
    let audio = AudioManager::with_backend(Box::new(CommandBackend::new()));
    let mut data = GameData::with_audio_manager(Arc::new(audio));
    data.vfs = vfs;
    data.set_window(crate::subsystem::resources::window::Window::new(
        p.get_screen_size(),
        1.0,
    ));
    data.video_manager.set_scene_size(p.get_screen_size());
    data.save_manager.hd_text_jump = true;
    data.save_manager.set_storage(Some(file::desktop_storage()));
    crate::script::global::GLOBAL.lock().unwrap().init_with(
        p.get_non_volatile_global_count(),
        p.get_volatile_global_count(),
    );
    let mut runner = crate::vm_runner::VmRunner::new(ThreadManager::new());
    runner.start_main(p.get_entry_point());
    for _ in 0..1200 {
        runner.tick(&mut data, &mut p, 16).unwrap();
        if data.motion_manager.graphs().iter().any(|g| {
            g.get_texture_ready()
                && g.get_texture_path()
                    .to_ascii_lowercase()
                    .contains("title_start")
        }) {
            fs::remove_dir(&temp).unwrap();
            return;
        }
    }
    panic!("Steam title menu did not load");
}
