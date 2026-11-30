//! `Linter::review`: deterministic candidates for the rules that need judgment.

use plainstep::lexicon::TermList;
use plainstep::{Config, Diagnostic, InputFormat, Linter, Severity};

fn review(src: &str, terms: &str) -> Vec<Diagnostic> {
    Linter::new(Config::default(), TermList::parse(terms)).review(src, InputFormat::Plain)
}

fn ids(src: &str, terms: &str) -> Vec<&'static str> {
    review(src, terms).iter().map(|d| d.rule).collect()
}

const TERMS: &str = "valve\tTN\npump\tTN\nbolt\tTN\npanel\tTN\nfastener\tTN\ncable\tTN\nlevel sensor\tTN\nultrasonic level sensor\tTN\nline number\tTN\ncolumn number\tTN\nlinter\tTN\n";

#[test]
fn all_points_are_info() {
    let d = review("Remove the valve from the pump. Then clean it.", TERMS);
    assert!(!d.is_empty());
    assert!(d.iter().all(|d| d.severity == Severity::Info));
}

#[test]
fn ambiguous_pronoun_gr3() {
    let d = review("Remove the valve from the pump. Then clean it.", TERMS);
    let p = d.iter().find(|d| d.rule == "GR-3").expect("GR-3");
    assert!(p.message.contains("valve") && p.message.contains("pump"), "{}", p.message);
    // A sentence-initial pronoun that continues the previous subject is clear.
    assert!(!ids("The linter reads the file. It finds the offenses.", TERMS).contains(&"GR-3"));
}

#[test]
fn this_as_pronoun_gr4() {
    assert!(ids("Read the label. This gives the voltage.", TERMS).contains(&"GR-4"));
    assert!(!ids("Read the label. This label gives the voltage.", TERMS).contains(&"GR-4"));
}

#[test]
fn restricted_meaning_once_per_word() {
    let d = review("The data about the valve is in the table. The table is about the pump.", TERMS);
    let p: Vec<_> = d.iter().filter(|d| d.rule == "STE-1.3" && d.message.contains("ABOUT")).collect();
    assert_eq!(p.len(), 1, "{d:?}");
    assert!(p[0].message.contains("2 uses") && p[0].message.contains("APPROXIMATELY"), "{}", p[0].message);
}

#[test]
fn nested_names_rule_1_11() {
    let src = "The ultrasonic level sensor is installed. The level sensor sends a pulse.";
    assert!(ids(src, TERMS).contains(&"STE-1.11"));
    let src = "Record the line number. Record the column number.";
    assert!(!ids(src, TERMS).contains(&"STE-1.11"));
}

#[test]
fn noun_for_action_rule_3_7() {
    let d = review("Make an adjustment to the valve.", TERMS);
    let p = d.iter().find(|d| d.rule == "STE-3.7").expect("3.7");
    assert!(p.message.contains("ADJUST"), "{}", p.message);
    assert!(!ids("Do a test of the valve.", TERMS).contains(&"STE-3.7"));
}

#[test]
fn missing_article_rule_4_5() {
    assert!(ids("Remove bolt from the panel.", TERMS).contains(&"STE-4.5"));
    assert!(!ids("Remove the bolt from the panel.", TERMS).contains(&"STE-4.5"));
    assert!(!ids("Turn the dial to position 4.", TERMS).contains(&"STE-4.5"));
    // A word that can be a verb, but follows an article, is part of the noun phrase.
    assert!(!ids("Open the drain valve.", TERMS).contains(&"STE-4.5"));
    assert!(!ids("Clean the panel with a dry cloth.", TERMS).contains(&"STE-4.5"));
}

#[test]
fn with_attachment_gr2() {
    assert!(ids("Attach the cable with the black clips.", TERMS).contains(&"GR-2"));
    assert!(!ids("Clean with a dry cloth.", TERMS).contains(&"GR-2"));
}

#[test]
fn safety_risk_rule_7_3() {
    assert!(ids("WARNING: Do not touch the cable.", TERMS).contains(&"STE-7.3"));
    let ok = "WARNING: Do not touch the cable. The cable can cause an electrical shock.";
    assert!(!ids(ok, TERMS).contains(&"STE-7.3"));
}

#[test]
fn parentheses_rule_8_3() {
    assert!(ids("Remove the pump (it is heavy and you must be careful).", TERMS).contains(&"STE-8.3"));
    assert!(!ids("Disconnect the hose (B).", TERMS).contains(&"STE-8.3"));
    assert!(!ids("Remove the pump (refer to figure 2).", TERMS).contains(&"STE-8.3"));
}

#[test]
fn vertical_list_and_topic() {
    let s = "Remove the bolt, the washer, the nut, and the seal from the panel.";
    assert!(ids(s, TERMS).contains(&"STE-4.3"));
    let p = "The pump is installed. The pump has a valve. The valve is open. The pump operates. The pump stops.";
    assert!(ids(p, TERMS).contains(&"STE-6.5"));
}

#[test]
fn directives_suppress_review_points() {
    let src = "<!-- plainstep-disable-next-line GR-3 -->\nRemove the valve from the pump. Then clean it.\n";
    let d = Linter::new(Config::default(), TermList::parse(TERMS)).review(src, InputFormat::Markdown);
    assert!(!d.iter().any(|d| d.rule == "GR-3"), "{d:?}");
}

#[test]
fn restricted_uses_rule_9_2() {
    for s in [
        "When the temperature goes down, close the vent.",
        "The status lamp turns red.",
        "This procedure extends to all units.",
        "The pump stops when the level is below 30 percent.",
        "Push the drawer to see if the latch engages.",
    ] {
        assert!(ids(s, TERMS).contains(&"STE-9.2"), "expected STE-9.2 for {s:?}");
    }
    for s in [
        "When the temperature decreases, close the vent.",
        "Turn the knob to the left.",
        "Install the lamp above the door.",
    ] {
        assert!(!ids(s, TERMS).contains(&"STE-9.2"), "unexpected STE-9.2 for {s:?}");
    }
}

fn points(src: &str, terms: &str, rule: &str) -> Vec<Diagnostic> {
    review(src, terms).into_iter().filter(|d| d.rule == rule).collect()
}

#[test]
fn term_meaning_for_an_approved_verb_rule_1_12() {
    let terms = "charge\tTV\tto bill a payment card\ncard\tTN\nbattery\tTN\n";
    let p = points("Charge the card. Then charge the battery.", terms, "STE-1.12");
    // One point at each use.
    assert_eq!(p.len(), 2, "{p:?}");
    assert_eq!(
        p[0].message,
        "'charge' is a term with the meaning 'to bill a payment card'. The dictionary has CHARGE (v): 'to accumulate or add electrical energy'. Which meaning does this use have?"
    );
    assert_eq!(p[0].severity, Severity::Info);
    assert_eq!((p[0].line, p[0].col), (1, 1));
    assert_eq!((p[1].line, p[1].col), (1, 23));
    // The term-list entry replaces the STE-1.3 point for the word.
    assert!(points("Charge the card.", terms, "STE-1.3").is_empty());
}

#[test]
fn term_meaning_for_a_not_approved_noun_rule_1_6() {
    let terms = "backup\tTN\ta copy of the data\nbackup battery\tTN\n";
    let p = points("Do the backup. Keep two backups.", terms, "STE-1.6");
    assert_eq!(p.len(), 2, "{p:?}");
    assert_eq!(
        p[0].message,
        "'backup' is a term with the meaning 'a copy of the data'. Outside that meaning, STE uses EMERGENCY (n), AUXILIARY (adj). Is this use the term?"
    );
    assert_eq!(p[1].message, p[0].message, "the plural uses the entry");
    assert_eq!(p[0].suggestions, ["EMERGENCY (n)", "AUXILIARY (adj)"]);
    // A word inside a multi-word entry is not a use of the one-word entry.
    assert!(points("Replace the backup battery.", terms, "STE-1.6").is_empty());
    // Part of a hyphenated word: lint accepts it, so review asks.
    assert_eq!(points("Connect the backup-power cable.", terms, "STE-1.6").len(), 1);
}

#[test]
fn no_term_meaning_point_without_an_overruling_entry() {
    // No meaning: lint reports the word, review does not ask.
    assert!(points("Charge the card.", "charge\tTV\ncard\tTN\n", "STE-1.12").is_empty());
    // A meaning on an entry that the dictionary does not have, or on a multi-word entry.
    assert!(points("Open the valve.", "valve\tTN\ta part\n", "STE-1.6").is_empty());
    assert!(points("Open the fuel valve.", "fuel valve\tTN\ta part\n", "STE-1.6").is_empty());
}

#[test]
fn names_with_adjectives_and_generic_tails() {
    let src = "Remove the accumulator. The hydraulic accumulator has a piston. The accumulator unit is in the bay.";
    let d = review(src, "accumulator\tTN\npiston\tTN\nbay\tTN\n");
    let p = d.iter().find(|d| d.rule == "STE-1.11").expect("1.11");
    assert!(p.message.contains("hydraulic accumulator") && p.message.contains("accumulator unit"), "{}", p.message);
}
