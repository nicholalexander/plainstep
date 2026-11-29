//! Rule 4.2: contractions and omitted words.

use super::{Ctx, Rule};
use crate::diagnostic::{Diagnostic, RuleId, Severity};
use crate::lexicon::lists;
use crate::text::{Sentence, Token, TokenKind};

/// STE-4.2: contractions (error) and "If loosened,"-style omitted subjects (warning).
pub struct OmittedWords;

const ID: RuleId = "STE-4.2";

/// Contraction suffixes that are never possessives.
const CONTRACTION_SUFFIXES: &[&str] = &["n't", "'ll", "'re", "'ve", "'d", "'m"];

/// Words that start a condition or time clause.
const CLAUSE_STARTERS: &[&str] = &["if", "when", "unless", "before", "after", "once"];

/// Irregular past participles (those that do not end in -ed).
const IRREGULAR_PARTICIPLES: &[&str] = &[
    "done", "given", "broken", "worn", "shown", "seen", "made", "set", "put", "cut", "found", "built", "held", "kept",
    "left", "lost", "taken", "written", "frozen", "torn", "bent", "fitted", "known", "chosen", "driven", "fallen",
    "hidden", "spun", "split", "struck", "stuck", "sold", "sent", "spent", "told", "thrown", "wound", "bound", "begun",
    "drawn", "grown", "ground", "laid", "led", "lit", "meant", "paid", "read", "shut", "undone", "rewound",
];

impl Rule for OmittedWords {
    fn ids(&self) -> &'static [RuleId] {
        &[ID]
    }

    fn check_sentence(&self, s: &Sentence, ctx: &Ctx, out: &mut Vec<Diagnostic>) {
        for t in &s.tokens {
            if t.kind == TokenKind::Contraction
                && let Some(d) = contraction(t, ctx)
            {
                out.push(d);
            }
        }
        if let Some(d) = omitted_subject(s, ctx) {
            out.push(d);
        }
    }
}

fn contraction(t: &Token, ctx: &Ctx) -> Option<Diagnostic> {
    let sev = ctx.severity(ID, Severity::Error);
    if let Some(full) = lists::contraction_expansion(&t.lower) {
        let full = match_case(&t.text, full);
        let msg = format!("Do not use contractions. Write '{full}', not '{}'.", t.text);
        return Some(Diagnostic::new(ID, sev, t.span, msg).with_suggestions([full]));
    }
    // An unlisted "X's" / "X'" is a possessive (GR-8), not a contraction.
    if CONTRACTION_SUFFIXES.iter().any(|suf| t.lower.ends_with(suf)) {
        let msg = format!("Do not use contractions. Write '{}' in full.", t.text);
        return Some(Diagnostic::new(ID, sev, t.span, msg));
    }
    None
}

/// "If loosened, tighten the screws." / "If not, ..." at the start of a sentence.
fn omitted_subject(s: &Sentence, ctx: &Ctx) -> Option<Diagnostic> {
    let toks = &s.tokens;
    let first = toks.first()?;
    if first.kind != TokenKind::Word || !CLAUSE_STARTERS.contains(&first.lower.as_str()) {
        return None;
    }
    let mut i = 1;
    let negated = toks.get(i).is_some_and(|t| t.kind == TokenKind::Word && t.lower == "not");
    if negated {
        i += 1;
    }
    let participle = toks.get(i).filter(|t| is_participle_like(t));
    if participle.is_some() {
        i += 1;
    } else if !negated {
        return None;
    }
    let comma = toks.get(i).filter(|t| t.is_punct(','))?;
    let span = first.span.join(comma.span);
    let shown = &ctx.src[span.start..span.end];
    let suggestion = match participle {
        Some(p) => format!("{} the <item> is {}{},", first.text, if negated { "not " } else { "" }, p.text),
        None => format!("{} the <item> is not <condition>,", first.text),
    };
    let msg = format!("Do not omit the subject: write '{suggestion}', not '{shown}'.");
    Some(Diagnostic::new(ID, ctx.severity(ID, Severity::Warning), span, msg).with_suggestions([suggestion]))
}

fn is_participle_like(t: &Token) -> bool {
    if !matches!(t.kind, TokenKind::Word | TokenKind::Hyphenated) {
        return false;
    }
    let w = t.lower.as_str();
    (w.ends_with("ed") && w.len() >= 4) || IRREGULAR_PARTICIPLES.contains(&w)
}

/// Give `replacement` the case pattern of `original`: "DON'T" -> "DO NOT", "Don't" -> "Do not".
pub(crate) fn match_case(original: &str, replacement: &str) -> String {
    let letters: Vec<char> = original.chars().filter(|c| c.is_alphabetic()).collect();
    if letters.len() >= 2 && letters.iter().all(|c| c.is_uppercase()) {
        return replacement.to_uppercase();
    }
    if original.chars().next().is_some_and(char::is_uppercase) {
        let mut c = replacement.chars();
        return match c.next() {
            Some(f) => f.to_uppercase().chain(c).collect(),
            None => String::new(),
        };
    }
    replacement.to_string()
}

#[cfg(test)]
mod tests {
    use super::super::punctuation::testkit::*;
    use super::*;
    use crate::text::TokenKind::*;

    #[test]
    fn contraction_after_condition() {
        // "When the LED is red, don't open the battery cover."
        let (doc, d) = check(
            &OmittedWords,
            &[
                (Word, "When"),
                (Word, "the"),
                (Abbrev, "LED"),
                (Word, "is"),
                (Word, "red"),
                (Punct, ","),
                (Contraction, "don't"),
                (Word, "open"),
                (Word, "the"),
                (Word, "battery"),
                (Word, "cover"),
                (Punct, "."),
            ],
        );
        assert_eq!(d.len(), 1);
        assert_eq!(d[0].severity, Severity::Error);
        assert_eq!(doc.text(d[0].span), "don't");
        assert_eq!(d[0].suggestions, vec!["do not"]);
    }

    #[test]
    fn contraction_case_and_curly_apostrophe() {
        let (_, d) = check(&OmittedWords, &[(Contraction, "Isn’t"), (Word, "it"), (Punct, "?")]);
        assert_eq!(d[0].suggestions, vec!["Is not"]);
        let (_, d) = check(&OmittedWords, &[(Contraction, "CAN'T"), (Word, "OPEN")]);
        assert_eq!(d[0].suggestions, vec!["CANNOT"]);
        let (_, d) = check(&OmittedWords, &[(Contraction, "won't")]);
        assert_eq!(d[0].suggestions, vec!["will not"]);
    }

    #[test]
    fn unlisted_contraction_suffix_is_error_without_suggestion() {
        let (_, d) = check(&OmittedWords, &[(Word, "The"), (Contraction, "pump'll"), (Word, "stop")]);
        assert_eq!(d.len(), 1);
        assert!(d[0].suggestions.is_empty());
    }

    #[test]
    fn possessive_is_not_a_contraction() {
        // A tokenizer can tag "manufacturer's" as a contraction; that is GR-8, not 4.2.
        let (_, d) = check(&OmittedWords, &[(Word, "the"), (Contraction, "manufacturer's"), (Word, "instructions")]);
        assert!(d.is_empty());
        let (_, d) = check(&OmittedWords, &[(Word, "the"), (Word, "manufacturer"), (Possessive, "'s")]);
        assert!(d.is_empty());
    }

    #[test]
    fn omitted_subject_after_if() {
        let (doc, d) = check_text(&OmittedWords, "If loosened, tighten the screws.");
        assert_eq!(d.len(), 1);
        assert_eq!(d[0].severity, Severity::Warning);
        assert_eq!(doc.text(d[0].span), "If loosened,");
        assert_eq!(d[0].suggestions, vec!["If the <item> is loosened,"]);
    }

    #[test]
    fn omitted_subject_variants() {
        for t in ["When removed, discard the seal.", "If damaged, replace the seal.", "If not broken, keep it."] {
            let (_, d) = check_text(&OmittedWords, t);
            assert_eq!(d.len(), 1, "{t}");
        }
        // All capitals, negated, no participle.
        let (_, d) = check_text(&OmittedWords, "IF NOT, THE MOTOR CAN STOP.");
        assert_eq!(d.len(), 1);
    }

    #[test]
    fn complete_condition_passes() {
        for t in [
            "If the screws are loose, tighten them.",
            "If necessary, replace the seal.",
            "When the valve is open, stop the pump.",
            "Remove the installed shims.",
            "If red, stop.",
        ] {
            let (_, d) = check_text(&OmittedWords, t);
            assert!(d.is_empty(), "{t}: {d:?}");
        }
    }

    #[test]
    fn case_matching() {
        assert_eq!(match_case("Don't", "do not"), "Do not");
        assert_eq!(match_case("DON'T", "do not"), "DO NOT");
        assert_eq!(match_case("don't", "do not"), "do not");
    }
}
