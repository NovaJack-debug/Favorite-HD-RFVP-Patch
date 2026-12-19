//! English display slots for the alternate GBK script. The VM always executes
//! the original GBK instructions and keeps their string addresses and save IDs.
use super::{slots, Nls, AVAILABLE, CHINESE, CHOICES, SPEAKERS};
use anyhow::{ensure, Context, Result};
use std::{collections::HashMap, env, fs, sync::{Arc, atomic::Ordering}};

// (extra index, Steam English index, count), after the 44 system samples.
// Derived by matching unique opaque GBK operands with the verified SD build,
// then applying its Steam alignment. Only bridge equal-length gaps between
// ordered anchors. Leave unmatched sections, splits and ambiguous gaps alone.
const SPANS: &[(usize, usize, usize)] = &[
    (0, 0, 27), (28, 29, 288), (319, 321, 854), (1174, 1177, 998),
    (2173, 2177, 118), (2292, 2297, 340), (2633, 2639, 268), (2904, 2911, 33),
    (2938, 2946, 1135), (4075, 4085, 1009), (5085, 5096, 978), (6064, 6076, 1194),
    (7262, 7273, 9424), (16688, 16700, 6638), (23327, 23340, 593), (23921, 23935, 3592),
    (27520, 27535, 19), (27540, 27556, 448), (27989, 28006, 5791), (33781, 33799, 16763),
    (50548, 50563, 3), (50884, 50568, 37), (51147, 50607, 23), (51512, 50635, 147),
    (51755, 50789, 22), (52481, 50814, 3), (52723, 50820, 12), (53232, 50834, 208),
    (53697, 51045, 46), (54049, 51094, 23), (54641, 51121, 122), (55101, 51247, 45),
];
// PushString opcodes in the extra script in the same order as SPEAKERS/CHOICES.
const NAMES: &[usize] = &[
    117,180,402,428,633,659,864,890,1082,1274,1466,1667,1693,1885,2079,2271,
    2463,2659,2864,2890,3086,3289,3326,3352,3555,3581,3773,3929,4085,4243,4349,4410,4521,
];
const OPTIONS: &[usize] = &[
    914981,915007,915027,1053014,1053036,1053052,1120705,1120725,1120739,
    1272527,1272554,1272576,1334832,1334854,1334870,1419929,1419955,1419975,
    1539571,1539595,1539613,1587016,1587038,1587054,1702775,1702804,1702830,
    1821962,1821999,1822021,2230267,2230295,2242245,2242269,2242287,
];

#[derive(Debug, Clone)]
pub(crate) struct ExtraEnglish {
    hd: Vec<u8>,
    offsets: HashMap<usize, usize>,
}

fn operand(bytes: &[u8], pos: usize) -> Option<&[u8]> {
    if pos < 2 || *bytes.get(pos-2)? != 14 { return None; }
    bytes.get(pos..pos+bytes[pos-1] as usize)?.strip_suffix(&[0])
}

fn usable(bytes: &[u8], nls: Nls) -> Option<String> {
    if bytes.is_empty() || bytes.contains(&0) { return None; }
    let (text, errors) = crate::text_codec::decode(nls, bytes);
    (!errors && !text.trim().is_empty()).then_some(text)
}

impl ExtraEnglish {
    fn new(extra: &[u8], hd: Vec<u8>) -> Result<Self> {
        ensure!(extra.len()==4154241 && hd.len()==8621065, "unexpected bilingual script pair");
        let cn = slots(extra, 4152053, 324653)?;
        let en = slots(&hd, 8618982, 314657)?;
        ensure!(cn.len()==55190 && en.len()==51336, "unexpected bilingual script layout");
        let mut offsets = HashMap::with_capacity(51269);
        let mut last = (0, 0);
        for &(a,b,n) in SPANS {
            ensure!(a>=last.0 && b>=last.1 && a+n<=cn.len()-44 && b+n<=en.len()-44,
                    "overlapping or out of range mapping");
            for i in 0..n {
                offsets.insert(cn[44+a+i], en[44+b+i]);
            }
            last = (a+n, b+n);
        }
        ensure!(offsets.len()==51201 && NAMES.len()==SPEAKERS.len() && OPTIONS.len()==CHOICES.len(),
                "incomplete bilingual map");
        let names = NAMES.iter().copied().zip(SPEAKERS.iter().map(|s| s.0));
        let choices = OPTIONS.iter().copied().zip(CHOICES.iter().map(|c| c.0));
        for (cn_op,en_op) in names.chain(choices) {
            ensure!(operand(extra,cn_op+2).is_some() && operand(&hd,en_op+2).is_some(),
                    "invalid speaker or choice at {cn_op}");
            ensure!(offsets.insert(cn_op+2,en_op+2).is_none(), "duplicate bilingual slot");
        }
        Ok(Self { hd, offsets })
    }

    pub(crate) fn display(&self, extra: &[u8], pos: usize, len: usize, zh: bool) -> Option<String> {
        let target = *self.offsets.get(&pos)?;
        if extra.get(pos.checked_sub(1)?).copied()? as usize != len { return None; }
        let cn = || usable(operand(extra,pos)?, Nls::GBK);
        let en = || usable(operand(&self.hd,target)?, Nls::ShiftJIS);
        if zh { cn().or_else(en) } else { en().or_else(cn) }
    }
}

pub(crate) fn install_extra(extra: &[u8]) -> Result<Option<Arc<ExtraEnglish>>> {
    let Some(path) = env::var_os("FAVORITE_MEMORIA_EN") else { return Ok(None) };
    let hd = fs::read(path).context("Steam English HD source")?;
    let map = ExtraEnglish::new(extra,hd)?;
    CHINESE.store(env::var_os("FAVORITE_HD_ENGLISH").is_none(), Ordering::Relaxed);
    AVAILABLE.store(true,Ordering::Release);
    log::info!("Steam 715580 extra bilingual display slots: {}",map.offsets.len());
    Ok(Some(Arc::new(map)))
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn fallback_both_directions() {
        let fake = |v| vec![14,2,v,0];
        let mut map = ExtraEnglish { hd:fake(b'E'), offsets: HashMap::from([(2,2)]) };
        for bad in [0, b' ', 0x81] {
            assert_eq!(map.display(&fake(bad),2,2,true).as_deref(),Some("E"));
            map.hd = fake(bad);
            assert_eq!(map.display(&fake(b'C'),2,2,false).as_deref(),Some("C"));
            map.hd = fake(b'E');
        }
        assert!(map.display(&fake(b'C'),2,1,false).is_none());
        assert!(map.display(&fake(b'C'),3,2,false).is_none());
    }

    #[test]
    #[ignore = "requires pinned extra build, Steam HD and a scratch language file"]
    fn local_extra_switch() -> Result<()> {
        use crate::script::parser::Parser;
        let input=fs::read(env::var_os("TEST_STEAM_PREPARED").unwrap())?;
        let mut p=Parser::from_bytes(input,Nls::GBK)?;
        let lines=slots(&p.buffer,4152053,324653)?;
        let map=Arc::make_mut(p.extra_english.as_mut().unwrap());
        assert_eq!(map.offsets.len(),51269);
        let sd=fs::read(env::var_os("FAVORITE_HD_MEMORIA_CN").unwrap())?;
        for (&a,&(_,_,b)) in OPTIONS.iter().zip(CHOICES) {
            ensure!(operand(&p.buffer,a+2)==operand(&sd,b+2),"choice mapping mismatch at {a}");
        }
        // Use only synthetic strings for parser and VM tests, never log operands.
        fn fill(b:&mut [u8],pos:usize,value:u8) -> Result<()> {
            let n=operand(b,pos).context("operand")?.len();
            ensure!(n>0,"zero-size slot at {pos}");
            b[pos..pos+n].fill(value);
            Ok(())
        }
        let cn=Arc::make_mut(&mut p.buffer);
        for &pos in &lines[44..] { fill(cn,pos,b'C')?; }
        for (&pos,&en) in &map.offsets {
            fill(cn,pos,b'C')?;
            fill(&mut map.hd,en,b'E')?;
        }
        let flags=map.offsets.keys().copied().collect::<std::collections::HashSet<_>>();
        let language=env::var_os("FAVORITE_HD_LANGUAGE_FILE").unwrap();
        let initial=env::var_os("FAVORITE_HD_ENGLISH").is_none();
        super::super::install_extra_ui(std::path::Path::new(&env::var_os("FAVORITE_HD_MEMORIA_CN").unwrap()))?;
        for zh in [initial,!initial,initial] {
            assert_eq!(super::super::chinese(),zh);
            for pos in lines[44..].iter().copied().chain(NAMES.iter().chain(OPTIONS).map(|n|n+2)) {
                let len=p.buffer[pos-1] as usize;
                let output=p.read_cstring(pos,len)?;
                let want=if zh || !flags.contains(&pos) { b'C' } else { b'E' };
                ensure!(!output.is_empty() && output.bytes().all(|x|x==want),"switch slot {pos}");
            }
            for index in [0,27,28,50552,50884,55145] {
                let pos=lines[44+index];
                let mut ctx=crate::script::context::Context::new((pos-2) as u32,0);
                ctx.push_string(&mut p)?;
                assert_eq!(ctx.get_pc(),pos+p.buffer[pos-1] as usize);
                assert!(ctx.capture_snapshot_v1().stack.iter().any(|v| matches!(v,
                    crate::script::Variant::ConstString(_,a) if *a as usize==pos)));
            }
            if !language.as_os_str().is_empty() {
                assert!(super::super::toggle().is_some());
                assert_eq!(fs::read_to_string(&language)?, if zh {"en"}else{"zh"});
            }
        }
        eprintln!("verified 51201 paired + 3945 fallback dialogue slots; 33 names, 35 choices; VM IDs preserved");
        Ok(())
    }
}
