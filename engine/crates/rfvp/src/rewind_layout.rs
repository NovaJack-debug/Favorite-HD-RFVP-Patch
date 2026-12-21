//! Decode instruction boundaries once at startup. Never search inside PushString payloads.
use super::Hd;

pub(super) fn positions(b: &[u8]) -> impl Iterator<Item = usize> + '_ {
    let mut pc = 4;
    std::iter::from_fn(move || {
        let at = pc;
        let n = match *b.get(at)? {
            2 | 6 | 7 | 10 | 13 => 4,
            1 | 3 | 11 | 15 | 17 | 21 | 23 => 2,
            12 | 16 | 18 | 22 | 24 => 1,
            14 => 1 + *b.get(at + 1)? as usize,
            _ => 0,
        };
        pc += 1 + n;
        (pc <= b.len()).then_some(at)
    })
}

pub(super) fn word(b: &[u8], i: usize) -> u16 {
    u16::from_le_bytes([b[i], b[i + 1]])
}
pub(super) fn target(b: &[u8], i: usize) -> usize {
    u32::from_le_bytes(b[i + 1..i + 5].try_into().unwrap()) as usize
}
fn row(a: &[u8]) -> bool {
    a.len() >= 18
        && a.starts_with(&[12, 2, 15])
        && a[5..9] == [3, 26, 0, 15]
        && a[11..16] == [3, 131, 0, 20, 21]
}
fn wait(a: &[u8]) -> bool {
    a.len() >= 18 && a.starts_with(&[8, 22, 15, 15]) && a[6..9] == [9, 34, 7] && a[13] == 15
}
fn snapshot(b: &[u8], i: usize) -> bool {
    let a = &b[i..];
    a.len() >= 15
        && ((a[0] == 6
            && a[5..8] == [8, 22, 17]
            && matches!(a[8], 2 | 8)
            && target(a, 0) > i
            && target(a, 0) <= i + 32)
            || (a[0] == 2
                && a[5..13] == [3, 133, 0, 20, 22, 19, 16, 19]
                && target(a, 0) < b.len()
                && a.get(20..22) == Some(&[8, 2])))
}
fn log_row(a: &[u8]) -> bool {
    a.len() >= 33
        && a.starts_with(&[20, 9, 34, 7])
        && a[8] == 12
        && a[9] < 5
        && a[10] == 17
        && a[13] == 17
        && a[16..19] == [8, 35, 7]
        && a[23] == 12
        && a[24] == a[9] + 1
        && a[25] == 21
        && a[28] == 6
}
fn click(a: &[u8]) -> bool {
    a.len() >= 50
        && a.starts_with(&[20, 12, 2, 31, 3, 31, 0, 20, 12, 0, 31, 33, 7])
        && a[17] == 15
        && a[20..24] == [12, 1, 27, 17]
        && a[26] == 17
        && a[45] == 2
}

#[derive(Default)]
struct Sites {
    rows: Vec<usize>,
    commit: Vec<usize>,
    snap: Vec<usize>,
    wait: Vec<usize>,
    skip: Vec<usize>,
    log: Vec<usize>,
    click: Vec<usize>,
}

#[derive(Debug, PartialEq)]
pub(super) enum Route {
    Dynamic,
    Fixed,
    F7,
    Disabled,
}

fn valid_capture(b: &[u8], g: &Hd) -> bool {
    let [r, s] = g.rows;
    let [snap, w] = g.capture;
    let c = g.commit;
    if !(r < s && s < c && c < snap.min(w) && snap.max(w) + 20 < b.len()) {
        return false;
    }
    row(&b[r..])
        && row(&b[s..])
        && b[r..r + 18] == b[s..s + 18]
        && b[c..c + 7] == [8, 8, 3, 26, 0, 8, 21]
        && snapshot(b, snap)
        && wait(&b[w..])
        && word(b, w + 14) == word(b, r + 3)
        && b[c..w]
            .windows(7)
            .any(|p| p[0] == 15 && word(p, 1) == g.skip && p[3..] == [9, 35, 32, 7])
}

// Bind the visible row, scrolling slot and history-age tables independently.
// The false branch after the click condition is the voice-handler join.
fn bind_log(b: &[u8], g: &mut Hd, rows: &[usize], click_pc: usize, globals: usize) -> bool {
    if rows.len() != 5
        || rows[0] <= g.capture[1]
        || click_pc < 7
        || click_pc + 50 > b.len()
        || b[click_pc - 3..click_pc] != [3, 31, 0]
        || !click(&b[click_pc..])
        || rows[4] + 33 >= click_pc
    {
        return false;
    }
    let sel = word(b, click_pc + 18);
    let slot = word(b, click_pc + 24);
    let age = word(b, rows[0] + 14);
    let join = target(b, click_pc + 12);
    if [sel, slot, age]
        .iter()
        .any(|&x| x == 0 || x as usize >= globals)
        || sel == slot
        || sel == age
        || age == slot
        || join < click_pc + 50
        || join + 10 > b.len()
        || b[join] != 6
        || !(4..b.len()).contains(&target(b, join))
        || b[join + 5] != 15
        || word(b, join + 6) != sel
        || b[join + 8..join + 10] != [12, 10]
    {
        return false;
    }
    let end = target(b, rows[0] + 28);
    if end <= rows[4] || end >= click_pc {
        return false;
    }
    for (index, &pc) in rows.iter().enumerate() {
        let a = &b[pc..];
        if pc < 7
            || !log_row(a)
            || a[9] as usize != index
            || word(a, 11) != slot
            || word(a, 14) != age
            || word(a, 26) != sel
            || target(a, 28) != end
            || b[pc - 3..pc] != [3, 76, 0]
            || target(a, 3) <= pc
            || target(a, 3) > end
            || target(a, 18) <= pc
            || target(a, 18) > end
        {
            return false;
        }
    }
    g.hits.copy_from_slice(rows);
    g.selected = sel;
    g.slots = slot;
    g.ages = age;
    g.click = click_pc;
    g.join = join;
    true
}

fn collect(b: &[u8]) -> Option<Sites> {
    let mut s = Sites::default();
    for pc in positions(b) {
        let a = &b[pc..];
        if a.len() < 20 {
            break;
        }
        let list = match a[0] {
            12 if row(a) => &mut s.rows,
            8 if a.starts_with(&[8, 8, 3, 26, 0, 8, 21]) => &mut s.commit,
            8 if wait(a) => &mut s.wait,
            // Deferred capture (Akaseka) supersedes the earlier input branch.
            6 | 2 if snapshot(b, pc) => &mut s.snap,
            15 if a[3..7] == [9, 35, 32, 7] => &mut s.skip,
            20 if log_row(a) => &mut s.log,
            20 if click(a) => &mut s.click,
            _ => continue,
        };
        if list.len() >= 256 {
            return None;
        }
        list.push(pc);
    }
    if let [early, late] = &s.snap[..] {
        if b[*early] == 6
            && b[*late] == 2
            && s.wait.len() == 1
            && *early < s.wait[0]
            && s.wait[0] < *late
        {
            s.snap.remove(0);
        }
    }
    Some(s)
}

pub(super) fn resolve(b: &[u8], globals: usize) -> (Route, Option<Hd>) {
    let Some(s) = collect(b) else {
        return (Route::Disabled, None);
    };
    let mut f7 = None;
    if let ([r1, r2], [commit], [snap], [wait]) =
        (&s.rows[..], &s.commit[..], &s.snap[..], &s.wait[..])
    {
        let mut skips = s.skip.iter().filter(|&&i| i > *commit && i < *wait);
        if let (Some(&pc), None) = (skips.next(), skips.next()) {
            let mut g = Hd {
                rows: [*r1, *r2],
                commit: *commit,
                capture: [*snap, *wait],
                skip: word(b, pc + 1),
                ..Hd::default()
            };
            if g.skip != 0 && (g.skip as usize) < globals && valid_capture(b, &g) {
                if let [click] = &s.click[..] {
                    if bind_log(b, &mut g, &s.log, *click, globals) {
                        return (Route::Dynamic, Some(g));
                    }
                }
                f7 = Some(g);
            }
        }
    }
    // Only accept a complete, independently verified known layout, never the first
    // approximate hit. Do not combine a partial dynamic result with fixed sites.
    for (rows, commit, capture, first, click, selected, skip) in super::FIXED {
        let hits = std::array::from_fn::<_, 5, _>(|i| first + i * 40);
        let mut g = Hd {
            rows,
            commit,
            capture,
            skip,
            ..Hd::default()
        };
        // A fixed byte sequence inside a string is never a callable site.
        if rows.iter().all(|pc| s.rows.contains(pc))
            && s.commit.contains(&commit)
            && s.snap.contains(&capture[0])
            && s.wait.contains(&capture[1])
            && hits.iter().all(|pc| s.log.contains(pc))
            && s.click.contains(&click)
            && s.skip.iter().any(|&pc| commit < pc && pc < capture[1] && word(b, pc + 1) == skip)
            && (skip as usize) < globals
            && valid_capture(b, &g)
            && bind_log(b, &mut g, &hits, click, globals)
            && g.selected == selected
            && g.slots == selected + 11
            && g.ages == selected + 8
            && g.join == click + 50
        {
            return (Route::Fixed, Some(g));
        }
    }
    if f7.is_some() {
        (Route::F7, f7)
    } else {
        (Route::Disabled, None)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    // Instruction-only fixture. No game data or external tools are required.
    fn fixture(shift: usize) -> (Vec<u8>, Hd) {
        let (rows, commit, capture, first, click, selected, skip) = super::super::FIXED[0];
        let g = Hd {
            rows: rows.map(|i| i + shift),
            commit: commit + shift,
            capture: capture.map(|i| i + shift),
            hits: std::array::from_fn(|i| first + shift + i * (40 + shift)),
            click: click + shift,
            join: click + 50 + shift * 2,
            selected,
            skip,
            slots: selected + 11 + shift as u16,
            ages: selected + 8 + shift as u16,
        };
        let mut b = vec![0; g.join + 200];
        let mut put = |at: usize, v: &[u8]| b[at..at + v.len()].copy_from_slice(v);
        for pc in g.rows {
            put(
                pc,
                &[
                    12, 2, 15, 20, 1, 3, 26, 0, 15, 1, 0, 3, 131, 0, 20, 21, 1, 0,
                ],
            );
        }
        put(
            g.commit,
            &[
                8, 8, 3, 26, 0, 8, 21, 1, 0, 15, skip as u8, 0, 9, 35, 32, 7, 4, 0, 0, 0,
            ],
        );
        let [snap, wait] = g.capture;
        put(snap, &[6, 0, 0, 0, 0, 8, 22, 17, 8]);
        put(snap + 1, &((snap + 13) as u32).to_le_bytes());
        put(
            wait,
            &[8, 22, 15, 15, 195, 0, 9, 34, 7, 4, 0, 0, 0, 15, 20, 1],
        );
        let end = (g.click - 12) as u32;
        for (n, &pc) in g.hits.iter().enumerate() {
            let i = n as u8;
            put(
                pc - 3,
                &[
                    3,
                    76,
                    0,
                    20,
                    9,
                    34,
                    7,
                    0,
                    0,
                    0,
                    0,
                    12,
                    i,
                    17,
                    0,
                    0,
                    17,
                    0,
                    0,
                    8,
                    35,
                    7,
                    0,
                    0,
                    0,
                    0,
                    12,
                    i + 1,
                    21,
                    0,
                    0,
                    6,
                    0,
                    0,
                    0,
                    0,
                ],
            );
            for off in [4, 19, 29] {
                put(pc + off, &end.to_le_bytes());
            }
            put(pc + 11, &g.slots.to_le_bytes());
            put(pc + 14, &g.ages.to_le_bytes());
            put(pc + 26, &g.selected.to_le_bytes());
        }
        put(g.click - 3, &[3, 31, 0]);
        put(
            g.click,
            &[
                20, 12, 2, 31, 3, 31, 0, 20, 12, 0, 31, 33, 7, 0, 0, 0, 0, 15, 0, 0, 12, 1, 27, 17,
                0, 0, 17,
            ],
        );
        put(g.click + 13, &(g.join as u32).to_le_bytes());
        put(g.click + 18, &g.selected.to_le_bytes());
        put(g.click + 24, &g.slots.to_le_bytes());
        put(g.click + 45, &[2, 4, 0, 0, 0]);
        put(g.join, &[6, 4, 0, 0, 0, 15, 0, 0, 12, 10]);
        put(g.join + 6, &g.selected.to_le_bytes());
        (b, g)
    }

    #[test]
    fn relocated_sites_and_nonuniform_row_stride() {
        let (mut b, g) = fixture(7);
        b[4..6].copy_from_slice(&[14, 50]);
        b.copy_within(g.click..g.click + 50, 6);
        assert_eq!(resolve(&b, 2000), (Route::Dynamic, Some(g)));
    }

    #[test]
    fn fixed_site_in_string_or_without_input_is_not_executable() {
        let (mut bytes, g) = fixture(0);
        bytes[g.click - 2] = 0;
        assert_eq!(resolve(&bytes, 2000).0, Route::F7);
        bytes[g.click - 2] = 31;
        bytes[g.click - 5..g.click - 3].copy_from_slice(&[14, 53]);
        assert_eq!(resolve(&bytes, 2000).0, Route::F7);
    }

    #[test]
    fn fixed_then_f7_then_disabled() {
        let (mut b, g) = fixture(0);
        b.copy_within(g.click..g.click + 50, 64);
        assert_eq!(resolve(&b, 2000), (Route::Fixed, Some(g.clone())));
        b[g.hits[2] + 26] ^= 1;
        let (route, partial) = resolve(&b, 2000);
        assert_eq!(route, Route::F7);
        assert_eq!(partial.unwrap().click, 0);
        b[g.commit] = 0;
        assert_eq!(resolve(&b, 2000), (Route::Disabled, None));
    }
}
