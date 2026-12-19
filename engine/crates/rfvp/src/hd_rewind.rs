use crate::script::parser::Parser;
use std::sync::OnceLock;

// Layouts from the HD scripts. Check the opcodes at each hook before enabling it.
pub(crate) struct Hd {
    pub rows: [usize; 2], pub commit: usize, pub capture: [usize; 2],
    pub first: usize, pub click: usize, pub selected: u16, pub skip: u16,
}
static GAME: OnceLock<Hd> = OnceLock::new();
pub(crate) fn game() -> Option<&'static Hd> { GAME.get() }
pub(crate) fn detect(parser: &Parser) -> bool {
    for (rows, commit, capture, first, click, selected, skip) in [
        // Steam 715580 (English HD bytecode, both display languages).
        ([314921,315332],316551,[317126,317351],522831,523624,978,119),
        // Separately selected local GBK script (16b5d4f7).
        ([324917,325318],326188,[326763,326988],525776,526569,976,119),
        ([0x5c3f7,0x5c588],0x5c930,[0x5cb76,0x5cc52],0x9f6c8,0x9f9e1,0x4d3,125),
        ([0x728ad,0x72a3e],0x72de6,[0x7302c,0x73108],0xbd8bf,0xbdbd8,0x517,125),
        ([0x4f531,0x4f6c2],0x4fa28,[0x4fc67,0x4fd48],0x805cc,0x808e5,976,119),
        ([0x549ab,0x54b3c],0x54ea2,[0x550e1,0x551c2],0x8614d,0x86466,977,119),
        ([0x3a3f6,0x3a587],0x3a8ed,[0x3ab33,0x3ac14],0x69162,0x6947b,918,124),
        ([0x44555,0x446e6],0x44a67,[0x44cad,0x44d8e],0x7976a,0x79a83,1030,124),
        ([0x4955f,0x496f0],0x49ae4,[0x49f42,0x49e06],0x79fb8,0x7a2d1,1059,124),
    ] {
        let matches = |pc:usize, bytes:&[u8]| bytes.iter().enumerate().all(|(i,b)| parser.read_u8(pc+i).ok()==Some(*b));
        if rows.iter().all(|&r| matches(r,&[12,2,15])) && matches(commit,&[8,8,3,26,0])
            && matches(capture[1], &[8,22,15]) && matches(click,&[20,12,2,31])
            && (0..5).all(|i| matches(first+i*40,&[20,9,34])) {
            return GAME.set(Hd{rows,commit,capture,first,click,selected,skip}).is_ok();
        }
    }
    false
}
