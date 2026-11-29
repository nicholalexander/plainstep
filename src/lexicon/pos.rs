//! Deterministic, context-based part-of-speech guess for one word in a sentence.
//!
//! Used only to tell apart senses of a word that is approved as one part of speech
//! and not another (CHECK (n) vs check (v); TEST (n) vs test (v)), and for rules 1.7 / 1.13.
//! The rules are a fixed table; the first match wins. `Unknown` means "context does
//! not decide" and callers report at a lower severity.

use super::dictionary::{Dictionary, Pos};
use super::function_words as fw;
use crate::text::{Sentence, Token};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum PosGuess {
    Verb,
    Noun,
    /// After a form of be/become/stay: a past participle or adjective (rule 3.3).
    Participle,
    Unknown,
}

/// Indices (into `s.tokens`) of word-like tokens, in order.
pub fn word_indices(s: &Sentence) -> Vec<usize> {
    s.tokens.iter().enumerate().filter(|(_, t)| t.is_wordlike()).map(|(i, _)| i).collect()
}

/// Guess the part of speech of `s.tokens[i]`.
pub fn guess(s: &Sentence, i: usize, dict: &Dictionary) -> PosGuess {
    guess_inner(s, i, dict, 0)
}

fn guess_inner(s: &Sentence, i: usize, dict: &Dictionary, depth: u8) -> PosGuess {
    let toks = &s.tokens;
    let prev = prev_word(toks, i);
    let next = next_word(toks, i);
    let next_lower = next.map(|j| toks[j].lower.as_str());

    // "X of ..." is a noun phrase head: "the check of the valve", "a test of".
    if next_lower == Some("of") && !is_clause_start(toks, i) {
        return PosGuess::Noun;
    }

    // Headings are noun phrases ("Tests", "Parts of speech"), except after "to" ("How to Film ...").
    if s.block == crate::source::BlockKind::Heading && is_clause_start(toks, i) {
        return PosGuess::Noun;
    }

    // Clause-initial position (sentence start, after "Do not", after a leading
    // condition clause's comma, after ";"/":"): imperative if an object follows.
    if is_clause_start(toks, i) {
        return match next_lower {
            Some(n) if fw::is_determiner(n) || is_object_pronoun(n) => PosGuess::Verb,
            Some(n) if is_finite_verb_like(n, dict) => PosGuess::Noun, // "Water flows ..."
            _ => PosGuess::Unknown,
        };
    }

    let Some(p) = prev else { return PosGuess::Unknown };
    let pl = toks[p].lower.as_str();
    // Is there punctuation between prev word and this one? ("valve, check ...")
    let punct_between = toks[p + 1..i].iter().any(|t| t.is_punct(',') || t.is_punct(';') || t.is_punct(':'));

    if !punct_between {
        if fw::is_be_like(pl) {
            return PosGuess::Participle;
        }
        // "that" is also a conjunction / relative pronoun ("particles that fall"): no signal.
        if (fw::is_determiner(pl) && pl != "that") || toks[p].kind == crate::text::TokenKind::Possessive {
            return PosGuess::Noun;
        }
        if pl == "not" {
            // "is not clear" -> adjective; "do not check", "must not touch" -> verb.
            let before = prev_word(toks, p).map(|pp| toks[pp].lower.as_str());
            return if before.is_some_and(fw::is_be_like) { PosGuess::Participle } else { PosGuess::Verb };
        }
        if pl == "to" {
            // "to position 2", "go to step 4", "an alternative to oils": "to" is a preposition.
            let next_is_number = next.is_some_and(|j| {
                matches!(toks[j].kind, crate::text::TokenKind::Number | crate::text::TokenKind::Alnum)
            });
            let w = toks[i].lower.as_str();
            let s_form = w.len() > 3 && w.ends_with('s') && !w.ends_with("ss");
            return if next_is_number || s_form { PosGuess::Noun } else { PosGuess::Verb };
        }
        if fw::is_verb_trigger(pl) {
            return PosGuess::Verb;
        }
        if is_preposition(pl, dict) {
            return PosGuess::Noun;
        }
        // The object of an approved verb: "can cause damage", "you use grease". Not for words that
        // are also approved adverbs or prepositions: "goes back", "moves up".
        let prev_senses = dict.lookup(pl);
        let this_senses = dict.lookup(&toks[i].lower);
        let adverbial = this_senses.iter().any(|s| s.approved && matches!(s.pos, Pos::Adv | Pos::Prep));
        // "cause" is also a noun: it is a verb here only after a modal, a subject pronoun or "to".
        let after_verb_trigger = prev_word(toks, p).is_some_and(|pp| fw::is_verb_trigger(&toks[pp].lower));
        let prev_is_verb = !adverbial
            && !prev_senses.is_empty()
            && prev_senses.iter().any(|s| s.pos == Pos::Verb && s.approved)
            && (after_verb_trigger || !prev_senses.iter().any(|s| s.pos != Pos::Verb && s.approved))
            && !fw::is_modal(pl)
            && !fw::is_be_like(pl)
            && !fw::is_have(pl)
            && !matches!(pl, "do" | "does" | "did" | "let" | "make" | "makes" | "made" | "help" | "helps");
        if prev_is_verb && !matches!(next_lower, Some(n) if fw::is_determiner(n) && n != "that") {
            return PosGuess::Noun;
        }
        if is_adjective_only(pl, dict) {
            return PosGuess::Noun;
        }
    }

    // Coordination: "remove and check the valve" / "the cover and test equipment".
    if (pl == "and" || pl == "or" || pl == "then") && depth == 0 {
        if let Some(pp) = prev_word(toks, p) {
            let g = guess_inner(s, pp, dict, depth + 1);
            if g == PosGuess::Verb && next_lower.is_some_and(|n| fw::is_determiner(n) || is_object_pronoun(n)) {
                return PosGuess::Verb;
            }
            if g == PosGuess::Noun && pl != "then" {
                return PosGuess::Noun;
            }
        }
        if pl == "then" && next_lower.is_some_and(|n| fw::is_determiner(n) || is_object_pronoun(n)) {
            return PosGuess::Verb;
        }
    }

    // Subject position: a finite verb follows ("the fuel pump supplies ...", "the pump rotates ...").
    if !fw::is_subject_pronoun(pl)
        && !fw::is_modal(pl)
        && pl != "to"
        && pl != "not"
        && let Some(j) = next
    {
        let n = toks[j].lower.as_str();
        if toks[j].is_wordlike() && is_finite_verb_like(n, dict) && !fw::is_be(n) {
            return PosGuess::Noun;
        }
    }

    // Subject + verb + object: "The operator ensures that ...", "The pump rotates the shaft".
    // The previous word is a noun-like word (not a determiner, preposition, adjective or
    // conjunction) and a determiner, object pronoun or "that" follows.
    let conj = matches!(pl, "and" | "or" | "then" | "but" | "than" | "as");
    let w = toks[i].lower.as_str();
    let finite_form = (w.ends_with('s') && !w.ends_with("ss")) || w.ends_with("ed");
    let adjacent = next.is_some_and(|j| !toks[i + 1..j].iter().any(|t| t.kind == crate::text::TokenKind::Punct));
    let object_follows = adjacent
        && next_lower.is_some_and(|n| is_object_start(n) || is_object_pronoun(n) || (n == "that" && finite_form));
    // The word right after a verb is its object: "make holes that hold", "repair damage".
    let prev_verb_only = {
        let senses = dict.lookup(pl);
        !senses.is_empty() && senses.iter().all(|s| s.pos == Pos::Verb && s.approved)
    };
    if !punct_between
        && !prev_verb_only
        && !conj
        && !fw::is_determiner(pl)
        && !is_preposition(pl, dict)
        && !is_adjective_only(pl, dict)
        && !fw::is_be_like(pl)
        && !fw::is_have(pl)
        && toks[p].is_wordlike()
        && object_follows
    {
        return PosGuess::Verb;
    }

    PosGuess::Unknown
}

/// True if token `i` is the first word of a clause where an imperative can stand.
pub fn is_clause_start(toks: &[Token], i: usize) -> bool {
    let Some(p) = prev_word(toks, i) else {
        return true; // first word of the sentence
    };
    let pl = toks[p].lower.as_str();
    // "Do not check ..." at sentence start.
    if pl == "not" && prev_word(toks, p).is_some_and(|pp| toks[pp].lower == "do" && prev_word(toks, pp).is_none()) {
        return true;
    }
    // After a clause separator, if the sentence starts with a condition word ("If ..., check ...").
    let sep_between = toks[p + 1..i].iter().any(|t| t.is_punct(',') || t.is_punct(';') || t.is_punct(':'));
    if sep_between {
        let first = toks.iter().find(|t| t.is_wordlike()).map(|t| t.lower.as_str());
        if first.is_some_and(|f| fw::is_condition_word(f) || f == "to") {
            return true;
        }
    }
    false
}

pub fn prev_word(toks: &[Token], i: usize) -> Option<usize> {
    (0..i).rev().find(|&j| toks[j].is_wordlike() || is_counted_nonword(&toks[j]))
}

pub fn next_word(toks: &[Token], i: usize) -> Option<usize> {
    (i + 1..toks.len()).find(|&j| toks[j].is_wordlike() || is_counted_nonword(&toks[j]))
}

/// Non-word tokens that occupy a word slot (numbers, abbreviations, quoted text...).
fn is_counted_nonword(t: &Token) -> bool {
    use crate::text::TokenKind::*;
    matches!(t.kind, Number | Alnum | Abbrev | Quoted | Possessive)
}

/// Words that open an object noun phrase (no ordinals or quantity words: "damage first").
fn is_object_start(w: &str) -> bool {
    matches!(
        w,
        "the"
            | "a"
            | "an"
            | "this"
            | "these"
            | "those"
            | "each"
            | "all"
            | "its"
            | "your"
            | "their"
            | "our"
            | "some"
            | "every"
            | "another"
            | "no"
    )
}

fn is_object_pronoun(w: &str) -> bool {
    matches!(w, "it" | "them" | "you" | "us" | "something" | "all")
}

fn is_preposition(w: &str, dict: &Dictionary) -> bool {
    if w == "to" {
        return false;
    }
    fw::is_preposition(w) || dict.lookup(w).iter().any(|s| s.pos == Pos::Prep && s.approved)
}

fn is_adjective_only(w: &str, dict: &Dictionary) -> bool {
    let senses = dict.lookup(w);
    !senses.is_empty() && senses.iter().all(|s| s.pos == Pos::Adj)
}

/// Third-person/past finite verb forms ("flows", "opens", "stopped") of dictionary verbs.
fn is_finite_verb_like(w: &str, dict: &Dictionary) -> bool {
    use super::dictionary::Form::*;
    dict.lookup(w).iter().any(|s| s.pos == Pos::Verb && matches!(s.form, ThirdSg | Past | PastOrPastPart))
        || fw::is_modal(w)
        || fw::is_be(w)
}
