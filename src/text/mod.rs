//! Text model: tokens -> sentences -> paragraphs -> document.
//!
//! All spans are byte ranges into the ORIGINAL source, so diagnostics map back
//! exactly even for Markdown input.

pub mod lexdata;
pub mod segment;
pub mod token;
pub mod tokenizer;
pub mod wordcount;

use crate::config::Mode;
use crate::diagnostic::Span;
use crate::source::{BlockKind, InputFormat};
pub use token::{Token, TokenKind};

/// Procedural (instruction, 20-word limit) or descriptive (25-word limit).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum SentenceKind {
    Procedural,
    #[default]
    Descriptive,
}

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Sentence {
    /// Tokens of this sentence. A parenthetical group appears here as ONE
    /// `TokenKind::Paren` token; its contents are a separate sentence in `children`.
    /// A leading step number ("1.", "(a)") and a leading label ("NOTE:") are NOT tokens.
    pub tokens: Vec<Token>,
    pub kind: SentenceKind,
    pub block: BlockKind,
    /// Leading label of the paragraph/block this sentence belongs to, uppercased
    /// without the colon (e.g. "NOTE", "WARNING", "CAUTION", "DANGER").
    pub label: Option<String>,
    /// Word count according to STE rules 8.4–8.7.
    pub word_count: u32,
    pub span: Span,
    /// True if the sentence ended with a colon (vertical-list lead-in, rule 8.4).
    pub ends_with_colon: bool,
    /// True for the first sentence of its paragraph/block.
    pub first_in_block: bool,
    /// Parenthetical sentences (rule 8.5).
    pub children: Vec<Sentence>,
}

impl Sentence {
    /// Word tokens (Word, Hyphenated, Contraction) in order.
    pub fn words(&self) -> impl Iterator<Item = &Token> {
        self.tokens.iter().filter(|t| t.is_wordlike())
    }
}

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Paragraph {
    pub block: BlockKind,
    pub label: Option<String>,
    pub sentences: Vec<Sentence>,
    pub span: Span,
}

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Document {
    pub paragraphs: Vec<Paragraph>,
}

impl Document {
    /// Visit every sentence, including parenthetical children (depth-first).
    pub fn for_each_sentence<'a>(&'a self, f: &mut dyn FnMut(&'a Sentence)) {
        fn walk<'a>(s: &'a Sentence, f: &mut dyn FnMut(&'a Sentence)) {
            f(s);
            for c in &s.children {
                walk(c, f);
            }
        }
        for p in &self.paragraphs {
            for s in &p.sentences {
                walk(s, f);
            }
        }
    }
}

/// Options for parsing. `is_imperative_verb` decides whether a lowercase word is the
/// base (imperative) form of an approved verb or project TV term; the lexicon supplies it.
pub struct ParseOptions<'a> {
    pub format: InputFormat,
    pub mode: Mode,
    pub is_imperative_verb: &'a dyn Fn(&str) -> bool,
}

/// Parse a source into a document.
pub fn parse(src: &str, opts: &ParseOptions) -> Document {
    segment::parse(src, opts)
}
