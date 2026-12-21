//! Compatibility with fvp-text-jump descendants. The source HCB stays intact.
//! The only visible changes at execution time are small, verified instruction spans.
use super::layout::{self, positions, target, word};
use anyhow::{bail, ensure, Context, Result};
use serde::{Deserialize, Serialize};
use std::io::{Read, Write};
use std::ops::Range;

#[path = "rewind_spec.rs"]
mod spec;

type Edits = Vec<(usize, Vec<u8>)>;

#[derive(Deserialize)]
struct Implementation {
    id: String,
    version: String,
}

fn identifier(s: &str) -> bool {
    (1..=64).contains(&s.len())
        && s.bytes().all(|c| c.is_ascii_alphanumeric() || b"._+-".contains(&c))
}

// Canonical v2 proof: sorted little-endian u32 PC, u8 width, then the
// displaced instruction bytes. Never hash a serializer's JSON formatting.
fn native_digest(edits: &Edits) -> Result<String> {
    let mut native = Vec::new();
    for (pc, bytes) in edits {
        native.extend_from_slice(&u32::try_from(*pc)?.to_le_bytes());
        native.push(u8::try_from(bytes.len())?);
        native.extend_from_slice(bytes);
    }
    digest(&native)
}

#[derive(Deserialize)]
struct Descriptor {
    #[serde(default)]
    schema: String,
    hash: String,
    original: String,
    size: usize,
    start: Option<usize>,
    length: Option<usize>,
    edits: Vec<(usize, String)>,
    implementation: Option<Implementation>,
    targets: Option<Vec<(usize, usize)>>,
    native_sha256: Option<String>,
    block_sha256: Option<String>,
    kind: Option<String>,
    game: Option<String>,
    script_version: Option<String>,
    script_regions: Option<spec::ScriptRegions>,
}

#[derive(Debug, Serialize, Deserialize)]
pub(crate) struct Plan {
    pub strategy: String,
    pub original: String,
    pub start: usize,
    pub end: usize,
    pub edits: Edits,
}

fn digest(b: &[u8]) -> Result<String> {
    use std::fmt::Write;
    let mut result = String::with_capacity(64);
    for n in crate::vm_runner::rewind::digest(b)? {
        write!(result, "{n:02x}")?;
    }
    Ok(result)
}

fn branch(op: u8, at: usize) -> Vec<u8> {
    let mut v = vec![op];
    v.extend_from_slice(&(at as u32).to_le_bytes());
    v
}

fn has(b: &[u8], needle: &[u8]) -> bool {
    b.windows(needle.len()).any(|v| v == needle)
}

fn jump_sites(b: &[u8], section: Range<usize>) -> Result<Vec<(usize, usize)>> {
    let mut hooks = vec![];
    let code = &b[..section.start.min(target_of_header(b))];
    for pc in positions(code) {
        if matches!(code[pc], 2 | 6 | 7) && section.contains(&target(code, pc)) {
            ensure!(
                code[pc] == 6 && hooks.len() < 32,
                "unexpected reference to rewind block"
            );
            hooks.push((pc, target(code, pc)));
        }
    }
    Ok(hooks)
}
fn target_of_header(b: &[u8]) -> usize {
    u32::from_le_bytes(b[..4].try_into().unwrap()) as usize
}

impl Plan {
    pub(crate) fn blocked(&self, pc: usize) -> bool {
        (self.start..self.end).contains(&pc)
    }

    // Resolve the complete operand from one hook. All original instructions
    // fit within their hook, including the legacy branch padding.
    #[inline]
    pub(crate) fn fetch(&self, pc: usize, len: usize) -> Result<Option<&[u8]>> {
        if self.blocked(pc) {
            bail!("E207: attempted entry into a disabled rewind block");
        }
        if pc < self.edits[0].0 || pc >= self.edits.last().unwrap().0 + 8 {
            return Ok(None);
        }
        let i = self.edits.partition_point(|(p, _)| *p <= pc);
        let (addr, bytes) = &self.edits[i - 1];
        let delta = pc - addr;
        if delta >= bytes.len() {
            return Ok(None);
        }
        Ok(Some(
            bytes
                .get(delta..delta + len)
                .context("operand crossed rewind hook")?,
        ))
    }

    pub(crate) fn visible_code(&self, b: &[u8]) -> Vec<u8> {
        let mut code = b[..self.start.min(b.len())].to_vec();
        for (pc, row) in &self.edits {
            code[*pc..*pc + row.len()].copy_from_slice(row);
        }
        code
    }

    // Recheck after launcher relocation. Neither the sidecar nor an environment
    // value authorizes writes to arbitrary bytecode or script data.
    pub(crate) fn check(&self, b: &[u8]) -> Result<()> {
        ensure!(
            b.len() >= 16
                && target_of_header(b) <= b.len()
                && self.start >= 4
                && self.start < self.end
                && self.end <= b.len()
                && self.end - self.start <= 65536
                && matches!(self.edits.len(), 9 | 11 | 12 | 13),
            "invalid rewind ranges"
        );
        let segment = &b[self.start..self.end];
        ensure!(
            has(segment, &[3, 96, 0]) && has(segment, &[3, 40, 0]) && has(segment, &[3, 133, 0]),
            "unexpected rewind extension"
        );
        let limit = self.start.min(target_of_header(b));
        let mut prev = 4;
        for (pc, v) in &self.edits {
            ensure!(
                *pc >= prev
                    && *pc < limit
                    && matches!(v.len(), 5 | 6 | 8)
                    && *pc + v.len() <= limit
                    && b[*pc] == 6
                    && self.blocked(target(b, *pc))
                    && b[*pc + 5..*pc + v.len()]
                        .iter()
                        .all(|&x| matches!(x, 0 | 4)),
                "bad rewind hook"
            );
            let ok = match v.as_slice() {
                [2 | 6 | 7, _, _, _, _] => (4..limit).contains(&target(v, 0)),
                [15, _, _, 22, 0]
                | [15, _, _, 12, 1]
                | [11, 246, 0, 12, 0]
                | [8, 8, 3, 26, 0]
                | [20, 22, 19, 16, 19]
                | [3, 34, 0, 20, 12, 1]
                | [3, 133, 0, 20, 22, 19]
                | [8, 22, 15, 15, _, _]
                | [12, 2, 15, _, _, 3, 26, 0] => true,
                [8, 22, 18, 6, _, _, _, _] => (4..limit).contains(&target(v, 3)),
                _ => false,
            };
            ensure!(ok, "unexpected native opcode");
            prev = *pc + v.len();
        }
        Ok(())
    }

    // Validate the logical original. Hashing a temporary projection cannot
    // change the input script, save PCs or the executable view used by RFVP.
    fn validate(mut self, b: &[u8], expected: Option<&Descriptor>) -> Result<Self> {
        self.edits.sort_by_key(|e| e.0);
        self.check(b)?;
        let table = target_of_header(b);
        ensure!(
            self.end == b.len() || self.end == table,
            "nonterminal rewind block"
        );
        ensure!(
            jump_sites(b, self.start..self.end)?
                .iter()
                .map(|e| e.0)
                .eq(self.edits.iter().map(|e| e.0)),
            "unmapped rewind branch"
        );
        let mut logical = self.visible_code(b);
        logical.extend_from_slice(&b[self.end..]);
        let cut = if self.end == table { self.start } else { table };
        logical[..4].copy_from_slice(&(cut as u32).to_le_bytes());
        self.original = digest(&logical)?;
        if let Some(expected) = expected {
            ensure!(
                self.original.eq_ignore_ascii_case(&expected.original),
                "ordinary HCB hash mismatch"
            );
        }
        let globals = word(b, table + 4) as usize + word(b, table + 6) as usize;
        let (_, native) = layout::resolve(&logical[..cut], globals);
        let hd = native.context("unverified history bindings")?;
        if let Some(descriptor) = expected.filter(|d| d.schema == spec::SCHEMA) {
            descriptor.check_regions(&logical, &self.original, &hd)?;
        }
        let has_site = |addr| self.edits.iter().any(|p| p.0 == addr);
        ensure!(
            hd.rows.iter().all(|&r| has_site(r))
                && has_site(hd.commit)
                && hd.click != 0
                && has_site(hd.click + 17),
            "incomplete history bindings"
        );
        Ok(self)
    }
}

impl Descriptor {
    fn decode(&self, b: &[u8], hash: &str, legacy: bool) -> Result<Plan> {
        ensure!(
            self.hash.eq_ignore_ascii_case(hash) && self.size < b.len(),
            "different HCB"
        );
        let (start, end, strategy) = if legacy {
            (self.size, b.len(), "fixed")
        } else {
            let start = self.start.context("missing block offset")?;
            let length = self.length.context("missing block length")?;
            ensure!(
                matches!(self.schema.as_str(), "rfvp-rewind/1" | "rfvp-rewind/2" | spec::SCHEMA)
                    && (self.schema != spec::SCHEMA
                        || (self.kind.as_deref() == Some("hcb") && self.hash == hash))
                    && length == b.len() - self.size
                    && length <= 65536
                    && (4..=self.size).contains(&start)
                    && matches!(self.edits.len(), 9 | 11 | 12 | 13),
                "invalid descriptor"
            );
            (start, start + length, "metadata")
        };
        let mut edits = Vec::new();
        for (pc, s) in &self.edits {
            ensure!(
                s.is_ascii() && matches!(s.len(), 10 | 12 | 16)
                    && (self.schema != spec::SCHEMA || !s.bytes().any(|x| x.is_ascii_uppercase())),
                "bad instruction size"
            );
            edits.push((
                *pc,
                (0..s.len())
                    .step_by(2)
                    .map(|i| u8::from_str_radix(&s[i..i + 2], 16))
                    .collect::<Result<Vec<_>, _>>()?,
            ));
        }
        if !legacy && self.schema != "rfvp-rewind/1" {
            let source = self.implementation.as_ref().context("missing rewind implementation")?;
            ensure!(
                identifier(&source.id) && identifier(&source.version),
                "invalid rewind implementation"
            );
            let targets = self.targets.as_ref().context("missing rewind targets")?;
            ensure!(
                targets.len() == edits.len()
                    && targets.iter().map(|t| t.0).eq(edits.iter().map(|e| e.0))
                    && *targets == jump_sites(b, start..end)?,
                "hook target mismatch"
            );
            ensure!(
                self.native_sha256.as_deref() == Some(native_digest(&edits)?.as_str())
                    && self.block_sha256.as_deref() == Some(digest(&b[start..end])?.as_str()),
                "rewind proof mismatch"
            );
        }
        Plan {
            strategy: strategy.into(),
            edits,
            original: String::new(),
            start,
            end,
        }
        .validate(b, Some(self))
    }
}

// A legacy block can begin with helpers (Port) or the history trampoline
// (upstream). Derive the bounds from the referenced allocation function.
fn locate(b: &[u8]) -> Result<Option<Range<usize>>> {
    let table = target_of_header(b);
    let mut found = None;
    for end in [table, b.len()] {
        if end == table && b.len() > table + 4096 {
            continue;
        }
        let lo = end
            .saturating_sub(65536)
            .max(if end == table { 4 } else { table });
        if lo >= end {
            continue;
        }
        let tail = &b[lo..end];
        for (j, x) in tail.windows(32).enumerate() {
            if x[0] != 8
                || x[1] != 21
                || x[4..6] != [8, 21]
                || x[8..10] != [8, 21]
                || x[12] != 15
                || x[15..18] != [22, 0, 6]
                || x[22..28] != [8, 8, 3, 26, 0, 2]
            {
                continue;
            }
            let pc = lo + j;
            let start = pc.min(target(x, 27));
            let hook = target(x, 17)
                .checked_sub(5)
                .context("invalid history return")?;
            ensure!(
                start >= lo
                    && hook >= 4
                    && hook + 5 <= start
                    && b[hook] == 6
                    && target(b, hook) == pc,
                "broken history trampoline"
            );
            // The common append-only translator omits the final zero byte
            // of its last return address. The jump tool supplies that byte.
            let pad =
                end != table && start == pc && b[start - 1] == 0 && start >= 5 && b[start - 5] == 6;
            let start = start - usize::from(pad);
            ensure!(found.is_none(), "ambiguous rewind block");
            found = Some(start..end);
        }
    }
    Ok(found)
}

// Recover the displaced operations from the fork's own trampolines. These
// patterns describe instructions (including their returns), not game addresses.
fn dynamic(b: &[u8], block: Range<usize>) -> Result<Plan> {
    let h = jump_sites(b, block.clone())?;
    let (start, end) = (block.start, block.end);
    let inline = end == target_of_header(b);
    let deferred = h.len() == 9;
    ensure!(
        matches!(h.len(), 9 | 11 | 12 | 13) && inline == (h.len() == 11),
        "unsupported hook set"
    );
    let pos = if deferred { 0 } else { 2 };
    let (origin, first) = h[pos];
    let segment = &b[start..end];
    ensure!(
        first + 32 <= end && target(b, first + 17) == origin + 5 && h[pos + 3].1 == first + 22,
        "unverified legacy save/load code"
    );
    let mut edits = Vec::new();
    // Every hook has a unique entry point. When possible recover the
    // instructions immediately before its jump back into the original code.
    let body = |idx: usize| -> Result<&[u8]> {
        let p = h[idx].1;
        let next = h
            .iter()
            .map(|x| x.1)
            .filter(|&n| n > p)
            .min()
            .unwrap_or(end);
        ensure!(
            next >= p + 8 && h.iter().filter(|x| x.1 == p).count() == 1,
            "ambiguous hook"
        );
        Ok(&b[p..next])
    };
    let echoed = |i: usize, width: usize| -> Result<Vec<u8>> {
        let code = body(i)?;
        let resume = branch(6, h[i].0 + width);
        let mut chunks = code.windows(width + 5).filter(|p| p[width..] == resume);
        let v = chunks.next().context("missing hook return")?;
        ensure!(chunks.next().is_none(), "duplicate hook return");
        Ok(v[..width].to_vec())
    };
    if !deferred {
        edits.push((h[0].0, echoed(0, 5)?));
        let post = branch(7, h[1].0 + 10);
        let code = body(1)?;
        ensure!(
            code[0] == 7 && has(code, &branch(6, h[1].0 + 5)),
            "bad snapshot condition"
        );
        edits.push((h[1].0, post));
    }
    edits.push((origin, echoed(pos, 5)?));
    for i in [pos + 1, pos + 2] {
        let code = body(i)?;
        ensure!(
            code.len() >= 10 && code[0] == 2 && code[5] == 6 && target(code, 5) == h[i].0 + 8,
            "invalid history row return"
        );
        let call = target(code, 0);
        ensure!(block.contains(&call) && b[call] == 1, "bad history helper");
        let mark = b[call..end]
            .windows(9)
            .take(96)
            .find(|x| x[..3] == [12, 2, 15] && x[5..] == [3, 26, 0, 4])
            .context("missing HistorySet")?;
        edits.push((h[i].0, mark[..8].to_vec()));
    }
    edits.push((h[pos + 3].0, body(pos + 3)?[..5].to_vec()));
    if deferred {
        edits.push((h[4].0, echoed(4, 5)?));
        edits.push((h[5].0, body(5)?[..5].to_vec()));
        edits.push((h[6].0, echoed(6, 5)?));
    } else {
        let site = h[6].0;
        let back = branch(6, site + if inline { 8 } else { 13 });
        let code = body(6)?;
        ensure!(
            has(code, &back) || has(code, &branch(7, target(&back, 0))),
            "missing early return"
        );
        edits.push((site, back));
        if inline {
            let pc = h[7].0;
            let mut op = vec![8, 22, 18];
            op.extend(branch(6, pc + 13));
            ensure!(has(body(7)?, &op), "missing FHD return");
            edits.push((pc, op));
            edits.push((h[8].0, echoed(8, 5)?));
        } else {
            for i in 7..=9 {
                edits.push((h[i].0, echoed(i, 6)?));
            }
        }
    }
    let close = h.len() - if h.len() == 13 { 3 } else { 2 };
    let unload = body(close)?;
    let off = unload
        .windows(12)
        .position(|s| s[..7] == [3, 133, 0, 8, 21, unload[1], unload[2]] && s[7] == 6)
        .context("missing LOG exit")?
        + 7;
    edits.push((h[close].0, unload[off..off + 5].to_vec()));
    if h.len() == 13 {
        edits.push((h[11].0, echoed(11, 5)?));
    }
    let i = h.len() - 1;
    // Some upstream builds share the voice branch with the exit routine.
    let resume = branch(6, h[i].0 + 5);
    let raw = segment
        .windows(10)
        .find(|p| p[0] == 15 && p[3..5] == [12, 1] && p[5..] == resume)
        .context("missing voice return")?;
    edits.push((h[i].0, raw[..5].to_vec()));
    Plan {
        edits,
        start,
        end,
        strategy: "dynamic".into(),
        original: String::new(),
    }
    .validate(b, None)
}

fn inspect(b: &[u8], metadata: Option<&[u8]>, known: &[u8]) -> Result<(Plan, bool)> {
    ensure!(
        b.len() > 16 && (4..=b.len() - 12).contains(&target_of_header(b)),
        "invalid HCB header"
    );
    let hash = digest(b)?;
    let legacy: Vec<Descriptor> = serde_json::from_slice(known)?;
    let known = legacy
        .into_iter()
        .find(|d| d.hash.eq_ignore_ascii_case(&hash));
    // A known script also pins its ordinary digest. Even a well-formed
    // companion cannot silently redefine that edition.
    let matches = |p: &Plan| {
        known
            .as_ref()
            .map_or(true, |d| d.original.eq_ignore_ascii_case(&p.original))
    };
    let descriptor = metadata.and_then(|s| serde_json::from_slice::<Descriptor>(s).ok());
    if let Some(plan) = descriptor
        .as_ref()
        .and_then(|d| d.decode(b, &hash, false).ok())
        .filter(matches)
    {
        return Ok((plan, false));
    }
    let located = locate(b);
    if let Ok(Some(r)) = &located {
        if let Ok(plan) = dynamic(b, r.clone()) {
            if matches(&plan) {
                return Ok((plan, metadata.is_some()));
            }
        }
    }
    if let Some(d) = known {
        return Ok((d.decode(b, &hash, true)?, metadata.is_some()));
    }
    // A damaged injection must not fall through into the unmodified VM.
    ensure!(located?.is_none(), "unverified rewind extension");
    for end in [target_of_header(b), b.len()] {
        let tail = &b[end.saturating_sub(8192)..end];
        ensure!(
            !(has(tail, &[11, 88, 2, 26, 3, 96, 0, 3, 133, 0])
                && has(tail, &[3, 40, 0, 3, 133, 0])),
            "partial rewind extension"
        );
    }
    let verified = descriptor.as_ref().is_some_and(|d| d.check_plain(b, &hash).is_ok());
    Ok((
        Plan {
            strategy: "plain".into(),
            original: hash,
            start: 0,
            end: 0,
            edits: vec![],
        },
        metadata.is_some() && !verified,
    ))
}

// Headless preflight: no App, VFS, UI, save files, or game executable.
pub(crate) fn preflight() -> Result<()> {
    let mut script = Vec::new();
    std::io::stdin()
        .lock()
        .take(64 * 1024 * 1024 + 1)
        .read_to_end(&mut script)?;
    ensure!(script.len() <= 64 * 1024 * 1024, "oversized script");
    let path = std::env::current_exe()?.with_file_name("Legacy-Rewind.json");
    let known = std::fs::read(path)?;
    let file = std::env::var_os("FAVORITE_HD_REWIND_DESCRIPTOR");
    let meta = file.as_ref().map(|path| {
        let mut bytes = Vec::new();
        if let Ok(f) = std::fs::File::open(path) {
            let _ = f.take(16385).read_to_end(&mut bytes);
        }
        if bytes.len() > 16384 {
            bytes.clear();
        }
        bytes
    });
    let (plan, rejected) = inspect(&script, meta.as_deref(), &known)?;
    let mut out = std::io::stdout().lock();
    writeln!(out, "{}", serde_json::to_string(&plan)?)?;
    if rejected {
        writeln!(out, "ignored metadata")?;
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn v2_canonical_native_bytes() {
        let edits = vec![(0x1234, vec![8, 8, 3, 26, 0]), (0x5678, vec![3, 34, 0, 20, 12, 1])];
        assert_eq!(
            native_digest(&edits).unwrap(),
            digest(&[52, 18, 0, 0, 5, 8, 8, 3, 26, 0, 120, 86, 0, 0, 6, 3, 34, 0, 20, 12, 1]).unwrap()
        );
        assert!(identifier("1.06-pre+1"));
        assert!(!identifier("") && !identifier("../invalid"));
    }

    #[test]
    fn metadata_cannot_override_a_plain_script() {
        let mut b = vec![0; 64];
        b[..4].copy_from_slice(&12u32.to_le_bytes());
        let malformed = serde_json::json!({
            "schema": "rfvp-rewind/1", "hash": digest(&b).unwrap(),
            "original": "", "start": 12, "length": 52, "size": 12,
            "edits": [[usize::MAX, "0808031a00"]]
        });
        let (p, ignored) =
            inspect(&b, Some(&serde_json::to_vec(&malformed).unwrap()), b"[]").unwrap();
        assert!(ignored && p.strategy == "plain" && p.edits.is_empty());
        assert!(inspect(&b[..5], None, b"[]").is_err());
    }

    #[test]
    fn incomplete_legacy_code_does_not_fall_through() {
        let mut b = vec![0; 64];
        b[..4].copy_from_slice(&12u32.to_le_bytes());
        b.extend([11, 88, 2, 26, 3, 96, 0, 3, 133, 0, 3, 40, 0, 3, 133, 0]);
        assert!(inspect(&b, None, b"[]").is_err());
    }

    #[test]
    #[ignore = "requires a local legacy script and its shipped digest table"]
    fn legacy_digest_fallback_only_for_verified_inputs() {
        let mut b = std::fs::read(std::env::var_os("TEST_LEGACY_HCB").unwrap()).unwrap();
        let known = std::fs::read(std::env::var_os("TEST_LEGACY_TABLE").unwrap()).unwrap();
        let (p, ignored) = inspect(&b, Some(b"bad"), &known).unwrap();
        assert!(ignored && p.strategy == "dynamic");
        let mut db: Vec<serde_json::Value> = serde_json::from_slice(&known).unwrap();
        let hash = digest(&b).unwrap();
        let record = db
            .iter_mut()
            .find(|d| d["hash"].as_str().unwrap().eq_ignore_ascii_case(&hash))
            .unwrap();
        // Simulate a different trampoline revision with a verified legacy entry.
        let start = target(&b, p.edits[if p.edits.len() == 9 { 0 } else { 2 }].0);
        b[start] ^= 1;
        assert!(inspect(&b, None, &known).is_err());
        record["hash"] = digest(&b).unwrap().into();
        let (fixed, _) = inspect(&b, None, &serde_json::to_vec(&db).unwrap()).unwrap();
        assert_eq!(fixed.strategy, "fixed");
        assert_eq!(fixed.original, p.original);
        assert_eq!(fixed.edits, p.edits);
    }

    #[test]
    #[ignore = "requires local -PrepareOnly -WithRewindPlan output"]
    fn prepared_vm_keeps_script_and_blocks_third_party_entries() {
        use crate::script::parser::{Nls, Parser};
        let bytes = std::fs::read(std::env::var_os("FVP_TEST_CONTINUE_HCB").unwrap()).unwrap();
        let mut p = Parser::from_bytes(bytes.clone(), Nls::GBK).unwrap();
        p.test_rewind_overlay();
        let plan = p.rewind_overlay.as_ref().unwrap();
        assert_eq!(*p.buffer, bytes);
        for (pc, native) in &plan.edits {
            assert_eq!(p.buffer[*pc], 6);
            assert!(p.read_u8(target(&bytes, *pc)).is_err());
            for (i, &byte) in native.iter().enumerate() {
                assert_eq!(p.read_u8(pc + i).unwrap(), byte);
            }
            if matches!(native[0], 2 | 6 | 7) {
                assert_eq!(p.read_u32(pc + 1).unwrap() as usize, target(native, 0));
            }
        }
        assert!(p.read_u8(plan.start).is_err());
        assert!(p.read_u8(plan.end - 1).is_err());
        // An appended block can end exactly at EOF. For an insertion the
        // first byte after it is still part of the untouched script.
        assert_eq!(p.read_u8(plan.end).ok(), bytes.get(plan.end).copied());
        assert!(!p.accepts_saved_addresses(vec![plan.start]));
        let code = plan.visible_code(&bytes);
        let (route, g) = layout::resolve(
            &code,
            p.non_volatile_global_count as usize + p.volatile_global_count as usize,
        );
        assert_eq!(route, layout::Route::Dynamic);
        let g = g.unwrap();
        assert!(p.accepts_saved_addresses(vec![g.rows[0], g.capture[1], g.click, g.join]));
    }
}
