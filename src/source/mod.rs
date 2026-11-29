//! Source handling: positions, Markdown prose extraction, inline directives.

pub mod directives;
pub mod line_index;
pub mod markdown;

/// Input format of a source file.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum InputFormat {
    #[default]
    Plain,
    Markdown,
}

impl InputFormat {
    /// `.md` / `.markdown` => Markdown, everything else => Plain.
    pub fn from_path(path: &std::path::Path) -> InputFormat {
        match path.extension().and_then(|e| e.to_str()).map(|e| e.to_ascii_lowercase()) {
            Some(e) if e == "md" || e == "markdown" => InputFormat::Markdown,
            _ => InputFormat::Plain,
        }
    }
}

use crate::diagnostic::Span;

/// Structural kind of a prose block.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum BlockKind {
    #[default]
    Paragraph,
    Heading,
    ListItem,
}

/// A unit of prose (paragraph, heading, list item) made of one or more source
/// segments. Segments are byte ranges into the ORIGINAL source; anything between
/// segments (Markdown syntax, inline code, URLs) is not prose and is not linted.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Block {
    pub kind: BlockKind,
    pub segments: Vec<Span>,
    /// Atomic spans (Markdown inline code). Each becomes ONE `Quoted` token: it counts
    /// as one word (quoted text, rule 8.6) and its contents are never word-checked.
    pub atoms: Vec<Span>,
}

/// Split a source into prose blocks.
pub fn blocks(src: &str, format: InputFormat) -> Vec<Block> {
    match format {
        InputFormat::Plain => plain_blocks(src),
        InputFormat::Markdown => markdown::blocks(src),
    }
}

/// Plain text:
/// - a blank line separates paragraphs;
/// - a line that starts with a list marker ("- ", "* ", "• ", "1.", "1)", "(1)", "a.", "(a)")
///   starts a `ListItem` block; the marker is not part of any segment (step numbers are
///   not counted, rule 8.6.1);
/// - a line indented deeper than its list marker continues that item; a line that is
///   not indented deeper ends the list and starts a paragraph;
/// - directive lines (`# plainstep-disable …`) are not prose and are skipped.
///
/// Each line is its own segment (trimmed); sentences may span segments.
pub fn plain_blocks(src: &str) -> Vec<Block> {
    let mut out = Vec::new();
    let mut cur: Option<Block> = None;
    let mut marker_indent = 0usize;
    let mut offset = 0;
    for line in src.split_inclusive('\n') {
        let line_start = offset;
        offset += line.len();
        let body = line.trim_end();
        let content = body.trim_start();
        if content.is_empty() {
            if let Some(b) = cur.take() {
                out.push(b);
            }
            continue;
        }
        if directives::is_directive_line(body) {
            continue;
        }
        let lead = body.len() - content.len();
        let indent = body[..lead].chars().map(|c| if c == '\t' { 4 } else { 1 }).sum::<usize>();
        if let Some(mlen) = list_marker(content) {
            if let Some(b) = cur.take() {
                out.push(b);
            }
            marker_indent = indent;
            let start = line_start + lead + mlen;
            let seg = Span::new(start, line_start + body.len());
            cur = Some(Block { kind: BlockKind::ListItem, segments: vec![seg], atoms: Vec::new() });
            continue;
        }
        let seg = Span::new(line_start + lead, line_start + body.len());
        match &mut cur {
            Some(b) if b.kind == BlockKind::ListItem && indent <= marker_indent => {
                out.push(cur.take().unwrap());
                cur = Some(Block { kind: BlockKind::Paragraph, segments: vec![seg], atoms: Vec::new() });
            }
            Some(b) => b.segments.push(seg),
            None => cur = Some(Block { kind: BlockKind::Paragraph, segments: vec![seg], atoms: Vec::new() }),
        }
    }
    if let Some(b) = cur {
        out.push(b);
    }
    out
}

/// If `s` (a line without its indentation) starts with a list marker, return the byte
/// length of the marker plus the whitespace after it.
///
/// Bullets: `-`, `*`, `+`, `•`, `◦`, `‣`, `–` followed by whitespace.
/// Step identifiers: `1.`, `1)`, `1.2.`, `(1)`, `a.`, `a)`, `(a)`, `(A)` followed by
/// whitespace and then an uppercase letter, digit, quote or "(" — so a wrapped line
/// such as "(2) in the flange" is not taken for a list item.
pub fn list_marker(s: &str) -> Option<usize> {
    let ws_len = |rest: &str| rest.len() - rest.trim_start().len();
    let mut chars = s.chars();
    let first = chars.next()?;
    if matches!(first, '-' | '*' | '+' | '•' | '◦' | '‣' | '–') {
        let rest = &s[first.len_utf8()..];
        let ws = ws_len(rest);
        if ws > 0 && !rest.trim().is_empty() {
            return Some(first.len_utf8() + ws);
        }
        return None;
    }
    let b = s.as_bytes();
    let mlen = if first == '(' {
        let close = s[1..].find(')')? + 1;
        let inner = &s[1..close];
        let ok = (!inner.is_empty() && inner.len() <= 3 && inner.bytes().all(|c| c.is_ascii_digit()))
            || (inner.len() == 1 && inner.bytes().all(|c| c.is_ascii_alphabetic()));
        if !ok {
            return None;
        }
        close + 1
    } else if first.is_ascii_digit() {
        let mut i = 0;
        loop {
            let st = i;
            while i < b.len() && b[i].is_ascii_digit() {
                i += 1;
            }
            if i == st || i - st > 3 {
                return None;
            }
            if i + 1 < b.len() && b[i] == b'.' && b[i + 1].is_ascii_digit() {
                i += 1;
                continue;
            }
            break;
        }
        if i < b.len() && (b[i] == b'.' || b[i] == b')') {
            i + 1
        } else {
            return None;
        }
    } else if first.is_ascii_alphabetic() && b.len() > 1 && (b[1] == b'.' || b[1] == b')') {
        2
    } else {
        return None;
    };
    let rest = &s[mlen..];
    let ws = ws_len(rest);
    if ws == 0 {
        return None;
    }
    let next = rest[ws..].chars().next()?;
    if next.is_uppercase() || next.is_ascii_digit() || "“\"‘'(".contains(next) { Some(mlen + ws) } else { None }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn texts(src: &str) -> Vec<(BlockKind, Vec<&str>)> {
        plain_blocks(src)
            .into_iter()
            .map(|b| (b.kind, b.segments.iter().map(|s| &src[s.start..s.end]).collect()))
            .collect()
    }

    #[test]
    fn markers() {
        assert_eq!(list_marker("- The motor"), Some(2));
        assert_eq!(list_marker("• A brush"), Some(4));
        assert_eq!(list_marker("1. Remove"), Some(3));
        assert_eq!(list_marker("12) Remove"), Some(4));
        assert_eq!(list_marker("(1) Set"), Some(4));
        assert_eq!(list_marker("(a)   Remove"), Some(6));
        assert_eq!(list_marker("a. Remove"), Some(3));
        assert_eq!(list_marker("1.2. Remove"), Some(5));
        assert_eq!(list_marker("(5) to the frame"), None);
        assert_eq!(list_marker("e.g. this"), None);
        assert_eq!(list_marker("10 mm is"), None);
        assert_eq!(list_marker("3.5 mm"), None);
        assert_eq!(list_marker("(This is text.)"), None);
        assert_eq!(list_marker("-5 degrees"), None);
    }

    #[test]
    fn paragraphs_and_lists() {
        let src = "The pump has three main parts:\n    - The motor\n    - The impeller\n      blades\nAfter text.\n\nNext para\ncontinues.\n";
        assert_eq!(
            texts(src),
            vec![
                (BlockKind::Paragraph, vec!["The pump has three main parts:"]),
                (BlockKind::ListItem, vec!["The motor"]),
                (BlockKind::ListItem, vec!["The impeller", "blades"]),
                (BlockKind::Paragraph, vec!["After text."]),
                (BlockKind::Paragraph, vec!["Next para", "continues."]),
            ]
        );
    }

    #[test]
    fn step_numbers_dropped() {
        let src = "(a) Remove the tag.\n(b) Open the valves.\n";
        assert_eq!(
            texts(src),
            vec![(BlockKind::ListItem, vec!["Remove the tag."]), (BlockKind::ListItem, vec!["Open the valves."]),]
        );
    }

    #[test]
    fn directive_lines_skipped() {
        let src = "# plainstep-disable-next-line STE-1.1\nRemove the lid.\n<!-- plainstep-enable -->\n";
        assert_eq!(texts(src), vec![(BlockKind::Paragraph, vec!["Remove the lid."])]);
    }
}
