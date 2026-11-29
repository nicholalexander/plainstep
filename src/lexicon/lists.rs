//! Small embedded word lists used by rules. Each list is a `data/lists/*.txt` file
//! embedded with `include_str!` and parsed once.
//!
//! File format (all lists): one entry per line, `key<TAB>value`. `#` at the start of a
//! line starts a comment; blank lines are ignored. Keys are lowercase with straight
//! apostrophes. Where a value can hold several alternatives, they are `;`-separated.
//!
//! To add a list: add the data file, a `static` + accessor below, and a test.

use std::collections::HashMap;
use std::sync::OnceLock;

/// A parsed `key<TAB>value` list: ordered entries plus an index.
#[derive(Debug, Default)]
pub struct PairList {
    entries: Vec<(&'static str, &'static str)>,
    index: HashMap<&'static str, &'static str>,
}

impl PairList {
    /// Parse `key<TAB>value` lines. Panics on a malformed line (the lists are embedded,
    /// so this is a build-time data error caught by the tests).
    pub fn parse(text: &'static str) -> PairList {
        let mut list = PairList::default();
        for (n, line) in text.lines().enumerate() {
            let line = line.trim_end_matches('\r');
            if line.trim().is_empty() || line.starts_with('#') {
                continue;
            }
            let (k, v) = line.split_once('\t').unwrap_or_else(|| panic!("list line {}: missing tab: {line:?}", n + 1));
            let (k, v) = (k.trim(), v.trim());
            assert!(!k.is_empty() && !v.is_empty(), "list line {}: empty key or value", n + 1);
            if list.index.insert(k, v).is_none() {
                list.entries.push((k, v));
            }
        }
        list
    }

    pub fn get(&self, key: &str) -> Option<&'static str> {
        self.index.get(key).copied()
    }

    /// Alternatives of `key` (the value split on `;`).
    pub fn alternatives(&self, key: &str) -> Vec<&'static str> {
        self.get(key).map(|v| v.split(';').map(str::trim).filter(|s| !s.is_empty()).collect()).unwrap_or_default()
    }

    /// Entries in file order.
    pub fn entries(&self) -> &[(&'static str, &'static str)] {
        &self.entries
    }

    pub fn len(&self) -> usize {
        self.entries.len()
    }

    pub fn is_empty(&self) -> bool {
        self.entries.is_empty()
    }
}

macro_rules! embedded_list {
    ($(#[$doc:meta])* $name:ident, $file:literal) => {
        $(#[$doc])*
        pub fn $name() -> &'static PairList {
            static LIST: OnceLock<PairList> = OnceLock::new();
            LIST.get_or_init(|| PairList::parse(include_str!(concat!("../../data/lists/", $file))))
        }
    };
}

embedded_list!(
    /// Contractions -> expansion ("don't" -> "do not"). Rule 4.2.
    contractions,
    "contractions.txt"
);
embedded_list!(
    /// Latin abbreviations, compact form ("e.g.", "etal.") -> `;`-separated English replacements. GR-6.
    latin_abbreviations,
    "latin.txt"
);
embedded_list!(
    /// British -> American spelling, one surface form per entry ("colour" -> "color"). Rule 1.14.
    uk_us_spellings,
    "uk_us.txt"
);
embedded_list!(
    /// Gender-specific words -> `;`-separated neutral replacements. GR-7.
    gendered_words,
    "gendered.txt"
);

/// Expansion of a contraction. `lower` is lowercase; curly apostrophes are accepted.
pub fn contraction_expansion(lower: &str) -> Option<&'static str> {
    let norm = lower.replace(['’', '‘'], "'");
    contractions().get(&norm)
}

/// American spelling of a British surface form (lowercase), from the embedded list.
pub fn uk_to_us(lower: &str) -> Option<&'static str> {
    uk_us_spellings().get(lower)
}

/// Neutral replacements for a gender-specific word, or `None` if `lower` is not one.
pub fn gendered_replacements(lower: &str) -> Option<Vec<&'static str>> {
    gendered_words().get(lower).map(|_| gendered_words().alternatives(lower))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn lists_load() {
        assert!(contractions().len() >= 50);
        assert!(latin_abbreviations().len() >= 8);
        assert!(uk_us_spellings().len() >= 300);
        assert!(gendered_words().len() >= 10);
    }

    #[test]
    fn contraction_lookup() {
        assert_eq!(contraction_expansion("don't"), Some("do not"));
        assert_eq!(contraction_expansion("can’t"), Some("cannot"));
        assert_eq!(contraction_expansion("won't"), Some("will not"));
        assert_eq!(contraction_expansion("it's"), Some("it is"));
        assert_eq!(contraction_expansion("manufacturer's"), None);
        assert_eq!(contraction_expansion("its"), None);
    }

    #[test]
    fn contraction_keys_have_apostrophes() {
        for (k, _) in contractions().entries() {
            assert!(k.contains('\''), "{k}");
            assert_eq!(*k, k.to_lowercase());
        }
    }

    #[test]
    fn spelling_lookup() {
        assert_eq!(uk_to_us("colour"), Some("color"));
        assert_eq!(uk_to_us("aluminium"), Some("aluminum"));
        assert_eq!(uk_to_us("labelled"), Some("labeled"));
        assert_eq!(uk_to_us("organisations"), Some("organizations"));
        assert_eq!(uk_to_us("color"), None);
        // Plural noun "analyses" is also American spelling.
        for plural in ["analyses", "paralyses", "catalyses", "hydrolyses", "electrolyses"] {
            assert_eq!(uk_to_us(plural), None, "{plural}");
        }
        assert_eq!(uk_to_us("analysed"), Some("analyzed"));
    }

    #[test]
    fn no_uk_key_is_a_us_value() {
        let list = uk_us_spellings();
        for (uk, us) in list.entries() {
            assert_ne!(uk, us);
            assert!(list.get(us).is_none(), "'{us}' is both a US value and a UK key");
            assert_eq!(*uk, uk.to_lowercase());
            assert!(!uk.contains(' '), "{uk}");
        }
    }

    #[test]
    fn latin_and_gendered() {
        assert_eq!(latin_abbreviations().alternatives("e.g."), vec!["for example"]);
        assert_eq!(latin_abbreviations().alternatives("etal."), vec!["and others"]);
        assert_eq!(gendered_replacements("he").unwrap()[0], "they");
        assert!(gendered_replacements("they").is_none());
    }
}
