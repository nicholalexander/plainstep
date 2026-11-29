//! Rule 1.14: American English spelling.

use super::sentences::match_case;
use super::{Ctx, Rule};
use crate::config::Spelling;
use crate::diagnostic::{Diagnostic, RuleId, Severity, Span};
use crate::lexicon::lists;
use crate::text::{Sentence, Token, TokenKind};

/// STE-1.14: British spellings from the embedded list, plus -ise/-yse/-our/-re patterns
/// when the American form is a known word (dictionary or term list).
pub struct AmericanSpelling;

const ID: RuleId = "STE-1.14";

/// (British suffix, American suffix, minimum stem length before the suffix).
/// Longer suffixes come first so that the longest match wins.
const PATTERNS: &[(&str, &str, usize)] = &[
    ("isations", "izations", 2),
    ("isation", "ization", 2),
    ("ourable", "orable", 3),
    ("ourless", "orless", 3),
    ("ourful", "orful", 3),
    ("ouring", "oring", 3),
    ("oured", "ored", 3),
    ("ising", "izing", 3),
    ("isers", "izers", 3),
    ("ysing", "yzing", 2),
    ("ised", "ized", 3),
    ("ises", "izes", 3),
    ("iser", "izer", 3),
    ("ysed", "yzed", 2),
    ("yser", "yzer", 2),
    ("ours", "ors", 3),
    ("tres", "ters", 3),
    ("bres", "bers", 2),
    ("ise", "ize", 3),
    ("yse", "yze", 2),
    ("our", "or", 3),
    ("tre", "ter", 3),
    ("bre", "ber", 2),
];

/// Words that match a pattern but are correct American spelling.
const PATTERN_EXCEPTIONS: &[&str] = &[
    "detour",
    "detours",
    "contour",
    "contours",
    "contoured",
    "devour",
    "devours",
    "devoured",
    "paramour",
    "troubadour",
    "velour",
    "glamour",
    "amour",
    "timbre",
    "timbres",
];

impl Rule for AmericanSpelling {
    fn ids(&self) -> &'static [RuleId] {
        &[ID]
    }

    fn check_sentence(&self, s: &Sentence, ctx: &Ctx, out: &mut Vec<Diagnostic>) {
        if ctx.cfg.spelling == Spelling::Off {
            return;
        }
        let first_word = s.tokens.iter().position(Token::is_wordlike);
        for (i, t) in s.tokens.iter().enumerate() {
            if !matches!(t.kind, TokenKind::Word | TokenKind::Hyphenated) {
                continue;
            }
            // Proper nouns: capitalized words that do not start the sentence.
            if t.is_capitalized() && Some(i) != first_word {
                continue;
            }
            if t.kind == TokenKind::Word {
                if let Some(us) = american(&t.lower, ctx) {
                    out.push(diag(ctx, t.span, &t.text, &match_case(&t.text, &us)));
                }
                continue;
            }
            // Hyphenated: check each part, report the whole token.
            let mut changed = false;
            let parts: Vec<String> = t
                .text
                .split('-')
                .map(|part| match american(&part.to_lowercase(), ctx) {
                    Some(us) => {
                        changed = true;
                        match_case(part, &us)
                    }
                    None => part.to_string(),
                })
                .collect();
            if changed {
                out.push(diag(ctx, t.span, &t.text, &parts.join("-")));
            }
        }
    }
}

fn diag(ctx: &Ctx, span: Span, found: &str, us: &str) -> Diagnostic {
    let msg = format!("'{found}' is British spelling. Use American spelling: '{us}'.");
    Diagnostic::new(ID, ctx.severity(ID, Severity::Error), span, msg).with_suggestions([us.to_string()])
}

/// American spelling of a lowercase word, or `None` if it is not British spelling.
fn american(lower: &str, ctx: &Ctx) -> Option<String> {
    // A word declared in the term list is accepted as written.
    if ctx.terms.get(lower).is_some() {
        return None;
    }
    if let Some(us) = lists::uk_to_us(lower) {
        return Some(us.to_string());
    }
    if PATTERN_EXCEPTIONS.contains(&lower) || is_known(lower, ctx) {
        return None;
    }
    let us = pattern_candidate(lower)?;
    is_known(&us, ctx).then_some(us)
}

/// The American form a British pattern would give, without checking that it is a word.
fn pattern_candidate(lower: &str) -> Option<String> {
    PATTERNS.iter().find_map(|(uk, us, min_stem)| {
        let stem = lower.strip_suffix(uk)?;
        (stem.chars().count() >= *min_stem && stem.chars().all(char::is_alphabetic)).then(|| format!("{stem}{us}"))
    })
}

/// Is `lower` a real word: listed in the dictionary, a plain inflection of a dictionary word
/// (plural, -s, -ed, -ing), or in the term list? Comparatives are excluded, because the -er
/// fallback would make pattern outputs such as "laster" (from "lastre") look like words.
fn is_known(lower: &str, ctx: &Ctx) -> bool {
    use crate::lexicon::Form;
    if !ctx.dict.lookup(lower).is_empty() || ctx.terms.get(lower).is_some() {
        return true;
    }
    let a = ctx.dict.analyze(lower);
    a.senses.iter().any(|s| !matches!(s.form, Form::Comparative | Form::Superlative))
}

#[cfg(test)]
mod tests {
    use super::super::punctuation::testkit::*;
    use super::*;
    use crate::config::Config;
    use crate::lexicon::TermList;
    use crate::text::TokenKind::*;

    fn run(text: &str, terms: &TermList) -> Vec<Diagnostic> {
        let toks = words(text);
        let toks: Vec<(TokenKind, &str)> = toks.iter().map(|(k, t)| (*k, t.as_str())).collect();
        check_with(&AmericanSpelling, &toks, &Config::default(), terms).1
    }

    #[test]
    fn british_form_and_american_form() {
        let d = run("Set the screen colour to blue.", &TermList::new());
        assert_eq!(d.len(), 1);
        assert_eq!(d[0].severity, Severity::Error);
        assert_eq!(d[0].suggestions, vec!["color"]);
        assert!(run("Set the screen color to blue.", &TermList::new()).is_empty());
    }

    #[test]
    fn hyphenated_parts() {
        let (doc, d) = check(
            &AmericanSpelling,
            &[
                (Word, "The"),
                (Word, "sensor"),
                (Word, "sends"),
                (Word, "light"),
                (Word, "through"),
                (Word, "a"),
                (Hyphenated, "dual-fibre-core"),
                (Word, "cable"),
            ],
        );
        assert_eq!(d.len(), 1);
        assert_eq!(doc.text(d[0].span), "dual-fibre-core");
        assert_eq!(d[0].suggestions, vec!["dual-fiber-core"]);
    }

    #[test]
    fn list_forms_and_case() {
        let d = run("Aluminium parts are labelled.", &TermList::new());
        assert_eq!(d.len(), 2);
        assert_eq!(d[0].suggestions, vec!["Aluminum"]);
        assert_eq!(d[1].suggestions, vec!["labeled"]);
        let d = run("THE TYRE IS GREY.", &TermList::new());
        assert_eq!(d.iter().map(|d| d.suggestions[0].as_str()).collect::<Vec<_>>(), vec!["TIRE", "GRAY"]);
    }

    #[test]
    fn proper_nouns_and_quoted_are_skipped() {
        // Mid-sentence capitalized word: a proper noun.
        assert!(run("Open the Colour Settings menu.", &TermList::new()).is_empty());
        let (_, d) = check(&AmericanSpelling, &[(Word, "Click"), (Quoted, "“Colour”"), (Punct, ".")]);
        assert!(d.is_empty());
    }

    #[test]
    fn spelling_off() {
        let cfg = Config { spelling: Spelling::Off, ..Config::default() };
        let (_, d) = check_with(&AmericanSpelling, &[(Word, "colour")], &cfg, &TermList::new());
        assert!(d.is_empty());
    }

    #[test]
    fn patterns_need_a_known_american_form() {
        // Not in the embedded list; known only through the term list.
        let terms = TermList::parse("pulverize\tTV\npulverized\tTV\nsaviorship\nspecter\n");
        let d = run("Pulverise the sample. It is pulverised.", &terms);
        assert_eq!(d.len(), 2, "{d:?}");
        assert_eq!(d[0].suggestions, vec!["Pulverize"]);
        // No known US form: no offense ("promise", "exercise", "advise").
        assert!(run("We promise to exercise and advise.", &terms).is_empty());
    }

    #[test]
    fn our_pattern_does_not_turn_four_into_for() {
        let terms = TermList::parse("for\nor\nhor\npor\nyor\nflor\ndetor\n");
        assert!(run("Pour four of our flour into your detour per hour.", &terms).is_empty());
    }

    #[test]
    fn term_list_overrides() {
        // A declared British technical noun is accepted.
        let terms = TermList::parse("colour\tTN\n");
        assert!(run("Set the colour.", &terms).is_empty());
    }

    #[test]
    fn pattern_candidates() {
        assert_eq!(pattern_candidate("organisation").as_deref(), Some("organization"));
        assert_eq!(pattern_candidate("analysing").as_deref(), Some("analyzing"));
        assert_eq!(pattern_candidate("calibre").as_deref(), Some("caliber"));
        assert_eq!(pattern_candidate("four"), None);
        assert_eq!(pattern_candidate("rise"), None);
    }
}
