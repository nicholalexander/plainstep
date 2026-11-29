//! Deterministic inflection stripping: surface form -> candidate (lemma, form) pairs.
//! Used only when a surface form is not listed in the dictionary.
//!
//! The rules over-generate on purpose ("filled" gives both "fill" and "fil"); the dictionary
//! keeps only candidates whose lemma is an entry with a matching part of speech.

use super::dictionary::Form;

const MIN_STEM: usize = 2;

fn is_vowel(c: u8) -> bool {
    matches!(c, b'a' | b'e' | b'i' | b'o' | b'u')
}

/// "stopp" -> "stop", "hott" -> "hot". Only for a doubled final consonant.
fn undouble(stem: &str) -> Option<String> {
    let b = stem.as_bytes();
    let n = b.len();
    if n >= 3 && b[n - 1] == b[n - 2] && b[n - 1].is_ascii_alphabetic() && !is_vowel(b[n - 1]) {
        Some(stem[..n - 1].to_string())
    } else {
        None
    }
}

fn ends_sibilant(stem: &str) -> bool {
    stem.ends_with('s')
        || stem.ends_with('x')
        || stem.ends_with('z')
        || stem.ends_with("ch")
        || stem.ends_with("sh")
        || stem.ends_with('o')
}

fn push(out: &mut Vec<(String, Form)>, lemma: String, form: Form) {
    if lemma.len() >= MIN_STEM && !out.iter().any(|(l, f)| *l == lemma && *f == form) {
        out.push((lemma, form));
    }
}

/// `stem` + "e" ("remov" -> "remove"), only when the stripped stem itself is long enough, so
/// "bed" does not give "be" and "ring" does not give "re".
fn push_restored(out: &mut Vec<(String, Form)>, stem: &str, form: Form) {
    if stem.len() >= MIN_STEM {
        push(out, format!("{stem}e"), form);
    }
}

/// Candidate lemmas for a lowercase surface form, most likely first.
///
/// - `-s` / `-es` / `-ies`->`y`: [`Form::Plural`] and [`Form::ThirdSg`]
/// - `-ed` / `-d` / `-ied`->`y`, with doubled-consonant undoubling: [`Form::PastOrPastPart`]
/// - `-ing`, with `e` restoration, undoubling and `-ying`->`ie`: [`Form::Ing`]
/// - `-er` / `-est` (also `-ier`/`-iest`->`y`, undoubling, `e` restoration):
///   [`Form::Comparative`] / [`Form::Superlative`]
pub fn candidates(lower: &str) -> Vec<(String, Form)> {
    let mut out = Vec::new();
    if !lower.is_ascii() || lower.len() < MIN_STEM + 1 {
        return out;
    }
    let w = lower;

    // -s / -es / -ies
    if let Some(stem) = w.strip_suffix("ies").filter(|s| s.len() >= MIN_STEM) {
        for f in [Form::Plural, Form::ThirdSg] {
            push(&mut out, format!("{stem}y"), f);
        }
    }
    if let Some(stem) = w.strip_suffix("es").filter(|s| ends_sibilant(s)) {
        for f in [Form::Plural, Form::ThirdSg] {
            push(&mut out, stem.to_string(), f);
        }
    }
    if let Some(stem) = w.strip_suffix('s').filter(|s| !s.ends_with('s') && !s.ends_with('\'')) {
        for f in [Form::Plural, Form::ThirdSg] {
            push(&mut out, stem.to_string(), f);
        }
    }

    // -ed / -d / -ied
    if let Some(stem) = w.strip_suffix("ied") {
        push(&mut out, format!("{stem}y"), Form::PastOrPastPart);
    }
    if let Some(stem) = w.strip_suffix("ed") {
        push_restored(&mut out, stem, Form::PastOrPastPart); // "removed" -> "remove"
        push(&mut out, stem.to_string(), Form::PastOrPastPart); // "adjusted" -> "adjust"
        if let Some(u) = undouble(stem) {
            push(&mut out, u, Form::PastOrPastPart); // "stopped" -> "stop"
        }
    }

    // -ing
    if let Some(stem) = w.strip_suffix("ing") {
        push(&mut out, stem.to_string(), Form::Ing); // "installing" -> "install"
        push_restored(&mut out, stem, Form::Ing); // "removing" -> "remove"
        if let Some(u) = undouble(stem) {
            push(&mut out, u, Form::Ing); // "cutting" -> "cut"
        }
        if let Some(s) = stem.strip_suffix('y') {
            push(&mut out, format!("{s}ie"), Form::Ing); // "tying" -> "tie"
        }
    }

    // -er / -est
    for (suffix, form) in [("est", Form::Superlative), ("er", Form::Comparative)] {
        let Some(stem) = w.strip_suffix(suffix) else { continue };
        if let Some(s) = stem.strip_suffix('i') {
            push(&mut out, format!("{s}y"), form); // "easier" -> "easy"
        }
        push(&mut out, stem.to_string(), form); // "harder" -> "hard"
        push_restored(&mut out, stem, form); // "larger" -> "large"
        if let Some(u) = undouble(stem) {
            push(&mut out, u, form); // "hotter" -> "hot"
        }
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    fn has(word: &str, lemma: &str, form: Form) -> bool {
        candidates(word).iter().any(|(l, f)| l == lemma && *f == form)
    }

    #[test]
    fn plurals_and_third_person() {
        assert!(has("valves", "valve", Form::Plural));
        assert!(has("valves", "valve", Form::ThirdSg));
        assert!(has("supplies", "supply", Form::Plural));
        assert!(has("pushes", "push", Form::ThirdSg));
        assert!(has("boxes", "box", Form::Plural));
        assert!(has("uses", "use", Form::ThirdSg));
        assert!(!candidates("glass").iter().any(|(l, _)| l == "glas"));
    }

    #[test]
    fn past_forms() {
        assert!(has("removed", "remove", Form::PastOrPastPart));
        assert!(has("adjusted", "adjust", Form::PastOrPastPart));
        assert!(has("stopped", "stop", Form::PastOrPastPart));
        assert!(has("supplied", "supply", Form::PastOrPastPart));
        assert!(has("ensured", "ensure", Form::PastOrPastPart));
        assert!(has("filled", "fill", Form::PastOrPastPart));
    }

    #[test]
    fn ing_forms() {
        assert!(has("removing", "remove", Form::Ing));
        assert!(has("installing", "install", Form::Ing));
        assert!(has("cutting", "cut", Form::Ing));
        assert!(has("tying", "tie", Form::Ing));
    }

    #[test]
    fn comparatives() {
        assert!(has("larger", "large", Form::Comparative));
        assert!(has("largest", "large", Form::Superlative));
        assert!(has("harder", "hard", Form::Comparative));
        assert!(has("hotter", "hot", Form::Comparative));
        assert!(has("easiest", "easy", Form::Superlative));
    }

    #[test]
    fn deterministic_and_bounded() {
        assert_eq!(candidates("removing"), candidates("removing"));
        assert!(candidates("is").is_empty());
        assert!(candidates("ok").is_empty());
        assert!(candidates("café").is_empty());
        // The stripped stem must be long enough before an "e" is restored.
        assert!(!has("bed", "be", Form::PastOrPastPart));
        assert!(has("used", "use", Form::PastOrPastPart));
    }
}
