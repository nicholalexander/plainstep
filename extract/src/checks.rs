//! Hard assertions against the spec's own totals and reference tables.

use crate::parse::{Alt, Entry, headword_of, normalize_quotes, parse_alternatives};
use std::collections::BTreeSet;

/// Totals stated in the dictionary introduction (Part 2, page 2-0-3).
pub const SPEC_APPROVED: usize = 875;
pub const SPEC_NOT_APPROVED: usize = 1274;

/// Totals measured in the Issue 9 word list, one per headword + part of speech (the spec's own
/// convention: "check (v)" and "CHECK (n)" are two entries). They do not match the introduction,
/// and no counting rule reconciles both numbers (per distinct headword gives 806 / 1256). The
/// PDF's tagged structure tree has the same rows, so this is not a layout error. The word list
/// is the source of truth; the extractor asserts these numbers exactly and prints the delta from
/// the stated ones on every run. The "re- (prefix)" row is removed by overrides.tsv and is not
/// counted; "FOR EXAMPLE" and "such as" (printed without a part of speech) are counted.
pub const MEASURED_APPROVED: usize = 879;
pub const MEASURED_NOT_APPROVED: usize = 1318;

/// Rows of "List of recurring errors" that do not resolve to a not-approved entry with the
/// same part of speech, or whose replacement differs from the dictionary entry. The table and
/// the word list disagree here; each case is listed with its evidence. Any other mismatch
/// fails, and so does a listed row that stops mismatching.
const RECURRING_EXCEPTIONS: &[(&str, &str)] = &[
    ("follow (v)", "FOLLOW (v) is approved; OBEY (v) is its alternative for other meanings"),
    ("since (conj)", "SINCE (conj) is approved; BECAUSE (conj) is its alternative for other meanings"),
    ("repeat (v)", "the entry repeat (v) gives AGAIN (adv), and its STE example uses DO (v) with AGAIN"),
    ("required (v)", "the word list has require (v) -> NECESSARY (adj), not required (v)"),
    ("using (v)", "the Highlights say the entry using (v) was dropped; USE (v) is approved"),
];

pub struct Report {
    pub info: Vec<String>,
    pub failures: Vec<String>,
}

fn columns(line: &str) -> Vec<String> {
    // Split a -layout table row at runs of 2+ spaces.
    let mut out = Vec::new();
    let mut cur = String::new();
    let mut spaces = 0;
    for c in line.chars() {
        if c == ' ' {
            spaces += 1;
            continue;
        }
        if spaces >= 2 && !cur.is_empty() {
            out.push(std::mem::take(&mut cur));
        } else if spaces == 1 && !cur.is_empty() {
            cur.push(' ');
        }
        spaces = 0;
        cur.push(c);
    }
    if !cur.is_empty() {
        out.push(cur);
    }
    out
}

fn is_footer(line: &str) -> bool {
    line.contains("Part 2 - Dictionary") || line.contains("Part 2 – Dictionary")
}

/// Rows of "List of recurring errors" (both pages): (non-STE text, STE text).
pub fn recurring_errors(text: &str) -> Vec<(String, String)> {
    let lines: Vec<&str> = text.lines().collect();
    let mut rows = Vec::new();
    let mut used_header = None;
    for (i, l) in lines.iter().enumerate() {
        if !l.trim_start().starts_with("List of recurring errors") {
            continue;
        }
        // The table header follows within a few lines (skips the table of contents entry).
        let Some(h) = (i + 1..(i + 8).min(lines.len())).find(|&k| columns(lines[k]) == ["Non-STE", "STE"]) else {
            continue;
        };
        if used_header.replace(h) == Some(h) {
            continue;
        }
        for l in &lines[h + 1..] {
            if is_footer(l) {
                break;
            }
            let c = columns(l);
            match c.len() {
                0 => continue,
                2 => rows.push((c[0].clone(), c[1].clone())),
                _ => rows.push((l.trim().to_string(), String::new())),
            }
        }
    }
    rows
}

/// Verbs in "List of approved verbs" (letter headings removed).
pub fn approved_verbs(text: &str) -> Vec<String> {
    let lines: Vec<&str> = text.lines().collect();
    let Some(start) = lines.iter().position(|l| l.contains("gives you the list of the approved verbs")) else {
        return Vec::new();
    };
    let mut out = Vec::new();
    for l in &lines[start + 1..] {
        if is_footer(l) {
            break;
        }
        if l.contains("quick-reference") {
            continue;
        }
        for c in columns(l) {
            let letters = c.chars().filter(|c| c.is_alphabetic()).count();
            if letters <= 1 || c == "X, Y, Z" {
                continue;
            }
            out.push(c);
        }
    }
    out
}

fn alt_key(a: &Alt) -> (String, String) {
    (
        normalize_quotes(&a.word).to_uppercase().replace('…', "...").split_whitespace().collect::<Vec<_>>().join(" "),
        a.pos.clone(),
    )
}

pub fn run(entries: &[Entry], text: &str) -> Result<Report, String> {
    let mut info = Vec::new();
    let mut failures = Vec::new();

    // Duplicates would make per-headword+pos counting ambiguous.
    let mut seen = BTreeSet::new();
    for e in entries {
        if !seen.insert((e.headword.as_str(), e.pos.as_str(), e.approved)) {
            failures.push(format!("duplicate entry {} ({}) on page {}", e.headword, e.pos, e.page));
        }
    }

    // (a) Totals, counted per headword + part of speech.
    let approved = entries.iter().filter(|e| e.approved).count();
    let not_approved = entries.len() - approved;
    let hw_a: BTreeSet<&str> = entries.iter().filter(|e| e.approved).map(|e| e.headword.as_str()).collect();
    let hw_n: BTreeSet<&str> = entries.iter().filter(|e| !e.approved).map(|e| e.headword.as_str()).collect();
    info.push(format!(
        "counts per headword+pos: {approved} approved, {not_approved} not approved \
         (per distinct headword: {} approved, {} not approved)",
        hw_a.len(),
        hw_n.len()
    ));
    info.push(format!(
        "the introduction states {SPEC_APPROVED} approved / {SPEC_NOT_APPROVED} not approved; \
         the word list has {approved} / {not_approved} (delta {:+} / {:+})",
        approved as i64 - SPEC_APPROVED as i64,
        not_approved as i64 - SPEC_NOT_APPROVED as i64
    ));
    if approved != MEASURED_APPROVED || not_approved != MEASURED_NOT_APPROVED {
        failures.push(format!(
            "totals: got {approved} approved / {not_approved} not approved per headword+pos, \
             expected exactly {MEASURED_APPROVED} / {MEASURED_NOT_APPROVED}"
        ));
    }

    // (b) Every verb in "List of approved verbs" is an approved (v) entry.
    let verbs = approved_verbs(text);
    if verbs.len() < 200 {
        failures.push(format!("approved verbs table: only {} verbs found", verbs.len()));
    }
    for v in &verbs {
        let hw = normalize_quotes(v).to_lowercase();
        if !entries.iter().any(|e| e.approved && e.pos == "v" && e.headword == hw) {
            failures.push(format!("approved verb {v} has no approved (v) entry"));
        }
    }
    let n_dict_verbs = entries.iter().filter(|e| e.approved && e.pos == "v").count();
    info.push(format!(
        "approved verbs table: {} verbs; dictionary has {n_dict_verbs} approved (v) entries",
        verbs.len()
    ));
    if n_dict_verbs != verbs.len() {
        let table: BTreeSet<String> = verbs.iter().map(|v| v.to_lowercase()).collect();
        for e in entries.iter().filter(|e| e.approved && e.pos == "v" && !table.contains(&e.headword)) {
            failures.push(format!("approved verb entry {} (v) is not in the approved verbs table", e.headword));
        }
    }

    // (c) Every recurring error resolves to a not-approved entry with that pos, and its STE
    // replacement words (not prose) are among that entry's alternatives.
    let rows = recurring_errors(text);
    if rows.len() < 30 {
        failures.push(format!("recurring errors table: only {} rows found", rows.len()));
    }
    for (non, ste) in &rows {
        let problem = recurring_problem(entries, non, ste);
        match (RECURRING_EXCEPTIONS.iter().find(|(k, _)| k == non), problem) {
            (None, None) => {}
            (None, Some(p)) => failures.push(format!("recurring error {non} -> {ste}: {p}")),
            (Some((_, why)), Some(p)) => info.push(format!("known spec inconsistency: {non} -> {ste}: {p} ({why})")),
            (Some(_), None) => failures.push(format!("recurring error {non} is listed as an exception but resolves")),
        }
    }
    for (k, _) in RECURRING_EXCEPTIONS {
        if !rows.iter().any(|(non, _)| non == k) {
            failures.push(format!("recurring-error exception {k} is not in the table"));
        }
    }
    info.push(format!("recurring errors table: {} rows", rows.len()));
    Ok(Report { info, failures })
}

/// Why a recurring-errors row does not resolve, or None if it does.
fn recurring_problem(entries: &[Entry], non: &str, ste: &str) -> Option<String> {
    let Some((hw, pos)) = headword_of(non) else {
        return Some("cannot parse the non-STE word".into());
    };
    let hw = normalize_quotes(&hw).to_lowercase();
    let Some(entry) = entries.iter().find(|e| e.headword == hw && e.pos == pos && !e.approved) else {
        return Some(match entries.iter().find(|e| e.headword == hw && e.pos == pos) {
            Some(e) => format!("only the approved entry {} exists", e.display_name()),
            None => format!("no entry {hw} ({pos})"),
        });
    };
    let have: BTreeSet<(String, String)> = entry.alternatives.iter().map(alt_key).collect();
    let missing: Vec<String> = parse_alternatives(ste)
        .into_iter()
        .filter(|a| !(a.pos.is_empty() && a.word.chars().any(|c| c.is_lowercase())))
        .filter(|a| !have.contains(&alt_key(a)))
        .map(|a| format!("{}/{}", a.word, a.pos))
        .collect();
    if missing.is_empty() {
        return None;
    }
    Some(format!(
        "{} lacks alternative(s) {}; has [{}]",
        entry.display_name(),
        missing.join(", "),
        entry.alternatives.iter().map(|a| format!("{}/{}", a.word, a.pos)).collect::<Vec<_>>().join("; ")
    ))
}

#[cfg(test)]
#[path = "checks_tests.rs"]
mod tests;
