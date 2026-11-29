//! Rule 6.6: paragraph length.

use super::{Ctx, Rule};
use crate::diagnostic::{Diagnostic, RuleId, Severity};
use crate::source::BlockKind;
use crate::text::Paragraph;

/// STE-6.6: a paragraph has at most six sentences.
pub struct ParagraphLength;

const ID: RuleId = "STE-6.6";

impl Rule for ParagraphLength {
    fn ids(&self) -> &'static [RuleId] {
        &[ID]
    }

    fn check_paragraph(&self, p: &Paragraph, ctx: &Ctx, out: &mut Vec<Diagnostic>) {
        if p.block != BlockKind::Paragraph {
            return;
        }
        let max = ctx.cfg.limits.paragraph_sentences as usize;
        // Top-level sentences only: parenthetical sentences are `children` and do not count.
        let n = p.sentences.len();
        if n <= max {
            return;
        }
        let Some(first_extra) = p.sentences.get(max) else { return };
        let advice = if n <= 2 * max { "Divide it into two paragraphs." } else { "Divide it into smaller paragraphs." };
        let msg = format!("Paragraph has {n} sentences (max {max}). {advice}");
        out.push(Diagnostic::new(ID, ctx.severity(ID, Severity::Warning), first_extra.span, msg));
    }
}

#[cfg(test)]
mod tests {
    use super::super::punctuation::testkit::*;
    use super::*;
    use crate::config::Config;
    use crate::lexicon::TermList;
    use crate::text::Sentence;
    use crate::text::TokenKind::*;

    fn para(doc: &mut Doc, n: usize) -> Paragraph {
        let sentences: Vec<Sentence> =
            (0..n).map(|i| doc.sentence(&[(Word, "Sentence"), (Number, &i.to_string()), (Punct, ".")])).collect();
        paragraph(sentences)
    }

    fn lint(p: &Paragraph, doc: &Doc, cfg: &Config) -> Vec<Diagnostic> {
        run_paragraph(&ParagraphLength, doc, p, cfg, &TermList::new())
    }

    #[test]
    fn six_sentences_pass() {
        let mut doc = Doc::default();
        let p = para(&mut doc, 6);
        assert!(lint(&p, &doc, &Config::default()).is_empty());
    }

    #[test]
    fn eight_sentences_fail_at_the_seventh() {
        let mut doc = Doc::default();
        let p = para(&mut doc, 8);
        let d = lint(&p, &doc, &Config::default());
        assert_eq!(d.len(), 1);
        assert_eq!(d[0].severity, Severity::Warning);
        assert_eq!(d[0].message, "Paragraph has 8 sentences (max 6). Divide it into two paragraphs.");
        assert_eq!(doc.text(d[0].span), "Sentence 6.");
    }

    #[test]
    fn parenthetical_children_do_not_count() {
        let mut doc = Doc::default();
        let mut p = para(&mut doc, 6);
        let child = doc.sentence(&[(Word, "child"), (Punct, ".")]);
        p.sentences[0].children = vec![child.clone(), child];
        assert!(lint(&p, &doc, &Config::default()).is_empty());
    }

    #[test]
    fn only_paragraph_blocks() {
        let mut doc = Doc::default();
        let mut p = para(&mut doc, 9);
        p.block = BlockKind::ListItem;
        assert!(lint(&p, &doc, &Config::default()).is_empty());
        p.block = BlockKind::Heading;
        assert!(lint(&p, &doc, &Config::default()).is_empty());
    }

    #[test]
    fn configurable_limit() {
        let mut doc = Doc::default();
        let p = para(&mut doc, 4);
        let mut cfg = Config::default();
        cfg.limits.paragraph_sentences = 3;
        let d = lint(&p, &doc, &cfg);
        assert_eq!(d[0].message, "Paragraph has 4 sentences (max 3). Divide it into two paragraphs.");
        cfg.limits.paragraph_sentences = 1;
        let d = lint(&p, &doc, &cfg);
        assert!(d[0].message.ends_with("Divide it into smaller paragraphs."));
    }
}
