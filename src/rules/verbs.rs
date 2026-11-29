//! Verb constructions:
//!   STE-3.2  progressive tenses (be + -ing)
//!   STE-3.4  complex constructions: have/has/had + participle; modal + be + participle; be + to be
//!   STE-3.6  passive voice with a known agent (be + participle + by ...)
//! Rule 3.3 is the exemption: be/become/stay + past participle as an adjective is accepted.

use super::{Ctx, Rule};
use crate::diagnostic::{Diagnostic, RuleId, Severity};
use crate::lexicon::function_words as fw;
use crate::lexicon::{Dictionary, Form, Pos};
use crate::text::{Sentence, Token};

pub struct Verbs;

const IDS: &[RuleId] = &["STE-3.2", "STE-3.4", "STE-3.6"];

/// Irregular past participles that the morphology cannot derive.
const IRREGULAR_PARTICIPLES: &[&str] = &[
    "done",
    "given",
    "taken",
    "made",
    "put",
    "set",
    "cut",
    "held",
    "kept",
    "found",
    "seen",
    "known",
    "shown",
    "written",
    "broken",
    "chosen",
    "driven",
    "frozen",
    "hidden",
    "spoken",
    "stolen",
    "torn",
    "worn",
    "thrown",
    "drawn",
    "grown",
    "built",
    "sent",
    "spent",
    "bent",
    "lost",
    "left",
    "led",
    "fed",
    "felt",
    "got",
    "gotten",
    "begun",
    "run",
    "come",
    "become",
    "gone",
    "been",
    "brought",
    "bought",
    "caught",
    "taught",
    "thought",
    "fought",
    "sold",
    "told",
    "hung",
    "struck",
    "stuck",
    "swung",
    "wound",
    "bound",
    "ground",
    "laid",
    "paid",
    "said",
    "meant",
    "read",
    "shut",
    "hit",
    "let",
    "fit",
    "split",
    "spread",
    "burnt",
    "dealt",
    "slid",
    "sunk",
    "spun",
    "blown",
    "fallen",
    "ridden",
    "risen",
    "shaken",
    "woken",
    "beaten",
    "bitten",
    "eaten",
    "forgotten",
    "undone",
];

impl Rule for Verbs {
    fn ids(&self) -> &'static [RuleId] {
        IDS
    }

    fn check_sentence(&self, s: &Sentence, ctx: &Ctx, out: &mut Vec<Diagnostic>) {
        let toks = &s.tokens;
        // Word-like tokens only, with their token index; adverbs like "not"/"fully"/"also" are skipped
        // when looking for the next verb in a construction.
        let words: Vec<usize> = (0..toks.len()).filter(|&i| toks[i].is_wordlike()).collect();
        let lw = |k: usize| toks[words[k]].lower.as_str();
        let mut k = 0;
        while k < words.len() {
            let w = lw(k);

            // have/has/had + participle (present/past perfect).
            if fw::is_have(w)
                && let Some(n) = next_main(&words, toks, k, ctx.dict)
                && is_participle(lw(n), ctx.dict)
                && !is_noun_phrase_start(lw(n))
            {
                out.push(diag(
                    ctx,
                    "STE-3.4",
                    toks,
                    words[k],
                    words[n],
                    "Do not use 'have' + past participle (perfect tense). Use the simple past or present tense.",
                ));
                k = n + 1;
                continue;
            }

            // modal + (not) + be + participle: "can be adjusted", "must be installed".
            if fw::is_modal(w)
                && let Some(b) = next_main(&words, toks, k, ctx.dict)
                && lw(b) == "be"
                && let Some(n) = next_main(&words, toks, b, ctx.dict)
                && is_verb_participle(lw(n), ctx.dict)
            {
                out.push(diag(ctx, "STE-3.4", toks, words[k], words[n],
                                    "Do not use a modal + 'be' + past participle (complex passive). Use the active voice, e.g. 'You can adjust ...' or an instruction."));
                k = n + 1;
                continue;
            }

            if fw::is_be(w) && w != "be" && w != "being" {
                // be + to be + participle: "The filter is to be replaced".
                if k + 2 < words.len() && lw(k + 1) == "to" && lw(k + 2) == "be" {
                    let end =
                        if k + 3 < words.len() && is_verb_participle(lw(k + 3), ctx.dict) { k + 3 } else { k + 2 };
                    out.push(diag(
                        ctx,
                        "STE-3.4",
                        toks,
                        words[k],
                        words[end],
                        "Do not use 'is/are to be' constructions. Write an instruction in the imperative form.",
                    ));
                    k = end + 1;
                    continue;
                }
                if let Some(n) = next_main(&words, toks, k, ctx.dict) {
                    let nw = lw(n);
                    // be + -ing (progressive), unless the -ing word is an approved adjective/noun ("missing").
                    if is_progressive_ing(nw, ctx.dict) {
                        out.push(diag(
                            ctx,
                            "STE-3.2",
                            toks,
                            words[k],
                            words[n],
                            "Do not use the progressive tense (be + -ing). Use the simple present or past tense.",
                        ));
                        k = n + 1;
                        continue;
                    }
                    // be + participle + by + agent.
                    if is_verb_participle(nw, ctx.dict)
                        && let Some(by) = (n + 1..words.len().min(n + 3)).find(|&m| lw(m) == "by")
                    {
                        // "by" directly after the participle (optionally one adverb between).
                        let agent_follows = by + 1 < words.len();
                        if agent_follows && !is_by_means(lw(by + 1)) {
                            out.push(diag(
                                ctx,
                                "STE-3.6",
                                toks,
                                words[k],
                                words[by],
                                "Passive voice with a known agent. Make the agent the subject (active voice).",
                            ));
                            k = by + 1;
                            continue;
                        }
                    }
                }
            }
            k += 1;
        }
    }
}

fn diag(ctx: &Ctx, id: RuleId, toks: &[Token], from: usize, to: usize, msg: &str) -> Diagnostic {
    let sev = ctx.severity(id, if id == "STE-3.6" { Severity::Warning } else { Severity::Error });
    let span = toks[from].span.join(toks[to].span);
    let text = &ctx.src[span.start..span.end];
    Diagnostic::new(id, sev, span, format!("'{text}': {msg}"))
}

/// Next word index after `k`, skipping "not" and adverbs.
fn next_main(words: &[usize], toks: &[Token], k: usize, dict: &Dictionary) -> Option<usize> {
    let mut n = k + 1;
    while n < words.len() {
        let w = toks[words[n]].lower.as_str();
        // Stop at punctuation between words.
        if toks[words[n - 1] + 1..words[n]].iter().any(|t| t.kind == crate::text::TokenKind::Punct) {
            return None;
        }
        if w == "not" || is_adverb(w, dict) {
            n += 1;
            continue;
        }
        return Some(n);
    }
    None
}

fn is_adverb(w: &str, dict: &Dictionary) -> bool {
    if w.ends_with("ly") && w.len() > 4 {
        return true;
    }
    let senses = dict.lookup(w);
    !senses.is_empty() && senses.iter().all(|s| s.pos == Pos::Adv)
}

/// Words that start a noun phrase rather than a participle ("has the", "has a").
fn is_noun_phrase_start(w: &str) -> bool {
    fw::is_determiner(w)
}

/// A past participle of any verb (approved or not), including approved participial adjectives.
fn is_participle(w: &str, dict: &Dictionary) -> bool {
    if IRREGULAR_PARTICIPLES.contains(&w) {
        return true;
    }
    let a = dict.analyze(w);
    if a.senses.iter().any(|s| s.pos == Pos::Verb && matches!(s.form, Form::PastPart | Form::PastOrPastPart)) {
        return true;
    }
    a.is_unknown() && w.len() > 4 && w.ends_with("ed")
}

/// A past participle used as a VERB form: excludes approved adjectives such as DAMAGED,
/// PERMITTED, CLOSED? (adjective entries win: rule 3.3 allows them after be).
fn is_verb_participle(w: &str, dict: &Dictionary) -> bool {
    let approved_adj = dict.lookup(w).iter().any(|s| s.pos == Pos::Adj && s.approved);
    !approved_adj && is_participle(w, dict)
}

fn is_progressive_ing(w: &str, dict: &Dictionary) -> bool {
    if !w.ends_with("ing") || w.len() < 5 {
        return false;
    }
    // Approved -ing words: MISSING (adj), REMAINING (adj), OPENING (n), DURING (prep), SOMETHING (pron)...
    let listed = dict.lookup(w);
    if listed.iter().any(|s| s.approved && s.pos != Pos::Verb) {
        return false;
    }
    if matches!(
        w,
        "something"
            | "nothing"
            | "anything"
            | "everything"
            | "during"
            | "thing"
            | "string"
            | "spring"
            | "ring"
            | "king"
            | "wing"
            | "ceiling"
            | "bring"
            | "sing"
    ) {
        return false;
    }
    true
}

/// "by hand", "by means of" are instruments, not agents... still passive, but keep them quiet.
fn is_by_means(w: &str) -> bool {
    matches!(w, "hand")
}
