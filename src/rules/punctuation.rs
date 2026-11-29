//! Rule 8.1: no semicolons.

use super::{Ctx, Rule};
use crate::diagnostic::{Diagnostic, RuleId, Severity};
use crate::text::{Sentence, TokenKind};

/// STE-8.1: semicolons are not permitted (other standard punctuation is).
pub struct Semicolon;

const ID: RuleId = "STE-8.1";

impl Rule for Semicolon {
    fn ids(&self) -> &'static [RuleId] {
        &[ID]
    }

    fn check_sentence(&self, s: &Sentence, ctx: &Ctx, out: &mut Vec<Diagnostic>) {
        // Quoted text and URLs are single tokens, so a `;` inside them is never a Punct token.
        for t in &s.tokens {
            let is_semicolon = matches!(t.kind, TokenKind::Punct | TokenKind::Symbol) && t.text == ";";
            if is_semicolon {
                out.push(Diagnostic::new(
                    ID,
                    ctx.severity(ID, Severity::Error),
                    t.span,
                    "Semicolons are not permitted in STE. Write two sentences.",
                ));
            }
        }
    }
}

/// Helpers for rule unit tests: build sentences and paragraphs from hand-written tokens.
#[cfg(test)]
pub(crate) mod testkit {
    use crate::config::Config;
    use crate::diagnostic::{Diagnostic, Span};
    use crate::lexicon::{Dictionary, TermList};
    use crate::rules::{Ctx, Rule};
    use crate::source::BlockKind;
    use crate::text::{Paragraph, Sentence, Token, TokenKind};

    /// Accumulates source text so that token spans point into a real string.
    #[derive(Default)]
    pub struct Doc {
        pub src: String,
    }

    impl Doc {
        /// Build a sentence. Tokens are separated by one space, except that `Punct`
        /// (other than "(") and `Possessive` attach to the previous token, and a token
        /// after "(" attaches too. Prefix a text with `~` to force attaching it.
        pub fn sentence(&mut self, tokens: &[(TokenKind, &str)]) -> Sentence {
            let mut out = Vec::new();
            // Nothing before the first token of the document; otherwise a space.
            let mut prev_open = self.src.is_empty();
            for (kind, text) in tokens {
                let (glue, text) = match text.strip_prefix('~') {
                    Some(t) => (true, t),
                    None => (false, *text),
                };
                let attach =
                    glue || prev_open || (*kind == TokenKind::Punct && text != "(") || *kind == TokenKind::Possessive;
                if !attach {
                    self.src.push(' ');
                }
                let start = self.src.len();
                self.src.push_str(text);
                out.push(Token::new(*kind, text, Span::new(start, self.src.len())));
                prev_open = text == "(";
            }
            let span = match (out.first(), out.last()) {
                (Some(a), Some(b)) => a.span.join(b.span),
                _ => Span::default(),
            };
            Sentence { tokens: out, span, ..Sentence::default() }
        }

        pub fn text(&self, span: Span) -> &str {
            &self.src[span.start..span.end]
        }
    }

    /// Words separated by spaces, with `,` `.` `;` `:` `?` `!` split off as Punct
    /// (a quick way to write simple test sentences).
    pub fn words(text: &str) -> Vec<(TokenKind, String)> {
        let mut v = Vec::new();
        for w in text.split_whitespace() {
            let mut w = w;
            let mut trail = Vec::new();
            while let Some(c) = w.chars().last().filter(|c| ",.;:?!".contains(*c)) {
                trail.push(c.to_string());
                w = &w[..w.len() - 1];
            }
            if !w.is_empty() {
                v.push((TokenKind::Word, w.to_string()));
            }
            v.extend(trail.into_iter().rev().map(|p| (TokenKind::Punct, p)));
        }
        v
    }

    pub fn paragraph(sentences: Vec<Sentence>) -> Paragraph {
        let span = match (sentences.first(), sentences.last()) {
            (Some(a), Some(b)) => a.span.join(b.span),
            _ => Span::default(),
        };
        Paragraph { block: BlockKind::Paragraph, label: None, sentences, span }
    }

    /// Run both hooks of `rule` over one paragraph (and every sentence in it, children included).
    pub fn run_paragraph(rule: &dyn Rule, doc: &Doc, p: &Paragraph, cfg: &Config, terms: &TermList) -> Vec<Diagnostic> {
        let dict = Dictionary::empty();
        let ctx = Ctx { dict: &dict, terms, cfg, src: &doc.src };
        let mut out = Vec::new();
        rule.check_paragraph(p, &ctx, &mut out);
        fn walk(rule: &dyn Rule, s: &Sentence, ctx: &Ctx, out: &mut Vec<Diagnostic>) {
            rule.check_sentence(s, ctx, out);
            for c in &s.children {
                walk(rule, c, ctx, out);
            }
        }
        for s in &p.sentences {
            walk(rule, s, &ctx, &mut out);
        }
        out
    }

    /// Lint one sentence given as tokens. Returns the source and the diagnostics.
    pub fn check_with(
        rule: &dyn Rule,
        tokens: &[(TokenKind, &str)],
        cfg: &Config,
        terms: &TermList,
    ) -> (Doc, Vec<Diagnostic>) {
        let mut doc = Doc::default();
        let s = doc.sentence(tokens);
        let p = paragraph(vec![s]);
        let out = run_paragraph(rule, &doc, &p, cfg, terms);
        (doc, out)
    }

    pub fn check(rule: &dyn Rule, tokens: &[(TokenKind, &str)]) -> (Doc, Vec<Diagnostic>) {
        check_with(rule, tokens, &Config::default(), &TermList::new())
    }

    /// Lint a simple sentence written as text (see `words`).
    pub fn check_text(rule: &dyn Rule, text: &str) -> (Doc, Vec<Diagnostic>) {
        let toks = words(text);
        let toks: Vec<(TokenKind, &str)> = toks.iter().map(|(k, t)| (*k, t.as_str())).collect();
        check(rule, &toks)
    }
}

#[cfg(test)]
mod tests {
    use super::testkit::*;
    use super::*;
    use crate::text::TokenKind::*;

    #[test]
    fn flags_semicolon() {
        let (doc, d) = check_text(&Semicolon, "Drain the tank; then flush the hose.");
        assert_eq!(d.len(), 1);
        assert_eq!(d[0].rule, "STE-8.1");
        assert_eq!(d[0].severity, Severity::Error);
        assert_eq!(doc.text(d[0].span), ";");
    }

    #[test]
    fn two_semicolons_two_offenses() {
        let (_, d) = check_text(&Semicolon, "Do this; do that; stop.");
        assert_eq!(d.len(), 2);
    }

    #[test]
    fn passes_without_semicolon() {
        let (_, d) = check_text(&Semicolon, "The fan has no fuse. The motor has a thermal cutout.");
        assert!(d.is_empty());
    }

    #[test]
    fn ignores_quoted_and_urls() {
        let (_, d) = check(
            &Semicolon,
            &[(Word, "Type"), (Quoted, "\"a; b\""), (Word, "at"), (Url, "https://x.example/a;b"), (Punct, ".")],
        );
        assert!(d.is_empty());
    }

    #[test]
    fn configured_severity() {
        let mut cfg = crate::config::Config::default();
        cfg.rules.insert(
            "STE-8.1".into(),
            crate::config::RuleConfig { severity: Some(Severity::Warning), ..Default::default() },
        );
        let (_, d) = check_with(&Semicolon, &[(Word, "a"), (Punct, ";"), (Word, "b")], &cfg, &Default::default());
        assert_eq!(d[0].severity, Severity::Warning);
    }
}
