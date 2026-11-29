//! STE-2.1: noun clusters longer than three words (heuristic).
//!
//! A run of consecutive noun-like words (nouns, adjectives, unknown words, technical nouns,
//! participial adjectives) with no article, preposition, verb or punctuation between, that ends
//! in a noun-like word, is a noun cluster. A hyphenated token counts as one word.

use super::{Ctx, Rule};
use crate::diagnostic::{Diagnostic, RuleId, Severity};
use crate::lexicon::function_words as fw;
use crate::lexicon::{Pos, TermKind};
use crate::source::BlockKind;
use crate::text::{Sentence, TokenKind};

pub struct Clusters;

#[derive(PartialEq, Eq, Clone, Copy)]
enum Class {
    Noun,
    Modifier,
    Break,
}

impl Rule for Clusters {
    fn ids(&self) -> &'static [RuleId] {
        &["STE-2.1"]
    }

    fn check_sentence(&self, s: &Sentence, ctx: &Ctx, out: &mut Vec<Diagnostic>) {
        if s.block == BlockKind::Heading {
            return;
        }
        let max = ctx.cfg.limits.noun_cluster as usize;
        let toks = &s.tokens;
        let mut run: Vec<(usize, Class)> = Vec::new();
        let flush = |run: &mut Vec<(usize, Class)>, out: &mut Vec<Diagnostic>| {
            // Trim trailing modifiers: the cluster must end in a noun.
            while run.last().is_some_and(|(_, c)| *c != Class::Noun) {
                run.pop();
            }
            // Leading proper nouns or capitalised first words are fine to include.
            if run.len() > max {
                let span = toks[run[0].0].span.join(toks[run[run.len() - 1].0].span);
                out.push(Diagnostic::new(
                    "STE-2.1",
                    ctx.severity("STE-2.1", Severity::Warning),
                    span,
                    format!(
                        "Noun cluster of {} words: '{}'. Use no more than {max} words, or use hyphens or a shorter form (rule 2.2).",
                        run.len(),
                        &ctx.src[span.start..span.end]
                    ),
                ));
            }
            run.clear();
        };
        let mut first_word = true;
        for (i, t) in toks.iter().enumerate() {
            let class = if t.is_wordlike() && t.kind != TokenKind::Contraction {
                let c = classify(&t.lower, ctx);
                // The first word of an instruction is a verb, never part of a cluster.
                if first_word && s.kind == crate::text::SentenceKind::Procedural { Class::Break } else { c }
            } else if matches!(t.kind, TokenKind::Alnum | TokenKind::Abbrev) {
                Class::Modifier
            } else {
                Class::Break
            };
            if t.is_wordlike() {
                first_word = false;
            }
            if class == Class::Break {
                flush(&mut run, out);
            } else {
                run.push((i, class));
            }
        }
        flush(&mut run, out);
    }
}

fn classify(w: &str, ctx: &Ctx) -> Class {
    if fw::is_determiner(w)
        || fw::is_preposition(w)
        || fw::is_be(w)
        || fw::is_have(w)
        || fw::is_modal(w)
        || fw::is_subject_pronoun(w)
        || fw::is_condition_word(w)
        || matches!(w, "and" | "or" | "but" | "to" | "not" | "that" | "which" | "than" | "as" | "if" | "then")
    {
        return Class::Break;
    }
    match ctx.terms.get(w) {
        Some(TermKind::Noun) => return Class::Noun,
        Some(TermKind::Verb) => return Class::Break,
        None => {}
    }
    let a = ctx.dict.analyze(w);
    if a.is_unknown() {
        return Class::Noun;
    }
    let has = |p: Pos| a.senses.iter().any(|s| s.pos == p);
    if has(Pos::Noun) {
        Class::Noun
    } else if has(Pos::Adj) {
        Class::Modifier
    } else {
        Class::Break
    }
}
