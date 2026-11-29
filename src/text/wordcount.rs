//! Word counting per STE rules 8.4–8.7.
//!
//! Each of these counts as ONE word:
//! - a number, or a number with its unit ("35 kg", "40 °C", "40 degrees Celsius"),
//!   or a number with "a.m."/"p.m." ("11 p.m.");
//! - an abbreviation (dotted or acronym); "No." with its number ("No. 3"); an
//!   acronym + "No." + number ("PSU No. 24-10-03", a reference number);
//! - an alphanumeric identifier ("12K4"), a hyphenated group ("fuel-and-oil");
//! - quoted text and a parenthetical group (the group is also its own sentence, 8.5);
//! - a URL or e-mail address;
//! - a formula: a run of operands and operators around "=" / "<" / ">" ("T = (L - K) + 0.25 mm");
//! - in a mixed-case sentence, a run of ALL-CAPS words ("LOW-SPEED START", quoted text
//!   shown by uppercase, 8.6.5). In an all-caps sentence every word counts;
//! - a proper-noun run: Capitalized words, with "of"/"and"/"the"/"for" allowed between
//!   them ("University of Leeds", "Pump Overhaul Guide"). The first word of a
//!   sentence starts a run only if the next word is Capitalized too and the first word
//!   is not a function word or an imperative verb. Not applied to Title Case lines
//!   (headings and titles, where every main word is Capitalized), because there each
//!   word counts ("Removal of the Front Access Panel (F/A) Cover" = 8).
//!
//! Punctuation, symbols and possessive "'s" count 0.
//!
//! The unit tests are original sentences, at least one for each counting rule above; each
//! expected count is worked out by hand from these rules.

use super::lexdata;
use super::token::{Token, TokenKind};

/// Count STE words in a sentence's tokens (parenthetical groups are one `Paren` token).
/// Mixed case is inferred from the tokens; no word is treated as a verb.
pub fn count(tokens: &[Token]) -> u32 {
    count_with(tokens, is_mixed_case(tokens), &|_| false)
}

/// True if a word token has a lowercase letter. (Units, numbers, quoted text and
/// parentheses are ignored, so "PUT 10 mm" is still an all-caps sentence.)
pub fn is_mixed_case(tokens: &[Token]) -> bool {
    tokens.iter().any(|t| {
        matches!(t.kind, TokenKind::Word | TokenKind::Hyphenated | TokenKind::Contraction)
            && t.text.chars().any(char::is_lowercase)
    })
}

/// Count with an explicit mixed-case flag (the segmenter decides it per sentence) and a
/// verb test used to stop an imperative first word from starting a proper-noun run.
pub fn count_with(tokens: &[Token], mixed_case: bool, is_verb: &dyn Fn(&str) -> bool) -> u32 {
    let n = tokens.len();
    let formula_end = formula_runs(tokens);
    let title = is_title_case(tokens);
    let first = tokens.iter().position(counts);
    let mut count = 0;
    let mut i = 0;
    while i < n {
        if let Some(end) = formula_end[i] {
            count += 1;
            i = end;
            continue;
        }
        let t = &tokens[i];
        match t.kind {
            TokenKind::Punct | TokenKind::Symbol | TokenKind::Possessive => i += 1,
            TokenKind::Number => {
                count += 1;
                i += 1;
                while i < n && tokens[i].kind == TokenKind::Unit {
                    i += 1;
                }
                if i < n && tokens[i].kind == TokenKind::Abbrev && matches!(tokens[i].lower.as_str(), "a.m." | "p.m.") {
                    i += 1;
                }
            }
            TokenKind::Abbrev if is_number_sign(t) && i + 1 < n && is_identifier(&tokens[i + 1]) => {
                count += 1;
                i += 2;
            }
            TokenKind::Abbrev
                if is_acronym(t) && i + 2 < n && is_number_sign(&tokens[i + 1]) && is_identifier(&tokens[i + 2]) =>
            {
                count += 1;
                i += 3;
            }
            _ if mixed_case && is_caps_word(t) => {
                count += 1;
                i += 1;
                while i < n && is_caps_word(&tokens[i]) {
                    i += 1;
                }
            }
            TokenKind::Word | TokenKind::Hyphenated if !title && t.is_capitalized() => {
                count += 1;
                i = proper_run_end(tokens, i, first == Some(i), is_verb);
            }
            _ => {
                count += 1;
                i += 1;
            }
        }
    }
    count
}

fn counts(t: &Token) -> bool {
    !matches!(t.kind, TokenKind::Punct | TokenKind::Symbol | TokenKind::Possessive)
}

fn is_number_sign(t: &Token) -> bool {
    t.kind == TokenKind::Abbrev && matches!(t.lower.as_str(), "no." | "nos.")
}

fn is_identifier(t: &Token) -> bool {
    matches!(t.kind, TokenKind::Number | TokenKind::Alnum)
}

/// ALL-CAPS acronym abbreviation ("ISO"), not a dotted one.
fn is_acronym(t: &Token) -> bool {
    t.kind == TokenKind::Abbrev && !t.text.contains('.') && t.is_all_caps()
}

fn is_caps_word(t: &Token) -> bool {
    (matches!(t.kind, TokenKind::Word | TokenKind::Hyphenated) || is_acronym(t)) && t.is_all_caps()
}

fn is_cap_word(t: &Token) -> bool {
    matches!(t.kind, TokenKind::Word | TokenKind::Hyphenated) && t.is_capitalized()
}

fn is_connector(t: &Token) -> bool {
    t.kind == TokenKind::Word && lexdata::PROPER_CONNECTORS.contains(&t.text.as_str())
}

/// End (exclusive) of a proper-noun run starting at Capitalized token `i`.
fn proper_run_end(tokens: &[Token], i: usize, sentence_start: bool, is_verb: &dyn Fn(&str) -> bool) -> usize {
    if sentence_start {
        let starts_run = tokens.get(i + 1).is_some_and(is_cap_word)
            && !lexdata::NOT_PROPER_STARTERS.contains(&tokens[i].lower.as_str())
            && !is_verb(&tokens[i].lower);
        if !starts_run {
            return i + 1;
        }
    }
    let mut end = i + 1;
    let mut j = i + 1;
    while j < tokens.len() {
        if is_cap_word(&tokens[j]) {
            j += 1;
            end = j;
        } else if is_connector(&tokens[j]) {
            let mut k = j;
            while k < tokens.len() && is_connector(&tokens[k]) {
                k += 1;
            }
            if k < tokens.len() && is_cap_word(&tokens[k]) {
                j = k;
            } else {
                break;
            }
        } else {
            break;
        }
    }
    end
}

/// Title Case line: no sentence-ending punctuation, at least two Capitalized words,
/// and every word is Capitalized, ALL-CAPS or a small function word.
pub fn is_title_case(tokens: &[Token]) -> bool {
    if tokens
        .iter()
        .rev()
        .find(|t| t.kind != TokenKind::Symbol)
        .is_some_and(|t| t.is_punct('.') || t.is_punct('?') || t.is_punct('!'))
    {
        return false;
    }
    let mut caps = 0;
    for t in tokens.iter().filter(|t| t.is_wordlike()) {
        if t.is_capitalized() || t.is_all_caps() {
            caps += 1;
        } else if !lexdata::TITLE_SMALL_WORDS.contains(&t.lower.as_str()) {
            return false;
        }
    }
    caps >= 2
}

/// For each token index that starts a formula run, the exclusive end of that run.
fn formula_runs(tokens: &[Token]) -> Vec<Option<usize>> {
    let n = tokens.len();
    let mut out = vec![None; n];
    let is_rel = |t: &Token| t.kind == TokenKind::Symbol && lexdata::FORMULA_RELATIONS.contains(&t.text.as_str());
    let is_op = |t: &Token| {
        matches!(t.kind, TokenKind::Symbol | TokenKind::Punct) && lexdata::FORMULA_OPERATORS.contains(&t.text.as_str())
    };
    let is_operand = |t: &Token| {
        matches!(t.kind, TokenKind::Number | TokenKind::Unit | TokenKind::Alnum | TokenKind::Paren)
            || (matches!(t.kind, TokenKind::Word | TokenKind::Abbrev) && t.text.chars().count() == 1)
    };
    let mut i = 0;
    while i < n {
        if !is_rel(&tokens[i]) {
            i += 1;
            continue;
        }
        let mut s = i;
        while s > 0 && (is_operand(&tokens[s - 1]) || is_op(&tokens[s - 1]) || is_rel(&tokens[s - 1])) {
            s -= 1;
        }
        let mut e = i + 1;
        while e < n && (is_operand(&tokens[e]) || is_op(&tokens[e]) || is_rel(&tokens[e])) {
            e += 1;
        }
        let left = tokens[s..i].iter().any(is_operand);
        let right = tokens[i + 1..e].iter().any(is_operand);
        if left && right {
            // Do not start a formula on a leading operator.
            while s < i && !is_operand(&tokens[s]) {
                s += 1;
            }
            out[s] = Some(e);
        }
        i = e;
    }
    out
}

#[cfg(test)]
mod tests {
    use crate::config::Mode;
    use crate::source::InputFormat;
    use crate::text::{Document, ParseOptions, Sentence, parse};

    const VERBS: &[&str] = &[
        "remove", "make", "do", "turn", "tighten", "move", "replace", "push", "hold", "use", "fill", "attach", "pour",
        "continue", "refer", "read", "write", "stop", "keep", "set", "put", "see",
    ];

    fn doc(src: &str) -> Document {
        let is_verb = |w: &str| VERBS.contains(&w);
        parse(src, &ParseOptions { format: InputFormat::Plain, mode: Mode::Auto, is_imperative_verb: &is_verb })
    }

    fn sentences(src: &str) -> Vec<Sentence> {
        doc(src).paragraphs.into_iter().flat_map(|p| p.sentences).collect()
    }

    fn counts(src: &str) -> Vec<u32> {
        sentences(src).iter().map(|s| s.word_count).collect()
    }

    /// Word count of `src`, which must be exactly one top-level sentence.
    #[track_caller]
    fn wc(src: &str) -> u32 {
        let s = sentences(src);
        assert_eq!(s.len(), 1, "expected one sentence in {src:?}, got {s:#?}");
        s[0].word_count
    }

    // ---- Rule 8.4 (vertical lists) ----

    #[test]
    fn rule_8_4_vertical_list() {
        // The lead-in wraps onto a second line and ends with a colon; each item is its own
        // sentence. "first-aid" is one word.
        let src = "To keep the workshop safe, these items must be kept near the main door\nat all times:\n     - A first-aid kit\n     - A fire blanket\n     - The emergency lamp\n     - The spare torch batteries.\n";
        let s = sentences(src);
        assert_eq!(s.iter().map(|s| s.word_count).collect::<Vec<_>>(), vec![17, 3, 3, 3, 4]);
        assert!(s[0].ends_with_colon);
    }

    // ---- Rule 8.5 (parentheses) ----

    #[test]
    fn rule_8_5_parentheses() {
        // The item number "(4)" is one word.
        assert_eq!(wc("Turn the adjustment knob (4)."), 5);
        // The parenthetical group is one word of the outer sentence and also a sentence of
        // its own: "the AUX switch is in the up position" = 8. "STBY" and "AUX" are acronyms.
        let s = sentences("Make sure that the green STBY lamp is on (the AUX switch is in the up position).");
        assert_eq!(s.len(), 1);
        assert_eq!(s[0].word_count, 10);
        assert_eq!(s[0].children.len(), 1);
        assert_eq!(s[0].children[0].word_count, 8);
        // Title Case lines: every word counts, the parenthetical abbreviation is one more.
        assert_eq!(wc("Removal of the Front Access Panel (F/A) Cover"), 8);
        assert_eq!(wc("Calibration and Leak Test Procedure for the\nLow-Pressure Fuel Return (LPFR) Line"), 12);
    }

    // ---- Rule 8.6.1 (numbers) ----

    #[test]
    fn rule_8_6_numbers() {
        // Each number, "thru" and the spelled-out "two" count 1.
        assert_eq!(wc("Tighten bolts 1 thru 6, then turn each one a further two turns."), 13);
        // "a" after a number is the article, not a unit.
        assert_eq!(wc("Move the lever to position 2 a second time."), 9);
        // A hyphenated spelled-out number is one word.
        assert_eq!(wc("The test rack holds forty-eight cards."), 6);
    }

    // ---- Rule 8.6.2 (numbers with units) ----

    #[test]
    fn rule_8_6_units() {
        // "40 °C", "40°C" and "40 degrees Celsius" are each one word.
        assert_eq!(wc("Keep the oil at a temperature of 40 °C."), 8);
        assert_eq!(wc("Keep the oil at a temperature of 40 degrees Celsius."), 8);
        assert_eq!(wc("Keep the oil at a temperature of 40°C."), 8);
        assert_eq!(wc("The crate weighs 35 kg."), 4);
        assert_eq!(wc("The crate weighs 35 kilograms."), 4);
        assert_eq!(wc("The crate weighs 35kg."), 4);
        // A bare number at the end of a block, and the same number with a unit word.
        assert_eq!(wc("The supply voltage must be 24"), 6);
        assert_eq!(wc("The supply voltage must be 24 volts."), 6);
    }

    // ---- Rule 8.6.3 (abbreviations) ----

    #[test]
    fn rule_8_6_abbreviations() {
        // "11 p.m." is one word and ends the sentence.
        assert_eq!(wc("The night shift starts its first inspection round at 11 p.m."), 10);
        // An acronym in the middle and at the end of a mixed-case sentence.
        assert_eq!(wc("Before you start, read the ISO checklist."), 7);
        assert_eq!(wc("To print the report, connect the PC."), 7);
    }

    // ---- Rule 8.6.4 (alphanumeric identifiers) ----

    #[test]
    fn rule_8_6_identifiers() {
        assert_eq!(wc("Lubricate the No. 3 hinge pin."), 5);
        assert_eq!(wc("Replace relay 12K4 on the left panel."), 7);
    }

    // ---- Rule 8.6.5 (quoted text) ----

    #[test]
    fn rule_8_6_quoted() {
        // Quoted text is one word, with curly or straight quotes.
        assert_eq!(wc("Push the “Main Menu” button to go back to the start screen."), 11);
        assert_eq!(wc("Push the \"Main Menu\" button to go back to the start screen."), 11);
        // Text shown by uppercase: "LOW-SPEED START" is one word.
        assert_eq!(wc("Hold down the LOW-SPEED START button."), 5);
        // A formula is one word.
        assert_eq!(wc("T = (L - K) + 0.25 mm"), 1);
    }

    // ---- Rule 8.6.6 (titles, headings, placards, labels) ----

    #[test]
    fn rule_8_6_titles() {
        // "Pump Overhaul Guide" is one word; "for the torque" does not continue it.
        assert_eq!(
            wc(
                "Before you install the new pump, read the Pump Overhaul Guide for the torque\nvalues and the tool list."
            ),
            17
        );
        // "Wiring and Connector Repair" is one word; the comma ends it.
        assert_eq!(wc("Refer to Wiring and Connector Repair, section 12."), 5);
        // "PSU No. 24-10-03" is one word and the quoted task title is one more:
        // This, task, is, for, the, check, of, PSU No. 24-10-03, “…” = 9.
        assert_eq!(
            wc(
                "This task is for the check of PSU No. 24-10-03, “Upper bay heater duct clamps and\nbrackets between frame 6 and frame 9, including the two drain lines.”"
            ),
            9
        );
        // A sentence that is all quoted text, and a quoted placard.
        assert_eq!(
            wc(
                "“Visitors must stay behind the yellow line at all times while the\npress is in operation, and must wear ear protection.”"
            ),
            1
        );
        assert_eq!(wc("“KEEP DRY - Store this side up.”"), 1);
    }

    /// Known limitation: a heading name used as a title in running text, joined by a word
    /// that is not a proper-noun connector. A human reads "Checks before Engine Start" as
    /// one title and counts 7: Refer, to, Checks before Engine Start, for, the, correct,
    /// sequence. Only knowing the document's headings tells it apart from ordinary text
    /// such as "trains before Easter Monday", so plainstep counts "Checks" (1), "before"
    /// (1) and "Engine Start" (1) separately: 9.
    #[test]
    fn rule_8_6_titles_heading_reference_known_limitation() {
        assert_eq!(wc("Refer to Checks before Engine Start for the correct sequence."), 9);
    }

    // ---- Rule 8.6.7 (proper nouns) ----

    #[test]
    fn rule_8_6_proper_nouns() {
        // "University of Leeds" and "Lake Geneva" are one word each:
        // The, team, from, the, University of Leeds, visited, Lake Geneva, in, June = 9.
        assert_eq!(wc("The team from the University of Leeds visited Lake Geneva in June."), 9);
    }

    /// Known limitation: a proper noun that contains a comma. A human reads "Guild of Glass,
    /// Stone and Metal Workers" as one name and counts 6: The, award, went, to, the, name.
    /// A comma between Capitalized words is also how a list of names is written ("France,
    /// Germany and Italy" = 3 words), and only world knowledge tells the two apart, so
    /// plainstep ends the run at the comma and counts "Guild of Glass" (1) and "Stone and
    /// Metal Workers" (1): 7.
    #[test]
    fn rule_8_6_proper_noun_with_comma_known_limitation() {
        assert_eq!(wc("The award went to the Guild of Glass, Stone and Metal Workers."), 7);
    }

    // ---- Rule 8.7 (hyphenated words) ----

    #[test]
    fn rule_8_7_hyphenated() {
        assert_eq!(wc("Fill the tank with a fuel-and-oil mixture."), 7);
        assert_eq!(wc("Use a step-by-step approach."), 4);
        // Capitalized hyphenated groups at the start of a line with no period.
        assert_eq!(wc("Drain-valve access cover"), 3);
        assert_eq!(wc("Rear-cargo-door lock-pin handle"), 3);
    }

    // ---- Longer sentences: parentheses, labels, units in parentheses, splits ----

    #[test]
    fn long_sentences_with_parentheses() {
        // Two item numbers in parentheses, one word each.
        assert_eq!(wc("Attach the two side brackets (5) to the frame of the base unit (7)."), 14);
        // A labelled all-caps sentence over two lines: the label is not counted, every other
        // word and each "(n)" counts (14 + 3 = 17).
        let s = sentences(
            "CAUTION:      WHEN YOU OPEN THE COVER (14), DO NOT TOUCH THE HOT\n              PARTS OF THE HEATER ELEMENT (8).",
        );
        assert_eq!(s.len(), 1);
        assert_eq!(s[0].label.as_deref(), Some("CAUTION"));
        assert_eq!(s[0].word_count, 17);
        // "15 mm" and "(0.6 inches)" are one word each.
        assert_eq!(
            wc(
                "Pour coolant into the reservoir through the filler neck until the level is\napproximately 15 mm (0.6 inches) below the top edge of the filter housing."
            ),
            24
        );
        // The same text as two sentences; "(0.6 in)" is a child sentence of one word.
        let s = sentences(
            "Pour coolant into the reservoir through the filler neck. Continue until\nthe level is approximately 15 mm (0.6 in) below the top edge of the filter housing.",
        );
        assert_eq!(s.iter().map(|s| s.word_count).collect::<Vec<_>>(), vec![9, 16]);
        assert_eq!(s[1].children[0].word_count, 1);
    }

    #[test]
    fn long_sentences_and_splits() {
        assert_eq!(
            wc(
                "While the train moves through the long tunnel, warning lamps on the side walls\ntell the driver how far it is to the next exit."
            ),
            25
        );
        assert_eq!(
            wc(
                "A weather station is a set of instruments that measures the conditions of the air and\nmany other values, such as wind speed, rainfall and humidity as well as the\nlevel of light from the sun at different times."
            ),
            39
        );
        assert_eq!(
            counts(
                "A weather station is a set of instruments that measures the conditions of the\nair. It records the wind speed and the rainfall, and it can also send the\ndata to a computer."
            ),
            vec![15, 18]
        );
        // The second sentence ends with a colon, which is also the end of the block.
        assert_eq!(
            counts(
                "If the gauge shows a pressure that is too high during this test, stop the pump and\nwrite the value in the log. Use the data in the list below:"
            ),
            vec![23, 7]
        );
    }

    #[test]
    fn all_caps_sentences_count_every_word() {
        assert_eq!(wc("DO NOT PUT THE HOT TRAY ON THE PLASTIC SHELF IN THE STORE ROOM."), 14);
        // "A" after a number is the article, not the unit ampere.
        assert_eq!(wc("TIGHTEN BOLTS 1 THRU 6 A SECOND TIME."), 8);
    }

    #[test]
    fn misc_counting() {
        assert_eq!(wc("Read the owner's guide."), 4);
        assert_eq!(wc("See https://example.com/a.b for data."), 4);
        assert_eq!(wc("Set the pressure to 30 psi at 10:30 a.m."), 7);
        assert_eq!(wc("Do not touch the wires."), 5);
        assert_eq!(wc("Keep the speed below 5 m/s."), 5);
        assert_eq!(wc("Put 2 in the box."), 5);
        assert_eq!(super::count(&[]), 0);
    }
}
