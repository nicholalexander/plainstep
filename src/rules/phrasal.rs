//! STE-9.3: phrasal verbs (heuristic).
//!
//! Flags a verb (any form of a dictionary verb, or a known phrasal-verb verb) directly followed
//! by a particle (up, down, out, off, back, away), unless the pair is an approved multi-word
//! verb (PUT ON, GO OFF, COME ON ...) or the particle starts a prepositional phrase
//! ("down the ladder"). Also flags a list of common phrasal verbs with in/on/over/through.

use super::{Ctx, Rule};
use crate::diagnostic::{Diagnostic, RuleId, Severity};
use crate::lexicon::function_words as fw;
use crate::lexicon::{Form, Pos};
use crate::text::Sentence;

pub struct Phrasal;

/// Motion verbs, where "up/down/out/back the ..." is a prepositional phrase of direction.
const MOTION: &[&str] = &["go", "come", "move", "walk", "climb", "fall", "flow", "pull", "push", "lift"];

const PARTICLES: &[&str] = &["up", "down", "out", "off", "back", "away"];

/// (verb lemma, particle) pairs that are phrasal verbs even with prepositional particles.
const KNOWN: &[(&str, &str)] = &[
    ("carry", "on"),
    ("go", "on"),
    ("look", "into"),
    ("take", "over"),
    ("go", "over"),
    ("go", "through"),
    ("look", "over"),
    ("fill", "in"),
    ("turn", "on"),
    ("turn", "in"),
    ("hand", "over"),
    ("pass", "on"),
    ("log", "in"),
    ("log", "on"),
    ("plug", "in"),
    ("hold", "on"),
    ("keep", "on"),
    ("get", "on"),
    ("get", "in"),
    ("put", "in"),
];

impl Rule for Phrasal {
    fn ids(&self) -> &'static [RuleId] {
        &["STE-9.3"]
    }

    fn check_sentence(&self, s: &Sentence, ctx: &Ctx, out: &mut Vec<Diagnostic>) {
        let toks = &s.tokens;
        for i in 0..toks.len().saturating_sub(1) {
            let (v, p) = (&toks[i], &toks[i + 1]);
            if !v.is_wordlike() || !p.is_wordlike() {
                continue;
            }
            // "the bolts in their holes": after a determiner the word is a noun.
            if i > 0 && toks[i - 1].is_wordlike() && fw::is_determiner(&toks[i - 1].lower) {
                continue;
            }
            let lemmas = verb_lemmas(&v.lower, ctx);
            if lemmas.is_empty() {
                continue;
            }
            let pl = p.lower.as_str();
            let known = lemmas.iter().any(|l| KNOWN.contains(&(l.as_str(), pl)));
            if !known && !PARTICLES.contains(&pl) {
                continue;
            }
            // A dictionary multi-word verb: approved (PUT ON, GO OFF) or reported by STE-1.1.
            if lemmas.iter().any(|l| {
                let w = [l.as_str(), pl];
                ctx.dict.multiword_at(&w).is_some_and(|(n, _)| n == 2)
            }) {
                continue;
            }
            // Particle used as a preposition: "out of the box", "Go down the ladder", "Move the unit back".
            let next = toks.get(i + 2).filter(|t| t.is_wordlike()).map(|t| t.lower.as_str());
            let motion = lemmas.iter().any(|l| MOTION.contains(&l.as_str()));
            if !known
                && next.is_some_and(|n| matches!(n, "of" | "to" | "from" | "into") || (motion && fw::is_determiner(n)))
            {
                continue;
            }
            out.push(Diagnostic::new(
                "STE-9.3",
                ctx.severity("STE-9.3", Severity::Warning),
                v.span.join(p.span),
                format!(
                    "'{} {}' is a phrasal verb. Use a single approved verb with its approved meaning.",
                    v.text, p.text
                ),
            ));
        }
    }
}

fn verb_lemmas(w: &str, ctx: &Ctx) -> Vec<String> {
    let mut out = Vec::new();
    let a = ctx.dict.analyze(w);
    for s in &a.senses {
        if s.pos == Pos::Verb && s.form != Form::Ing {
            let h = ctx.dict.entry(s.entry).headword.clone();
            if !h.contains(' ') && !out.contains(&h) {
                out.push(h);
            }
        }
    }
    if out.is_empty() && KNOWN.iter().any(|(l, _)| *l == w) {
        out.push(w.to_string());
    }
    out
}
