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
