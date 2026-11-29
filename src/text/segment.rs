//! Segmentation: blocks -> paragraphs -> sentences.
//!
//! Per block, in this order:
//! 1. tokenize every segment (Markdown inline code becomes one `Quoted` token);
//! 2. strip a leading label ("WARNING:", "NOTE:", "**CAUTION:**") into `label`;
//! 3. pair quote marks into `Quoted` tokens (“…”, "…", ‘…’, '…'); a trailing
//!    apostrophe ("operators’") closes an open single quote, else it is a possessive;
//! 4. make units after numbers `Unit` tokens ("35 kg", "40 °C", "40 degrees Celsius",
//!    "5 m/s"); "in" before a determiner and "A" before a word stay words;
//! 5. group parentheses (nested) into `Paren` tokens whose contents become child sentences;
//! 6. split sentences at . ? ! (not inside decimals, URLs or abbreviations, which are
//!    single tokens), after an abbreviation that can end a sentence ("etc.", "a.m.")
//!    when a capital or the block end follows, after quoted or parenthetical text that
//!    ends with . ? ! when a capital or the block end follows, and at a colon that ends a
//!    line or block (`ends_with_colon`, rule 8.4);
//! 7. per sentence: ALL-CAPS words of 2 to 6 letters become `Abbrev` when the sentence is
//!    mixed case; then kind and word count.
//!
//! A list item that follows a labelled lead-in ending with a colon inherits its label
//! ("CAUTION: … DO NOT:" + "- STAND ON …").

use super::{
    Document, Paragraph, ParseOptions, Sentence, SentenceKind, Token, TokenKind, lexdata, tokenizer, wordcount,
};
use crate::config::Mode;
use crate::diagnostic::Span;
use crate::source::{self, Block, BlockKind};

/// A token, or a parenthetical group with its inner items.
enum Item {
    Tok(Token),
    Group(Token, Vec<Item>),
}

impl Item {
    fn token(&self) -> &Token {
        match self {
            Item::Tok(t) | Item::Group(t, _) => t,
        }
    }
}

struct Ctx<'a, 'o> {
    src: &'a str,
    opts: &'a ParseOptions<'o>,
    block: BlockKind,
    label: Option<String>,
}

pub fn parse(src: &str, opts: &ParseOptions) -> Document {
    let mut doc = Document::default();
    let mut list_label: Option<String> = None;
    let mut pending_label: Option<String> = None;
    for block in source::blocks(src, opts.format) {
        let tokens = block_tokens(src, &block);
        if tokens.is_empty() {
            continue;
        }
        let span = block_span(&block);
        let (own_label, tokens) = strip_label(tokens, opts);
        let label = own_label
            .clone()
            .or_else(|| pending_label.take())
            .or_else(|| if block.kind == BlockKind::ListItem { list_label.clone() } else { None });
        let tokens = pair_quotes(src, tokens);
        let tokens = mark_units(src, tokens);
        let items = group_parens(src, tokens);
        let ctx = Ctx { src, opts, block: block.kind, label: label.clone() };
        let sentences = build_sentences(items, &ctx, None);

        if sentences.is_empty() && label.is_some() {
            // "WARNING:" on its own: the label applies to the next block.
            pending_label = label.clone();
        }
        let ends_colon = sentences.last().is_some_and(|s| s.ends_with_colon);
        list_label = if label.is_some() && ends_colon {
            label.clone()
        } else if block.kind == BlockKind::ListItem {
            list_label
        } else {
            None
        };
        doc.paragraphs.push(Paragraph { block: block.kind, label, sentences, span });
    }
    doc
}

fn block_span(block: &Block) -> Span {
    let mut it = block.segments.iter().chain(block.atoms.iter());
    let Some(first) = it.next() else { return Span::default() };
    it.fold(*first, |a, b| a.join(*b))
}

fn block_tokens(src: &str, block: &Block) -> Vec<Token> {
    let mut out = Vec::new();
    let mut atoms = block.atoms.iter().peekable();
    for seg in &block.segments {
        while let Some(a) = atoms.next_if(|a| a.start < seg.start) {
            out.push(Token::new(TokenKind::Quoted, &src[a.start..a.end], *a));
        }
        tokenizer::tokenize_into(src, *seg, &mut out);
    }
    for a in atoms {
        out.push(Token::new(TokenKind::Quoted, &src[a.start..a.end], *a));
    }
    out
}

fn is_label_word(t: &Token) -> bool {
    matches!(t.kind, TokenKind::Word | TokenKind::Hyphenated | TokenKind::Abbrev)
        && t.is_all_caps()
        && t.text.chars().all(|c| c.is_alphabetic() || c == '-')
}

/// "WARNING:" / "SAFETY NOTICE:" at the start of a block (up to 3 ALL-CAPS words).
/// Two or more words starting with an imperative verb ("DO NOT:") are not a label.
fn strip_label(mut tokens: Vec<Token>, opts: &ParseOptions) -> (Option<String>, Vec<Token>) {
    let k = tokens.iter().take(3).take_while(|t| is_label_word(t)).count();
    if k == 0 || !tokens.get(k).is_some_and(|t| t.is_punct(':')) {
        return (None, tokens);
    }
    if k >= 2 && (opts.is_imperative_verb)(&tokens[0].lower) {
        return (None, tokens);
    }
    let label = tokens[..k].iter().map(|t| t.text.to_uppercase()).collect::<Vec<_>>().join(" ");
    tokens.drain(..=k);
    (Some(label), tokens)
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum QKind {
    Double,
    Single,
}

#[derive(Clone, Copy)]
enum Role {
    Open(QKind),
    Close(QKind),
    None,
}

fn prev_char(src: &str, pos: usize) -> Option<char> {
    src[..pos].chars().next_back()
}

fn next_char(src: &str, pos: usize) -> Option<char> {
    src[pos..].chars().next()
}

fn quote_role(src: &str, t: &Token, single_open: bool) -> Role {
    let opener_ctx = || prev_char(src, t.span.start).is_none_or(|p| p.is_whitespace() || "([{“‘\"'—–/*_".contains(p));
    match (t.kind, t.text.as_str()) {
        (TokenKind::Symbol, "“") => Role::Open(QKind::Double),
        (TokenKind::Symbol, "”") => Role::Close(QKind::Double),
        (TokenKind::Symbol, "‘") => Role::Open(QKind::Single),
        (TokenKind::Symbol, "’") => Role::Close(QKind::Single),
        (TokenKind::Symbol, "\"") => {
            if opener_ctx() {
                Role::Open(QKind::Double)
            } else {
                Role::Close(QKind::Double)
            }
        }
        (TokenKind::Symbol, "'") => {
            if opener_ctx() && next_char(src, t.span.end).is_some_and(|c| !c.is_whitespace()) {
                Role::Open(QKind::Single)
            } else {
                Role::Close(QKind::Single)
            }
        }
        (TokenKind::Possessive, "'" | "’") if single_open => Role::Close(QKind::Single),
        _ => Role::None,
    }
}

/// Pair quote marks and collapse each outermost pair into one `Quoted` token. Linear.
fn pair_quotes(src: &str, tokens: Vec<Token>) -> Vec<Token> {
    // One stack of open-mark indices per quote kind. Closing a quote also discards the
    // other kind's openers inside it (each index is pushed and popped once: linear).
    let mut doubles: Vec<usize> = Vec::new();
    let mut singles: Vec<usize> = Vec::new();
    let mut pairs: Vec<(usize, usize)> = Vec::new();
    for (i, t) in tokens.iter().enumerate() {
        if !matches!(t.kind, TokenKind::Symbol | TokenKind::Possessive) {
            continue;
        }
        match quote_role(src, t, !singles.is_empty()) {
            Role::Open(QKind::Double) => doubles.push(i),
            Role::Open(QKind::Single) => singles.push(i),
            Role::Close(k) => {
                let (own, other) =
                    if k == QKind::Double { (&mut doubles, &mut singles) } else { (&mut singles, &mut doubles) };
                if let Some(o) = own.pop() {
                    pairs.push((o, i));
                    while other.last().is_some_and(|&x| x > o) {
                        other.pop();
                    }
                }
            }
            Role::None => {}
        }
    }
    if pairs.is_empty() {
        return tokens;
    }
    pairs.sort_unstable();
    let mut keep: Vec<(usize, usize)> = Vec::new();
    for p in pairs {
        if keep.last().is_none_or(|k| p.0 > k.1) {
            keep.push(p);
        }
    }
    let mut out = Vec::with_capacity(tokens.len());
    let mut k = keep.into_iter().peekable();
    let mut open: Option<(usize, Span)> = None;
    for (i, t) in tokens.into_iter().enumerate() {
        if let Some((close, start)) = open {
            if i == close {
                let span = start.join(t.span);
                out.push(Token::new(TokenKind::Quoted, &src[span.start..span.end], span));
                open = None;
            }
            continue;
        }
        if let Some((_, c)) = k.next_if(|&(o, _)| o == i) {
            open = Some((c, t.span));
            continue;
        }
        out.push(t);
    }
    out
}

fn single_unit(t: &Token) -> bool {
    match t.kind {
        TokenKind::Word | TokenKind::Hyphenated => lexdata::is_symbol_unit(&t.text) || lexdata::is_word_unit(&t.lower),
        TokenKind::Symbol => lexdata::is_symbol_unit(&t.text),
        _ => false,
    }
}

/// Number of tokens at `j` that form a unit after a number (0 = none).
fn unit_len(tokens: &[Token], j: usize) -> usize {
    let mut best = 0;
    for m in lexdata::MULTI_UNITS {
        if m.len() > best
            && tokens.len() >= j + m.len()
            && m.iter().enumerate().all(|(k, w)| tokens[j + k].kind == TokenKind::Word && tokens[j + k].lower == *w)
        {
            best = m.len();
        }
    }
    if best == 0 {
        let Some(t) = tokens.get(j) else { return 0 };
        if !single_unit(t) {
            return 0;
        }
        let next = tokens.get(j + 1);
        if t.lower == "in"
            && next.is_some_and(|n| n.kind == TokenKind::Word && lexdata::DETERMINERS.contains(&n.lower.as_str()))
        {
            return 0;
        }
        if t.text == "A" && next.is_some_and(|n| n.is_wordlike()) {
            return 0;
        }
        best = 1;
    }
    // Compound units written without spaces: "m/s", "ft/min", "l/min".
    let mut end = j + best;
    while end + 1 < tokens.len()
        && tokens[end].is_punct('/')
        && tokens[end].span.start == tokens[end - 1].span.end
        && tokens[end + 1].span.start == tokens[end].span.end
        && single_unit(&tokens[end + 1])
    {
        end += 2;
    }
    end - j
}

/// Turn units after numbers into single `Unit` tokens.
fn mark_units(src: &str, tokens: Vec<Token>) -> Vec<Token> {
    let mut repl: Vec<(usize, usize)> = Vec::new();
    let mut i = 0;
    while i + 1 < tokens.len() {
        if tokens[i].kind == TokenKind::Number {
            let len = unit_len(&tokens, i + 1);
            if len > 0 {
                repl.push((i + 1, len));
                i += 1 + len;
                continue;
            }
        }
        i += 1;
    }
    if repl.is_empty() {
        return tokens;
    }
    let mut out = Vec::with_capacity(tokens.len());
    let mut r = repl.into_iter().peekable();
    let mut it = tokens.into_iter().enumerate();
    while let Some((i, t)) = it.next() {
        match r.peek() {
            Some(&(s, len)) if s == i => {
                let mut span = t.span;
                for _ in 1..len {
                    if let Some((_, u)) = it.next() {
                        span = span.join(u.span);
                    }
                }
                out.push(Token::new(TokenKind::Unit, &src[span.start..span.end], span));
                r.next();
            }
            _ => out.push(t),
        }
    }
    out
}

/// Group "( … )" into `Paren` tokens (nesting allowed). Unmatched brackets stay `Punct`.
fn group_parens(src: &str, tokens: Vec<Token>) -> Vec<Item> {
    // Pass 1: find which "(" have a matching ")" (linear).
    let mut matched = vec![false; tokens.len()];
    let mut opens: Vec<usize> = Vec::new();
    for (i, t) in tokens.iter().enumerate() {
        if t.is_punct('(') {
            opens.push(i);
        } else if t.is_punct(')')
            && let Some(o) = opens.pop()
        {
            matched[o] = true;
            matched[i] = true;
        }
    }
    // Pass 2: build the tree; every frame pushed here is closed again.
    let mut stack: Vec<(Token, Vec<Item>)> = Vec::new();
    let mut top: Vec<Item> = Vec::with_capacity(tokens.len());
    for (i, t) in tokens.into_iter().enumerate() {
        if matched[i] && t.is_punct('(') {
            let parent = std::mem::take(&mut top);
            stack.push((t, parent));
        } else if matched[i] && t.is_punct(')') {
            let (open, parent) = stack.pop().expect("matched paren");
            let inner = std::mem::replace(&mut top, parent);
            let span = open.span.join(t.span);
            top.push(Item::Group(Token::new(TokenKind::Paren, &src[span.start..span.end], span), inner));
        } else {
            top.push(Item::Tok(t));
        }
    }
    top
}

fn is_end_punct(t: &Token) -> bool {
    t.is_punct('.') || t.is_punct('?') || t.is_punct('!')
}

/// Does the token after a possible sentence end start with an uppercase letter?
fn starts_upper(t: &Token) -> bool {
    t.text.chars().find(|c| c.is_alphanumeric()).is_some_and(char::is_uppercase)
}

/// Inner text of a Quoted / Paren token ends with . ? !
fn inner_ends_sentence(t: &Token) -> bool {
    let inner = match t.kind {
        TokenKind::Quoted => t.text.trim_end_matches(['”', '"', '’', '\'', '*', '_']),
        TokenKind::Paren => t.text.strip_suffix(')').unwrap_or(&t.text),
        _ => return false,
    };
    inner.trim_end().ends_with(['.', '?', '!'])
}

/// (ends sentence, ends with colon)
fn boundary(src: &str, it: &Item, next: Option<&Item>) -> (bool, bool) {
    let t = it.token();
    let next = next.map(Item::token);
    if t.kind == TokenKind::Punct {
        if is_end_punct(t) {
            let glued = next.is_some() && next_char(src, t.span.end).is_some_and(|c| c.is_alphanumeric());
            return (!glued, false);
        }
        if t.is_punct(':') {
            let eol = match next {
                None => true,
                Some(n) => src[t.span.end..n.span.start.max(t.span.end)].contains('\n'),
            };
            return (eol, eol);
        }
        return (false, false);
    }
    let can_end = match t.kind {
        TokenKind::Abbrev => t.text.ends_with('.') && lexdata::abbrev_can_end(&t.lower),
        TokenKind::Quoted | TokenKind::Paren => inner_ends_sentence(t),
        _ => false,
    };
    (can_end && next.is_none_or(starts_upper), false)
}

fn is_trailing(it: &Item) -> bool {
    match it {
        Item::Tok(t) => is_end_punct(t) || (t.kind == TokenKind::Symbol && matches!(t.text.as_str(), "”" | "’" | "\"")),
        Item::Group(..) => false,
    }
}

fn split(src: &str, items: Vec<Item>) -> Vec<(Vec<Item>, bool)> {
    let mut out = Vec::new();
    let mut cur = Vec::new();
    let mut iter = items.into_iter().peekable();
    while let Some(it) = iter.next() {
        let (end, colon) = boundary(src, &it, iter.peek());
        cur.push(it);
        if end {
            if !colon {
                while let Some(nx) = iter.next_if(is_trailing) {
                    cur.push(nx);
                }
            }
            out.push((std::mem::take(&mut cur), colon));
        }
    }
    if !cur.is_empty() {
        out.push((cur, false));
    }
    out
}

fn has_lower(items: &[Item]) -> bool {
    items.iter().any(|it| match it {
        Item::Tok(t) => {
            matches!(t.kind, TokenKind::Word | TokenKind::Hyphenated | TokenKind::Contraction)
                && t.text.chars().any(char::is_lowercase)
        }
        Item::Group(..) => false,
    })
}

/// ALL-CAPS word of 2 to 6 letters ("ISO", "PC", "STBY").
fn is_acronym_word(t: &Token) -> bool {
    t.kind == TokenKind::Word && {
        let n = t.text.chars().count();
        (2..=6).contains(&n) && t.text.chars().all(|c| c.is_alphabetic() && c.is_uppercase())
    }
}

fn build_sentences(items: Vec<Item>, ctx: &Ctx, parent_mixed: Option<bool>) -> Vec<Sentence> {
    let mut out: Vec<Sentence> = Vec::new();
    for (mut group, colon) in split(ctx.src, items) {
        if group.iter().all(|it| matches!(it.token().kind, TokenKind::Punct | TokenKind::Symbol)) {
            continue;
        }
        let mixed = has_lower(&group) || parent_mixed.unwrap_or(false);
        if mixed {
            for it in &mut group {
                if let Item::Tok(t) = it
                    && is_acronym_word(t)
                {
                    t.kind = TokenKind::Abbrev;
                }
            }
        }
        let mut tokens = Vec::with_capacity(group.len());
        let mut children = Vec::new();
        for it in group {
            match it {
                Item::Tok(t) => tokens.push(t),
                Item::Group(t, inner) => {
                    tokens.push(t);
                    children.extend(build_sentences(inner, ctx, Some(mixed)));
                }
            }
        }
        let kind =
            if ctx.block == BlockKind::Heading { SentenceKind::Descriptive } else { classify(&tokens, ctx.opts) };
        let word_count = wordcount::count_with(&tokens, mixed, ctx.opts.is_imperative_verb);
        let span = tokens.first().unwrap().span.join(tokens.last().unwrap().span);
        let first_in_block = parent_mixed.is_none() && out.is_empty();
        out.push(Sentence {
            tokens,
            kind,
            block: ctx.block,
            label: ctx.label.clone(),
            word_count,
            span,
            ends_with_colon: colon,
            first_in_block,
            children,
        });
    }
    out
}

/// Sentence kind, respecting `opts.mode`. In `Auto`, a sentence is Procedural if it
/// starts with an imperative verb (per `opts.is_imperative_verb`), checked:
/// - at the first word, after skipping "Then", "Also", "Always", "-ly" adverbs and commas;
/// - "Do not X" / "Don't X": X (or "do" itself) is the verb;
/// - "Make sure": "make";
/// - after a leading condition or purpose clause (If/When/Before/After/Until/While/
///   As soon as/Unless/To/During/For …), at the first word after the clause's comma.
pub fn classify(tokens: &[Token], opts: &ParseOptions) -> SentenceKind {
    match opts.mode {
        Mode::Procedural => SentenceKind::Procedural,
        Mode::Descriptive => SentenceKind::Descriptive,
        Mode::Auto => {
            if is_procedural(tokens, opts.is_imperative_verb) {
                SentenceKind::Procedural
            } else {
                SentenceKind::Descriptive
            }
        }
    }
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum W<'a> {
    Word(&'a str),
    Comma,
    Other,
}

fn imperative_at(seq: &[W], mut i: usize, is_verb: &dyn Fn(&str) -> bool) -> bool {
    while let Some(&w) = seq.get(i) {
        match w {
            W::Word(x)
                if !is_verb(x) && (lexdata::LEADING_SKIPS.contains(&x) || (x.len() > 4 && x.ends_with("ly"))) =>
            {
                i += 1
            }
            W::Comma => i += 1,
            _ => break,
        }
    }
    match seq.get(i) {
        Some(W::Word("do")) if seq.get(i + 1) == Some(&W::Word("not")) => {
            matches!(seq.get(i + 2), Some(W::Word(x)) if is_verb(x)) || is_verb("do")
        }
        Some(W::Word("don't")) => is_verb("do"),
        Some(W::Word(x)) => is_verb(x),
        _ => false,
    }
}

fn is_procedural(tokens: &[Token], is_verb: &dyn Fn(&str) -> bool) -> bool {
    let seq: Vec<W> = tokens
        .iter()
        .map(|t| {
            if t.is_punct(',') {
                W::Comma
            } else if t.is_wordlike() || (t.kind == TokenKind::Abbrev && !t.text.contains('.')) {
                W::Word(t.lower.as_str())
            } else {
                W::Other
            }
        })
        .collect();
    if imperative_at(&seq, 0, is_verb) {
        return true;
    }
    let first = seq.iter().position(|w| matches!(w, W::Word(_)));
    if let Some(f) = first
        && let W::Word(w) = seq[f]
        && lexdata::CONDITION_STARTERS.contains(&w)
        && let Some(c) = seq[f..].iter().position(|w| *w == W::Comma)
    {
        return imperative_at(&seq, f + c + 1, is_verb);
    }
    false
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::source::InputFormat;
    use crate::text::{Document, parse};

    const VERBS: &[&str] = &["remove", "make", "do", "mark", "release", "open", "close", "set", "lift", "be", "keep"];

    fn doc_fmt(src: &str, format: InputFormat, mode: Mode) -> Document {
        let is_verb = |w: &str| VERBS.contains(&w);
        parse(src, &ParseOptions { format, mode, is_imperative_verb: &is_verb })
    }

    fn doc(src: &str) -> Document {
        doc_fmt(src, InputFormat::Plain, Mode::Auto)
    }

    fn sents(src: &str) -> Vec<Sentence> {
        doc(src).paragraphs.into_iter().flat_map(|p| p.sentences).collect()
    }

    fn texts(src: &str) -> Vec<String> {
        sents(src).iter().map(|s| src[s.span.start..s.span.end].to_string()).collect()
    }

    fn kinds_of(s: &Sentence) -> Vec<TokenKind> {
        s.tokens.iter().map(|t| t.kind).collect()
    }

    #[test]
    fn abbreviations_do_not_end_sentences() {
        assert_eq!(
            texts("Use a solvent, e.g. alcohol. Grease the No. 2 hinge."),
            vec!["Use a solvent, e.g. alcohol.", "Grease the No. 2 hinge."]
        );
        assert_eq!(
            texts("Do the test at 10 a.m. each day. Then stop."),
            vec!["Do the test at 10 a.m. each day.", "Then stop."]
        );
        assert_eq!(
            texts("Clean the bolts, nuts, etc. Then install them."),
            vec!["Clean the bolts, nuts, etc.", "Then install them."]
        );
        let s = sents("Clean the bolts, nuts, etc.");
        assert_eq!(s.len(), 1);
        assert_eq!(s[0].tokens.last().unwrap().kind, TokenKind::Abbrev);
    }

    #[test]
    fn decimals_and_urls() {
        assert_eq!(
            texts("The gap is 0.25 mm. Go to www.example.com/a.html for data."),
            vec!["The gap is 0.25 mm.", "Go to www.example.com/a.html for data."]
        );
        let s = sents("The gap is 0.25 mm.");
        assert_eq!(kinds_of(&s[0])[3..], [TokenKind::Number, TokenKind::Unit, TokenKind::Punct]);
        assert_eq!(texts("Edit config.toml now."), vec!["Edit config.toml now."]);
    }

    #[test]
    fn question_exclamation_and_ellipsis_in_quotes() {
        assert_eq!(texts("Is it open? Close it! Now."), vec!["Is it open?", "Close it!", "Now."]);
        let s = sents("Mark it “OUT OF... SERVICE” and stop.");
        assert_eq!(s.len(), 1);
        assert_eq!(
            texts("Mark the pump with “OUT OF SERVICE.” Release the LOCK lever."),
            vec!["Mark the pump with “OUT OF SERVICE.”", "Release the LOCK lever."]
        );
    }

    #[test]
    fn vertical_list_with_colon() {
        let src = "The pump has three main parts:\n    - The motor\n    - The impeller\n    - The housing.\n";
        let d = doc(src);
        assert_eq!(d.paragraphs.len(), 4);
        assert!(d.paragraphs[0].sentences[0].ends_with_colon);
        assert_eq!(d.paragraphs[1].block, BlockKind::ListItem);
        assert_eq!(d.paragraphs[1].sentences[0].block, BlockKind::ListItem);
        assert_eq!(d.paragraphs[3].sentences[0].word_count, 2);
        // A colon inside a line does not end the sentence.
        assert_eq!(sents("The kit has two tools: a brush and a cloth.").len(), 1);
        // A colon that ends a line does.
        let s = sents("Use the values in the list below:\nThe first value.");
        assert_eq!(s.len(), 2);
        assert!(s[0].ends_with_colon);
        assert!(!s[1].ends_with_colon);
    }

    #[test]
    fn labels() {
        let d = doc("WARNING: Do not touch the wires. They are hot.\n\nNOTE: This is a note.\n\nNormal text.");
        assert_eq!(d.paragraphs[0].label.as_deref(), Some("WARNING"));
        assert_eq!(d.paragraphs[0].sentences.len(), 2);
        assert!(d.paragraphs[0].sentences.iter().all(|s| s.label.as_deref() == Some("WARNING")));
        assert_eq!(d.paragraphs[0].sentences[0].tokens[0].text, "Do");
        assert!(d.paragraphs[0].sentences[0].first_in_block);
        assert!(!d.paragraphs[0].sentences[1].first_in_block);
        assert_eq!(d.paragraphs[0].sentences[0].word_count, 5);
        assert_eq!(d.paragraphs[1].label.as_deref(), Some("NOTE"));
        assert_eq!(d.paragraphs[2].label, None);
        // "DO NOT:" is a command, not a label.
        assert_eq!(doc("DO NOT:\n- STAND ON THE TOP STEP.").paragraphs[0].label, None);
        // A label on a line of its own applies to the text under it.
        let d = doc("CAUTION:\nDO NOT LIFT ALONE.");
        assert_eq!(d.paragraphs[0].sentences[0].label.as_deref(), Some("CAUTION"));
        assert_eq!(d.paragraphs[0].sentences[0].word_count, 4);
    }

    #[test]
    fn label_inherited_by_list_items() {
        let src = "CAUTION: WHEN YOU WORK IN THE ENGINE BAY THROUGH\n         THE LOWER HATCH:\n           - DO NOT STAND ON THE HYD LINE.\n           - DO NOT HOLD THE HYD LINE FOR SUPPORT.\nNext text.";
        let d = doc(src);
        let labels: Vec<_> = d.paragraphs.iter().map(|p| p.label.as_deref()).collect();
        assert_eq!(labels, vec![Some("CAUTION"), Some("CAUTION"), Some("CAUTION"), None]);
        // All-caps sentence: HYD stays a Word and every word counts.
        let item = &d.paragraphs[1].sentences[0];
        assert!(item.tokens.iter().any(|t| t.text == "HYD" && t.kind == TokenKind::Word));
        assert_eq!(item.word_count, 7);
        assert_eq!(item.kind, SentenceKind::Procedural);
    }

    #[test]
    fn step_numbers_are_not_tokens() {
        let src = "If the Main Water Pump (MWP) is stopped:\n    (a) Remove the cap.\n    (b) Open the bleed screws.\n    (c) Slowly and carefully lift the MWP cover and keep it clear of\n        the cables.\n";
        let d = doc(src);
        assert_eq!(d.paragraphs.len(), 4);
        let first = &d.paragraphs[1].sentences[0];
        assert_eq!(first.tokens[0].text, "Remove");
        assert_eq!(first.word_count, 3);
        assert_eq!(d.paragraphs[3].sentences[0].word_count, 14);
        assert_eq!(d.paragraphs[0].sentences[0].children[0].tokens[0].kind, TokenKind::Abbrev);
        let s = sents("1. Set the MODE switch to the second position.\n2. Make sure that all the lamps are OFF.");
        assert_eq!(s.len(), 2);
        assert_eq!(s[0].tokens[0].text, "Set");
        assert_eq!(s[0].word_count, 8);
    }

    #[test]
    fn parentheses_nested_and_children() {
        let s = sents("Remove the cover (refer to the figure (sheet 2) for data). Then stop.");
        assert_eq!(s.len(), 2);
        let paren = s[0].tokens.iter().find(|t| t.kind == TokenKind::Paren).unwrap();
        assert_eq!(paren.text, "(refer to the figure (sheet 2) for data)");
        assert_eq!(s[0].word_count, 4);
        assert_eq!(s[0].children.len(), 1);
        let child = &s[0].children[0];
        assert_eq!(child.word_count, 7);
        assert_eq!(child.children[0].word_count, 2);
        assert!(!child.first_in_block);
        // Unmatched parens stay punctuation.
        let s = sents("Remove the cover (refer to the figure.");
        assert_eq!(s[0].tokens.iter().filter(|t| t.kind == TokenKind::Paren).count(), 0);
        // A period inside parentheses does not end the outer sentence.
        assert_eq!(sents("Close the valve (step 3.) and wait.").len(), 1);
    }

    #[test]
    fn quotes_and_apostrophes() {
        let s = sents("It's the operators’ manual, not the manufacturer’s ‘special’ one.");
        let k: Vec<_> = s[0].tokens.iter().map(|t| (t.kind, t.text.as_str())).collect();
        assert_eq!(k[0], (TokenKind::Contraction, "It's"));
        assert!(k.contains(&(TokenKind::Possessive, "’")));
        assert!(k.contains(&(TokenKind::Possessive, "’s")));
        assert!(k.contains(&(TokenKind::Quoted, "‘special’")));
        // A trailing apostrophe closes an open single quote.
        let s = sents("Tag it ‘for the operators’ now.");
        assert!(s[0].tokens.iter().any(|t| t.kind == TokenKind::Quoted && t.text == "‘for the operators’"));
        // Unpaired quote marks stay symbols.
        let s = sents("He said “stop and left.");
        assert!(s[0].tokens.iter().all(|t| t.kind != TokenKind::Quoted));
    }

    #[test]
    fn acronyms_only_in_mixed_case() {
        let s = sents("Obey ISO rules. OBEY ISO RULES.");
        assert_eq!(s[0].tokens[1].kind, TokenKind::Abbrev);
        assert_eq!(s[1].tokens[1].kind, TokenKind::Word);
        // Lowercase only inside parentheses does not make the outer sentence mixed case.
        let s = sents("REMOVE THE LID (see the figure).");
        assert_eq!(s[0].tokens[0].kind, TokenKind::Word);
        assert_eq!(s[0].word_count, 4);
    }

    #[test]
    fn classification() {
        let kind = |s: &str| sents(s)[0].kind;
        use SentenceKind::*;
        assert_eq!(kind("Remove the lid."), Procedural);
        assert_eq!(kind("Do not remove the lid."), Procedural);
        assert_eq!(kind("Do the test."), Procedural);
        assert_eq!(kind("Make sure that the fan runs."), Procedural);
        assert_eq!(kind("If the valve is open, close it."), Procedural);
        assert_eq!(kind("If the valve is open, the pressure decreases."), Descriptive);
        assert_eq!(kind("When the bell rings, do not release the switch."), Procedural);
        assert_eq!(kind("As soon as the bell rings, release the switch."), Procedural);
        assert_eq!(kind("To save power, keep the cover on."), Procedural);
        assert_eq!(kind("Then, remove the cover."), Procedural);
        assert_eq!(kind("Also remove the cover."), Procedural);
        assert_eq!(kind("Carefully remove the cover."), Procedural);
        assert_eq!(kind("The valve is closed."), Descriptive);
        assert_eq!(kind("WHEN YOU OPEN THE HATCH (3), BE CAREFUL."), Procedural);
        let forced = doc_fmt("The valve is closed.", InputFormat::Plain, Mode::Procedural);
        assert_eq!(forced.paragraphs[0].sentences[0].kind, Procedural);
        let forced = doc_fmt("Remove the lid.", InputFormat::Plain, Mode::Descriptive);
        assert_eq!(forced.paragraphs[0].sentences[0].kind, Descriptive);
        let heading = doc_fmt("# Remove the Unit", InputFormat::Markdown, Mode::Procedural);
        assert_eq!(heading.paragraphs[0].block, BlockKind::Heading);
        assert_eq!(heading.paragraphs[0].sentences[0].kind, Descriptive);
    }

    #[test]
    fn markdown_sentences_span_segments() {
        let src = "Remove the **lid**. Install the `nut-2` in 10 **mm** of the slot.";
        let d = doc_fmt(src, InputFormat::Markdown, Mode::Auto);
        let s = &d.paragraphs[0].sentences;
        assert_eq!(s.len(), 2);
        assert_eq!(&src[s[0].span.start..s[0].span.end], "Remove the **lid**.");
        assert_eq!(s[0].word_count, 3);
        assert!(s[1].tokens.iter().any(|t| t.kind == TokenKind::Quoted && t.text == "`nut-2`"));
        assert!(s[1].tokens.iter().any(|t| t.kind == TokenKind::Unit && t.text == "mm"));
        assert_eq!(s[1].word_count, 8);
        let d = doc_fmt("**WARNING:** Do not touch the wires.", InputFormat::Markdown, Mode::Auto);
        assert_eq!(d.paragraphs[0].label.as_deref(), Some("WARNING"));
        assert_eq!(d.paragraphs[0].sentences[0].tokens[0].text, "Do");
    }

    #[test]
    fn empty_and_punctuation_only() {
        assert!(doc("").paragraphs.is_empty());
        assert!(doc("\n\n   \n").paragraphs.is_empty());
        assert!(sents("— . ;").is_empty());
    }
}
