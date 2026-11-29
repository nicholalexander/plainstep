//! Unit tests for checks.rs and overrides.rs (included as the `tests` child module of checks).

use super::*;
use crate::overrides;

/// A synthetic `pdftotext -layout` extract in the shape of the two reference tables. The rows
/// are made up; only the markers the parser keys on are real: the table title, the
/// "Non-STE  STE" column header, the "Part 2 - Dictionary" page footer, the sentence that
/// introduces the verb list, and the "quick-reference" line after it.
const LAYOUT: &str = "\
List of recurring errors ........ 2-0-16
List of recurring errors
Some introductory text.

 Non-STE                                       STE
 fuzzy (adj)                                   CLEAR (adj)
 wobbly (adj)                                  LOOSE (adj), WEAK (adj), BENT (adj)
 go on (v)                                     Write the step as a command

                        Part 2 - Dictionary            Page 7
List of approved verbs
This part gives you the list of the approved verbs, with a
quick-reference line.
 A                  HUM ALONG           X, Y, Z
 BLINK              SPIN
                        Part 2 - Dictionary            Page 8
";

fn entry(hw: &str, pos: &str, approved: bool, alts: &[(&str, &str)]) -> Entry {
    Entry {
        headword: hw.into(),
        pos: pos.into(),
        approved,
        alternatives: alts.iter().map(|(w, p)| Alt { word: (*w).into(), pos: (*p).into() }).collect(),
        ..Default::default()
    }
}

#[test]
fn reads_reference_tables() {
    assert_eq!(columns(" wobbly (adj)       LOOSE (adj), WEAK (adj)"), ["wobbly (adj)", "LOOSE (adj), WEAK (adj)"]);
    let rows = recurring_errors(LAYOUT);
    assert_eq!(rows.len(), 3);
    assert_eq!(rows[1], ("wobbly (adj)".to_string(), "LOOSE (adj), WEAK (adj), BENT (adj)".to_string()));
    assert_eq!(approved_verbs(LAYOUT), ["HUM ALONG", "BLINK", "SPIN"]);
}

#[test]
fn recurring_rows_resolve() {
    let entries = vec![
        entry("fuzzy", "adj", false, &[("CLEAR", "adj")]),
        entry("wobbly", "adj", false, &[("LOOSE", "adj"), ("WEAK", "adj")]),
        entry("drift", "v", true, &[("MOVE", "v")]),
    ];
    assert_eq!(recurring_problem(&entries, "fuzzy (adj)", "CLEAR (adj)"), None);
    // Prose replacements are not checked; missing word alternatives are.
    assert_eq!(recurring_problem(&entries, "go on (v)", "Write the step"), Some("no entry go on (v)".into()));
    let p = recurring_problem(&entries, "wobbly (adj)", "LOOSE (adj), WEAK (adj), BENT (adj)").unwrap();
    assert!(p.contains("BENT/adj"), "{p}");
    let p = recurring_problem(&entries, "drift (v)", "MOVE (v)").unwrap();
    assert!(p.contains("only the approved entry DRIFT (v)"), "{p}");
}

#[test]
fn applies_overrides() {
    let dir = std::env::temp_dir().join(format!("plainstep-extract-test-{}", std::process::id()));
    std::fs::create_dir_all(&dir).unwrap();
    let path = dir.join("overrides.tsv");
    std::fs::write(
        &path,
        "# comment\n\
         pos\tfor example\t\tadv\n\
         delete\tre-\tprefix\n\
         set\tget\tv\t0\t*\tBECOME/v;GO/\t*\t*\n\
         set\tnew word\tn\t1\t\t\tA meaning\t\n",
    )
    .unwrap();
    let mut entries = vec![
        entry("for example", "", true, &[]),
        entry("get", "v", true, &[]),
        entry("get", "v", false, &[("BECOME", "v")]),
        entry("re-", "prefix", false, &[]),
        entry("zero", "v", false, &[]),
    ];
    assert_eq!(overrides::apply(&mut entries, &path).unwrap(), 4);
    let names: Vec<String> = entries.iter().map(|e| format!("{}/{}/{}", e.headword, e.pos, e.approved)).collect();
    assert_eq!(names, ["for example/adv/true", "get/v/true", "get/v/false", "new word/n/true", "zero/v/false"]);
    assert_eq!(
        entries[2].alternatives,
        [Alt { word: "BECOME".into(), pos: "v".into() }, Alt { word: "GO".into(), pos: "".into() }]
    );
    assert!(entries[1].alternatives.is_empty());
    assert_eq!(entries[3].meaning, "A meaning");

    // An ambiguous key fails instead of guessing.
    std::fs::write(&path, "delete\tget\tv\n").unwrap();
    assert!(overrides::apply(&mut entries, &path).unwrap_err().contains("ambiguous"));
    std::fs::remove_dir_all(&dir).unwrap();
}
