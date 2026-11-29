//! Lexicon: the STE dictionary, morphology, project term list, small word lists.

pub mod dictionary;
pub mod function_words;
pub mod lists;
pub mod morphology;
pub mod pos;
pub mod terms;

pub use dictionary::{Analysis, Dictionary, Entry, Form, Pos, Sense};
pub use terms::{TermKind, TermList};
