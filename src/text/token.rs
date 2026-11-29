//! Tokens.

use crate::diagnostic::Span;

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum TokenKind {
    /// Ordinary word: "remove", "valve", "Smith".
    Word,
    /// Word with internal hyphens: "first-aid", "forty-eight". Counts as 1 word (8.7).
    /// Parts can be obtained with `Token::hyphen_parts`.
    Hyphenated,
    /// Contraction: "don't", "isn't", "it's", "we'll" (rule 4.2). `text` keeps the original.
    Contraction,
    /// Possessive suffix "'s" / "’s" / trailing "'" following a word (GR-8): "manufacturer" + "'s",
    /// "operators" + "'". Emitted as its own token directly after the word it belongs to (a Word,
    /// or an Abbrev/Alnum such as "ISO's"). "it's", "that's", "let's" … are Contractions.
    Possessive,
    /// Number: "13", "0.25", "1,000", "±0.5", "-5", "10:30", "1/2", "24-10-03". Spelled numbers
    /// ("three", "twenty-one") are Words/Hyphenated. "10 °C" and "10°C" are Number "10" + Unit "°C".
    Number,
    /// Alphanumeric identifier: "12K4", "A320", "BAT1", "MK-2", "2nd". "No. 1" is Abbrev+Number
    /// (wordcount joins them).
    Alnum,
    /// Abbreviation: dotted, ONE token including the dots ("a.m.", "e.g.", "etc.", "et al.", "N.B.",
    /// "No." before a number), or an ALL-CAPS acronym of 2 to 6 letters ("ISO", "PC") in a
    /// mixed-case sentence. In an all-caps sentence, acronyms stay Words.
    Abbrev,
    /// Unit of measurement, only directly after a Number: "mm", "kPa", "°C", "kg", "mA", "%",
    /// "m/s", and multi-word units as ONE token ("degrees Celsius"). Elsewhere "in"/"m"/"A" are Words.
    Unit,
    /// Quoted text including the quotes: “Main Menu”, "…", ‘…’. Counts as 1 word, not
    /// word-checked. Markdown inline code (`x`) is also a Quoted token.
    Quoted,
    /// A parenthetical group "(...)" including parentheses. Counts as 1 word; its
    /// contents are a child sentence.
    Paren,
    /// URL or e-mail address. Counts as 1 word.
    Url,
    /// Punctuation: one char, e.g. "," ";" ":" "." "?" "!" "(" ")" "[" "]" "-" "–" "—" "/".
    Punct,
    /// Any other symbol: "+", "=", "&", "#", "…", "...", and unpaired quote marks.
    Symbol,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Token {
    pub kind: TokenKind,
    /// Text exactly as in the source.
    pub text: String,
    /// Lowercased text with curly apostrophes normalised to `'`. Used for lookups.
    pub lower: String,
    pub span: Span,
}

impl Token {
    pub fn new(kind: TokenKind, text: &str, span: Span) -> Token {
        let lower = text.to_lowercase().replace(['’', '‘'], "'");
        Token { kind, text: text.to_string(), lower, span }
    }

    /// Word, Hyphenated or Contraction.
    pub fn is_wordlike(&self) -> bool {
        matches!(self.kind, TokenKind::Word | TokenKind::Hyphenated | TokenKind::Contraction)
    }

    pub fn is_punct(&self, c: char) -> bool {
        self.kind == TokenKind::Punct && self.text.starts_with(c) && self.text.chars().count() == 1
    }

    /// Lowercased parts of a hyphenated token ("first-aid" -> ["first", "aid"]).
    pub fn hyphen_parts(&self) -> Vec<&str> {
        self.lower.split('-').filter(|p| !p.is_empty()).collect()
    }

    /// First char uppercase, at least one lowercase char after it ("Smith", not "ISO").
    pub fn is_capitalized(&self) -> bool {
        let mut chars = self.text.chars();
        matches!(chars.next(), Some(c) if c.is_uppercase()) && self.text.chars().any(|c| c.is_lowercase())
    }

    /// Every letter is uppercase and there are at least two letters ("ISO", "LOW-SPEED").
    pub fn is_all_caps(&self) -> bool {
        let letters: Vec<char> = self.text.chars().filter(|c| c.is_alphabetic()).collect();
        letters.len() >= 2 && letters.iter().all(|c| c.is_uppercase())
    }
}
