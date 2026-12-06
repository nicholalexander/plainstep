//! Word-level dictionary checks. One pass, several rule IDs, because they share the analysis:
//!   STE-1.1  not-approved words (error) and unknown words (warning by default)
//!            a one-word term-list entry for a dictionary word hides it only with a meaning
//!            (see `term_status` and `overruled_term`)
//!   STE-1.2  approved word used as a part of speech it is not approved for
//!   STE-1.4  unlisted comparative / superlative of an approved adjective
//!   STE-1.7  technical noun (term list) used as a verb
//!   STE-1.13 technical verb (term list) used as a noun
//!   STE-3.1  unlisted verb form of an approved verb
//!   STE-3.5  -ing form of a verb

use super::{Ctx, Rule};
use crate::diagnostic::{Diagnostic, RuleId, Severity, Span};
use crate::lexicon::function_words as fw;
use crate::lexicon::pos::{self, PosGuess};
use crate::lexicon::{Dictionary, Entry, Form, Pos, Sense, TermKind, TermList};
use crate::source::BlockKind;
use crate::text::{Sentence, Token, TokenKind};

pub struct Lexical;

const IDS: &[RuleId] = &["STE-1.1", "STE-1.2", "STE-1.4", "STE-1.7", "STE-1.13", "STE-3.1", "STE-3.5"];

/// Prefixes that may stand alone in hyphenated words ("sub-assembly", "non-metallic").
const PREFIXES: &[&str] = &[
    "sub", "non", "pre", "re", "co", "multi", "semi", "anti", "self", "counter", "post", "inter", "micro", "mini",
    "bi", "tri", "mid", "pro",
];

impl Rule for Lexical {
    fn ids(&self) -> &'static [RuleId] {
        IDS
    }

    fn check_sentence(&self, s: &Sentence, ctx: &Ctx, out: &mut Vec<Diagnostic>) {
        let toks = &s.tokens;
        let all_caps = is_all_caps_sentence(s);
        let mut i = 0;
        while i < toks.len() {
            // A project term can start with an acronym or an identifier: "USB port", "A320 manual".
            if matches!(toks[i].kind, TokenKind::Abbrev | TokenKind::Alnum) {
                let run = word_run(toks, i, 6);
                let words: Vec<&str> = run.iter().map(|&j| toks[j].lower.as_str()).collect();
                if let Some((n, _)) = ctx.terms.multiword_at(&words) {
                    i = run[n - 1] + 1;
                    continue;
                }
            }
            if !toks[i].is_wordlike() || toks[i].kind == TokenKind::Contraction || is_optional_plural(&toks[i], ctx.src)
            {
                i += 1;
                continue;
            }
            let run = word_run(toks, i, 6);
            let words: Vec<&str> = run.iter().map(|&j| toks[j].lower.as_str()).collect();

            // Project multi-word terms first ("torque wrench").
            if let Some((n, _)) = ctx.terms.multiword_at(&words) {
                i = run[n - 1] + 1;
                continue;
            }
            // Dictionary multi-word entries ("make sure", "have to"), also with an inflected first word.
            if let Some((n, senses)) = multiword(ctx.dict, &words) {
                // After a determiner the words are a noun phrase, not the multi-word entry:
                // "the rear of the trailer", "the switch on the wall".
                let after_det = pos::prev_word(toks, i)
                    .is_some_and(|p| fw::is_determiner(&toks[p].lower) || toks[p].kind == TokenKind::Possessive);
                if !after_det {
                    if !senses.iter().any(|s| s.approved) {
                        let span = toks[run[0]].span.join(toks[run[n - 1]].span);
                        let phrase = words[..n].join(" ");
                        let mut d = not_approved(ctx, span, &phrase, None, &senses);
                        // Every word approved on its own ("turn" + "on"): the literal reading
                        // ("the nuts turn on the sleeves") is possible, so only warn. Same for a
                        // verb entry in a non-verbal position ("the cancel switch on the panel").
                        let literal = words[..n].iter().all(|w| ctx.dict.lookup(w).iter().any(|s| s.approved));
                        let verb_entry = senses.iter().all(|s| s.pos == Pos::Verb);
                        if literal || (verb_entry && !verbal_use(s, i, ctx)) {
                            d.severity = d.severity.min(Severity::Warning);
                            d.message
                                .push_str(" (If the words have their literal approved meanings here, ignore this.)");
                        }
                        out.push(d);
                    }
                    i = run[n - 1] + 1;
                    continue;
                }
            }
            self.check_word(s, i, ctx, all_caps, out);
            i += 1;
        }
    }
}

impl Lexical {
    fn check_word(&self, s: &Sentence, i: usize, ctx: &Ctx, all_caps: bool, out: &mut Vec<Diagnostic>) {
        let t = &s.tokens[i];
        // A hyphenated dictionary headword ("air-dry", "safety-wire") is analysed as one word.
        if t.kind == TokenKind::Hyphenated && ctx.dict.lookup(&t.lower).is_empty() {
            return self.check_hyphenated(t, ctx, out);
        }
        let w = t.lower.as_str();
        // Spelled numbers are not vocabulary, unless the dictionary lists them ("zero (v)").
        if (fw::is_number_word(w) && ctx.dict.lookup(w).is_empty()) || !w.chars().any(char::is_alphabetic) {
            return;
        }
        // Mid-sentence capitalised words are proper nouns (rule 8.6.7), unless --strict.
        let first = pos::prev_word(&s.tokens, i).is_none();
        if !ctx.cfg.strict && !all_caps && !first && t.is_capitalized() {
            return;
        }

        // A single-word term-list entry does not override the dictionary: the dictionary's verdict
        // on the word, in the entry's part of speech, comes first. STE itself permits a
        // not-approved word as a technical noun or verb in some contexts (rules 1.6 and 1.12), and
        // an approved verb as a technical verb with a field meaning (rule 1.12). But a term list
        // applies to every use of the word, also its general meaning. So plainstep accepts such a
        // word inside a multi-word entry, or when the entry declares its meaning. Then each use
        // is a review point (`plainstep review`): is this use the term?
        let mut term_note: Option<String> = None;
        if let Some(kind) = ctx.terms.get(w) {
            let entry = ctx.terms.entry_for(w).unwrap_or_else(|| w.to_string());
            let mut status = term_status(ctx.dict, w, kind);
            if ctx.terms.meaning_for(&entry).is_some() {
                status = TermStatus::Free;
            }
            match status {
                TermStatus::Free => {
                    let before = out.len();
                    check_term_usage(s, i, kind, ctx, out);
                    // A technical noun used as a verb ("Fuel the aircraft." with "fuel" as a TN):
                    // if the dictionary does not approve the verb, the dictionary finding applies too.
                    let used_as_verb = out[before..].iter().any(|d| d.rule == "STE-1.7");
                    let senses = ctx.dict.analyze(w).senses;
                    let verbs = senses.iter().filter(|s| s.pos == Pos::Verb);
                    if used_as_verb && verbs.clone().next().is_some() && !verbs.clone().any(|s| s.approved) {
                        self.check_dictionary_word(s, i, ctx, out);
                    }
                    return;
                }
                TermStatus::Approved(sense) => out.push(approved_term(ctx, t, &entry, sense)),
                TermStatus::NotApproved => {
                    let (what, rule, example) = if kind == TermKind::Verb {
                        (
                            "technical verb",
                            "1.12",
                            "'The scanner detects metal objects', not 'If you detect broken wires'",
                        )
                    } else {
                        ("technical noun", "1.6", "'the base of the triangle', not 'the base of the unit'")
                    };
                    term_note = Some(format!(
                        " '{entry}' is in your term list, but the STE dictionary does not approve it. STE permits a not-approved word as a {what} only where it names a concept of your field (rule {rule}: {example}). A term list cannot see that difference, so plainstep does not accept a one-word entry for a not-approved word without a meaning. Rewrite the sentence, or list the multi-word term that your field uses. {GIVE_MEANING}"
                    ));
                }
            }
        }
        // Same analysis as without the term list. For a not-approved entry, the finding for this
        // word also says that the term list does not change the result.
        let before = out.len();
        self.check_dictionary_word(s, i, ctx, out);
        if let Some(note) = term_note {
            for d in out[before..].iter_mut().filter(|d| d.span == t.span) {
                d.message.push_str(&note);
            }
        }
    }

    fn check_dictionary_word(&self, s: &Sentence, i: usize, ctx: &Ctx, out: &mut Vec<Diagnostic>) {
        let t = &s.tokens[i];
        let w = t.lower.as_str();
        let a = ctx.dict.analyze(w);
        if a.is_unknown() {
            out.push(unknown(ctx, t));
            return;
        }

        if a.derived
            && a.senses.iter().all(|s| matches!(s.form, Form::Comparative | Form::Superlative))
            && !a.senses.iter().any(|s| s.approved && matches!(s.pos, Pos::Adj | Pos::Adv))
        {
            // "damper", "reverser": an -er noun, not a comparative of DAMP/REVERSE.
            out.push(unknown(ctx, t));
            return;
        }
        let senses = with_self_tn(ctx.dict, &a.senses, a.derived);
        let verdicts: Vec<(Sense, Verdict)> = senses.iter().map(|&s| (s, verdict(ctx.dict, s, a.derived))).collect();
        let allowed: Vec<&Sense> = verdicts.iter().filter(|(_, v)| *v == Verdict::Allowed).map(|(s, _)| s).collect();
        let bad: Vec<&(Sense, Verdict)> = verdicts.iter().filter(|(_, v)| *v != Verdict::Allowed).collect();

        if bad.is_empty() {
            // Approved word, but used at a clause start in front of an object although it has no verb sense:
            // "Water the plants." (rule 1.2, warning only).
            // Only content words: "If the ...", "When the ..." are conjunctions, not verbs.
            let content = allowed.iter().all(|s| matches!(s.pos, Pos::Noun | Pos::Adj));
            if content && !allowed.iter().any(|s| s.pos == Pos::Verb) && strong_verb_position(s, i) {
                let pos_list = pos_names(allowed.iter().map(|s| s.pos));
                out.push(Diagnostic::new(
                    "STE-1.2",
                    ctx.severity("STE-1.2", Severity::Warning),
                    t.span,
                    format!("'{}' is approved only as {pos_list}. Do not use it as a verb.", t.text),
                ));
            }
            return;
        }
        if allowed.is_empty() {
            // Technical-noun candidates (rules 1.5, 3.5): the word is in the dictionary only as a
            // not-approved verb ("fuel (v)", "switch (v)") or is an -ing form ("cleaning"), in a
            // noun-capable form, and the context is not verbal ("the fuel pump", "a cleaning agent").
            let verb_only = bad.iter().all(|(s, _)| s.pos == Pos::Verb);
            let noun_form =
                bad.iter().all(|(s, _)| matches!(s.form, Form::Base | Form::ThirdSg | Form::Plural | Form::Ing));
            if verb_only && noun_form && !verbal_use(s, i, ctx) {
                let ing = bad.iter().any(|(s, _)| s.form == Form::Ing);
                if let Some(d) = tn_candidate(s, ctx, t, &bad, ing) {
                    out.push(d);
                }
                return;
            }
            return report_bad(s, i, ctx, &bad, a.derived, out);
        }

        // Mixed: decide from context.
        // Preposition vs conjunction ("as a noun" vs "as the valve opens"): a conjunction starts a
        // clause, so a finite verb follows before the next punctuation mark.
        let pos_set = |v: &[&Sense]| v.iter().map(|s| s.pos).collect::<Vec<_>>();
        let allowed_pos = pos_set(&allowed);
        let bad_senses: Vec<&Sense> = bad.iter().map(|(s, _)| s).collect();
        let bad_pos = pos_set(&bad_senses);
        let prep_conj = |a: &[Pos], b: &[Pos]| {
            a.iter().all(|p| matches!(p, Pos::Prep | Pos::Conj | Pos::Adv))
                && b.iter().all(|p| matches!(p, Pos::Prep | Pos::Conj | Pos::Adv))
        };
        if prep_conj(&allowed_pos, &bad_pos) {
            let as_conj = clause_follows(s, i, ctx);
            let chosen = if as_conj { Pos::Conj } else { Pos::Prep };
            if allowed_pos.contains(&chosen) || !bad_pos.contains(&chosen) {
                return;
            }
            let (sense, _) = bad.iter().find(|(s, _)| s.pos == chosen).copied().expect("chosen in bad");
            let entry = ctx.dict.entry(sense.entry);
            let mut d = Diagnostic::new(
                "STE-1.2",
                ctx.severity("STE-1.2", Severity::Warning),
                t.span,
                format!(
                    "'{}' starts a clause here ({}), but it is approved only as {}.{}",
                    t.text,
                    pos_name(chosen),
                    pos_names(allowed_pos.iter().copied()),
                    alt_sentence(entry)
                ),
            );
            d.suggestions = alternatives(entry);
            out.push(d);
            return;
        }
        let g = pos::guess(s, i, ctx.dict);
        if allowed.iter().any(|s| matches_guess(s, g)) {
            return;
        }
        let matching_bad: Vec<&(Sense, Verdict)> = bad.iter().copied().filter(|(s, _)| matches_guess(s, g)).collect();
        let approved_as = pos_names(allowed.iter().map(|s| s.pos));
        if !matching_bad.is_empty() {
            // Context selects a not-approved sense.
            let (sense, v) = matching_bad[0];
            if *v == Verdict::NotApproved {
                let entry = ctx.dict.entry(sense.entry);
                let mut d = Diagnostic::new(
                    "STE-1.2",
                    ctx.severity("STE-1.2", Severity::Error),
                    t.span,
                    format!(
                        "'{}' is not approved as {} here. It is approved only as {approved_as}.{}",
                        t.text,
                        pos_name(sense.pos),
                        alt_sentence(entry)
                    ),
                );
                d.suggestions = alternatives(entry);
                out.push(d);
            } else {
                report_bad(s, i, ctx, &matching_bad, a.derived, out);
            }
            return;
        }
        // Context says noun, but the dictionary has no noun sense ("add a light"): the noun is a
        // possible technical noun (rule 1.5), like a word that is not in the dictionary.
        let content_word = senses.iter().all(|s| matches!(s.pos, Pos::Adj | Pos::Verb));
        if g == PosGuess::Noun && content_word && !senses.iter().any(|s| s.pos == Pos::Noun) {
            let sev = ctx.cfg.rule("STE-1.1").and_then(|r| r.unknown_severity).unwrap_or(Severity::Warning);
            out.push(Diagnostic::new(
                "STE-1.1",
                sev,
                t.span,
                format!(
                    "'{}' is not in the STE dictionary as a noun (it is approved only as {approved_as}). If it is a technical noun here, add it to the term list (rule 1.5).",
                    t.text
                ),
            ));
            return;
        }
        // Context does not decide.
        let bad_pos = pos_names(bad.iter().map(|(s, _)| s.pos));
        let mut d = Diagnostic::new(
            "STE-1.2",
            // Context does not decide (usually a noun compound: "code blocks"), so only inform.
            Severity::Info,
            t.span,
            format!(
                "'{}' is approved only as {approved_as}, not as {bad_pos}. Make sure that you use it as {approved_as}.",
                t.text
            ),
        );
        if let Some((sense, _)) = bad.iter().find(|(_, v)| *v == Verdict::NotApproved) {
            d.suggestions = alternatives(ctx.dict.entry(sense.entry));
        }
        out.push(d);
    }

    fn check_hyphenated(&self, t: &Token, ctx: &Ctx, out: &mut Vec<Diagnostic>) {
        if (ctx.terms.get(&t.lower).is_some() || !ctx.dict.lookup(&t.lower).is_empty())
            && (ctx.dict.lookup(&t.lower).iter().any(|s| s.approved) || ctx.terms.get(&t.lower).is_some())
        {
            return;
        }
        let mut unknown_parts = Vec::new();
        let original: Vec<&str> = t.text.split('-').filter(|p| !p.is_empty()).collect();
        let mixed_case = t.text.chars().any(char::is_lowercase);
        for (k, part) in t.hyphen_parts().into_iter().enumerate() {
            // "non-STE", "AC-powered": an ALL-CAPS part in a mixed-case word is an acronym.
            let acronym = mixed_case
                && original.get(k).is_some_and(|o| {
                    let n = o.chars().count();
                    (2..=6).contains(&n) && o.chars().all(|c| c.is_ascii_uppercase() || c.is_ascii_digit())
                });
            if acronym {
                continue;
            }
            if fw::is_number_word(part)
                || !part.chars().any(char::is_alphabetic)
                || part.chars().count() == 1
                || PREFIXES.contains(&part)
                // A not-approved part stays a finding, also when the part alone is a term-list entry.
                // A meaning makes the entry accepted (rules 1.6, 1.12).
                || ctx.terms.get(part).is_some_and(|k| {
                    term_status(ctx.dict, part, k) != TermStatus::NotApproved
                        || ctx.terms.entry_for(part).is_some_and(|e| ctx.terms.meaning_for(&e).is_some())
                })
                || matches!(part, "and" | "or" | "to" | "by" | "in" | "off" | "on" | "out" | "up")
            {
                continue;
            }
            let a = ctx.dict.analyze(part);
            if a.is_unknown() {
                unknown_parts.push(part.to_string());
                continue;
            }
            let any_allowed = a.senses.iter().any(|&s| verdict(ctx.dict, s, a.derived) == Verdict::Allowed);
            if !any_allowed {
                // Hyphenated groups are usually technical nouns ("heat-resistant coating"), so a
                // not-approved part is a warning: rewrite it, or add the whole term to the term list.
                let senses: Vec<Sense> = a.senses.iter().copied().collect();
                let mut d = not_approved(ctx, t.span, part, None, &senses);
                d.severity = d.severity.min(Severity::Warning);
                d.message = format!(
                    "'{part}' in '{}': {} If '{}' is a technical noun, add it to the term list.",
                    t.text, d.message, t.text
                );
                out.push(d);
            }
        }
        if !unknown_parts.is_empty() {
            let mut d = unknown(ctx, t);
            d.message = format!(
                "'{}' contains words that are not in the STE dictionary ({}). If it is a technical noun, add it to the term list (rule 1.5).",
                t.text,
                unknown_parts.join(", ")
            );
            out.push(d);
        }
    }
}

/// The sentence that the STE-1.1 findings for a one-word entry add: how to declare a deliberate,
/// context-bound use of a dictionary word (rules 1.6, 1.12).
const GIVE_MEANING: &str =
    "To use it as a term of your field, give the entry a meaning: `charge<TAB>TV<TAB>to bill a payment card`.";

/// A single-word term-list entry that overrules the dictionary with a meaning.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct OverruledTerm {
    /// The entry ("backup" for a use of "backups").
    pub entry: String,
    pub kind: TermKind,
    /// The meaning that the entry declares.
    pub meaning: String,
    /// The dictionary status of the word: `Approved` or `NotApproved`, never `Free`.
    pub status: TermStatus,
    /// For a not-approved word: the dictionary's alternatives ("EMERGENCY (n)").
    pub alternatives: Vec<String>,
}

/// The entry that a use of the word `lower` matches, if it is a single-word entry for a word that
/// the dictionary has in the entry's part of speech, and the entry has a meaning. Lint accepts
/// such a use; review asks about it.
pub fn overruled_term(dict: &Dictionary, terms: &TermList, lower: &str) -> Option<OverruledTerm> {
    let kind = terms.get(lower)?;
    let entry = terms.entry_for(lower)?;
    let meaning = terms.meaning_for(&entry)?.to_string();
    let status = term_status(dict, lower, kind);
    let mut alts: Vec<String> = Vec::new();
    match status {
        TermStatus::Free => return None,
        TermStatus::Approved(_) => {}
        TermStatus::NotApproved => {
            let pos = if kind == TermKind::Verb { Pos::Verb } else { Pos::Noun };
            for s in dict.analyze(lower).senses.iter().filter(|s| s.pos == pos && !s.approved) {
                for a in alternatives(dict.entry(s.entry)) {
                    if !alts.contains(&a) {
                        alts.push(a);
                    }
                }
            }
        }
    }
    Some(OverruledTerm { entry, kind, meaning, status, alternatives: alts })
}

/// What the dictionary says about a single-word term-list entry, in the entry's part of speech
/// (noun for a TN, verb for a TV).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum TermStatus {
    /// The dictionary does not have the word in that part of speech, or it names the word as a
    /// technical noun itself ("cover (v)": use COVER (TN)). The entry is a correct term.
    Free,
    /// The dictionary approves the word in that part of speech. The entry gives an approved word
    /// a second meaning. The sense is the approved one.
    Approved(Sense),
    /// The dictionary has the word in that part of speech only as a not-approved word. The entry
    /// does not make it approved: STE permits it as a technical noun or verb only in some contexts
    /// (rules 1.6, 1.12). A multi-word entry can contain it, and an entry with a meaning declares
    /// that context (see `overruled_term`).
    NotApproved,
}

/// The dictionary status of the word `lower` (a term-list entry or an inflected use of one)
/// as a technical noun or technical verb.
pub fn term_status(dict: &Dictionary, lower: &str, kind: TermKind) -> TermStatus {
    let pos = if kind == TermKind::Verb { Pos::Verb } else { Pos::Noun };
    let a = dict.analyze(lower);
    // The same senses as for a word that is not in the term list, with the dictionary's own
    // technical-noun uses ("support (v)": use SUPPORT (TN)).
    let senses = with_self_tn(dict, &a.senses, a.derived);
    let matching: Vec<&Sense> = senses.iter().filter(|s| s.pos == pos).collect();
    if matching.is_empty() {
        return TermStatus::Free;
    }
    if !matching.iter().any(|s| s.approved) {
        // The dictionary's own note can make the word a term: "failure ... is a technical noun",
        // "comply ... Refer to rule 1.12".
        if matching.iter().all(|s| note_allows_term(dict.entry(s.entry), kind)) {
            return TermStatus::Free;
        }
        return TermStatus::NotApproved;
    }
    // An approved sense that the dictionary lists (not only the synthetic technical noun).
    match matching.iter().find(|s| s.approved && a.senses.contains(s)) {
        Some(s) => TermStatus::Approved(**s),
        None => TermStatus::Free,
    }
}

/// Does the dictionary note of a not-approved entry say that the word itself can be a technical
/// noun (TN) or a technical verb (TV)? "Part of a technical noun" is not enough: rule 1.6 already
/// permits that, in multi-word entries.
fn note_allows_term(e: &Entry, kind: TermKind) -> bool {
    let note = e.note.to_lowercase();
    match kind {
        TermKind::Noun => note.contains("is a technical noun") || note.contains("be a technical noun"),
        TermKind::Verb => note.contains("rule 1.12") || note.contains("technical verb"),
    }
}

/// Warning for a term-list entry that gives an approved word a second meaning (rule 1.1:
/// one word, one meaning).
fn approved_term(ctx: &Ctx, t: &Token, entry: &str, sense: Sense) -> Diagnostic {
    let meaning = &ctx.dict.entry(sense.entry).meaning;
    let with = if meaning.is_empty() { String::new() } else { format!(" with the meaning '{meaning}'") };
    Diagnostic::new(
        "STE-1.1",
        ctx.severity("STE-1.1", Severity::Error).min(Severity::Warning),
        t.span,
        format!(
            "'{entry}' is an approved STE word{with}. A term-list entry gives it a second meaning. Remove the entry, or use the word only with its approved meaning. {GIVE_MEANING}"
        ),
    )
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Verdict {
    Allowed,
    NotApproved,
    /// Approved lemma, but this form is not listed: the rule that it breaks.
    BadForm(RuleId),
}

fn verdict(dict: &Dictionary, s: Sense, derived: bool) -> Verdict {
    let entry = dict.entry(s.entry);
    let _ = entry;
    if !s.approved {
        return Verdict::NotApproved;
    }
    if !derived {
        return Verdict::Allowed;
    }
    match (s.pos, s.form) {
        (Pos::Noun, Form::Plural) => Verdict::Allowed,
        (Pos::Verb, Form::Ing) => Verdict::BadForm("STE-3.5"),
        (Pos::Verb, _) => Verdict::BadForm("STE-3.1"),
        (Pos::Adj, Form::Comparative | Form::Superlative) => Verdict::BadForm("STE-1.4"),
        (Pos::Adv, Form::Comparative | Form::Superlative) => Verdict::BadForm("STE-1.4"),
        _ => Verdict::NotApproved,
    }
}

/// "cover (v)" lists "COVER (TN)" as an alternative: the noun use of the same word is a
/// technical noun and is allowed. Add a synthetic approved noun sense for it.
fn with_self_tn(dict: &Dictionary, senses: &[Sense], derived: bool) -> Vec<Sense> {
    let mut out: Vec<Sense> = senses.to_vec();
    for s in senses {
        if s.approved || s.pos == Pos::Noun {
            continue;
        }
        let e = dict.entry(s.entry);
        let self_tn = e.alternatives.iter().any(|a| {
            let last_word = a.word.rsplit(|c: char| !c.is_alphanumeric() && c != '-').find(|w| !w.is_empty());
            // "COVER (TN)", and "(WITH A FILE" + TN when nested brackets split the alternative.
            (a.pos == "TN" && last_word.is_some_and(|w| w.eq_ignore_ascii_case(&e.headword)))
                || mentions_as_tn(&a.word, &e.headword)
        });
        let form = match (derived, s.form) {
            (false, _) => Form::Base,
            (true, Form::ThirdSg | Form::Plural) => Form::Plural,
            _ => continue,
        };
        if self_tn && !out.iter().any(|x| x.approved && x.pos == Pos::Noun) {
            out.push(Sense { entry: s.entry, pos: Pos::Noun, approved: true, form });
        }
    }
    out
}

/// "ATTACH (WITH A BOLT [TN] OR BOLTS [TN])": the alternative's context names the headword as a TN.
fn mentions_as_tn(alt: &str, headword: &str) -> bool {
    let up = alt.to_uppercase();
    let h = headword.to_uppercase();
    [format!("{h} [TN]"), format!("{h}S [TN]"), format!("{h}ES [TN]"), format!("{h} (TN)"), format!("{h}S (TN)")]
        .iter()
        .any(|pat| up.match_indices(pat.as_str()).any(|(i, _)| i == 0 || !up.as_bytes()[i - 1].is_ascii_alphabetic()))
}

/// Does a clause (with a finite verb) follow token `i` before the next punctuation mark?
fn clause_follows(s: &Sentence, i: usize, ctx: &Ctx) -> bool {
    for t in s.tokens[i + 1..].iter().take_while(|t| t.kind != TokenKind::Punct) {
        if !t.is_wordlike() {
            continue;
        }
        let w = t.lower.as_str();
        if fw::is_be(w) || fw::is_modal(w) || fw::is_have(w) {
            return true;
        }
        let finite = ctx
            .dict
            .lookup(w)
            .iter()
            .any(|s| s.pos == Pos::Verb && matches!(s.form, Form::ThirdSg | Form::Past | Form::PastOrPastPart));
        if finite {
            return true;
        }
    }
    false
}

/// Is the word at `i` used as a verb (as opposed to a noun, or a word inside a technical noun)?
fn verbal_use(s: &Sentence, i: usize, ctx: &Ctx) -> bool {
    let toks = &s.tokens;
    let g = pos::guess(s, i, ctx.dict);
    let w = toks[i].lower.as_str();
    // After be/become/stay only a participle (-ed) is verbal; "is fuel leakage" is a noun.
    let participle_form = w.ends_with("ed") || w.ends_with("en");
    if g == PosGuess::Verb || (g == PosGuess::Participle && participle_form) {
        return true;
    }
    let next = pos::next_word(toks, i).map(|j| toks[j].lower.as_str());
    let next_obj = next.is_some_and(|n| (fw::is_determiner(n) && n != "same") || matches!(n, "it" | "them" | "you"));
    if !toks[i].lower.ends_with("ing") {
        return strong_verb_position(s, i);
    }
    // -ing: an object follows ("before installing the unit", "agents containing solvents"), or a
    // plural subject precedes ("mechanics wearing gloves").
    if next_obj {
        return true;
    }
    let prev = pos::prev_word(toks, i).map(|p| toks[p].lower.as_str());
    let prev_det = prev.is_some_and(|p| fw::is_determiner(p) || fw::is_preposition(p));
    let followed = next.is_some_and(|n| !fw::is_be(n) && !fw::is_modal(n));
    !prev_det
        && followed
        && prev.is_some_and(|p| p.len() > 3 && p.ends_with('s') && !p.ends_with("ss") && !fw::is_be(p))
}

fn tn_candidate(s: &Sentence, ctx: &Ctx, t: &Token, bad: &[&(Sense, Verdict)], ing: bool) -> Option<Diagnostic> {
    if ing {
        if s.block == BlockKind::Heading {
            return None;
        }
        return Some(Diagnostic::new(
            "STE-3.5",
            ctx.severity("STE-3.5", Severity::Warning).min(Severity::Warning),
            t.span,
            format!(
                "'{}' is an -ing form. Keep -ing forms for technical nouns and their modifiers; if this is one, add it to the term list (rule 3.5).",
                t.text
            ),
        ));
    }
    let entry = ctx.dict.entry(bad[0].0.entry);
    let sev = ctx.cfg.rule("STE-1.1").and_then(|r| r.unknown_severity).unwrap_or(Severity::Warning);
    let mut d = Diagnostic::new(
        "STE-1.1",
        sev,
        t.span,
        format!(
            "'{}' is not approved as a verb{}. If it is a technical noun here, add it to the term list (rule 1.5).",
            t.text,
            match alternatives(entry).as_slice() {
                [] => String::new(),
                a => format!(" (use {})", a.join(", ")),
            }
        ),
    );
    d.suggestions = alternatives(entry);
    Some(d)
}

fn report_bad(s: &Sentence, i: usize, ctx: &Ctx, bad: &[&(Sense, Verdict)], derived: bool, out: &mut Vec<Diagnostic>) {
    let t = &s.tokens[i];
    // Prefer a form problem with an approved lemma over "not approved".
    if let Some((sense, Verdict::BadForm(rule))) = bad.iter().copied().find(|(_, v)| matches!(v, Verdict::BadForm(_))) {
        let entry = ctx.dict.entry(sense.entry);
        let forms = approved_forms(entry);
        let (msg, sugg): (String, Vec<String>) = match *rule {
            "STE-3.5" => {
                // be + -ing is reported by STE-3.2 (progressive); headings may use -ing (rule 3.5).
                let prev_be = pos::prev_word(&s.tokens, i).is_some_and(|p| fw::is_be(&s.tokens[p].lower));
                if prev_be || s.block == BlockKind::Heading {
                    return;
                }
                (
                    format!(
                        "'{}' is an -ing form of {}. -ing forms are permitted only in technical nouns (rule 3.5). Approved forms: {forms}.",
                        t.text,
                        entry.display()
                    ),
                    vec![],
                )
            }
            "STE-3.1" => (
                format!("'{}' is not an approved form of {}. Approved forms: {forms}.", t.text, entry.display()),
                vec![],
            ),
            _ => (
                format!("'{}' is not an approved form of {}. Approved forms: {forms}.", t.text, entry.display()),
                vec![],
            ),
        };
        let mut d = Diagnostic::new(rule, ctx.severity(rule, Severity::Error), t.span, msg);
        d.suggestions = sugg;
        out.push(d);
        return;
    }
    let senses: Vec<Sense> = bad.iter().map(|(s, _)| *s).collect();
    let lemma = if derived { Some(ctx.dict.entry(senses[0].entry).headword.as_str()) } else { None };
    out.push(not_approved(ctx, t.span, &t.text, lemma, &senses));
}

fn not_approved(ctx: &Ctx, span: Span, word: &str, lemma: Option<&str>, senses: &[Sense]) -> Diagnostic {
    let mut entries: Vec<&Entry> = Vec::new();
    for s in senses {
        let e = ctx.dict.entry(s.entry);
        if !entries.iter().any(|x| std::ptr::eq(*x, e)) {
            entries.push(e);
        }
    }
    let mut sugg: Vec<String> = Vec::new();
    for e in &entries {
        for a in alternatives(e) {
            if !sugg.contains(&a) {
                sugg.push(a);
            }
        }
    }
    let what = match lemma {
        Some(l) if !l.eq_ignore_ascii_case(word) => format!("'{word}' (a form of '{l}')"),
        _ => format!("'{word}'"),
    };
    let tail = if sugg.is_empty() { String::new() } else { format!(" Use: {}.", sugg.join(", ")) };
    let mut d = Diagnostic::new(
        "STE-1.1",
        ctx.severity("STE-1.1", Severity::Error),
        span,
        format!("{what} is not approved in STE.{tail}"),
    );
    d.suggestions = sugg;
    d
}

fn unknown(ctx: &Ctx, t: &Token) -> Diagnostic {
    let sev = ctx.cfg.rule("STE-1.1").and_then(|r| r.unknown_severity).unwrap_or(Severity::Warning);
    Diagnostic::new(
        "STE-1.1",
        sev,
        t.span,
        format!(
            "'{}' is not in the STE dictionary. If it is a technical noun or technical verb, add it to the term list (rules 1.5, 1.12).",
            t.text
        ),
    )
}

fn check_term_usage(s: &Sentence, i: usize, kind: TermKind, ctx: &Ctx, out: &mut Vec<Diagnostic>) {
    let t = &s.tokens[i];
    match kind {
        TermKind::Noun
            if s.block != BlockKind::Heading && (strong_verb_position(s, i) || imperative_position(s, i, ctx)) =>
        {
            out.push(Diagnostic::new(
                "STE-1.7",
                ctx.severity("STE-1.7", Severity::Warning),
                t.span,
                format!("'{}' is a technical noun. Use it only as a noun, not as a verb.", t.text),
            ))
        }
        TermKind::Verb if pos::guess(s, i, ctx.dict) == PosGuess::Noun => {
            let prev_det = pos::prev_word(&s.tokens, i).is_some_and(|p| fw::is_determiner(&s.tokens[p].lower));
            if prev_det {
                out.push(Diagnostic::new(
                    "STE-1.13",
                    ctx.severity("STE-1.13", Severity::Warning),
                    t.span,
                    format!("'{}' is a technical verb. Use it only as a verb, not as a noun.", t.text),
                ));
            }
        }
        _ => {}
    }
}

/// Instruction start ("Hose the floor.", "Do not crate fragile parts.", "..., then pump oil")
/// with a word after it and no finite verb later in the clause ("Pump pressure is high" is a noun).
fn imperative_position(s: &Sentence, i: usize, ctx: &Ctx) -> bool {
    let toks = &s.tokens;
    let after_then = pos::prev_word(toks, i).is_some_and(|p| toks[p].lower == "then");
    if !(pos::is_clause_start(toks, i) || after_then) {
        return false;
    }
    let Some(j) = pos::next_word(toks, i) else { return false };
    if !toks[j].is_wordlike() || toks[i + 1..j].iter().any(|t| t.kind == TokenKind::Punct) {
        return false;
    }
    // Scan the rest of the clause (to the next comma) for a finite verb.
    for t in toks[j..].iter().take_while(|t| !t.is_punct(',') && !t.is_punct(';')) {
        if !t.is_wordlike() {
            continue;
        }
        let w = t.lower.as_str();
        if fw::is_be(w) || fw::is_modal(w) || fw::is_have(w) {
            return false;
        }
        let finite = ctx
            .dict
            .lookup(w)
            .iter()
            .any(|s| s.pos == Pos::Verb && matches!(s.form, Form::ThirdSg | Form::Past | Form::PastOrPastPart));
        if finite {
            return false;
        }
    }
    true
}

/// Clause start followed by a determiner/object, or after a modal + determiner follows: clearly a verb.
fn strong_verb_position(s: &Sentence, i: usize) -> bool {
    let toks = &s.tokens;
    let next_det =
        pos::next_word(toks, i).is_some_and(|j| fw::is_determiner(&toks[j].lower) && toks[j].lower != "that");
    if !next_det {
        return false;
    }
    if pos::is_clause_start(toks, i) {
        return true;
    }
    pos::prev_word(toks, i).is_some_and(|p| {
        let pl = toks[p].lower.as_str();
        let between_punct = toks[p + 1..i].iter().any(|t| t.kind == TokenKind::Punct);
        !between_punct && (fw::is_modal(pl) || pl == "not" || matches!(pl, "you" | "we" | "they"))
    })
}

fn matches_guess(s: &Sense, g: PosGuess) -> bool {
    match g {
        PosGuess::Verb => s.pos == Pos::Verb,
        PosGuess::Noun => s.pos == Pos::Noun,
        PosGuess::Participle => {
            s.pos == Pos::Adj || (s.pos == Pos::Verb && matches!(s.form, Form::PastPart | Form::PastOrPastPart))
        }
        PosGuess::Unknown => false,
    }
}

/// Multi-word dictionary entry at the start of `words`, also trying the base form of an
/// inflected first word ("makes sure" -> "make sure").
fn multiword(dict: &Dictionary, words: &[&str]) -> Option<(usize, Vec<Sense>)> {
    if words.len() < 2 {
        return None;
    }
    if let Some((n, s)) = dict.multiword_at(words) {
        return Some((n, s.to_vec()));
    }
    let mut bases: Vec<String> = Vec::new();
    for s in dict.lookup(words[0]) {
        if s.pos == Pos::Verb && s.form != Form::Base {
            let h = dict.entry(s.entry).headword.clone();
            if !h.contains(' ') && !bases.contains(&h) {
                bases.push(h);
            }
        }
    }
    for b in bases {
        let mut w: Vec<&str> = vec![b.as_str()];
        w.extend_from_slice(&words[1..]);
        if let Some((n, s)) = dict.multiword_at(&w) {
            return Some((n, s.to_vec()));
        }
    }
    None
}

/// Consecutive word-like tokens starting at `i` with no punctuation between them.
fn word_run(toks: &[Token], i: usize, max: usize) -> Vec<usize> {
    let mut run = vec![i];
    let mut j = i + 1;
    while j < toks.len() && run.len() < max {
        if toks[j].is_wordlike() {
            run.push(j);
        } else {
            break;
        }
        j += 1;
    }
    run
}

/// The "s" of an optional plural, written directly after its noun: "the filter(s)".
/// It is not a word of its own, so it is not looked up. The check reads the source text,
/// because the text in parentheses is a sentence of its own.
fn is_optional_plural(t: &Token, src: &str) -> bool {
    let b = src.as_bytes();
    let (start, end) = (t.span.start, t.span.end);
    t.lower == "s"
        && start >= 2
        && b[start - 1] == b'('
        && b[start - 2].is_ascii_alphanumeric()
        && b.get(end) == Some(&b')')
}

fn is_all_caps_sentence(s: &Sentence) -> bool {
    let mut any = false;
    for t in &s.tokens {
        if t.text.chars().any(char::is_lowercase) && t.is_wordlike() {
            return false;
        }
        any |= t.is_wordlike();
    }
    any
}

pub(crate) fn alternatives(e: &Entry) -> Vec<String> {
    e.alternatives
        .iter()
        .filter(|a| !a.word.is_empty())
        .map(|a| if a.pos.is_empty() { a.word.clone() } else { format!("{} ({})", a.word, a.pos) })
        .collect()
}

fn alt_sentence(e: &Entry) -> String {
    let a = alternatives(e);
    if a.is_empty() { String::new() } else { format!(" Use: {}.", a.join(", ")) }
}

fn approved_forms(e: &Entry) -> String {
    let mut v = vec![e.headword.to_uppercase()];
    v.extend(e.forms.iter().map(|f| f.to_uppercase()));
    v.dedup();
    v.join(", ")
}

fn pos_name(p: Pos) -> &'static str {
    match p {
        Pos::Noun => "a noun",
        Pos::Verb => "a verb",
        Pos::Adj => "an adjective",
        Pos::Adv => "an adverb",
        Pos::Pron => "a pronoun",
        Pos::Art => "an article",
        Pos::Prep => "a preposition",
        Pos::Conj => "a conjunction",
    }
}

fn pos_names(it: impl Iterator<Item = Pos>) -> String {
    let mut v: Vec<Pos> = it.collect();
    v.sort();
    v.dedup();
    v.into_iter().map(pos_name).collect::<Vec<_>>().join(" or ")
}
