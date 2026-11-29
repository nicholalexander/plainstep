//! General recommendations GR-1, GR-6, GR-7 and GR-8.

use super::sentences::match_case;
use super::{Ctx, Rule};
use crate::diagnostic::{Diagnostic, RuleId, Severity, Span};
use crate::lexicon::lists;
use crate::text::{Paragraph, Sentence, Token, TokenKind};

// ---------------------------------------------------------------------------------------------
// GR-1: "that" after "make sure" and "recommend"

/// GR-1: use "that" after "make sure" and "recommend".
pub struct ConjunctionThat;

const GR1: RuleId = "GR-1";

const MAKE: &[&str] = &["make", "makes", "made", "making"];
const RECOMMEND: &[&str] = &["recommend", "recommends", "recommended"];
/// Subjects that show a clause starts directly after "recommend".
const SUBJECTS: &[&str] = &["you", "we", "they", "it", "he", "she", "i", "personnel"];
/// Words after "make sure" that do not start a clause.
const NOT_A_CLAUSE: &[&str] = &["that", "of", "to"];

impl Rule for ConjunctionThat {
    fn ids(&self) -> &'static [RuleId] {
        &[GR1]
    }

    fn check_sentence(&self, s: &Sentence, ctx: &Ctx, out: &mut Vec<Diagnostic>) {
        let toks = &s.tokens;
        for (i, t) in toks.iter().enumerate() {
            if t.kind != TokenKind::Word {
                continue;
            }
            if MAKE.contains(&t.lower.as_str()) {
                let Some(sure) = toks.get(i + 1).filter(|n| n.kind == TokenKind::Word && n.lower == "sure") else {
                    continue;
                };
                let Some(next) = toks.get(i + 2) else { continue };
                let starts_clause = matches!(
                    next.kind,
                    TokenKind::Word
                        | TokenKind::Hyphenated
                        | TokenKind::Contraction
                        | TokenKind::Abbrev
                        | TokenKind::Alnum
                        | TokenKind::Number
                        | TokenKind::Quoted
                ) && !NOT_A_CLAUSE.contains(&next.lower.as_str());
                if starts_clause {
                    let span = t.span.join(sure.span);
                    let found = &ctx.src[span.start..span.end];
                    let fix = format!("{found} that");
                    let msg = format!("Use 'that' after 'make sure': write '{fix} …'.");
                    out.push(
                        Diagnostic::new(GR1, ctx.severity(GR1, Severity::Warning), span, msg).with_suggestions([fix]),
                    );
                }
            } else if RECOMMEND.contains(&t.lower.as_str()) {
                let Some(next) = toks.get(i + 1).filter(|n| n.kind == TokenKind::Word) else { continue };
                if SUBJECTS.contains(&next.lower.as_str()) {
                    let fix = format!("{} that {}", t.text, next.text);
                    let msg = format!("Use 'that' after '{}': write '{fix} …'.", t.lower);
                    out.push(
                        Diagnostic::new(GR1, ctx.severity(GR1, Severity::Warning), t.span.join(next.span), msg)
                            .with_suggestions([fix]),
                    );
                }
            }
        }
    }
}

// ---------------------------------------------------------------------------------------------
// GR-6: Latin abbreviations

/// GR-6: do not use Latin abbreviations (e.g., i.e., etc., viz., cf., vs., et al., N.B.).
///
/// Works on the paragraph so that it also finds abbreviations that a tokenizer split into
/// `e` `.` `g` `.` (even across a sentence break caused by the dots).
pub struct LatinAbbreviations;

const GR6: RuleId = "GR-6";

impl Rule for LatinAbbreviations {
    fn ids(&self) -> &'static [RuleId] {
        &[GR6]
    }

    fn check_paragraph(&self, p: &Paragraph, ctx: &Ctx, out: &mut Vec<Diagnostic>) {
        let toks = flatten(p);
        let list = lists::latin_abbreviations();
        let mut i = 0;
        while i < toks.len() {
            match latin_at(&toks, i, ctx) {
                Some((end, key)) => {
                    let span = toks[i].span.join(toks[end].span);
                    let found = &ctx.src[span.start..span.end];
                    let alts = list.alternatives(key);
                    let msg = match alts.first() {
                        Some(a) => format!("Do not use Latin abbreviations. Write '{a}', not '{found}'."),
                        None => format!("Do not use Latin abbreviations ('{found}')."),
                    };
                    out.push(
                        Diagnostic::new(GR6, ctx.severity(GR6, Severity::Warning), span, msg).with_suggestions(alts),
                    );
                    i = end + 1;
                }
                None => i += 1,
            }
        }
    }
}

/// All tokens of a paragraph in source order, including parenthetical sentences
/// (the `Paren` token itself is left out because its contents are in `children`).
fn flatten(p: &Paragraph) -> Vec<&Token> {
    fn walk<'a>(s: &'a Sentence, v: &mut Vec<&'a Token>) {
        v.extend(s.tokens.iter().filter(|t| t.kind != TokenKind::Paren));
        for c in &s.children {
            walk(c, v);
        }
    }
    let mut v = Vec::new();
    for s in &p.sentences {
        walk(s, &mut v);
    }
    v.sort_by_key(|t| (t.span.start, t.span.end));
    v.dedup_by_key(|t| t.span);
    v
}

/// Longest Latin abbreviation starting at `toks[i]`: (index of its last token, list key).
fn latin_at(toks: &[&Token], i: usize, ctx: &Ctx) -> Option<(usize, &'static str)> {
    let list = lists::latin_abbreviations();
    let first = toks[i];
    if !matches!(first.kind, TokenKind::Word | TokenKind::Abbrev) || !first.text.starts_with(char::is_alphabetic) {
        return None;
    }
    // Not in the middle of a word ("x.e.g").
    if i > 0 {
        let prev = toks[i - 1];
        if prev.span.end == first.span.start && prev.kind != TokenKind::Punct {
            return None;
        }
    }
    let mut key = String::new();
    let mut best = None;
    for (j, t) in toks.iter().enumerate().skip(i).take(6) {
        if j > i {
            let prev = toks[j - 1];
            let gap = ctx.src.get(prev.span.end..t.span.start).unwrap_or("x");
            // Parts are adjacent, except "et al" which has a space.
            let ok_gap = gap.is_empty() || (key == "et" && gap.trim().is_empty());
            let ok_kind = matches!(t.kind, TokenKind::Word | TokenKind::Abbrev) || t.is_punct('.');
            if !ok_gap || !ok_kind {
                break;
            }
        }
        key.extend(t.lower.chars().filter(|c| !c.is_whitespace()));
        if !list.entries().iter().any(|(k, _)| k.starts_with(key.as_str())) {
            break;
        }
        if let Some((k, _)) = list.entries().iter().find(|(k, _)| *k == key) {
            best = Some((j, *k));
        }
    }
    let (end, k) = best?;
    // An undotted single token in capitals ("VS", "ETC") is more likely an acronym.
    if end == i && !k.contains('.') && first.is_all_caps() {
        return None;
    }
    // Followed directly by a letter: part of a longer word.
    if let Some(next) = toks.get(end + 1)
        && next.span.start == toks[end].span.end
        && next.text.starts_with(char::is_alphanumeric)
    {
        return None;
    }
    Some((end, k))
}

// ---------------------------------------------------------------------------------------------
// GR-7: inclusive language

/// GR-7: gender-specific pronouns and "man"/"woman" are not permitted.
pub struct InclusiveLanguage;

const GR7: RuleId = "GR-7";
const PRONOUNS_IN_CONTRACTIONS: &[&str] = &["he", "she"];

impl Rule for InclusiveLanguage {
    fn ids(&self) -> &'static [RuleId] {
        &[GR7]
    }

    fn check_sentence(&self, s: &Sentence, ctx: &Ctx, out: &mut Vec<Diagnostic>) {
        let first_word = s.tokens.iter().position(Token::is_wordlike);
        for (i, t) in s.tokens.iter().enumerate() {
            let word = match t.kind {
                TokenKind::Word => t.lower.as_str(),
                // "he's", "she'll": the pronoun before the apostrophe.
                TokenKind::Contraction => match t.lower.split_once('\'') {
                    Some((w, _)) if PRONOUNS_IN_CONTRACTIONS.contains(&w) => w,
                    _ => continue,
                },
                _ => continue,
            };
            // Mid-sentence capitalized words are names ("Isle of Man").
            if t.is_capitalized() && Some(i) != first_word {
                continue;
            }
            let Some(alts) = lists::gendered_replacements(word) else { continue };
            let msg = format!("'{}' is gender-specific. Use gender-neutral language (GR-7).", t.text);
            let alts: Vec<String> = alts.iter().map(|a| match_case(&t.text, a)).collect();
            out.push(Diagnostic::new(GR7, ctx.severity(GR7, Severity::Warning), t.span, msg).with_suggestions(alts));
        }
    }
}

// ---------------------------------------------------------------------------------------------
// GR-8: possessive form

/// GR-8: the possessive form is permitted, but must be used correctly (informational).
pub struct PossessiveForm;

const GR8: RuleId = "GR-8";

impl Rule for PossessiveForm {
    fn ids(&self) -> &'static [RuleId] {
        &[GR8]
    }

    fn check_sentence(&self, s: &Sentence, ctx: &Ctx, out: &mut Vec<Diagnostic>) {
        for (i, t) in s.tokens.iter().enumerate() {
            let span = match t.kind {
                TokenKind::Possessive => match i.checked_sub(1).map(|p| &s.tokens[p]) {
                    Some(prev) if prev.span.end == t.span.start => prev.span.join(t.span),
                    _ => t.span,
                },
                // Robustness: a tokenizer that does not split possessives gives "manufacturer's"
                // as one Contraction token. Real contractions are in the contraction list.
                TokenKind::Contraction if is_unsplit_possessive(t) => t.span,
                _ => continue,
            };
            out.push(possessive(ctx, span));
        }
    }
}

fn is_unsplit_possessive(t: &Token) -> bool {
    (t.lower.ends_with("'s") || t.lower.ends_with('\'')) && lists::contraction_expansion(&t.lower).is_none()
}

fn possessive(ctx: &Ctx, span: Span) -> Diagnostic {
    let found = &ctx.src[span.start..span.end];
    let msg = format!(
        "Possessive form '{found}': make sure that it is correct, or rewrite it (for example, 'the instructions of the manufacturer')."
    );
    Diagnostic::new(GR8, ctx.severity(GR8, Severity::Info), span, msg)
}

#[cfg(test)]
mod tests {
    use super::super::punctuation::testkit::*;
    use super::*;
    use crate::config::Config;
    use crate::lexicon::TermList;
    use crate::text::TokenKind::*;

    // --- GR-1

    #[test]
    fn make_sure_without_that() {
        let (doc, d) = check_text(&ConjunctionThat, "Make sure the fan has power.");
        assert_eq!(d.len(), 1);
        assert_eq!(d[0].rule, "GR-1");
        assert_eq!(d[0].severity, Severity::Warning);
        assert_eq!(doc.text(d[0].span), "Make sure");
        assert_eq!(d[0].suggestions, vec!["Make sure that"]);
    }

    #[test]
    fn make_sure_that_passes() {
        for t in [
            "Make sure that the fan has power.",
            "Make sure of the result.",
            "Make sure: the fan has power.",
            "Make sure.",
            "They make the parts sure.",
        ] {
            let (_, d) = check_text(&ConjunctionThat, t);
            assert!(d.is_empty(), "{t}");
        }
    }

    #[test]
    fn recommend_with_subject() {
        let (doc, d) = check_text(&ConjunctionThat, "The supplier recommends you store the batteries in a dry room.");
        assert_eq!(d.len(), 1);
        assert_eq!(doc.text(d[0].span), "recommends you");
        assert_eq!(d[0].suggestions, vec!["recommends that you"]);
        let (_, d) = check_text(&ConjunctionThat, "The supplier recommends that you store the batteries.");
        assert!(d.is_empty());
        let (_, d) = check_text(&ConjunctionThat, "The supplier recommends this method.");
        assert!(d.is_empty());
    }

    #[test]
    fn show_is_not_flagged() {
        let (_, d) = check_text(&ConjunctionThat, "The screen shows the job is complete.");
        assert!(d.is_empty());
    }

    // --- GR-6

    fn gr6(p: &Paragraph, doc: &Doc) -> Vec<Diagnostic> {
        run_paragraph(&LatinAbbreviations, doc, p, &Config::default(), &TermList::new())
    }

    #[test]
    fn eg_as_one_token() {
        // "Clean the tools (e.g., brushes)."
        let mut doc = Doc::default();
        let s = doc.sentence(&[
            (Word, "Clean"),
            (Word, "the"),
            (Word, "tools"),
            (Punct, "("),
            (Abbrev, "e.g."),
            (Punct, ","),
            (Word, "brushes"),
            (Punct, ")"),
            (Punct, "."),
        ]);
        let p = paragraph(vec![s]);
        let d = gr6(&p, &doc);
        assert_eq!(d.len(), 1);
        assert_eq!(doc.text(d[0].span), "e.g.");
        assert_eq!(d[0].suggestions, vec!["for example"]);
        assert_eq!(d[0].severity, Severity::Warning);
    }

    #[test]
    fn eg_split_into_letters_and_dots_across_sentences() {
        // A tokenizer that splits "e.g." and a segmenter that ends sentences at each dot.
        let mut doc = Doc::default();
        let a = doc.sentence(&[(Word, "Clean"), (Word, "tools"), (Punct, "("), (Word, "e"), (Punct, ".")]);
        let b = doc.sentence(&[(Word, "~g"), (Punct, ".")]);
        let c = doc.sentence(&[(Punct, "~,"), (Word, "brushes"), (Punct, ")"), (Punct, ".")]);
        let p = paragraph(vec![a, b, c]);
        let d = gr6(&p, &doc);
        assert_eq!(d.len(), 1, "{:?} in {:?}", d, doc.src);
        assert_eq!(doc.text(d[0].span), "e.g.");
    }

    #[test]
    fn etc_and_others() {
        let mut doc = Doc::default();
        let s1 =
            doc.sentence(&[(Word, "blue"), (Punct, ","), (Word, "red"), (Punct, ","), (Word, "etc"), (Punct, ".")]);
        let s2 = doc.sentence(&[(Word, "Smith"), (Word, "et"), (Word, "al"), (Punct, "."), (Word, "wrote")]);
        let s3 =
            doc.sentence(&[(Abbrev, "i.e."), (Word, "this"), (Abbrev, "N.B."), (Abbrev, "et al."), (Abbrev, "viz.")]);
        let s4 = doc.sentence(&[(Word, "A"), (Word, "vs"), (Word, "B"), (Abbrev, "cf."), (Word, "fig")]);
        let p = paragraph(vec![s1, s2, s3, s4]);
        let d = gr6(&p, &doc);
        let found: Vec<&str> = d.iter().map(|d| doc.text(d.span)).collect();
        assert_eq!(found, vec!["etc.", "et al.", "i.e.", "N.B.", "et al.", "viz.", "vs", "cf."]);
        assert_eq!(d[0].suggestions, vec!["and so on", "or other items"]);
    }

    #[test]
    fn no_false_latin() {
        let mut doc = Doc::default();
        let s = doc.sentence(&[
            (Word, "The"),
            (Word, "etching"),
            (Word, "et"),
            (Word, "cetera"),
            (Abbrev, "VS"),
            (Word, "e"),
            (Word, "cf"),
            (Abbrev, "a.m."),
            (Quoted, "\"e.g.\""),
            (Punct, "."),
        ]);
        let p = paragraph(vec![s]);
        assert!(gr6(&p, &doc).is_empty());
    }

    #[test]
    fn latin_in_parenthetical_child() {
        let mut doc = Doc::default();
        let child = doc.sentence(&[(Abbrev, "e.g."), (Word, "brushes")]);
        let mut parent = doc.sentence(&[(Word, "Clean"), (Word, "tools"), (Punct, ".")]);
        parent.children.push(child);
        let p = paragraph(vec![parent]);
        assert_eq!(gr6(&p, &doc).len(), 1);
    }

    // --- GR-7

    #[test]
    fn gendered_pronouns() {
        let (doc, d) = check_text(&InclusiveLanguage, "If the operator is tired, he must stop his work.");
        let found: Vec<&str> = d.iter().map(|d| doc.text(d.span)).collect();
        assert_eq!(found, vec!["he", "his"]);
        assert_eq!(d[0].suggestions[0], "they");
        assert!(d[0].message.contains("gender-neutral"));
    }

    #[test]
    fn he_slash_she_and_man() {
        let (doc, d) = check(
            &InclusiveLanguage,
            &[
                (Word, "He"),
                (Punct, "/"),
                (Word, "she"),
                (Word, "and"),
                (Word, "one"),
                (Word, "man"),
                (Contraction, "she's"),
            ],
        );
        let found: Vec<&str> = d.iter().map(|d| doc.text(d.span)).collect();
        assert_eq!(found, vec!["He", "she", "man", "she's"]);
        assert_eq!(d[0].suggestions[0], "They");
    }

    #[test]
    fn neutral_text_and_names_pass() {
        let (_, d) = check_text(&InclusiveLanguage, "The operators must stop their work on the Isle of Man.");
        assert!(d.is_empty());
        let (_, d) = check(&InclusiveLanguage, &[(Word, "Type"), (Quoted, "\"he\""), (Punct, ".")]);
        assert!(d.is_empty());
    }

    // --- GR-8

    #[test]
    fn possessive_token() {
        let (doc, d) = check(
            &PossessiveForm,
            &[
                (Word, "Refer"),
                (Word, "to"),
                (Word, "the"),
                (Word, "manufacturer"),
                (Possessive, "’s"),
                (Word, "instructions"),
            ],
        );
        assert_eq!(d.len(), 1);
        assert_eq!(d[0].severity, Severity::Info);
        assert_eq!(doc.text(d[0].span), "manufacturer’s");
        assert!(d[0].message.contains("the instructions of the manufacturer"));
    }

    #[test]
    fn unsplit_possessive_and_contractions() {
        let (_, d) = check(&PossessiveForm, &[(Word, "the"), (Contraction, "operators'"), (Word, "manual")]);
        assert_eq!(d.len(), 1);
        let (_, d) = check(&PossessiveForm, &[(Contraction, "it's"), (Contraction, "let's"), (Contraction, "don't")]);
        assert!(d.is_empty());
        let (_, d) = check_text(&PossessiveForm, "Its cover is open.");
        assert!(d.is_empty());
    }
}
