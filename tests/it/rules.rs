//! Rule fixtures: short sentences that do or do not break one rule.
//! Each case checks for the presence or absence of specific rule IDs at error/warning level.

use plainstep::lexicon::TermList;
use plainstep::{Config, Diagnostic, InputFormat, Linter, Mode, Severity};

fn lint_with(src: &str, cfg: Config, terms: &str) -> Vec<Diagnostic> {
    Linter::new(cfg, TermList::parse(terms)).lint(src, InputFormat::Plain)
}

fn lint(src: &str) -> Vec<Diagnostic> {
    lint_with(src, Config::default(), "")
}

fn has(src: &str, id: &str) -> bool {
    lint(src).iter().any(|d| d.rule == id)
}

fn has_sev(src: &str, id: &str, sev: Severity) -> bool {
    lint(src).iter().any(|d| d.rule == id && d.severity == sev)
}

fn show(src: &str) -> String {
    lint(src).iter().map(|d| format!("{} {:?} {}\n", d.rule, d.severity, d.message)).collect()
}

macro_rules! yes {
    ($src:expr, $id:expr) => {
        assert!(has($src, $id), "expected {} in {:?}\n{}", $id, $src, show($src));
    };
}
macro_rules! no {
    ($src:expr, $id:expr) => {
        assert!(!has($src, $id), "did not expect {} in {:?}\n{}", $id, $src, show($src));
    };
}

// ---- 1.1 / 1.2 -------------------------------------------------------------------------------

#[test]
fn not_approved_word_is_error_with_alternative() {
    let d = lint("Ensure that the valve is closed.");
    let e = d.iter().find(|d| d.rule == "STE-1.1" && d.severity == Severity::Error).expect("1.1 error");
    assert!(e.message.contains("MAKE SURE"), "{}", e.message);
    assert_eq!((e.line, e.col), (1, 1));
}

#[test]
fn inflected_not_approved_word() {
    assert!(has_sev("The operator ensured that the valve was closed.", "STE-1.1", Severity::Error));
}

#[test]
fn recurring_errors_verbs_used_as_verbs() {
    for s in [
        "Check the hinge for cracks.",
        "Test the battery charger.",
        "Do not damage the gasket.",
        "Cover the drain with tape.",
    ] {
        let d = lint(s);
        assert!(
            d.iter().any(|d| matches!(d.rule, "STE-1.1" | "STE-1.2") && d.severity == Severity::Error),
            "expected an error for {s:?}\n{}",
            show(s)
        );
    }
}

#[test]
fn recurring_errors_nouns_used_as_nouns_are_clean() {
    for s in [
        "Do a check of the brake lines.",
        "Do the leak test two times.",
        "Examine the tires for damage.",
        "Remove the cover from the battery box.",
    ] {
        let d = lint(s);
        assert!(
            !d.iter().any(|d| matches!(d.rule, "STE-1.1" | "STE-1.2") && d.severity == Severity::Error),
            "unexpected error for {s:?}\n{}",
            show(s)
        );
    }
}

#[test]
fn unknown_word_is_warning_and_term_list_silences_it() {
    let src = "Remove the altimeter.";
    assert!(has_sev(src, "STE-1.1", Severity::Warning));
    let d = lint_with(src, Config::default(), "altimeter\tTN\n");
    assert!(!d.iter().any(|d| d.rule == "STE-1.1"), "{d:?}");
}

#[test]
fn optional_plural_s_is_not_a_word() {
    // "(s)" directly after a noun is the optional plural, not an unknown word "s".
    let d = lint_with("Record the number(s) of the new filter(s).", Config::default(), "filter\tTN\n");
    assert!(d.is_empty(), "{d:?}");
    // A separate "(s)" is still looked up.
    assert!(has_sev("Record the value (s) of the test.", "STE-1.1", Severity::Warning));
}

#[test]
fn term_can_start_with_an_acronym_or_identifier() {
    // "port" alone is a not-approved word. As part of the declared term it is correct.
    let terms = "USB port\tTN\nIP address\tTN\nprinter\tTN\n";
    let d = lint_with("Connect the printer to the USB port. Then set the IP address.", Config::default(), terms);
    assert!(d.is_empty(), "{d:?}");
    assert!(has_sev("Connect the cable to the USB port.", "STE-1.1", Severity::Error));
}

#[test]
fn unknown_severity_configurable() {
    let cfg = Config::from_toml_str("[rules.\"STE-1.1\"]\nunknown_severity = \"error\"\n").unwrap();
    let d = lint_with("Remove the altimeter.", cfg, "");
    assert!(d.iter().any(|d| d.rule == "STE-1.1" && d.severity == Severity::Error));
}

#[test]
fn approved_plural_is_clean() {
    no!("Remove the parts.", "STE-1.1");
}

#[test]
fn multiword_term_is_clean() {
    let d = lint_with("Use the torque wrench.", Config::default(), "torque wrench\tTN\n");
    assert!(!d.iter().any(|d| d.rule == "STE-1.1"), "{d:?}");
}

#[test]
fn technical_noun_used_as_verb() {
    let d = lint_with("Torque the bolt.", Config::default(), "torque\tTN\n");
    assert!(d.iter().any(|d| d.rule == "STE-1.7"), "{d:?}");
    let d = lint_with("Torque the bolt.", Config::default(), "torque\tTV\n");
    assert!(!d.iter().any(|d| d.rule == "STE-1.7"), "{d:?}");
}

#[test]
fn proper_nouns_mid_sentence_are_skipped() {
    no!("Refer to the Hydraulic Systems Handbook.", "STE-1.1");
}

// ---- term list against the dictionary --------------------------------------------------------

fn errors_and_warnings(d: &[Diagnostic]) -> Vec<&Diagnostic> {
    d.iter().filter(|d| d.severity >= Severity::Warning).collect()
}

#[test]
fn term_entry_does_not_hide_a_not_approved_word() {
    // "option (n)" is not approved (use ALTERNATIVE). A TN entry does not change that.
    let without = lint("Select the option.");
    let with = lint_with("Select the option.", Config::default(), "option\tTN\n");
    let plain = without.iter().find(|d| d.rule == "STE-1.1").expect("1.1 without the term list");
    let e = with.iter().find(|d| d.rule == "STE-1.1").expect("1.1 with the term list");
    assert_eq!(e.severity, Severity::Error);
    assert_eq!(e.severity, plain.severity);
    assert_eq!(e.suggestions, plain.suggestions);
    assert!(e.message.contains("ALTERNATIVE"), "{}", e.message);
    assert!(e.message.contains("'option' is in your term list"), "{}", e.message);
    assert!(e.message.contains("rule 1.6"), "{}", e.message);
    // STE permits the word as a technical noun in some contexts; the message must not say otherwise.
    assert!(e.message.contains("only where it names a concept of your field"), "{}", e.message);
    assert!(e.message.contains("multi-word term"), "{}", e.message);
    assert!(!e.message.contains("on its own"), "{}", e.message);
    // A plural of the entry gets the same finding.
    let d = lint_with("Select one of the options.", Config::default(), "option\tTN\n");
    let e = d.iter().find(|d| d.rule == "STE-1.1").expect("1.1 for the plural");
    assert_eq!(e.severity, Severity::Error);
    assert!(e.message.contains("'option' is in your term list"), "{}", e.message);
}

#[test]
fn tv_entry_does_not_hide_a_not_approved_verb() {
    // "test (v)" is not approved; TEST (n) is. A TV entry does not make the verb approved.
    let d = lint_with("Test the pump.", Config::default(), "test\tTV\n");
    let e = d.iter().find(|d| d.severity == Severity::Error).expect("error");
    assert!(e.message.contains("'test' is in your term list"), "{}", e.message);
    assert!(e.message.contains("technical verb"), "{}", e.message);
    assert!(e.message.contains("rule 1.12"), "{}", e.message);
}

#[test]
fn term_entry_for_an_approved_word_is_a_warning() {
    // ERROR (n) is approved with its own meaning. A TN entry gives it a second meaning.
    let d = lint_with("Find the error in the log file.", Config::default(), "error\tTN\nlog file\tTN\n");
    let w = d.iter().find(|d| d.rule == "STE-1.1").expect("1.1 warning");
    assert_eq!(w.severity, Severity::Warning);
    assert!(w.message.contains("'error' is an approved STE word with the meaning '"), "{}", w.message);
    assert!(w.message.contains("second meaning"), "{}", w.message);
    assert!(!d.iter().any(|d| d.severity == Severity::Error), "{d:?}");
    // Without the entry, the text is clean.
    let d = lint_with("Find the error in the log file.", Config::default(), "log file\tTN\n");
    assert!(errors_and_warnings(&d).is_empty(), "{d:?}");
}

const GIVE_MEANING: &str =
    "To use it as a term of your field, give the entry a meaning: `charge<TAB>TV<TAB>to bill a payment card`.";

#[test]
fn findings_for_one_word_entries_tell_how_to_give_a_meaning() {
    // Not approved: error. Approved: warning. Both end with the same sentence.
    let d = lint_with("Select the option.", Config::default(), "option\tTN\n");
    let e = d.iter().find(|d| d.rule == "STE-1.1").expect("1.1");
    assert_eq!(e.severity, Severity::Error);
    assert!(e.message.ends_with(GIVE_MEANING), "{}", e.message);
    let d = lint_with("Charge the card.", Config::default(), "charge\tTV\ncard\tTN\n");
    let w = d.iter().find(|d| d.rule == "STE-1.1").expect("1.1 warning");
    assert_eq!(w.severity, Severity::Warning);
    assert!(w.message.contains("'charge' is an approved STE word"), "{}", w.message);
    assert!(w.message.ends_with(GIVE_MEANING), "{}", w.message);
}

#[test]
fn entry_with_a_meaning_overrules_the_dictionary() {
    // Approved verb with a field meaning (rule 1.12).
    let terms = "charge\tTV\tto bill a payment card\ncard\tTN\n";
    let d = lint_with("Charge the card.", Config::default(), terms);
    assert!(d.is_empty(), "{d:?}");
    // Not-approved noun as a technical noun (rule 1.6), also in the plural.
    let terms = "backup\tTN\ta copy of the data # comment\n";
    for src in ["Do the backup.", "Keep the backups."] {
        let d = lint_with(src, Config::default(), terms);
        assert!(d.is_empty(), "{src:?}: {d:?}");
    }
    // A not-approved part of a hyphenated word.
    let d = lint_with("Connect the backup-power cable.", Config::default(), "backup\tTN\ta copy\ncable\tTN\n");
    assert!(!d.iter().any(|d| d.message.contains("'backup' in")), "{d:?}");
    let d = lint_with("Connect the backup-power cable.", Config::default(), "backup\tTN\ncable\tTN\n");
    assert!(d.iter().any(|d| d.message.contains("'backup' in")), "{d:?}");
}

#[test]
fn a_meaning_applies_only_to_its_own_line() {
    // A TV entry lists its forms. Each form line needs the meaning.
    let src = "The terminal charged the card.";
    let d =
        lint_with(src, Config::default(), "charge\tTV\tto bill a payment card\ncharged\tTV\nterminal\tTN\ncard\tTN\n");
    let w = d.iter().find(|d| d.rule == "STE-1.1").expect("warning for the form without a meaning");
    assert_eq!(w.severity, Severity::Warning);
    let terms = "charge\tTV\tto bill a payment card\ncharged\tTV\tto bill a payment card\nterminal\tTN\ncard\tTN\n";
    let d = lint_with(src, Config::default(), terms);
    assert!(errors_and_warnings(&d).is_empty(), "{d:?}");
    // The space-separated form has no meaning.
    let d = lint_with("Select the option.", Config::default(), "option TN\n");
    assert!(d.iter().any(|d| d.severity == Severity::Error), "{d:?}");
}

#[test]
fn technical_noun_with_a_meaning_used_as_a_verb() {
    // "detail (v)" is not approved. A TN entry with a meaning does not make the verb correct.
    let d = lint_with("Detail the steps.", Config::default(), "detail\tTN\ta part of a figure\n");
    assert!(d.iter().any(|d| d.rule == "STE-1.7"), "{d:?}");
    assert!(d.iter().any(|d| d.rule == "STE-1.1" && d.severity == Severity::Error), "{d:?}");
}

#[test]
fn a_meaning_on_other_entries_is_documentation() {
    // Multi-word entries and words that the dictionary does not have: unchanged.
    let d = lint_with(
        "Disconnect the fuel return line.",
        Config::default(),
        "fuel return line\tTN\tthe line back to the tank\n",
    );
    assert!(d.is_empty(), "{d:?}");
    let d = lint_with("Open the valve.", Config::default(), "valve\tTN\ta part that controls a flow\n");
    assert!(d.is_empty(), "{d:?}");
}

#[test]
fn multiword_term_with_dictionary_words_is_clean() {
    // Rule 1.6: a multi-word technical noun can contain approved and not-approved words.
    let d = lint_with("Disconnect the fuel return line.", Config::default(), "fuel return line\tTN\n");
    assert!(errors_and_warnings(&d).is_empty(), "{d:?}");
    let d = lint_with("Select the option list.", Config::default(), "option list\tTN\n");
    assert!(errors_and_warnings(&d).is_empty(), "{d:?}");
}

#[test]
fn term_entry_not_in_the_dictionary_is_clean() {
    let d = lint_with("Open the valve.", Config::default(), "valve\tTN\n");
    assert!(d.is_empty(), "{d:?}");
}

#[test]
fn term_entry_for_a_not_approved_verb_used_as_a_noun_is_clean() {
    // The dictionary has these words only as verbs ("warn (v)", "caution (v)", "fuel (v)"), or names
    // them as technical nouns itself ("cover (v)": use COVER (TN); "support (v)": SUPPORT (TN)).
    // As nouns, they are correct technical nouns.
    for (src, terms) in [
        ("Read the warning.", "warning\tTN\n"),
        ("Read the warnings.", "warning\tTN\n"),
        ("Read the caution.", "caution\tTN\n"),
        ("Fill the fuel tank with fuel.", "fuel\tTN\nfuel tank\tTN\n"),
        ("Remove the cover.", "cover\tTN\n"),
        ("Remove the support.", "support\tTN\n"),
        ("Do the steps in the correct order.", "order\tTN\n"),
    ] {
        let d = lint_with(src, Config::default(), terms);
        assert!(errors_and_warnings(&d).is_empty(), "{src:?} with {terms:?}: {d:?}");
    }
}

#[test]
fn dictionary_note_can_make_a_not_approved_word_a_term() {
    // "failure (n)": "... when it means a performance error or loss of serviceability is a technical noun".
    let d = lint_with("Record the failure.", Config::default(), "failure\tTN\n");
    assert!(errors_and_warnings(&d).is_empty(), "{d:?}");
    assert!(has_sev("Record the failure.", "STE-1.1", Severity::Error));
}

#[test]
fn dictionary_notes_that_free_a_word_as_a_term() {
    use plainstep::lexicon::{Dictionary, TermKind};
    use plainstep::rules::{TermStatus, term_status};
    let dict = Dictionary::embedded();
    // Notes: "... is a technical noun", "can be a technical noun", "Refer to rule 1.12",
    // "Refer to technical verbs".
    for w in ["failure", "danger", "process", "interference"] {
        assert_eq!(term_status(dict, w, TermKind::Noun), TermStatus::Free, "{w}");
    }
    for w in ["comply", "harden", "rework"] {
        assert_eq!(term_status(dict, w, TermKind::Verb), TermStatus::Free, "{w}");
    }
    // "Use the name of the facility as a technical noun" does not make "facility" a term.
    assert_eq!(term_status(dict, "facility", TermKind::Noun), TermStatus::NotApproved);
    assert_eq!(term_status(dict, "option", TermKind::Noun), TermStatus::NotApproved);
    assert!(matches!(term_status(dict, "error", TermKind::Noun), TermStatus::Approved(_)));
    assert_eq!(term_status(dict, "valve", TermKind::Noun), TermStatus::Free);
}

#[test]
fn term_entry_with_a_not_approved_noun_and_an_approved_verb() {
    // "increase (n)" is not approved; INCREASE (v) is. The noun use gets the usual STE-1.2 error
    // with the term-list note. The verb use is correct.
    let terms = "increase\tTN\n";
    let d = lint_with("Record the increase.", Config::default(), terms);
    let e = d.iter().find(|d| d.severity == Severity::Error).expect("error");
    assert_eq!(e.rule, "STE-1.2");
    assert!(e.message.contains("'increase' is in your term list"), "{}", e.message);
    let d = lint_with("Increase the speed.", Config::default(), terms);
    assert!(!d.iter().any(|d| d.severity == Severity::Error), "{d:?}");
}

#[test]
fn technical_noun_used_as_a_not_approved_verb_is_an_error() {
    // "fuel (v)" is not approved (use REFUEL). A TN entry "fuel" is correct, but its verb use
    // gets the dictionary error as well as STE-1.7.
    let d = lint_with("Fuel the airplane.", Config::default(), "fuel\tTN\nairplane\tTN\n");
    assert!(d.iter().any(|d| d.rule == "STE-1.7"), "{d:?}");
    let e = d.iter().find(|d| d.rule == "STE-1.1" && d.severity == Severity::Error).expect("1.1 error");
    assert!(e.message.contains("REFUEL"), "{}", e.message);
    // With an approved verb, only STE-1.7.
    let d = lint_with("Torque the bolt.", Config::default(), "torque\tTN\n");
    assert!(!d.iter().any(|d| d.severity == Severity::Error), "{d:?}");
}

#[test]
fn hyphenated_part_does_not_hide_a_not_approved_word() {
    let d = lint_with("Select an option-based value.", Config::default(), "option\tTN\n");
    assert!(d.iter().any(|d| d.rule == "STE-1.1" && d.message.contains("'option' in")), "{d:?}");
}

// ---- 3.x -------------------------------------------------------------------------------------

#[test]
fn ing_form_is_rule_3_5() {
    yes!("Mechanics wearing gloves must obey the precautions.", "STE-3.5");
    // OPENING (n) is an approved -ing word.
    no!("Close the opening.", "STE-3.5");
}

#[test]
fn progressive_is_rule_3_2() {
    yes!("When you are cleaning the filter, stop the fan.", "STE-3.2");
    no!("When you clean the filter, stop the fan.", "STE-3.2");
}

#[test]
fn perfect_tense_is_rule_3_4() {
    yes!("The technician has replaced the fuse.", "STE-3.4");
    no!("The technician replaced the fuse.", "STE-3.4");
}

#[test]
fn modal_passive_is_rule_3_4() {
    yes!("The fan speed can be changed.", "STE-3.4");
    yes!("The tire pressure must be measured.", "STE-3.4");
    yes!("The battery is to be charged before the first use.", "STE-3.4");
    no!("You can change the fan speed.", "STE-3.4");
}

#[test]
fn passive_with_agent_is_rule_3_6() {
    yes!("The labels are supplied by the vendor.", "STE-3.6");
    yes!("The motors are controlled by a timer.", "STE-3.6");
    no!("A timer controls the motors.", "STE-3.6");
}

#[test]
fn participle_as_adjective_is_clean() {
    // be + past participle without an agent (rule 3.3).
    for s in ["A water filter is installed in the cabinet.", "When the cover is fully removed, clean the seal."] {
        let d = lint(s);
        assert!(!d.iter().any(|d| matches!(d.rule, "STE-3.2" | "STE-3.4" | "STE-3.6")), "{s:?}\n{}", show(s));
    }
}

// ---- 5.x / 6.x / 7.x -------------------------------------------------------------------------

#[test]
fn procedural_length_limit() {
    // 21 words, imperative.
    let s =
        "Remove the cover and the seal from the pump and put them in a clean container near the work area for one day.";
    yes!(s, "STE-5.1");
    let ok = "Remove the cover from the pump.";
    no!(ok, "STE-5.1");
}

#[test]
fn descriptive_length_limit() {
    let s = "The system has two pumps that supply fuel to the engine and one valve that controls the flow of the fuel from the tank to the engine when the engine operates.";
    yes!(s, "STE-6.3");
}

#[test]
fn mode_override_changes_limit() {
    // 22 descriptive words: OK as descriptive, too long when forced procedural.
    let s = "The system has two pumps that supply fuel to the engine and one valve that controls the flow of the fuel.";
    no!(s, "STE-6.3");
    let cfg = Config { mode: Mode::Procedural, ..Config::default() };
    let d = lint_with(s, cfg, "");
    assert!(d.iter().any(|d| d.rule == "STE-5.1"), "{d:?}");
}

#[test]
fn two_instructions_rule_5_2() {
    yes!("Remove the bolt and install the cover.", "STE-5.2");
    // "lock" is also an approved verb, but here it is a noun after "the".
    no!("Remove the screw and the lock.", "STE-5.2");
}

#[test]
fn condition_comma_rule_5_4() {
    yes!("If the pressure is too high open the valve.", "STE-5.4");
    no!("If the pressure is too high, open the valve.", "STE-5.4");
}

#[test]
fn note_with_instruction_rule_5_5() {
    yes!("NOTE: Remove the cap before the test.", "STE-5.5");
    no!("NOTE: The cap is not necessary for the test.", "STE-5.5");
}

#[test]
fn safety_rules_7_1_7_2() {
    yes!("WARNING: The system is under pressure.", "STE-7.2");
    no!("WARNING: Make sure that the power cable is disconnected.", "STE-7.2");
    yes!("DANGER: Do not touch the cable.", "STE-7.1");
}

// ---- 2.1 / 9.3 -------------------------------------------------------------------------------

#[test]
fn noun_cluster_rule_2_1() {
    let d = lint_with(
        "The engine fuel pump inlet pressure is high.",
        Config::default(),
        "engine\tTN\nfuel\tTN\npump\tTN\ninlet\tTN\n",
    );
    assert!(d.iter().any(|d| d.rule == "STE-2.1"), "{d:?}");
    let d = lint_with("The fuel pump is installed.", Config::default(), "fuel\tTN\npump\tTN\n");
    assert!(!d.iter().any(|d| d.rule == "STE-2.1"), "{d:?}");
}

#[test]
fn phrasal_verbs_rule_9_3() {
    yes!("Set up the equipment.", "STE-9.3");
    no!("Put on the safety gloves.", "STE-9.3");
}

#[test]
fn third_person_not_approved_verbs_are_errors() {
    for s in
        ["The operator ensures that the valve is closed.", "The pump rotates the shaft.", "The system tests the valve."]
    {
        let d = lint(s);
        assert!(
            d.iter().any(|d| matches!(d.rule, "STE-1.1" | "STE-1.2") && d.severity == Severity::Error),
            "expected an error for {s:?}\n{}",
            show(s)
        );
    }
    // Nouns in subject position stay clean of errors.
    let s = "The fuel pump supplies the engine.";
    assert!(!lint(s).iter().any(|d| d.severity == Severity::Error), "{}", show(s));
}

#[test]
fn technical_noun_at_instruction_start_is_a_verb() {
    let terms = "pipe\tTN\ncoolant\tTN\npump\tTN\npressure\tTN\n";
    let d = lint_with("Pipe coolant to the pump.", Config::default(), terms);
    assert!(d.iter().any(|d| d.rule == "STE-1.7"), "{d:?}");
    let d = lint_with("Pump pressure is high.", Config::default(), terms);
    assert!(!d.iter().any(|d| d.rule == "STE-1.7"), "{d:?}");
}

#[test]
fn hyphenated_and_number_headwords() {
    yes!("Air-dry the brushes before you use them.", "STE-1.1");
    let zero = "Zero the scale before you use it.";
    assert!(lint(zero).iter().any(|d| d.severity == Severity::Error), "{}", show(zero));
    no!("The unit has twenty-one parts.", "STE-1.1");
}

#[test]
fn british_list_never_contains_an_approved_word() {
    let dict = plainstep::lexicon::Dictionary::embedded();
    for (uk, _) in plainstep::lexicon::lists::uk_us_spellings().entries() {
        assert!(!dict.lookup(uk).iter().any(|s| s.approved), "'{uk}' is an approved STE word");
    }
}

#[test]
fn spelling_patterns_need_a_real_us_word() {
    // "-tre" -> "-ter" must not accept "laster" just because LAST has an -er form.
    no!("Use the lastre.", "STE-1.14");
    yes!("Clean the colour panel.", "STE-1.14");
}

#[test]
fn conjunctions_are_not_verbs_and_adjective_nouns_are_tn_candidates() {
    no!("If the image is not clear, do the test again.", "STE-1.2");
    no!("When the test is completed, push the button.", "STE-1.2");
    let d = lint("Add a light.");
    assert!(!d.iter().any(|d| d.rule == "STE-1.2"), "{d:?}");
    assert!(d.iter().any(|d| d.rule == "STE-1.1" && d.message.contains("as a noun")), "{d:?}");
}

#[test]
fn headings_prepositions_and_hyphenated_acronyms() {
    let d = Linter::new(Config::default(), TermList::new())
        .lint("# Tests\n\nThe tests are completed.\n", InputFormat::Markdown);
    assert!(!d.iter().any(|d| d.rule == "STE-1.2"), "{d:?}");
    // "as" + noun phrase is a preposition; no part-of-speech finding.
    no!("CHECK is approved as a noun.", "STE-1.2");
    // ALL-CAPS part of a hyphenated word is an acronym.
    let d = lint("Examine the non-STE examples.");
    assert!(!d.iter().any(|d| d.message.contains("(ste)")), "{d:?}");
    // FILE is named as a TN in the dictionary's alternatives: the noun is clean.
    let d = lint("Open the file.");
    assert!(!d.iter().any(|d| d.message.contains("'file'")), "{d:?}");
}

#[test]
fn objects_adverbs_and_nouns_after_articles() {
    // The object of a verb is a noun: no part-of-speech note on "damage".
    let d = lint("The cable can cause damage to the unit.");
    assert!(!d.iter().any(|d| d.rule == "STE-1.2"), "{d:?}");
    // An adverb after a verb stays an adverb.
    assert!(!lint("The arm moves back to its first position.").iter().any(|d| d.severity == Severity::Error));
    // A noun after an article is not a phrasal verb ("plug in" is one).
    no!("Keep the plugs in their sockets.", "STE-9.3");
}
