//! rfvp-rewind/3. Derive all ranges from the ordinary VM view. JSON never
//! supplies an instruction address to either the layout resolver or the VM.
use super::{digest, identifier, layout, target_of_header, word, Descriptor};
use crate::hd_rewind::Hd;
use anyhow::{ensure, Context, Result};
use serde::Deserialize;

pub(super) const SCHEMA: &str = "rfvp-rewind/3";

#[derive(Deserialize)]
struct Game {
    game: String,
    file: String,
    original: Option<String>,
    metadata_sha256: Option<String>,
    metadata_size: usize,
    dialogue_prefix: usize,
    dialogue_size: usize,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub(super) struct ScriptRegions {
    file: String,
    algorithm: String,
    regions: Regions,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Regions {
    dialogue: Span,
    history: Span,
    metadata: Span,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Span {
    start: String,
    end: String,
    sha256: String,
}

impl Span {
    fn check(&self, raw: &[u8], lo: usize, hi: usize) -> Result<()> {
        ensure!(self.start == format!("0x{lo:X}") && self.end == format!("0x{hi:X}")
            && self.sha256 == digest(raw.get(lo..hi).context("invalid region")?)?,
            "script region mismatch");
        Ok(())
    }
}

fn identify(raw: &[u8], original: &str) -> Result<Game> {
    let table = target_of_header(raw);
    let games: Vec<Game> = serde_json::from_str(include_str!("rewind-games.json"))?;
    for game in games {
        let Some(metadata) = raw.get(table + 4..table + game.metadata_size) else {
            continue;
        };
        let matches = if let Some(pin) = &game.original {
            pin == original
        } else {
            game.metadata_sha256.as_deref() == Some(digest(metadata)?.as_str())
        };
        if matches {
            return Ok(game);
        }
    }
    anyhow::bail!("unknown script identity")
}

impl Descriptor {
    pub(super) fn check_regions(&self, raw: &[u8], original: &str, hd: &Hd) -> Result<()> {
        let game = identify(raw, original)?;
        let regions = self.script_regions.as_ref().context("missing script regions")?;
        let version = format!("sha256-{}", &original[..16]);
        ensure!(
            self.original == original && self.game.as_ref() == Some(&game.game)
            && self.script_version.as_ref() == Some(&version)
            && regions.file == game.file && regions.algorithm == "sha256",
            "wrong game or script version"
        );
        let table = target_of_header(raw);
        let start = hd.rows[0].checked_sub(game.dialogue_prefix).context("bad dialogue anchor")?;
        let end = start + game.dialogue_size;
        let log = hd.hits[0].checked_sub(0x353).context("bad LOG anchor")?;
        let exit = hd.click + 0x91;
        ensure!(start >= 4 && end <= log && log < hd.click && exit <= table, "invalid script spans");
        regions.regions.dialogue.check(raw, start, end)?;
        regions.regions.history.check(raw, log, exit)?;
        regions.regions.metadata.check(raw, table, table + game.metadata_size)
    }

    // This check is deliberately called only after normal third-party
    // detection. A plain declaration can never hide a patched script.
    pub(super) fn check_plain(&self, raw: &[u8], hash: &str) -> Result<()> {
        let source = self.implementation.as_ref().context("missing implementation")?;
        ensure!(
            self.schema == SCHEMA && self.kind.as_deref() == Some("plain")
            && self.hash == hash && self.size == raw.len()
            && identifier(&source.id) && identifier(&source.version)
            && self.start == Some(0) && self.length == Some(0) && self.edits.is_empty()
            && self.targets.as_deref() == Some(&[][..])
            && self.native_sha256.is_none() && self.block_sha256.is_none(),
            "invalid ordinary script declaration"
        );
        let cut = target_of_header(raw);
        let globals = word(raw, cut + 4) as usize + word(raw, cut + 6) as usize;
        let (_, hd) = layout::resolve(&raw[..cut], globals);
        self.check_regions(raw, hash, &hd.context("unverified ordinary script")?)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn catalog_uses_distinct_content_keys() {
        let catalog: Vec<Game> = serde_json::from_str(include_str!("rewind-games.json")).unwrap();
        let mut games = std::collections::HashSet::new();
        let mut keys = std::collections::HashSet::new();
        for game in catalog {
            assert!(games.insert(game.game));
            assert!(game.original.is_some() ^ game.metadata_sha256.is_some());
            let key = game.original.or(game.metadata_sha256).unwrap();
            assert!(key.len() == 64 && key.bytes().all(|x| x.is_ascii_hexdigit()));
            assert!(keys.insert(key));
            assert!(game.dialogue_prefix < game.dialogue_size && game.metadata_size >= 12);
        }
    }

    #[test]
    fn span_rejects_an_equally_hashed_slice_at_the_wrong_offset() {
        let raw = [1, 2, 1, 2];
        let span = Span {
            start: "0x2".into(),
            end: "0x4".into(),
            sha256: digest(&raw[2..]).unwrap(),
        };
        assert!(span.check(&raw, 2, 4).is_ok());
        assert!(span.check(&raw, 0, 2).is_err());
        assert!(span.check(&[1, 2, 1, 3], 2, 4).is_err());
    }
}
