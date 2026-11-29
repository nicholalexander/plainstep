//! Hand corrections applied after parsing (extract/overrides.tsv).
//!
//! Format (tab-separated, `#` comments; every row should say why it exists in a comment above it):
//!   set     headword  pos  approved  forms  alternatives  meaning  note
//!   pos     headword  pos  new-pos
//!   delete  headword  pos
//! `pos` may be empty to address a headword printed without a part of speech ("FOR EXAMPLE").
//! An entry is found by headword + pos; if both an approved and a not-approved entry match
//! ("GET (v)" and "get (v)"), `set` picks by its `approved` field and the other actions fail.
//! `set` replaces the fields of that entry (adding it, in alphabetical position, if the parser
//! missed it). A field of `*` keeps the parsed value. `forms` and `alternatives` use the
//! dictionary.tsv syntax (`;`-separated, alternatives as WORD/pos).

use crate::parse::{Alt, Entry, HEAD_POS};
use std::path::Path;

fn split_list(s: &str) -> Vec<String> {
    s.split(';').map(str::trim).filter(|x| !x.is_empty()).map(String::from).collect()
}

pub fn parse_alt_field(s: &str) -> Vec<Alt> {
    split_list(s)
        .into_iter()
        .map(|a| match a.rsplit_once('/') {
            Some((w, p)) => Alt { word: w.to_string(), pos: p.to_string() },
            None => Alt { word: a, pos: String::new() },
        })
        .collect()
}

fn find(entries: &[Entry], hw: &str, pos: &str, approved: Option<bool>) -> Result<Option<usize>, String> {
    let hits: Vec<usize> = (0..entries.len())
        .filter(|&i| {
            let e = &entries[i];
            e.headword == hw && e.pos == pos && approved.is_none_or(|a| e.approved == a)
        })
        .collect();
    match hits.len() {
        0 => Ok(None),
        1 => Ok(Some(hits[0])),
        _ => Err("ambiguous: several entries match (give approved 0/1)".into()),
    }
}

pub fn apply(entries: &mut Vec<Entry>, path: &Path) -> Result<usize, String> {
    let text = match std::fs::read_to_string(path) {
        Ok(t) => t,
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => return Ok(0),
        Err(e) => return Err(format!("cannot read {}: {e}", path.display())),
    };
    let mut n = 0;
    for (ln, row) in text.lines().enumerate() {
        if row.trim().is_empty() || row.starts_with('#') {
            continue;
        }
        let f: Vec<&str> = row.split('\t').collect();
        let at = |msg: &str| format!("{}:{}: {msg}", path.display(), ln + 1);
        if f.len() < 3 || !(f[2].is_empty() || HEAD_POS.contains(&f[2])) {
            return Err(at("expected: action, headword, pos, ..."));
        }
        let (hw, pos) = (f[1].to_string(), f[2].to_string());
        match f[0] {
            "delete" => {
                let i = find(entries, &hw, &pos, None).map_err(|e| at(&e))?.ok_or_else(|| at("no such entry"))?;
                entries.remove(i);
            }
            "pos" => {
                if f.len() != 4 || !HEAD_POS.contains(&f[3]) {
                    return Err(at("pos needs: pos, headword, old pos, new pos"));
                }
                let i = find(entries, &hw, &pos, None).map_err(|e| at(&e))?.ok_or_else(|| at("no such entry"))?;
                entries[i].pos = f[3].to_string();
            }
            "set" => {
                if f.len() != 8 {
                    return Err(at("set needs 8 fields"));
                }
                let approved = match f[3] {
                    "1" => Some(true),
                    "0" => Some(false),
                    "*" => None,
                    _ => return Err(at("approved must be 0, 1 or *")),
                };
                let i = match find(entries, &hw, &pos, approved).map_err(|e| at(&e))? {
                    Some(i) => i,
                    None => {
                        let i = entries.iter().position(|e| e.headword > hw).unwrap_or(entries.len());
                        entries.insert(i, Entry { headword: hw.clone(), pos: pos.clone(), ..Default::default() });
                        i
                    }
                };
                let e = &mut entries[i];
                let keep = |s: &str| s == "*";
                if let Some(a) = approved {
                    e.approved = a;
                }
                if !keep(f[4]) {
                    e.forms = split_list(f[4]);
                }
                if !keep(f[5]) {
                    e.alternatives = parse_alt_field(f[5]);
                }
                if !keep(f[6]) {
                    e.meaning = f[6].to_string();
                }
                if !keep(f[7]) {
                    e.note = f[7].to_string();
                }
            }
            other => return Err(at(&format!("unknown action {other:?}"))),
        }
        n += 1;
    }
    Ok(n)
}
