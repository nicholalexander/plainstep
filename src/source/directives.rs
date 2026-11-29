//! Inline directives:
//!   `plainstep-disable-next-line [IDS]`
//!   `plainstep-disable [IDS]` ... `plainstep-enable [IDS]`
//!
//! A directive is a whole line that starts (after indentation) with a comment marker:
//! `<!--`, `#` (any number) or `//`, then the directive. IDS is a comma/space separated
//! list of rule IDs ("1.1", "STE-1.1", "gr6", "GR-6" are normalised with
//! `rules::normalize_id`); no IDS means all rules. Anything after ` -- ` is a comment.
//!
//! - `disable-next-line` applies to the next line that is not itself a directive line.
//! - `disable` lasts until a matching `enable`, or the end of the file.
//! - `enable` with no IDS re-enables everything; with IDS it re-enables those rules
//!   (also inside a `disable` of all rules).
//!
//! Directive lines are not prose: plain-text and Markdown block extraction skip them.

use crate::rules::normalize_id;

#[derive(Clone, Debug, PartialEq, Eq)]
enum Ids {
    All,
    Some(Vec<String>),
}

impl Ids {
    fn contains(&self, norm: &str) -> bool {
        match self {
            Ids::All => true,
            Ids::Some(v) => v.iter().any(|i| i == norm),
        }
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
enum Kind {
    DisableNextLine,
    Disable,
    Enable,
}

#[derive(Debug, Default)]
pub struct Suppressions {
    /// (line, disable?, ids) for disable/enable, in line order.
    ranges: Vec<(u32, bool, Ids)>,
    /// (target line, ids) for disable-next-line, in line order.
    next_line: Vec<(u32, Ids)>,
}

/// Parse a directive from one line, if the line is a directive line.
fn parse_line(line: &str) -> Option<(Kind, Ids)> {
    let t = line.trim_start();
    let rest = if let Some(r) = t.strip_prefix("<!--") {
        r
    } else if let Some(r) = t.strip_prefix("//") {
        r
    } else if t.starts_with('#') {
        t.trim_start_matches('#')
    } else {
        return None;
    };
    let rest = rest.trim_start().strip_prefix("plainstep-")?;
    let (kind, rest) = if let Some(r) = rest.strip_prefix("disable-next-line") {
        (Kind::DisableNextLine, r)
    } else if let Some(r) = rest.strip_prefix("disable") {
        (Kind::Disable, r)
    } else if let Some(r) = rest.strip_prefix("enable") {
        (Kind::Enable, r)
    } else {
        return None;
    };
    // The keyword must end here ("plainstep-disabled" is not a directive).
    if !(rest.is_empty() || rest.starts_with(char::is_whitespace) || rest.starts_with("-->")) {
        return None;
    }
    let mut body = rest;
    for end in ["-->", "*/"] {
        if let Some(p) = body.find(end) {
            body = &body[..p];
        }
    }
    let mut ids = Vec::new();
    for word in body.split(|c: char| c == ',' || c.is_whitespace()).filter(|w| !w.is_empty()) {
        if word == "--" {
            break;
        }
        if word.eq_ignore_ascii_case("all") {
            return Some((kind, Ids::All));
        }
        ids.push(normalize_id(word));
    }
    Some((kind, if ids.is_empty() { Ids::All } else { Ids::Some(ids) }))
}

/// Is this source line a directive line (and therefore not prose)?
pub fn is_directive_line(line: &str) -> bool {
    let t = line.trim_start();
    (t.starts_with("<!--") || t.starts_with('#') || t.starts_with("//"))
        && t.contains("plainstep-")
        && parse_line(t).is_some()
}

/// Byte ranges (start, end) of every directive line in `src`, in order.
pub fn directive_line_ranges(src: &str) -> Vec<(usize, usize)> {
    let mut out = Vec::new();
    let mut offset = 0;
    for line in src.split_inclusive('\n') {
        if line.contains("plainstep-") && is_directive_line(line) {
            out.push((offset, offset + line.len()));
        }
        offset += line.len();
    }
    out
}

impl Suppressions {
    pub fn parse(src: &str) -> Self {
        let mut s = Suppressions::default();
        let mut pending: Vec<Ids> = Vec::new();
        for (idx, line) in src.lines().enumerate() {
            let n = idx as u32 + 1;
            let parsed = if line.contains("plainstep-") { parse_line(line) } else { None };
            match parsed {
                Some((Kind::DisableNextLine, ids)) => pending.push(ids),
                Some((Kind::Disable, ids)) => s.ranges.push((n, true, ids)),
                Some((Kind::Enable, ids)) => s.ranges.push((n, false, ids)),
                None => {
                    for ids in pending.drain(..) {
                        s.next_line.push((n, ids));
                    }
                }
            }
        }
        s
    }

    /// Is `rule` suppressed on 1-based `line`?
    pub fn is_suppressed(&self, rule: &str, line: u32) -> bool {
        if self.ranges.is_empty() && self.next_line.is_empty() {
            return false;
        }
        let norm = normalize_id(rule);
        if self.next_line.iter().any(|(l, ids)| *l == line && ids.contains(&norm)) {
            return true;
        }
        // Replay disable/enable directives above `line`.
        let mut all = false;
        let mut except: Vec<&str> = Vec::new();
        let mut disabled: Vec<&str> = Vec::new();
        for (l, disable, ids) in &self.ranges {
            if *l >= line {
                break;
            }
            match (disable, ids) {
                (true, Ids::All) => {
                    all = true;
                    except.clear();
                }
                (true, Ids::Some(v)) => {
                    for id in v {
                        if all {
                            except.retain(|e| e != id);
                        } else if !disabled.contains(&id.as_str()) {
                            disabled.push(id);
                        }
                    }
                }
                (false, Ids::All) => {
                    all = false;
                    except.clear();
                    disabled.clear();
                }
                (false, Ids::Some(v)) => {
                    for id in v {
                        disabled.retain(|d| d != id);
                        if all {
                            except.push(id);
                        }
                    }
                }
            }
        }
        (all && !except.contains(&norm.as_str())) || disabled.contains(&norm.as_str())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn next_line() {
        let src = "<!-- plainstep-disable-next-line 1.1, gr6 -->\nfoo\nbar\n";
        let s = Suppressions::parse(src);
        assert!(s.is_suppressed("STE-1.1", 2));
        assert!(s.is_suppressed("GR-6", 2));
        assert!(!s.is_suppressed("STE-8.1", 2));
        assert!(!s.is_suppressed("STE-1.1", 3));
    }

    #[test]
    fn next_line_all_and_stacked() {
        let src = "# plainstep-disable-next-line\n// plainstep-disable-next-line STE-8.1\ntext\n";
        let s = Suppressions::parse(src);
        assert!(s.is_suppressed("STE-1.1", 3));
        assert!(s.is_suppressed("STE-8.1", 3));
        assert!(!s.is_suppressed("STE-1.1", 4));
    }

    #[test]
    fn ranges() {
        let src = "a\n<!-- plainstep-disable STE-1.1 -->\nb\nc\n<!-- plainstep-enable 1.1 -->\nd\n";
        let s = Suppressions::parse(src);
        assert!(!s.is_suppressed("STE-1.1", 1));
        assert!(s.is_suppressed("STE-1.1", 3));
        assert!(s.is_suppressed("1.1", 4));
        assert!(!s.is_suppressed("STE-8.1", 4));
        assert!(!s.is_suppressed("STE-1.1", 6));
    }

    #[test]
    fn disable_all_until_eof_with_exception() {
        let src = "# plainstep-disable\nx\n# plainstep-enable gr-8\ny\n";
        let s = Suppressions::parse(src);
        assert!(s.is_suppressed("STE-5.1", 2));
        assert!(s.is_suppressed("GR-8", 2));
        assert!(s.is_suppressed("STE-5.1", 4));
        assert!(!s.is_suppressed("GR-8", 4));
        assert!(s.is_suppressed("STE-5.1", 100));
    }

    #[test]
    fn not_directives() {
        assert!(!is_directive_line("Use plainstep-disable to turn rules off."));
        assert!(!is_directive_line("# plainstep-disabled"));
        assert!(is_directive_line("  <!-- plainstep-enable -->"));
        assert!(is_directive_line("## plainstep-disable 1.1 -- reason here"));
        let s = Suppressions::parse("Use plainstep-disable here.\nfoo\n");
        assert!(!s.is_suppressed("STE-1.1", 2));
    }

    #[test]
    fn comment_after_ids() {
        assert_eq!(
            parse_line("# plainstep-disable 1.1 8.1 -- because"),
            Some((Kind::Disable, Ids::Some(vec!["STE-1.1".into(), "STE-8.1".into()])))
        );
    }
}
