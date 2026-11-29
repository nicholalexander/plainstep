//! Safety instructions:
//!   STE-7.1  use an applicable signal word (configured `safety_labels`, default WARNING, CAUTION)
//!   STE-7.2  the first sentence of a safety instruction is a command or a condition

use super::procedural::starts_imperative;
use super::{Ctx, Rule};
use crate::diagnostic::{Diagnostic, RuleId, Severity};
use crate::lexicon::TermKind;
use crate::lexicon::function_words as fw;
use crate::text::Paragraph;

pub struct Safety;

/// Labels that look like safety signal words.
const SAFETY_LIKE: &[&str] =
    &["DANGER", "IMPORTANT", "ATTENTION", "NOTICE", "ALERT", "HAZARD", "CAUTIONS", "WARNINGS", "SAFETY"];

impl Rule for Safety {
    fn ids(&self) -> &'static [RuleId] {
        &["STE-7.1", "STE-7.2"]
    }

    fn check_paragraph(&self, p: &Paragraph, ctx: &Ctx, out: &mut Vec<Diagnostic>) {
        let Some(label) = p.label.as_deref() else { return };
        let accepted = ctx.cfg.safety_labels.iter().any(|l| l.eq_ignore_ascii_case(label));
        let note = ctx.cfg.note_labels.iter().any(|l| l.eq_ignore_ascii_case(label));
        let Some(first) = p.sentences.first() else { return };

        if !accepted && !note && SAFETY_LIKE.contains(&label.to_ascii_uppercase().as_str()) {
            out.push(Diagnostic::new(
                "STE-7.1",
                ctx.severity("STE-7.1", Severity::Info),
                first.span,
                format!(
                    "'{label}' is not a configured safety signal word ({}). Use an applicable word to show the level of risk.",
                    ctx.cfg.safety_labels.join(", ")
                ),
            ));
        }
        if accepted {
            let is_verb = |w: &str| ctx.dict.is_approved_verb_base(w) || ctx.terms.get(w) == Some(TermKind::Verb);
            let first_word = first.tokens.iter().find(|t| t.is_wordlike()).map(|t| t.lower.as_str()).unwrap_or("");
            let ok = starts_imperative(&first.tokens, &is_verb).is_some() || fw::is_condition_word(first_word);
            if !ok {
                out.push(Diagnostic::new(
                    "STE-7.2",
                    ctx.severity("STE-7.2", Severity::Warning),
                    first.span,
                    format!("Start the {label} with a clear command or condition (e.g. 'Do not ...', 'Make sure that ...', 'If ...')."),
                ));
            }
        }
    }
}
