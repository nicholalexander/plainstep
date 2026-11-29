//! Tokenizer: a single forward scan over one source segment. Purely lexical.
//!
//! Context-dependent decisions are made later, over the whole block, in `segment.rs`:
//! pairing quote marks into `Quoted` tokens, units after numbers, parenthetical groups,
//! and ALL-CAPS acronyms. This scanner emits:
//!
//! - `Word`, `Hyphenated` ("first-aid"), `Alnum` ("12K4", "MK-2"), `Number`
//!   ("13", "0.25", "1,000", "±0.5", "-5", "10:30", "1/2", "24-10-03");
//! - `Contraction` ("don't", "it's"), and `Word` + `Possessive` for "manufacturer's"
//!   and "operators'";
//! - `Abbrev` for dotted abbreviations ("e.g.", "a.m.", "etc.", "No." before a number,
//!   "et al.");
//! - `Url` for http(s)/ftp/www links and e-mail addresses;
//! - `Punct` for , ; : . ? ! ( ) [ ] – — / and a lone "-";
//! - `Symbol` for everything else, including the quote marks “ ” ‘ ’ " ' (paired later),
//!   "°C"/"°F"/"°" (made a `Unit` after a number later), "%", "…" and "...".
//!
//! Digits glued to a unit symbol ("10mm", "5V") give `Number` + `Word`; the segmenter
//! turns that word into a `Unit`.

use super::lexdata;
use super::token::{Token, TokenKind};
use crate::diagnostic::Span;

const PUNCT: &[char] = &[',', ';', ':', '.', '?', '!', '(', ')', '[', ']', '–', '—', '/', '-'];

/// Tokenize `src[seg.start..seg.end]`. Token spans are offsets into `src`.
pub fn tokenize(src: &str, seg: Span) -> Vec<Token> {
    let mut out = Vec::new();
    tokenize_into(src, seg, &mut out);
    out
}

/// Like [`tokenize`], appending to `out`.
pub fn tokenize_into(src: &str, seg: Span, out: &mut Vec<Token>) {
    let mut s = Scanner { text: &src[seg.start..seg.end], base: seg.start, out };
    s.run();
}

struct Scanner<'a, 'o> {
    text: &'a str,
    base: usize,
    out: &'o mut Vec<Token>,
}

fn char_at(text: &str, i: usize) -> Option<char> {
    text.get(i..).and_then(|t| t.chars().next())
}

fn char_before(text: &str, i: usize) -> Option<char> {
    text[..i].chars().next_back()
}

impl Scanner<'_, '_> {
    fn push(&mut self, kind: TokenKind, start: usize, end: usize) {
        let t = &self.text[start..end];
        self.out.push(Token::new(kind, t, Span::new(self.base + start, self.base + end)));
    }

    fn run(&mut self) {
        let text = self.text;
        let mut i = 0;
        while let Some(c) = char_at(text, i) {
            let cl = c.len_utf8();
            if c.is_whitespace() {
                i += cl;
                continue;
            }
            if c.is_alphanumeric() {
                if let Some(end) = url_end(text, i).or_else(|| email_end(text, i)) {
                    self.push(TokenKind::Url, i, end);
                    i = end;
                    continue;
                }
                if let Some(end) = initialism_end(text, i) {
                    self.push(TokenKind::Abbrev, i, end);
                    i = end;
                    continue;
                }
                i = self.word(i, 0);
                continue;
            }
            if matches!(c, '±' | '+' | '-' | '−')
                && char_at(text, i + cl).is_some_and(|d| d.is_ascii_digit())
                && char_before(text, i).is_none_or(|p| p.is_whitespace() || "([=<>~".contains(p))
            {
                i = self.word(i, cl);
                continue;
            }
            match c {
                '°' | 'º' => {
                    let mut end = i + cl;
                    if let Some(d) = char_at(text, end)
                        && matches!(d, 'C' | 'F' | 'K')
                        && char_at(text, end + 1).is_none_or(|e| !e.is_alphanumeric())
                    {
                        end += 1;
                    }
                    self.push(TokenKind::Symbol, i, end);
                    i = end;
                }
                '.' if text[i..].starts_with("...") => {
                    let mut end = i;
                    while text[end..].starts_with('.') {
                        end += 1;
                    }
                    self.push(TokenKind::Symbol, i, end);
                    i = end;
                }
                _ => {
                    let kind = if PUNCT.contains(&c) { TokenKind::Punct } else { TokenKind::Symbol };
                    self.push(kind, i, i + cl);
                    i += cl;
                }
            }
        }
    }

    /// Scan a word-like run starting at `start` (`sign` = byte length of a leading sign).
    /// Emits one or more tokens and returns the end offset.
    fn word(&mut self, start: usize, sign: usize) -> usize {
        let text = self.text;
        let mut j = start + sign;
        loop {
            while let Some(c) = char_at(text, j) {
                if c.is_alphanumeric() {
                    j += c.len_utf8();
                } else {
                    break;
                }
            }
            let Some(d) = char_at(text, j) else { break };
            let prev = char_before(text, j);
            let next = char_at(text, j + d.len_utf8());
            let numeric_so_far = || text[start + sign..j].chars().all(|c| c.is_ascii_digit() || ",.:/".contains(c));
            let ok = match d {
                '-' | '\u{2011}' => next.is_some_and(|n| n.is_alphanumeric()),
                '\'' | '’' | '·' => {
                    prev.is_some_and(|p| p.is_alphabetic()) && next.is_some_and(|n| n.is_alphabetic())
                }
                '.' => prev.is_some_and(|p| p.is_ascii_digit()) && next.is_some_and(|n| n.is_ascii_digit()),
                ':' | '/' => {
                    prev.is_some_and(|p| p.is_ascii_digit())
                        && next.is_some_and(|n| n.is_ascii_digit())
                        && numeric_so_far()
                }
                ',' => {
                    let after = &text.as_bytes()[j + 1..];
                    prev.is_some_and(|p| p.is_ascii_digit())
                        && after.len() >= 3
                        && after[..3].iter().all(u8::is_ascii_digit)
                        && after.get(3).is_none_or(|b| !b.is_ascii_digit())
                        && numeric_so_far()
                }
                _ => false,
            };
            if !ok {
                break;
            }
            j += d.len_utf8();
        }
        let word = &text[start..j];

        // Dotted abbreviations: "etc.", "No. 1", "et al."
        if text[j..].starts_with('.') && word.chars().all(|c| c.is_alphabetic()) {
            let lower = word.to_lowercase();
            if lexdata::dotted_stem(&lower).is_some() {
                let ok = if lexdata::needs_following_number(&lower) {
                    let rest = text[j + 1..].trim_start_matches([' ', '\t', '\u{a0}']);
                    rest.starts_with(|c: char| c.is_ascii_digit())
                } else {
                    char_at(text, j + 1).is_none_or(|c| !c.is_alphanumeric())
                };
                if ok {
                    self.push(TokenKind::Abbrev, start, j + 1);
                    return j + 1;
                }
            }
            // A sentence that ends with "No." is a word "No" + "."
        }
        if word == "et" || word == "Et" {
            let rest = &text[j..];
            let trimmed = rest.trim_start_matches([' ', '\t']);
            if trimmed.len() < rest.len()
                && trimmed.starts_with("al.")
                && char_at(trimmed, 3).is_none_or(|c| !c.is_alphanumeric())
            {
                let end = j + (rest.len() - trimmed.len()) + 3;
                self.push(TokenKind::Abbrev, start, end);
                return end;
            }
        }

        // Apostrophes inside the word: contraction or possessive "'s".
        if word.contains(['\'', '’']) {
            let lower = word.to_lowercase().replace('’', "'");
            if lexdata::is_contraction(&lower) {
                self.push(TokenKind::Contraction, start, j);
                return j;
            }
            if lower.ends_with("'s") {
                let apos = word.rfind(['\'', '’']).unwrap();
                self.classified(start, start + apos);
                self.push(TokenKind::Possessive, start + apos, j);
                return j;
            }
            self.push(TokenKind::Word, start, j);
            return j;
        }

        self.classified(start, j);

        // Plural possessive: "operators'" (the segmenter may turn it into a closing quote).
        if let Some(a) = char_at(text, j)
            && (a == '\'' || a == '’')
            && word.ends_with(['s', 'S'])
            && word.chars().any(|c| c.is_alphabetic())
            && char_at(text, j + a.len_utf8()).is_none_or(|n| !n.is_alphanumeric())
        {
            self.push(TokenKind::Possessive, j, j + a.len_utf8());
            return j + a.len_utf8();
        }
        j
    }

    /// Push `text[start..end]` as Number / Alnum / Hyphenated / Word, splitting a glued
    /// unit ("10mm" -> "10" + "mm").
    fn classified(&mut self, start: usize, end: usize) {
        let w = &self.text[start..end];
        let has_alpha = w.chars().any(|c| c.is_alphabetic());
        let has_digit = w.chars().any(|c| c.is_ascii_digit());
        if !has_alpha {
            let kind = if has_digit { TokenKind::Number } else { TokenKind::Word };
            self.push(kind, start, end);
            return;
        }
        if has_digit {
            let num_end = w
                .char_indices()
                .find(|&(i, c)| {
                    !(c.is_ascii_digit() || (i > 0 && ".,:/".contains(c)) || (i == 0 && "±+-−".contains(c)))
                })
                .map(|(i, _)| i)
                .unwrap_or(w.len());
            if num_end > 0 && w[..num_end].chars().any(|c| c.is_ascii_digit()) && lexdata::is_glued_unit(&w[num_end..])
            {
                self.push(TokenKind::Number, start, start + num_end);
                self.push(TokenKind::Word, start + num_end, end);
                return;
            }
            self.push(TokenKind::Alnum, start, end);
            return;
        }
        let kind = if w.contains(['-', '\u{2011}']) { TokenKind::Hyphenated } else { TokenKind::Word };
        self.push(kind, start, end);
    }
}

/// "http://…", "https://…", "ftp://…", "www.…" up to whitespace, minus trailing punctuation.
fn url_end(text: &str, i: usize) -> Option<usize> {
    let rest = &text.as_bytes()[i..];
    let starts = |p: &str| rest.len() > p.len() && rest[..p.len()].eq_ignore_ascii_case(p.as_bytes());
    if !(starts("http://") || starts("https://") || starts("ftp://") || starts("www.")) {
        return None;
    }
    let end = text[i..].find(char::is_whitespace).map(|e| i + e).unwrap_or(text.len());
    let trimmed = text[i..end].trim_end_matches(|c: char| ".,;:!?\"'’”)]}>*_".contains(c));
    Some(i + trimmed.len())
}

/// "name@example.com" (local part starts at `i`).
fn email_end(text: &str, i: usize) -> Option<usize> {
    let chunk_end = text[i..].find(char::is_whitespace).map(|e| i + e).unwrap_or(text.len());
    let chunk = &text[i..chunk_end];
    let at = chunk.find('@')?;
    if at == 0 || !chunk[..at].chars().all(|c| c.is_alphanumeric() || "._%+-".contains(c)) {
        return None;
    }
    let dom = &chunk[at + 1..];
    let dom_len = dom.find(|c: char| !(c.is_alphanumeric() || c == '.' || c == '-')).unwrap_or(dom.len());
    let dom = dom[..dom_len].trim_end_matches(['.', '-']);
    let dot = dom.find('.')?;
    if dot == 0 || dot + 1 >= dom.len() {
        return None;
    }
    Some(i + at + 1 + dom.len())
}

/// Letter-dot initialisms with at least two pairs: "e.g.", "i.e.", "a.m.", "U.S.A.", "N.B.".
fn initialism_end(text: &str, i: usize) -> Option<usize> {
    let mut j = i;
    let mut pairs = 0;
    loop {
        let c = char_at(text, j)?;
        if !c.is_alphabetic() || char_at(text, j + c.len_utf8()) != Some('.') {
            break;
        }
        j += c.len_utf8() + 1;
        pairs += 1;
        if char_at(text, j).is_none_or(|n| !n.is_alphabetic()) {
            break;
        }
    }
    if pairs >= 2 && char_at(text, j).is_none_or(|n| !n.is_alphanumeric()) { Some(j) } else { None }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn toks(s: &str) -> Vec<(TokenKind, String)> {
        tokenize(s, Span::new(0, s.len())).into_iter().map(|t| (t.kind, t.text)).collect()
    }

    fn kinds(s: &str) -> Vec<TokenKind> {
        toks(s).into_iter().map(|t| t.0).collect()
    }

    use TokenKind::*;

    #[test]
    fn words_and_punct() {
        assert_eq!(
            toks("Remove the lid."),
            vec![(Word, "Remove".into()), (Word, "the".into()), (Word, "lid".into()), (Punct, ".".into())]
        );
    }

    #[test]
    fn contractions_and_possessives() {
        assert_eq!(
            kinds("don't isn’t can't won't it's that’s there's let's we'll you're they've I'd"),
            vec![Contraction; 12]
        );
        assert_eq!(toks("manufacturer's"), vec![(Word, "manufacturer".into()), (Possessive, "'s".into())]);
        assert_eq!(toks("manufacturer’s"), vec![(Word, "manufacturer".into()), (Possessive, "’s".into())]);
        assert_eq!(
            toks("operators' manual"),
            vec![(Word, "operators".into()), (Possessive, "'".into()), (Word, "manual".into())]
        );
        assert_eq!(toks("ISO's"), vec![(Word, "ISO".into()), (Possessive, "'s".into())]);
        assert_eq!(kinds("o'clock"), vec![Word]);
        let t = tokenize("isn’t", Span::new(0, "isn’t".len()));
        assert_eq!(t[0].lower, "isn't");
    }

    #[test]
    fn abbreviations() {
        assert_eq!(
            toks("e.g. i.e. a.m. N.B. U.S.A."),
            vec![
                (Abbrev, "e.g.".into()),
                (Abbrev, "i.e.".into()),
                (Abbrev, "a.m.".into()),
                (Abbrev, "N.B.".into()),
                (Abbrev, "U.S.A.".into())
            ]
        );
        assert_eq!(toks("No. 1"), vec![(Abbrev, "No.".into()), (Number, "1".into())]);
        assert_eq!(
            toks("The answer is No."),
            vec![
                (Word, "The".into()),
                (Word, "answer".into()),
                (Word, "is".into()),
                (Word, "No".into()),
                (Punct, ".".into())
            ]
        );
        assert_eq!(
            toks("cats, dogs, etc."),
            vec![
                (Word, "cats".into()),
                (Punct, ",".into()),
                (Word, "dogs".into()),
                (Punct, ",".into()),
                (Abbrev, "etc.".into())
            ]
        );
        assert_eq!(
            toks("Smith et al. said"),
            vec![(Word, "Smith".into()), (Abbrev, "et al.".into()), (Word, "said".into())]
        );
        assert_eq!(kinds("viz. cf. vs. Fig. 3"), vec![Abbrev, Abbrev, Abbrev, Abbrev, Number]);
    }

    #[test]
    fn numbers() {
        assert_eq!(
            toks("13 0.25 1,000 ±0.5 -5 10:30"),
            vec![
                (Number, "13".into()),
                (Number, "0.25".into()),
                (Number, "1,000".into()),
                (Number, "±0.5".into()),
                (Number, "-5".into()),
                (Number, "10:30".into())
            ]
        );
        assert_eq!(kinds("2, 6, and 7."), vec![Number, Punct, Number, Punct, Word, Number, Punct]);
        assert_eq!(toks("0.25 mm"), vec![(Number, "0.25".into()), (Word, "mm".into())]);
        assert_eq!(toks("10mm"), vec![(Number, "10".into()), (Word, "mm".into())]);
        assert_eq!(
            toks("10°C 10 °C 90°"),
            vec![
                (Number, "10".into()),
                (Symbol, "°C".into()),
                (Number, "10".into()),
                (Symbol, "°C".into()),
                (Number, "90".into()),
                (Symbol, "°".into())
            ]
        );
        assert_eq!(kinds("50%"), vec![Number, Symbol]);
        assert_eq!(kinds("A - B"), vec![Word, Punct, Word]);
        assert_eq!(toks("24-10-03"), vec![(Number, "24-10-03".into())]);
    }

    #[test]
    fn alnum_and_hyphenated() {
        assert_eq!(kinds("12K4 A320 BAT1 MK-2 1990s"), vec![Alnum; 5]);
        assert_eq!(kinds("first-aid forty-eight LOW-SPEED"), vec![Hyphenated; 3]);
        assert_eq!(kinds("three-"), vec![Word, Punct]);
        assert_eq!(toks("N·m"), vec![(Word, "N·m".into())]);
    }

    #[test]
    fn urls_and_email() {
        assert_eq!(
            toks("See https://example.com/a.b?c=1. Then"),
            vec![
                (Word, "See".into()),
                (Url, "https://example.com/a.b?c=1".into()),
                (Punct, ".".into()),
                (Word, "Then".into())
            ]
        );
        assert_eq!(kinds("www.my-site42.org"), vec![Url]);
        assert_eq!(
            toks("mail ops@example.co.uk."),
            vec![(Word, "mail".into()), (Url, "ops@example.co.uk".into()), (Punct, ".".into())]
        );
    }

    #[test]
    fn quotes_and_symbols() {
        assert_eq!(kinds("“Main Menu”"), vec![Symbol, Word, Word, Symbol]);
        assert_eq!(kinds("‘a’ \"b\""), vec![Symbol, Word, Symbol, Symbol, Word, Symbol]);
        assert_eq!(kinds("wait... now… = + & #"), vec![Word, Symbol, Word, Symbol, Symbol, Symbol, Symbol, Symbol]);
        assert_eq!(kinds("( ) [ ] – — / ; : ! ?"), vec![Punct; 11]);
    }

    #[test]
    fn spans_are_source_offsets() {
        let src = "xx “Valve” yy";
        let seg = Span::new(3, src.len() - 3);
        let t = tokenize(src, seg);
        assert_eq!(&src[t[1].span.start..t[1].span.end], "Valve");
        assert_eq!(t.len(), 3);
    }
}
