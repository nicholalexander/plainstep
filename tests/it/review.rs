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

#[test]
fn names_with_adjectives_and_generic_tails() {
    let src = "Remove the accumulator. The hydraulic accumulator has a piston. The accumulator unit is in the bay.";
    let d = review(src, "accumulator\tTN\npiston\tTN\nbay\tTN\n");
    let p = d.iter().find(|d| d.rule == "STE-1.11").expect("1.11");
    assert!(p.message.contains("hydraulic accumulator") && p.message.contains("accumulator unit"), "{}", p.message);
}
