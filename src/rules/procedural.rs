//! Sentence length and procedural writing:
//!   STE-5.1  procedural sentence > 20 words      STE-6.3  descriptive sentence > 25 words
//!   STE-5.2  more than one instruction            STE-5.3  instruction not imperative (--mode procedural)
//!   STE-5.4  leading condition without a comma   STE-5.5  instruction inside a note

use super::{Ctx, Rule};
use crate::config::Mode;
use crate::diagnostic::{Diagnostic, RuleId, Severity, Span};
use crate::lexicon::function_words as fw;
use crate::lexicon::pos;
use crate::lexicon::{Form, Pos, TermKind};
use crate::source::BlockKind;
use crate::text::{Sentence, SentenceKind, Token};

pub struct Length;
pub struct Procedural;

impl Rule for Length {
    fn ids(&self) -> &'static [RuleId] {
        &["STE-5.1", "STE-6.3"]
    }

    fn check_sentence(&self, s: &Sentence, ctx: &Ctx, out: &mut Vec<Diagnostic>) {
        if s.block == BlockKind::Heading {
            return;
        }
        let (id, max, what) = match s.kind {
            SentenceKind::Procedural => ("STE-5.1", ctx.cfg.limits.procedural, "Procedural"),
            SentenceKind::Descriptive => ("STE-6.3", ctx.cfg.limits.descriptive, "Descriptive"),
        };
        if s.word_count > max {
            out.push(Diagnostic::new(
                id,
                ctx.severity(id, Severity::Error),
                first_line_span(s, ctx.src),
                format!(
                    "{what} sentence has {} words (max {max}). Write shorter sentences or use a vertical list (rule 4.3).",
                    s.word_count
                ),
            ));
        }
    }
}

impl Rule for Procedural {
    fn ids(&self) -> &'static [RuleId] {
        &["STE-5.2", "STE-5.3", "STE-5.4", "STE-5.5"]
    }

    fn check_sentence(&self, s: &Sentence, ctx: &Ctx, out: &mut Vec<Diagnostic>) {
        if s.block == BlockKind::Heading {
            return;
        }
        let is_verb = |w: &str| ctx.dict.is_approved_verb_base(w) || ctx.terms.get(w) == Some(TermKind::Verb);
        let imperative = starts_imperative(&s.tokens, &is_verb);
        let note = s.label.as_deref().is_some_and(|l| ctx.cfg.note_labels.iter().any(|n| n.eq_ignore_ascii_case(l)));

        // 5.5: notes give information, not instructions.
        if note && imperative.is_some() {
            out.push(Diagnostic::new(
                "STE-5.5",
                ctx.severity("STE-5.5", Severity::Warning),
                s.span,
                "This note contains an instruction. A note gives information only; put instructions in the procedure.",
            ));
        }

        // 5.3: forced procedural mode, sentence is not an instruction.
        let safety =
            s.label.as_deref().is_some_and(|l| ctx.cfg.safety_labels.iter().any(|n| n.eq_ignore_ascii_case(l)));
        if ctx.cfg.mode == Mode::Procedural
            && imperative.is_none()
            && !note
            && !safety
            && !s.ends_with_colon
            && let Some(first) = s.tokens.iter().find(|t| t.is_wordlike())
        {
            out.push(Diagnostic::new(
                "STE-5.3",
                ctx.severity("STE-5.3", Severity::Warning),
                first.span,
                "This sentence is not a command. Write each instruction in the imperative form.",
            ));
        }

        // 5.4: "If the light comes on stop the engine." -> comma after the condition.
        let words: Vec<&Token> = s.tokens.iter().filter(|t| t.is_wordlike()).collect();
        if let Some(first) = words.first() {
            let has_comma = s.tokens.iter().any(|t| t.is_punct(','));
            if fw::is_condition_word(&first.lower) && !has_comma && words.len() > 3 {
                // Is there an imperative later? An approved verb base form that is not after a subject,
                // modal or "to", and is followed by a determiner/object.
                let toks = &s.tokens;
                let cmd = (1..toks.len()).find(|&i| {
                    toks[i].is_wordlike() && is_verb(&toks[i].lower) && {
                        let prev = pos::prev_word(toks, i).map(|p| toks[p].lower.as_str()).unwrap_or("");
                        let next = pos::next_word(toks, i).map(|j| toks[j].lower.as_str()).unwrap_or("");
                        !fw::is_verb_trigger(prev)
                            && !fw::is_determiner(prev)
                            && !fw::is_condition_word(prev)
                            && !is_noun_like(prev, ctx)
                            && (fw::is_determiner(next) || next == "it" || next == "them")
                    }
                });
                if let Some(c) = cmd {
                    out.push(Diagnostic::new(
                        "STE-5.4",
                        ctx.severity("STE-5.4", Severity::Warning),
                        toks[c].span,
                        "Put a comma between the condition and the instruction (e.g. 'If ..., do ...').",
                    ));
                }
            }
        }

        // 5.2: one instruction per sentence. "Remove the bolt and install the cover."
        if s.kind == SentenceKind::Procedural && imperative.is_some() {
            let toks = &s.tokens;
            for i in 1..toks.len() {
                let t = &toks[i];
                if !(t.is_wordlike() && is_verb(&t.lower)) {
                    continue;
                }
                let Some(p) = pos::prev_word(toks, i) else { continue };
                if Some(i) == imperative || Some(p) == imperative {
                    continue;
                }
                let pl = toks[p].lower.as_str();
                let comma_before = toks[p + 1..i].iter().any(|x| x.is_punct(','));
                let joined = matches!(pl, "and" | "then") || (comma_before && !fw::is_condition_word(pl));
                let next_obj = pos::next_word(toks, i).is_some_and(|j| {
                    let n = toks[j].lower.as_str();
                    fw::is_determiner(n) && n != "that" || matches!(n, "it" | "them")
                });
                // "and then install", "then install the"
                let after_and = pl == "then" && pos::prev_word(toks, p).is_some_and(|pp| toks[pp].lower == "and");
                if (joined || after_and) && next_obj && !after_subject(toks, i) {
                    out.push(Diagnostic::new(
                        "STE-5.2",
                        ctx.severity("STE-5.2", Severity::Warning),
                        t.span,
                        format!(
                            "Second instruction ('{}') in one sentence. Write one instruction per sentence, unless the actions are simultaneous.",
                            t.text
                        ),
                    ));
                    break;
                }
            }
        }
    }
}

/// Index of the imperative verb if the sentence starts with an instruction
/// (after optional "Do not", "Then", or a leading condition clause ending in a comma).
pub fn starts_imperative(toks: &[Token], is_verb: &dyn Fn(&str) -> bool) -> Option<usize> {
    let words: Vec<usize> = (0..toks.len()).filter(|&i| toks[i].is_wordlike()).collect();
    let first = *words.first()?;
    let fl = toks[first].lower.as_str();
    let mut idx = 0;
    if fw::is_condition_word(fl) || fl == "to" {
        // Skip to after the first comma.
        let comma = (first..toks.len()).find(|&i| toks[i].is_punct(','))?;
        idx = words.iter().position(|&w| w > comma)?;
    }
    let mut w = *words.get(idx)?;
    let l = toks[w].lower.as_str();
    if l == "then" || l == "also" {
        w = *words.get(idx + 1)?;
    }
    if toks[w].lower == "do" && words.get(idx + 1).is_some_and(|&n| toks[n].lower == "not") {
        let n = *words.get(idx + 2)?;
        return is_verb(&toks[n].lower).then_some(n);
    }
    is_verb(&toks[w].lower).then_some(w)
}

/// "... and you remove" / "the valve and the pump turn": a subject before the verb.
fn after_subject(toks: &[Token], i: usize) -> bool {
    pos::prev_word(toks, i).is_some_and(|p| fw::is_subject_pronoun(&toks[p].lower))
}

fn is_noun_like(w: &str, ctx: &Ctx) -> bool {
    if ctx.terms.get(w) == Some(TermKind::Noun) {
        return true;
    }
    let a = ctx.dict.analyze(w);
    a.senses.iter().any(|s| s.pos == Pos::Noun && (s.form == Form::Base || s.form == Form::Plural))
}

/// Span of the sentence clipped to its first line (keeps multi-line spans readable).
fn first_line_span(s: &Sentence, src: &str) -> Span {
    let start = s.span.start;
    let end = src[start..s.span.end].find('\n').map(|n| start + n).unwrap_or(s.span.end);
    Span::new(start, end.max(start))
}
