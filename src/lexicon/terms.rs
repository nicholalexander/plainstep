//! Project term list: technical nouns (TN) and technical verbs (TV).
//!
//! File format: one term per line, `term<TAB>TN` or `term<TAB>TV` (also accepts
//! `term TN` with a final space-separated tag). Tag defaults to TN. `#` starts a comment.
//! Terms may be multi-word ("torque wrench"). Matching is case-insensitive.
//! For TV terms, list the forms you use ("torque", "torques", "torqued").

use std::collections::HashMap;
use std::path::Path;

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub enum TermKind {
    Noun,
    Verb,
}

#[derive(Clone, Debug, Default)]
pub struct TermList {
    single: HashMap<String, TermKind>,
    /// First word -> (all words, kind), longest first.
    multi: HashMap<String, Vec<(Vec<String>, TermKind)>>,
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
            let (term, kind) = split_tag(line);
            t.add(term, kind);
        }
        t
    }

    pub fn load(path: &Path) -> Result<TermList, String> {
        std::fs::read_to_string(path).map(|s| TermList::parse(&s)).map_err(|e| format!("{}: {e}", path.display()))
    }

    pub fn merge(&mut self, other: TermList) {
        self.single.extend(other.single);
        for (k, mut v) in other.multi {
            let e = self.multi.entry(k).or_default();
            e.append(&mut v);
            e.sort_by_key(|(w, _)| std::cmp::Reverse(w.len()));
        }
    }

    pub fn add(&mut self, term: &str, kind: TermKind) {
        let words: Vec<String> =
            term.to_lowercase().replace(['’', '‘'], "'").split_whitespace().map(str::to_string).collect();
        match words.len() {
            0 => {}
            1 => {
                self.single.insert(words.into_iter().next().unwrap(), kind);
            }
            _ => {
                let e = self.multi.entry(words[0].clone()).or_default();
                e.push((words, kind));
                e.sort_by_key(|(w, _)| std::cmp::Reverse(w.len()));
            }
        }
    }

    /// Exact match, or the plural of a technical noun ("relays" for "relay", "boxes", "assemblies").
    pub fn get(&self, lower: &str) -> Option<TermKind> {
        if let Some(k) = self.single.get(lower) {
            return Some(*k);
        }
        singulars(lower).into_iter().find_map(|s| match self.single.get(&s) {
            Some(TermKind::Noun) => Some(TermKind::Noun),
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
            .find(|(w, k)| {
                w.len() <= words.len()
                    && w.iter().zip(words).enumerate().all(|(n, (a, b))| {
                        a == b || (n + 1 == w.len() && *k == TermKind::Noun && singulars(b).iter().any(|s| s == a))
                    })
            })
            .map(|(w, k)| (w.as_slice(), *k))
    }

    /// Every entry as (term, kind), sorted by term. Multi-word terms are joined with spaces.
    pub fn entries(&self) -> Vec<(String, TermKind)> {
        let mut v: Vec<(String, TermKind)> = self.single.iter().map(|(k, v)| (k.clone(), *v)).collect();
        for list in self.multi.values() {
            for (words, kind) in list {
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
        singulars(lower).into_iter().find(|s| self.single.get(s) == Some(&TermKind::Noun))
    }

    /// The multi-word entry matched at `words[0]`, as (number of words, entry).
    pub fn multiword_entry_at(&self, words: &[&str]) -> Option<(usize, String)> {
        self.multiword_match(words).map(|(w, _)| (w.len(), w.join(" ")))
    }

    pub fn is_empty(&self) -> bool {
        self.single.is_empty() && self.multi.is_empty()
    }
}

/// Candidate singulars of a plural form: "relays" -> relay, "boxes" -> box, "assemblies" -> assembly.
fn singulars(w: &str) -> Vec<String> {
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

fn split_tag(line: &str) -> (&str, TermKind) {
    let (head, tag) = match line.rsplit_once('\t') {
        Some((h, t)) => (h.trim(), t.trim()),
        None => match line.rsplit_once(' ') {
            Some((h, t)) if matches!(t, "TN" | "TV" | "tn" | "tv") => (h.trim(), t),
            _ => (line, "TN"),
        },
    };
    let kind = if tag.eq_ignore_ascii_case("TV") { TermKind::Verb } else { TermKind::Noun };
    (head, kind)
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
}
