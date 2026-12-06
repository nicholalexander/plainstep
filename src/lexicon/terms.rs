//! Project term list: technical nouns (TN) and technical verbs (TV).
//!
//! File format: one term per line, `term<TAB>TN` or `term<TAB>TV`, with an optional third
//! field, the meaning: `charge<TAB>TV<TAB>to bill a payment card`. A final space-separated tag
//! (`term TN`) is also accepted, but that form has no meaning. Tag defaults to TN. `#` starts a
//! comment, so a meaning cannot contain `#`. Terms may be multi-word ("torque wrench").
//! Matching is case-insensitive. For TV terms, list the forms you use ("torque", "torques",
//! "torqued"). A meaning applies only to its own line.

use std::collections::HashMap;
use std::path::Path;

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub enum TermKind {
    Noun,
    Verb,
}

/// A multi-word entry: (all words, kind, meaning).
type MultiEntry = (Vec<String>, TermKind, Option<String>);

#[derive(Clone, Debug, Default)]
pub struct TermList {
    /// Word -> (kind, meaning).
    single: HashMap<String, (TermKind, Option<String>)>,
    /// First word -> multi-word entries that start with it, longest first.
    multi: HashMap<String, Vec<MultiEntry>>,
}

impl TermList {
    pub fn new() -> TermList {
        TermList::default()
    }

    pub fn parse(text: &str) -> TermList {
        let mut t = TermList::new();
        for line in text.lines() {
            let line = line.split('#').next().unwrap_or("").trim();
            if line.is_empty() {
                continue;
            }
            let (term, kind, meaning) = split_line(line);
            t.add_with_meaning(term, kind, meaning.as_deref());
        }
        t
    }

    pub fn load(path: &Path) -> Result<TermList, String> {
        std::fs::read_to_string(path).map(|s| TermList::parse(&s)).map_err(|e| format!("{}: {e}", path.display()))
    }

    pub fn merge(&mut self, other: TermList) {
        self.single.extend(other.single);
        for (k, v) in other.multi {
            let e = self.multi.entry(k).or_default();
            for item in v {
                // A later list replaces an entry with the same words.
                e.retain(|(w, _, _)| *w != item.0);
                e.push(item);
            }
            e.sort_by_key(|(w, _, _)| std::cmp::Reverse(w.len()));
        }
    }

    pub fn add(&mut self, term: &str, kind: TermKind) {
        self.add_with_meaning(term, kind, None);
    }

    /// Add an entry with an optional meaning (the third field of a term-list line).
    pub fn add_with_meaning(&mut self, term: &str, kind: TermKind, meaning: Option<&str>) {
        let words = normalize(term);
        let meaning = meaning.map(str::trim).filter(|m| !m.is_empty()).map(str::to_string);
        match words.len() {
            0 => {}
            1 => {
                self.single.insert(words.into_iter().next().unwrap(), (kind, meaning));
            }
            _ => {
                let e = self.multi.entry(words[0].clone()).or_default();
                e.retain(|(w, _, _)| *w != words);
                e.push((words, kind, meaning));
                e.sort_by_key(|(w, _, _)| std::cmp::Reverse(w.len()));
            }
        }
    }

    /// The meaning of an entry (as `entries`, `entry_for` or `multiword_entry_at` give it), if
    /// its line has one.
    pub fn meaning_for(&self, entry: &str) -> Option<&str> {
        let words = normalize(entry);
        match words.len() {
            0 => None,
            1 => self.single.get(&words[0]).and_then(|(_, m)| m.as_deref()),
            _ => self.multi.get(&words[0])?.iter().find(|(w, _, _)| *w == words).and_then(|(_, _, m)| m.as_deref()),
        }
    }

    /// Exact match, or the plural of a technical noun ("relays" for "relay", "boxes", "assemblies").
    pub fn get(&self, lower: &str) -> Option<TermKind> {
        if let Some((k, _)) = self.single.get(lower) {
            return Some(*k);
        }
        singulars(lower).into_iter().find_map(|s| match self.single.get(&s) {
            Some((TermKind::Noun, _)) => Some(TermKind::Noun),
            _ => None,
        })
    }

    /// Longest multi-word term starting at `words[0]` (lowercase). Returns (len, kind).
    /// The last word of a technical noun may be plural ("split pins" for "split pin").
    pub fn multiword_at(&self, words: &[&str]) -> Option<(usize, TermKind)> {
        self.multiword_match(words).map(|(w, k)| (w.len(), k))
    }

    /// The longest multi-word entry that matches at `words[0]`. Candidates are sorted longest first.
    fn multiword_match(&self, words: &[&str]) -> Option<(&[String], TermKind)> {
        let cands = self.multi.get(*words.first()?)?;
        cands
            .iter()
            .find(|(w, k, _)| {
                w.len() <= words.len()
                    && w.iter().zip(words).enumerate().all(|(n, (a, b))| {
                        a == b || (n + 1 == w.len() && *k == TermKind::Noun && singulars(b).iter().any(|s| s == a))
                    })
            })
            .map(|(w, k, _)| (w.as_slice(), *k))
    }

    /// Every entry as (term, kind), sorted by term. Multi-word terms are joined with spaces.
    pub fn entries(&self) -> Vec<(String, TermKind)> {
        let mut v: Vec<(String, TermKind)> = self.single.iter().map(|(k, (v, _))| (k.clone(), *v)).collect();
        for list in self.multi.values() {
            for (words, kind, _) in list {
                v.push((words.join(" "), *kind));
            }
        }
        v.sort();
        v.dedup();
        v
    }

    /// The entry that a single word matches (exact, or the singular of a TN plural).
    pub fn entry_for(&self, lower: &str) -> Option<String> {
        if self.single.contains_key(lower) {
            return Some(lower.to_string());
        }
        singulars(lower).into_iter().find(|s| matches!(self.single.get(s), Some((TermKind::Noun, _))))
    }

    /// The multi-word entry matched at `words[0]`, as (number of words, entry).
    pub fn multiword_entry_at(&self, words: &[&str]) -> Option<(usize, String)> {
        self.multiword_match(words).map(|(w, _)| (w.len(), w.join(" ")))
    }

    pub fn is_empty(&self) -> bool {
        self.single.is_empty() && self.multi.is_empty()
    }
}

fn normalize(term: &str) -> Vec<String> {
    term.to_lowercase().replace(['’', '‘'], "'").split_whitespace().map(str::to_string).collect()
}

/// Candidate singulars of a plural form: "relays" -> relay, "boxes" -> box, "assemblies" -> assembly.
pub fn singulars(w: &str) -> Vec<String> {
    let mut v = Vec::new();
    if let Some(s) = w.strip_suffix("ies").filter(|s| s.len() > 1) {
        v.push(format!("{s}y"));
    }
    if let Some(s) = w.strip_suffix("es").filter(|s| s.len() > 1) {
        v.push(s.to_string());
    }
    if let Some(s) = w.strip_suffix('s').filter(|s| s.len() > 1 && !s.ends_with('s')) {
        v.push(s.to_string());
    }
    v
}

/// One line without its comment: (term, kind, meaning). Tab-separated fields are term, tag and
/// meaning; empty fields (two tabs) are skipped. A line without a tab can end in a
/// space-separated tag, and has no meaning.
fn split_line(line: &str) -> (&str, TermKind, Option<String>) {
    let (head, tag, meaning) = if line.contains('\t') {
        let fields: Vec<&str> = line.split('\t').map(str::trim).filter(|f| !f.is_empty()).collect();
        let meaning = fields.get(2..).map(|m| m.join(" ")).filter(|m| !m.is_empty());
        (fields.first().copied().unwrap_or(""), fields.get(1).copied().unwrap_or("TN"), meaning)
    } else {
        match line.rsplit_once(' ') {
            Some((h, t)) if matches!(t, "TN" | "TV" | "tn" | "tv") => (h.trim(), t, None),
            _ => (line, "TN", None),
        }
    };
    let kind = if tag.eq_ignore_ascii_case("TV") { TermKind::Verb } else { TermKind::Noun };
    (head, kind, meaning)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn multiword_entry_is_the_one_that_matched() {
        // Three entries start with "battery" and have two words. Each use belongs to its own entry.
        let t = TermList::parse("battery cover\tTN\nbattery connector\tTN\nbattery terminal\tTN\n");
        assert_eq!(t.multiword_entry_at(&["battery", "connector"]), Some((2, "battery connector".to_string())));
        assert_eq!(t.multiword_entry_at(&["battery", "terminals", "x"]), Some((2, "battery terminal".to_string())));
        assert_eq!(t.multiword_entry_at(&["battery", "cover"]), Some((2, "battery cover".to_string())));
        assert_eq!(t.multiword_entry_at(&["battery", "charger"]), None);
    }

    #[test]
    fn parses_single_and_multi() {
        let t = TermList::parse("# c\ntorque wrench\tTN\ntorque TV\nPitot head\naltimeter\n");
        assert_eq!(t.get("torque"), Some(TermKind::Verb));
        assert_eq!(t.get("altimeter"), Some(TermKind::Noun));
        assert_eq!(t.multiword_at(&["pitot", "head", "x"]), Some((2, TermKind::Noun)));
        assert_eq!(t.multiword_at(&["torque", "wrench"]), Some((2, TermKind::Noun)));
        assert_eq!(t.multiword_at(&["pitot"]), None);
        assert_eq!(t.multiword_at(&["pitot", "heads"]), Some((2, TermKind::Noun)));
        assert_eq!(t.get("altimeters"), Some(TermKind::Noun));
        assert_eq!(t.get("torques"), None, "TV terms must list their forms");
    }

    #[test]
    fn parses_the_meaning_column() {
        let t = TermList::parse(
            "charge\tTV\tto bill a payment card  # field use\nbackup\tTN\ta copy of the data\n\
             valve\tTN # no meaning\nfuel pump\tTN\tthe pump that moves fuel\ntorque TV\n\
             spare\t\tTN\t\ta part that you keep\nplain\tTN\t\n",
        );
        assert_eq!(t.get("charge"), Some(TermKind::Verb));
        assert_eq!(t.meaning_for("charge"), Some("to bill a payment card"));
        assert_eq!(t.meaning_for("Backup"), Some("a copy of the data"));
        assert_eq!(t.meaning_for("valve"), None);
        assert_eq!(t.get("valve"), Some(TermKind::Noun));
        assert_eq!(t.meaning_for("fuel pump"), Some("the pump that moves fuel"));
        assert_eq!(t.get("torque"), Some(TermKind::Verb));
        assert_eq!(t.meaning_for("torque"), None);
        // Empty fields (two tabs) are skipped.
        assert_eq!(t.meaning_for("spare"), Some("a part that you keep"));
        assert_eq!(t.meaning_for("plain"), None);
        // A plural finds its entry, and the entry has the meaning.
        assert_eq!(t.entry_for("backups").as_deref(), Some("backup"));
        // The space-separated form has no meaning: "to bill" is part of the term.
        let t = TermList::parse("charge TV to bill\n");
        assert_eq!(t.meaning_for("charge"), None);
        assert!(t.entries().iter().any(|(e, _)| e == "charge tv to bill"));
    }

    #[test]
    fn a_later_list_replaces_the_meaning() {
        let mut t = TermList::parse("charge\tTV\tto bill a payment card\nfuel pump\tTN\told\n");
        t.merge(TermList::parse("charge\tTV\nfuel pump\tTN\tnew\n"));
        assert_eq!(t.meaning_for("charge"), None);
        assert_eq!(t.meaning_for("fuel pump"), Some("new"));
        assert_eq!(t.entries().len(), 2);
    }
}
