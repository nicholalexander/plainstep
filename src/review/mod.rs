//! Review points: deterministic candidates for the STE rules that code cannot decide.
//!
//! A review point is a question for a person or an AI agent ("'it' could refer to: valve, pump"),
//! not an offense. The finders here only locate the places to look:
//!
//! | ID        | Candidate                                                                 |
//! |-----------|---------------------------------------------------------------------------|
//! | STE-1.3   | approved word with a restricted meaning (the entry lists other-meaning alternatives) |
//! | STE-1.6   | a use of a TN entry with a meaning that overrules the dictionary (is this use the term?) |
//! | STE-1.12  | a use of a TV entry with a meaning that overrules the dictionary (which meaning?) |
//! | STE-1.11  | a technical-noun name inside a longer one ("level sensor", "ultrasonic level sensor") |
//! | STE-3.7   | do/make/give + noun of an approved verb ("make an adjustment" -> ADJUST)   |
//! | STE-4.3   | a sentence that lists several items                                        |
//! | STE-4.5   | an imperative verb directly followed by a singular noun (article missing?) |
//! | STE-6.5   | a paragraph of five or more sentences (one topic?)                         |
//! | STE-7.3   | a WARNING/CAUTION with no stated risk or result                            |
//! | STE-8.3   | parentheses that hold more than an identifier, reference or abbreviation   |
//! | STE-9.2   | rule 9.2's restricted uses: go down/up/through, turn + color, extend to, above/below + value, see if |
//! | GR-2      | "with" after an object noun (how to do it, or which item?)                 |
//! | GR-3      | a pronoun with more than one possible item before it                       |
//! | GR-4      | "this"/"these"/"those" used as a pronoun                                   |

use crate::diagnostic::{Diagnostic, RuleId, Severity, Span};
use crate::lexicon::function_words as fw;
use crate::lexicon::{Form, Pos, TermKind};
use crate::rules::{Ctx, OverruledTerm, TermStatus, overruled_term};
use crate::source::BlockKind;
use crate::text::{Document, Paragraph, Sentence, SentenceKind, Token, TokenKind};
use std::collections::BTreeMap;

/// IDs that `plainstep review` can emit.
pub const REVIEW_IDS: &[RuleId] = &[
    "STE-1.3", "STE-1.6", "STE-1.11", "STE-1.12", "STE-3.7", "STE-4.3", "STE-4.5", "STE-6.5", "STE-7.3", "STE-8.3",
    "STE-9.2", "GR-2", "GR-3", "GR-4",
];

pub fn run(doc: &Document, ctx: &Ctx) -> Vec<Diagnostic> {
    let mut out = Vec::new();
    for p in &doc.paragraphs {
        paragraph_topic(p, ctx, &mut out);
        safety_risk(p, ctx, &mut out);
        let mut prev: Option<&Sentence> = None;
        for s in &p.sentences {
            pronouns(s, prev, ctx, &mut out);
            with_attachment(s, ctx, &mut out);
            noun_for_action(s, ctx, &mut out);
            missing_article(s, ctx, &mut out);
            vertical_list(s, ctx, &mut out);
            parentheses(s, ctx, &mut out);
            restricted_uses(s, &mut out);
            prev = Some(s);
        }
    }
    terminology(doc, ctx, &mut out);
    restricted_meanings(doc, ctx, &mut out);
    doc.for_each_sentence(&mut |s| term_meanings(s, ctx, &mut out));
    out
}

fn point(rule: RuleId, span: Span, msg: impl Into<String>) -> Diagnostic {
    Diagnostic::new(rule, Severity::Info, span, msg)
}

// ---- noun helpers -----------------------------------------------------------------------------

/// Is this word a noun the text could refer back to? Technical nouns, dictionary nouns, and
/// words that are not in the dictionary (probably technical nouns).
fn is_noun(t: &Token, ctx: &Ctx) -> bool {
    if !t.is_wordlike() || t.kind == TokenKind::Contraction {
        return false;
    }
    let w = t.lower.as_str();
    if fw::is_determiner(w)
        || fw::is_preposition(w)
        || fw::is_be(w)
        || fw::is_have(w)
        || fw::is_modal(w)
        || fw::is_subject_pronoun(w)
        || is_pronoun(w)
        || matches!(w, "and" | "or" | "but" | "to" | "not" | "that" | "which" | "if" | "when" | "then" | "you" | "we")
    {
        return false;
    }
    match ctx.terms.get(w) {
        Some(TermKind::Noun) => return true,
        Some(TermKind::Verb) => return false,
        None => {}
    }
    let a = ctx.dict.analyze(w);
    if a.is_unknown() {
        return w.chars().all(|c| c.is_alphabetic() || c == '-') && w.len() > 2;
    }
    if a.senses.iter().any(|s| s.pos == Pos::Noun) {
        return !a.senses.iter().any(|s| s.pos == Pos::Verb && s.approved);
    }
    // Only a not-approved verb in the dictionary ("gauge (v)", "pump (v)", "fuel (v)"): the noun
    // is a technical noun.
    a.senses.iter().all(|s| s.pos == Pos::Verb && !s.approved)
}

fn is_plural(t: &Token, ctx: &Ctx) -> bool {
    let w = t.lower.as_str();
    if ctx.dict.analyze(w).senses.iter().any(|s| s.form == Form::Plural) {
        return true;
    }
    w.len() > 3 && w.ends_with('s') && !w.ends_with("ss") && !w.ends_with("us") && !w.ends_with("is")
}

/// Heads of noun phrases in a sentence before token index `limit`: the last noun of each run.
fn noun_heads<'a>(s: &'a Sentence, limit: usize, ctx: &Ctx) -> Vec<&'a Token> {
    let toks = &s.tokens[..limit.min(s.tokens.len())];
    let mut heads = Vec::new();
    for (i, t) in toks.iter().enumerate() {
        if !is_noun(t, ctx) {
            continue;
        }
        let next_is_noun = toks.get(i + 1).is_some_and(|n| is_noun(n, ctx));
        if !next_is_noun {
            heads.push(t);
        }
    }
    heads
}

fn is_pronoun(w: &str) -> bool {
    matches!(w, "it" | "its" | "they" | "them" | "their" | "this" | "these" | "those")
}

// ---- STE-1.3 restricted meanings ---------------------------------------------------------------

/// One point per restricted word per document, at its first use, with the number of uses:
/// the agent checks every use against the one approved meaning.
fn restricted_meanings(doc: &Document, ctx: &Ctx, out: &mut Vec<Diagnostic>) {
    // entry id -> (first token text, first span, uses)
    let mut uses: BTreeMap<u32, (String, Span, usize)> = BTreeMap::new();
    doc.for_each_sentence(&mut |s| {
        for t in s.tokens.iter().filter(|t| t.kind == TokenKind::Word) {
            if ctx.terms.get(&t.lower).is_some() {
                continue;
            }
            for sense in ctx.dict.lookup(&t.lower) {
                let e = ctx.dict.entry(sense.entry);
                // Restricted: other-meaning alternatives, or a restriction note
                // ("Do not use this word to mean BECOME, GO ...", "for safety instructions only").
                if sense.approved
                    && !e.meaning.is_empty()
                    && (!e.alternatives.is_empty() || !meaning_note(&e.note).is_empty())
                {
                    uses.entry(sense.entry).or_insert((t.text.clone(), t.span, 0)).2 += 1;
                }
            }
        }
    });
    for (id, (text, span, n)) in uses {
        let e = ctx.dict.entry(id);
        let count = if n > 1 { format!(" ({n} uses: check each one)") } else { String::new() };
        let others = if e.alternatives.is_empty() {
            String::new()
        } else {
            format!(" For other meanings, use: {}.", e.alternatives_display())
        };
        let mn = meaning_note(&e.note);
        let note = if mn.is_empty() { String::new() } else { format!(" Note: {mn}") };
        let mut d = point(
            "STE-1.3",
            span,
            format!(
                "'{text}'{count}: {} is approved only with the meaning \"{}\". Is that the meaning here?{others}{note}",
                e.display(),
                e.meaning
            ),
        );
        d.suggestions = e.alternatives.iter().map(|a| a.display()).collect();
        out.push(d);
    }
}

/// The parts of a dictionary note that restrict meaning or use ("Do not use this word to mean
/// BECOME ...", "Use this word for safety instructions only"), without the notes about forms
/// ("No other verb forms.") and cross-references ("Refer to section 9, GR-2.").
fn meaning_note(note: &str) -> String {
    note.split(" | ")
        .map(str::trim)
        .filter(|p| !p.is_empty() && !p.starts_with("No other") && !p.starts_with("Refer"))
        .collect::<Vec<_>>()
        .join(" ")
}

// ---- STE-1.6 / STE-1.12 entries that overrule the dictionary with a meaning --------------------

/// One point at each use of a one-word entry that overrules the dictionary with a meaning
/// (`charge<TAB>TV<TAB>to bill a payment card`). Lint accepts every use; the reader decides if
/// each use is the term or the dictionary word. A word inside a multi-word entry is not a use.
fn term_meanings(s: &Sentence, ctx: &Ctx, out: &mut Vec<Diagnostic>) {
    let toks = &s.tokens;
    let mut i = 0;
    while i < toks.len() {
        let starts_term = toks[i].is_wordlike() || matches!(toks[i].kind, TokenKind::Abbrev | TokenKind::Alnum);
        if !starts_term {
            i += 1;
            continue;
        }
        let run: Vec<&str> = std::iter::once(&toks[i])
            .chain(toks[i + 1..].iter().take_while(|t| t.is_wordlike()))
            .take(6)
            .map(|t| t.lower.as_str())
            .collect();
        if let Some((n, _)) = ctx.terms.multiword_at(&run) {
            i += n;
            continue;
        }
        let t = &toks[i];
        if t.is_wordlike() {
            if let Some(o) = overruled_term(ctx.dict, ctx.terms, &t.lower) {
                out.push(term_meaning_point(&o, t.span, ctx));
            } else if t.kind == TokenKind::Hyphenated && ctx.terms.get(&t.lower).is_none() {
                // Lint accepts such an entry as a part of a hyphenated word too ("backup-power").
                for part in t.hyphen_parts() {
                    if let Some(o) = overruled_term(ctx.dict, ctx.terms, part) {
                        out.push(term_meaning_point(&o, t.span, ctx));
                    }
                }
            }
        }
        i += 1;
    }
}

fn term_meaning_point(o: &OverruledTerm, span: Span, ctx: &Ctx) -> Diagnostic {
    let rule = if o.kind == TermKind::Verb { "STE-1.12" } else { "STE-1.6" };
    let head = format!("'{}' is a term with the meaning '{}'.", o.entry, o.meaning);
    let mut d = match o.status {
        TermStatus::Approved(sense) => {
            let e = ctx.dict.entry(sense.entry);
            let has = if e.meaning.is_empty() {
                format!("The dictionary has {} as an approved word.", e.display())
            } else {
                format!("The dictionary has {}: '{}'.", e.display(), lower_first(&e.meaning))
            };
            point(rule, span, format!("{head} {has} Which meaning does this use have?"))
        }
        _ => {
            let outside = if o.alternatives.is_empty() {
                "Outside that meaning, the word is not approved in STE.".to_string()
            } else {
                format!("Outside that meaning, STE uses {}.", o.alternatives.join(", "))
            };
            point(rule, span, format!("{head} {outside} Is this use the term?"))
        }
    };
    d.suggestions = o.alternatives.clone();
    d
}

/// "To accumulate ..." -> "to accumulate ...". An acronym ("AC power") stays as it is.
fn lower_first(s: &str) -> String {
    let mut c = s.chars();
    match (c.next(), c.next()) {
        (Some(a), Some(b)) if a.is_uppercase() && b.is_lowercase() => {
            a.to_lowercase().chain(s.chars().skip(1)).collect()
        }
        _ => s.to_string(),
    }
}

// ---- STE-9.2 restricted uses (the rule's own examples) -----------------------------------------

const COLORS: &[&str] = &["green", "red", "amber", "yellow", "white", "blue", "black", "orange", "gray", "grey"];

fn restricted_uses(s: &Sentence, out: &mut Vec<Diagnostic>) {
    let toks = &s.tokens;
    let words: Vec<usize> = (0..toks.len()).filter(|&i| toks[i].is_wordlike()).collect();
    for (k, &i) in words.iter().enumerate() {
        let w = toks[i].lower.as_str();
        let next = words.get(k + 1).map(|&j| toks[j].lower.as_str());
        let after = |i: usize| toks.get(i + 1).map(|t| t.kind);
        let msg: Option<(Span, &str)> = match (w, next) {
            ("go" | "goes" | "went" | "gone", Some("down" | "up")) => Some((
                toks[i].span.join(toks[words[k + 1]].span),
                "GO with DOWN/UP is for a physical movement (an indicator or a flag goes down). For a value such as pressure or temperature, use DECREASE or INCREASE.",
            )),
            ("go" | "goes" | "went" | "gone", Some("through")) => Some((
                toks[i].span.join(toks[words[k + 1]].span),
                "GO THROUGH is only for movement through an object or an opening, not for a requirement or a condition.",
            )),
            ("turn" | "turns" | "turned", Some(c)) if COLORS.contains(&c) => Some((
                toks[i].span.join(toks[words[k + 1]].span),
                "TURN is only for rotation (for example, of a knob or a shaft), not for a change of color. For a color, use CHANGE: 'The lamp changes to red.'",
            )),
            ("extend" | "extends" | "extended", Some("to")) => Some((
                toks[i].span,
                "EXTEND is for something that becomes longer or larger. If you mean 'is applicable to', write that.",
            )),
            ("see", Some("if" | "whether")) => {
                Some((toks[i].span, "SEE is only for what you see with your eyes. For 'find out', use MAKE SURE THAT."))
            }
            ("above" | "below", _) if matches!(after(i), Some(TokenKind::Number)) => Some((
                toks[i].span,
                "ABOVE and BELOW give a physical position, not a limit. For a value, use MORE THAN or LESS THAN.",
            )),
            _ => None,
        };
        if let Some((span, m)) = msg {
            out.push(point("STE-9.2", span, format!("'{}': {m}", toks[i].text)));
        }
    }
}

// ---- STE-1.11 several names for one item -------------------------------------------------------

fn terminology(doc: &Document, ctx: &Ctx, out: &mut Vec<Diagnostic>) {
    // head word (singular) -> name -> (count, first span)
    let mut groups: BTreeMap<String, BTreeMap<String, (usize, Span)>> = BTreeMap::new();
    doc.for_each_sentence(&mut |s| {
        let toks = &s.tokens;
        let member = |t: &Token| (is_noun(t, ctx) || is_modifier(t, ctx)) && !is_name_like(t);
        let mut i = 0;
        while i < toks.len() {
            if !member(&toks[i]) {
                i += 1;
                continue;
            }
            let start = i;
            while i + 1 < toks.len() && member(&toks[i + 1]) {
                i += 1;
            }
            // A name ends in a noun: drop trailing modifiers ("the valve is open" has no name "open").
            let mut end = i;
            while end > start && !is_noun(&toks[end], ctx) {
                end -= 1;
            }
            if !is_noun(&toks[end], ctx) {
                i += 1;
                continue;
            }
            let run = &toks[start..=end];
            // Only names that contain a technical noun or an unknown word: the domain vocabulary.
            let domain =
                run.iter().any(|t| ctx.terms.get(&t.lower).is_some() || ctx.dict.analyze(&t.lower).is_unknown());
            if domain {
                let mut words: Vec<String> = run.iter().map(|t| t.lower.clone()).collect();
                let last = words.last_mut().expect("non-empty run");
                if is_plural(&toks[end], ctx) {
                    *last = singular(last);
                }
                let name = words.join(" ");
                // "accumulator unit" names the accumulator: a generic last word does not set the head.
                if words.len() > 1 && GENERIC.contains(&words[words.len() - 1].as_str()) {
                    words.pop();
                }
                let head = words.last().cloned().unwrap_or_default();
                let span = run[0].span.join(run[run.len() - 1].span);
                let e = groups.entry(head).or_default().entry(name).or_insert((0, span));
                e.0 += 1;
            }
            i += 1;
        }
    });
    for (head, names) in groups {
        // Only when one name is the tail of another ("level sensor" / "ultrasonic level sensor"):
        // different modifiers ("line number" / "column number") usually name different items.
        // Compare without a generic tail: "accumulator unit" ~ "accumulator".
        let core = |n: &str| -> String {
            match n.rsplit_once(' ') {
                Some((rest, last)) if GENERIC.contains(&last) => rest.to_string(),
                _ => n.to_string(),
            }
        };
        let keys: Vec<String> = names.keys().map(|k| core(k)).collect();
        let nested = keys
            .iter()
            .enumerate()
            .any(|(i, a)| keys.iter().enumerate().any(|(j, b)| i != j && (a == b || b.ends_with(&format!(" {a}")))));
        if names.len() < 2 || !nested {
            continue;
        }
        let mut list: Vec<(&String, &(usize, Span))> = names.iter().collect();
        list.sort_by_key(|(_, (_, span))| span.start);
        let described: Vec<String> = list.iter().map(|(n, (c, _))| format!("'{n}' ({c}x)")).collect();
        let anchor = list[1].1.1;
        out.push(point(
            "STE-1.11",
            anchor,
            format!(
                "Several names end in '{head}': {}. If they are the same item, use one name everywhere (rules 1.11, 9.4).",
                described.join(", ")
            ),
        ));
    }
}

/// Generic last words of a name: "accumulator unit" = "accumulator".
const GENERIC: &[&str] = &["unit", "assembly", "system", "device", "component", "equipment"];

/// An approved adjective inside a name ("hydraulic accumulator", "primary filter").
fn is_modifier(t: &Token, ctx: &Ctx) -> bool {
    if !t.is_wordlike() || fw::is_determiner(&t.lower) {
        return false;
    }
    let senses = ctx.dict.lookup(&t.lower);
    !senses.is_empty() && senses.iter().all(|s| s.pos == Pos::Adj && s.approved)
}

fn is_name_like(t: &Token) -> bool {
    t.is_capitalized() || t.is_all_caps()
}

fn singular(w: &str) -> String {
    if let Some(s) = w.strip_suffix("ies") {
        return format!("{s}y");
    }
    if w.ends_with("ses") || w.ends_with("xes") || w.ends_with("ches") || w.ends_with("shes") {
        return w[..w.len() - 2].to_string();
    }
    w.strip_suffix('s').unwrap_or(w).to_string()
}

// ---- GR-3 / GR-4 pronouns ------------------------------------------------------------------------

fn pronouns(s: &Sentence, prev: Option<&Sentence>, ctx: &Ctx, out: &mut Vec<Diagnostic>) {
    for (i, t) in s.tokens.iter().enumerate() {
        let w = t.lower.as_str();
        if !t.is_wordlike() || !is_pronoun(w) {
            continue;
        }
        let demonstrative = matches!(w, "this" | "these" | "those");
        if demonstrative {
            // "this procedure" is a determiner; only "This gives ..." is a pronoun.
            let next = s.tokens.get(i + 1);
            if next.is_some_and(|n| is_noun(n, ctx) || n.kind == TokenKind::Number || n.kind == TokenKind::Alnum) {
                continue;
            }
        }
        let plural = matches!(w, "they" | "them" | "their" | "these" | "those");
        let mut cands: Vec<String> = Vec::new();
        let mut add = |tok: &Token| {
            if is_plural(tok, ctx) == plural && !cands.iter().any(|c| c == &tok.lower) {
                cands.push(tok.lower.clone());
            }
        };
        if let Some(p) = prev {
            for h in noun_heads(p, p.tokens.len(), ctx) {
                add(h);
            }
        }
        for h in noun_heads(s, i, ctx) {
            add(h);
        }
        if demonstrative {
            let what = if cands.is_empty() { "the previous statement".to_string() } else { cands.join(", ") };
            out.push(point(
                "GR-4",
                t.span,
                format!(
                    "'{}' is used as a pronoun. Can the reader tell what it refers to? Possible: {what}. If not clear, repeat the noun ('this procedure', 'this valve').",
                    t.text
                ),
            ));
        } else if cands.len() >= 2 && !continues_subject(s, i, prev, plural, ctx) {
            out.push(point(
                "GR-3",
                t.span,
                format!(
                    "'{}' could refer to: {}. Make sure that the reader knows which item; if not, repeat the noun.",
                    t.text,
                    cands.join(", ")
                ),
            ));
        }
    }
}

/// "The linter does not use AI. It uses a dictionary.": a sentence-initial subject pronoun that
/// continues the subject of the previous sentence is clear.
fn continues_subject(s: &Sentence, i: usize, prev: Option<&Sentence>, plural: bool, ctx: &Ctx) -> bool {
    let first_word = s.tokens.iter().position(|t| t.is_wordlike());
    if first_word != Some(i) || !matches!(s.tokens[i].lower.as_str(), "it" | "they") {
        return false;
    }
    let Some(p) = prev else { return false };
    // Subject of the previous sentence: the first noun head before its first verb.
    let verb_at = p
        .tokens
        .iter()
        .position(|t| {
            t.is_wordlike()
                && (fw::is_be(&t.lower)
                    || fw::is_modal(&t.lower)
                    || ctx.dict.lookup(&t.lower).iter().any(|s| s.pos == Pos::Verb && s.form != Form::Base))
        })
        .unwrap_or(p.tokens.len());
    noun_heads(p, verb_at, ctx).last().is_some_and(|h| is_plural(h, ctx) == plural)
}

// ---- GR-2 "with" -------------------------------------------------------------------------------

fn with_attachment(s: &Sentence, ctx: &Ctx, out: &mut Vec<Diagnostic>) {
    let toks = &s.tokens;
    for (i, t) in toks.iter().enumerate() {
        if t.lower != "with" || i == 0 {
            continue;
        }
        let prev = &toks[i - 1];
        let after: Vec<&Token> = toks[i + 1..].iter().take_while(|x| x.kind != TokenKind::Punct).collect();
        // (a) A hidden condition: "with" + noun phrase + past participle ("with the power switched off").
        let condition = after.iter().skip(1).any(|x| {
            x.is_wordlike()
                && (x.lower.ends_with("ed") || x.lower.ends_with("en"))
                && ctx.dict.analyze(&x.lower).senses.iter().any(|s| s.pos == Pos::Verb)
        });
        // (b) "Attach the cable with the black clips": an object noun before "with" and a
        // definite noun phrase after it (which item?). "Remove it with a wire brush" (the tool) is fine.
        let has_verb = toks[..i].iter().any(|x| x.is_wordlike() && is_action_verb(x, ctx));
        let definite =
            after.first().is_some_and(|x| matches!(x.lower.as_str(), "the" | "these" | "those" | "its" | "their"));
        if condition {
            out.push(point(
                "GR-2",
                t.span,
                "'with' introduces a condition here. Write the condition as its own clause (e.g. 'When the power is off, ...').",
            ));
        } else if is_noun(prev, ctx) && has_verb && definite {
            out.push(point(
                "GR-2",
                t.span,
                format!(
                    "'with' after '{}': does it tell how to do the action (the tool), or which item? If it can mean both, write the sentence differently.",
                    prev.text
                ),
            ));
        }
    }
}

fn is_action_verb(t: &Token, ctx: &Ctx) -> bool {
    ctx.dict.lookup(&t.lower).iter().any(|s| s.pos == Pos::Verb && s.approved && !fw::is_be(&t.lower))
        && !fw::is_modal(&t.lower)
}

// ---- STE-3.7 noun for an action ----------------------------------------------------------------

fn noun_for_action(s: &Sentence, ctx: &Ctx, out: &mut Vec<Diagnostic>) {
    let words: Vec<&Token> = s.tokens.iter().filter(|t| t.is_wordlike()).collect();
    for k in 0..words.len() {
        if !matches!(
            words[k].lower.as_str(),
            "do" | "does" | "did" | "make" | "makes" | "made" | "give" | "gives" | "gave"
        ) {
            continue;
        }
        let mut j = k + 1;
        if words.get(j).is_some_and(|t| fw::is_determiner(&t.lower)) {
            j += 1;
        }
        let Some(noun) = words.get(j) else { continue };
        if let Some(verb) = verb_of_noun(&noun.lower, ctx) {
            out.push(point(
                "STE-3.7",
                words[k].span.join(noun.span),
                format!(
                    "'{}': a noun describes the action. Use the approved verb {} (v) if it gives the same information.",
                    &ctx.src[words[k].span.start..noun.span.end],
                    verb.to_uppercase()
                ),
            ));
        }
    }
}

/// "adjustment" -> adjust, "installation" -> install, "removal" -> remove, "connection" -> connect.
fn verb_of_noun(w: &str, ctx: &Ctx) -> Option<String> {
    const SUFFIXES: &[&str] = &["ments", "ment", "ations", "ation", "ions", "ion", "als", "al", "ances", "ance"];
    for suf in SUFFIXES {
        let Some(stem) = w.strip_suffix(suf) else { continue };
        if stem.len() < 3 {
            continue;
        }
        for cand in [stem.to_string(), format!("{stem}e")] {
            if ctx.dict.is_approved_verb_base(&cand) {
                return Some(cand);
            }
        }
    }
    None
}

// ---- STE-4.5 missing article -------------------------------------------------------------------

fn missing_article(s: &Sentence, ctx: &Ctx, out: &mut Vec<Diagnostic>) {
    if s.kind != SentenceKind::Procedural || s.block == BlockKind::Heading {
        return;
    }
    let toks = &s.tokens;
    for i in 0..toks.len().saturating_sub(1) {
        let (v, n) = (&toks[i], &toks[i + 1]);
        if !v.is_wordlike() || !ctx.dict.is_approved_verb_base(&v.lower) {
            continue;
        }
        // "the drain valve", "a dry cloth": after a determiner the word is part of a noun phrase,
        // not the instruction verb, and the article is already there.
        if i > 0 && fw::is_determiner(&toks[i - 1].lower) {
            continue;
        }
        if !is_noun(n, ctx) || is_plural(n, ctx) || is_name_like(n) {
            continue;
        }
        // "Go to position 4", "Do steps 5 thru 9": a number after the noun names the item.
        let numbered = toks.get(i + 2).is_some_and(|x| matches!(x.kind, TokenKind::Number | TokenKind::Alnum));
        // Mass nouns and noun-verb ambiguity are common; only nouns with a noun sense or TN.
        let countable_hint = ctx.terms.get(&n.lower) == Some(TermKind::Noun)
            || ctx.dict.lookup(&n.lower).iter().any(|s| s.pos == Pos::Noun && s.approved)
            || ctx.dict.analyze(&n.lower).is_unknown();
        if !numbered && countable_hint {
            out.push(point(
                "STE-4.5",
                n.span,
                format!(
                    "Is an article missing before '{}' ('the {}', 'a {}')? Do not omit articles (rules 4.2, 4.5).",
                    n.text, n.lower, n.lower
                ),
            ));
        }
    }
}

// ---- STE-4.3 vertical list ---------------------------------------------------------------------

fn vertical_list(s: &Sentence, _ctx: &Ctx, out: &mut Vec<Diagnostic>) {
    if s.block != BlockKind::Paragraph {
        return;
    }
    let commas = s.tokens.iter().filter(|t| t.is_punct(',')).count();
    let and_or = s.tokens.iter().filter(|t| t.lower == "and" || t.lower == "or").count();
    if commas >= 3 || (commas >= 2 && and_or >= 1 && s.word_count >= 15) {
        out.push(point(
            "STE-4.3",
            s.tokens.first().map(|t| t.span).unwrap_or(s.span),
            "This sentence lists several items or actions. Would a vertical list be easier to read (rule 4.3)?",
        ));
    }
}

// ---- STE-6.5 one topic per paragraph -----------------------------------------------------------

fn paragraph_topic(p: &Paragraph, ctx: &Ctx, out: &mut Vec<Diagnostic>) {
    if p.block != BlockKind::Paragraph || p.sentences.len() < 5 {
        return;
    }
    let first = &p.sentences[0];
    let topic: String = ctx.src[first.span.start..first.span.end].chars().take(90).collect();
    out.push(point(
        "STE-6.5",
        first.span,
        format!(
            "Paragraph of {} sentences. Does it have only one topic, given by its first sentence (\"{topic}\")? If not, divide it (rules 6.4, 6.5).",
            p.sentences.len()
        ),
    ));
}

// ---- STE-7.3 risk in safety instructions -------------------------------------------------------

fn safety_risk(p: &Paragraph, ctx: &Ctx, out: &mut Vec<Diagnostic>) {
    let Some(label) = p.label.as_deref() else { return };
    if !ctx.cfg.safety_labels.iter().any(|l| l.eq_ignore_ascii_case(label)) {
        return;
    }
    const RESULT: &[&str] = &[
        "can",
        "cause",
        "causes",
        "injury",
        "injuries",
        "damage",
        "burn",
        "burns",
        "kill",
        "death",
        "result",
        "risk",
        "dangerous",
        "explosion",
        "fire",
        "shock",
        "occur",
        "prevent",
        "prevents",
    ];
    let states_risk =
        p.sentences.iter().any(|s| s.tokens.iter().any(|t| RESULT.contains(&t.lower.as_str()) || t.lower == "if"));
    if !states_risk || p.sentences.len() == 1 {
        let span = p.sentences.first().map(|s| s.span).unwrap_or(p.span);
        out.push(point(
            "STE-7.3",
            span,
            format!(
                "Does this {label} tell the reader the risk or the possible result if they do not obey it (rule 7.3)? Example: 'Hot oil can cause burns.'"
            ),
        ));
    }
}

// ---- STE-8.3 parentheses -----------------------------------------------------------------------

fn parentheses(s: &Sentence, ctx: &Ctx, out: &mut Vec<Diagnostic>) {
    for (t, child) in s.tokens.iter().filter(|t| t.kind == TokenKind::Paren).zip(s.children.iter()) {
        let words: Vec<&str> = child.tokens.iter().filter(|x| x.is_wordlike()).map(|x| x.lower.as_str()).collect();
        if words.len() < 3 {
            continue; // identifiers, step numbers, abbreviations: "(10)", "(B/C)", "(IFE)"
        }
        let reference = words.iter().any(|w| {
            matches!(
                *w,
                "refer" | "fig" | "figure" | "table" | "step" | "steps" | "see" | "page" | "chapter" | "section"
            )
        });
        // The permitted "explanation" use rarely needs a clause; a verb or pronoun inside the
        // parentheses usually means a sentence was put there ("(this can cause damage)").
        let clause = words.iter().any(|w| {
            is_pronoun(w)
                || fw::is_be(w)
                || fw::is_modal(w)
                || ctx.dict.lookup(w).iter().any(|s| s.pos == Pos::Verb && s.form != Form::Base)
        });
        if !reference && clause {
            out.push(point(
                "STE-8.3",
                t.span,
                format!(
                    "Text in parentheses: {}. Use parentheses for references, identifiers, step numbers and abbreviations (rule 8.3). If this is other information, write it as a sentence.",
                    &ctx.src[t.span.start..t.span.end]
                ),
            ));
        }
    }
}
