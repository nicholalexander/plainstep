//! Unit tests for parse.rs (included as its `tests` child module).

use super::*;
use crate::layout::{dictionary_pages, parse_tsv};

#[test]
fn heads() {
    let h = |s: &str| parse_head(s).map(|h| (h.word, h.pos, h.variants));
    let some = |w: &str, p: &str| Some((w.to_string(), p.to_string(), Vec::<String>::new()));
    assert_eq!(h("FOLLOW (v),"), some("FOLLOW", "v"));
    assert_eq!(h("MAKE SURE (v),"), some("MAKE SURE", "v"));
    assert_eq!(h("left-hand (adj)"), some("left-hand", "adj"));
    assert_eq!(h("least (at least) (adv)"), some("at least", "adv"));
    assert_eq!(h("prevent (from) (v)"), some("prevent from", "v"));
    assert_eq!(h("process (in the process of ) (prep)"), some("in the process of", "prep"));
    assert_eq!(h("MATT (or MATTE) (adj)"), Some(("MATT".into(), "adj".into(), vec!["MATTE".into()])));
    assert_eq!(h("ABSORBS,"), None);
    assert_eq!(h("(LARGER,"), None);
    assert_eq!(h("PREVENTED prevent (from) (v)"), None, "mixed case is not one headword");
    assert_eq!(h("BEFORE (con)"), None);
    assert_eq!(join_head(&["INTERCHANGE-", "ABLE (adj)"]), "INTERCHANGEABLE (adj)");
    assert_eq!(join_head(&["DOWNSTREAM", "OF (prep)"]), "DOWNSTREAM OF (prep)");
}

#[test]
fn alternatives() {
    let a = |s: &str| parse_alternatives(s).into_iter().map(|a| format!("{}/{}", a.word, a.pos)).collect::<Vec<_>>();
    assert_eq!(a("PRECISION (n)"), ["PRECISION/n"]);
    assert_eq!(a("DEFECT (TN)"), ["DEFECT/TN"]);
    assert_eq!(a("LOOSE (adj), WEAK (adj), BENT (adj)"), ["LOOSE/adj", "WEAK/adj", "BENT/adj"]);
    assert_eq!(a("DO (v) … AGAIN"), ["DO … AGAIN/v"]);
    assert_eq!(a("THUS (adv), AS A RESULT"), ["THUS/adv", "AS A RESULT/"]);
    assert_eq!(a("MORE THAN"), ["MORE THAN/"]);
    assert_eq!(a("Write the step as a command"), ["Write the step as a command/"]);
    assert_eq!(a("MANUFACTURER’S (adj)"), ["MANUFACTURER'S/adj"]);
}

#[test]
fn joins_lines() {
    let l = |t: &str| Line { page: 1, x: 0.0, y: 0.0, text: t.into() };
    assert_eq!(join_lines(&[l("THE LIGHT-"), l("WEIGHT UNIT")]), "THE LIGHT-WEIGHT UNIT");
    assert_eq!(join_lines(&[l("CLEAN THE"), l("FILTER.")]), "CLEAN THE FILTER.");
    assert_eq!(join_lines(&[l("STEPS 1 -"), l("4")]), "STEPS 1 - 4");
    assert!(starts_numbered("2. A second meaning"));
    assert!(!starts_numbered("4KX AND 9KX"));
}

/// A tiny `pdftotext -tsv` page: column header and footer around rows of (x, top, height, text).
fn tsv_page(rows: &[(f64, f64, f64, &str)]) -> String {
    let mut s =
        String::from("level\tpage_num\tpar_num\tblock_num\tline_num\tword_num\tleft\ttop\twidth\theight\tconf\ttext\n");
    let header = [
        (72.0, 67.25, "Word"),
        (180.0, 67.25, "Approved"),
        (229.0, 67.25, "meaning/"),
        (72.0, 78.77, "(part"),
        (180.0, 78.77, "ALTERNATIVES"),
        (309.6, 78.77, "STE"),
        (331.8, 78.77, "EXAMPLE"),
        (439.2, 78.77, "Non-STE"),
        (484.1, 78.77, "example"),
    ];
    let footer = [(265.0, 726.69, "Part"), (306.4, 726.69, "Dictionary"), (491.0, 726.69, "Page")];
    let all = header
        .iter()
        .map(|&(x, t, w)| (x, t, 9.21, w))
        .chain(rows.iter().copied())
        .chain(footer.iter().map(|&(x, t, w)| (x, t, 10.21, w)));
    for (x, top, h, text) in all {
        // Width: a rough 4pt per character, so words on a line stay apart.
        let w = text.chars().count() as f64 * 4.0;
        s.push_str(&format!("5\t1\t0\t0\t0\t0\t{x}\t{top}\t{w}\t{h}\t100\t{text}\n"));
    }
    s
}

#[test]
fn parses_a_page_with_column_bleed() {
    // A made-up page. "A (art)" must start the first page. CAN has forms, a column-1 help note
    // on the same rows as column-2 text ("One note for" | "test only"), and a column-2 help
    // note with its own example pair. "accuracy (n)" is not approved.
    let words: Vec<(f64, f64, f64, &str)> = vec![
        (72.0, 95.29, 10.21, "A"),
        (83.0, 95.29, 10.21, "(art)"),
        (180.0, 91.74, 15.07, "Sample"),
        (225.0, 91.74, 15.07, "text"),
        (309.6, 91.74, 15.07, "A"),
        (320.0, 91.74, 15.07, "BOX."),
        (72.0, 140.0, 10.21, "CAN"),
        (99.0, 140.0, 10.21, "(v),"),
        (180.0, 136.4, 15.07, "Made-up"),
        (230.0, 136.4, 15.07, "meaning"),
        (309.6, 136.4, 15.07, "BIRDS"),
        (330.0, 136.4, 15.07, "CAN"),
        (72.0, 152.0, 10.21, "CAN,"),
        (180.0, 148.4, 15.07, "for"),
        (180.0, 160.4, 15.07, "this"),
        (180.0, 172.4, 15.07, "test"),
        (229.0, 172.4, 15.07, "only"),
        (309.6, 148.4, 15.07, "FLY."),
        (72.0, 164.0, 10.21, "COULD"),
        (105.8, 172.4, 15.07, "One"),
        (123.0, 172.4, 15.07, "note"),
        (147.0, 172.4, 15.07, "for"),
        (105.8, 184.4, 15.07, "forms."),
        (213.7, 200.0, 15.07, "See"),
        (230.0, 200.0, 15.07, "also"),
        (309.6, 200.0, 15.07, "IT"),
        (325.0, 200.0, 15.07, "CAN"),
        (350.0, 200.0, 15.07, "RAIN."),
        (439.2, 200.0, 15.07, "It"),
        (450.0, 200.0, 15.07, "could"),
        (480.0, 200.0, 15.07, "rain."),
        (72.0, 240.0, 10.21, "accuracy"),
        (120.0, 240.0, 10.21, "(n)"),
        (180.0, 236.4, 15.07, "PRECISION"),
        (240.0, 236.4, 15.07, "(n)"),
        (309.6, 236.4, 15.07, "THE"),
        (330.0, 236.4, 15.07, "PRECISION"),
        (309.6, 248.4, 15.07, "IS"),
        (330.0, 248.4, 15.07, "GOOD."),
        (439.2, 236.4, 15.07, "The"),
        (460.0, 236.4, 15.07, "accuracy"),
        (439.2, 248.4, 15.07, "is"),
        (460.0, 248.4, 15.07, "good."),
    ];
    let tsv = tsv_page(&words);
    let pages = dictionary_pages(&parse_tsv(&tsv).unwrap()).unwrap();
    let mut warnings = Vec::new();
    let entries = parse(&pages, &mut warnings);
    assert!(warnings.is_empty(), "{warnings:?}");
    assert_eq!(entries.iter().map(Entry::display_name).collect::<Vec<_>>(), ["A (art)", "CAN (v)", "accuracy (n)"]);

    let can = &entries[1];
    assert_eq!(can.forms, ["can", "could"]);
    assert_eq!(can.meaning, "Made-up meaning for this test only");
    assert_eq!(can.note, "One note for forms. | See also");
    assert_eq!(
        can.examples,
        [("BIRDS CAN FLY.".into(), String::new()), ("IT CAN RAIN.".into(), "It could rain.".into())]
    );

    let acc = &entries[2];
    assert!(!acc.approved);
    assert_eq!(acc.alternatives, [Alt { word: "PRECISION".into(), pos: "n".into() }]);
    assert_eq!(acc.examples, [("THE PRECISION IS GOOD.".into(), "The accuracy is good.".into())]);
}
