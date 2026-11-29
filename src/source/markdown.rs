//! Markdown -> prose blocks with source byte ranges, using pulldown-cmark's offset iterator.
//!
//! - `Text` inside paragraphs, headings, list items and table cells becomes segments.
//!   Contiguous text events are merged into one segment (pulldown-cmark splits text at
//!   `_`, `*`, `[`, `&` and escapes), so words never break at those points.
//! - Not prose (skipped): code blocks, HTML blocks and inline HTML, link and image URLs,
//!   image alt text, YAML front matter, footnote references, and directive lines.
//! - Inline code becomes an atomic span (`Block::atoms`): ONE `Quoted` token.
//! - Headings -> `Heading`; list items -> `ListItem`; block-quote paragraphs -> `Paragraph`.
//! - A paragraph line that starts with a step identifier that CommonMark does not treat
//!   as a list ("(a) ", "(1) ", "a. ", and "2. " inside a paragraph) starts a `ListItem`
//!   block, and the identifier is dropped, as in plain text.

use super::{Block, BlockKind, directives, list_marker};
use crate::diagnostic::Span;
use pulldown_cmark::{Event, Options, Parser, Tag, TagEnd};

struct Builder<'a> {
    src: &'a str,
    directive_lines: Vec<(usize, usize)>,
    out: Vec<Block>,
    cur: Option<Block>,
    item_depth: u32,
    skip_depth: u32,
}

impl Builder<'_> {
    fn flush(&mut self) {
        if let Some(b) = self.cur.take()
            && (!b.segments.is_empty() || !b.atoms.is_empty())
        {
            self.out.push(b);
        }
    }

    fn start(&mut self, kind: BlockKind) {
        self.flush();
        self.cur = Some(Block { kind, segments: Vec::new(), atoms: Vec::new() });
    }

    fn on_directive_line(&self, pos: usize) -> bool {
        let i = self.directive_lines.partition_point(|&(s, _)| s <= pos);
        i > 0 && pos < self.directive_lines[i - 1].1
    }

    fn ensure_block(&mut self) {
        if self.cur.is_none() {
            let kind = if self.item_depth > 0 { BlockKind::ListItem } else { BlockKind::Paragraph };
            self.cur = Some(Block { kind, segments: Vec::new(), atoms: Vec::new() });
        }
    }

    fn text(&mut self, range: std::ops::Range<usize>, text: &str) {
        if self.skip_depth > 0 || text.is_empty() {
            return;
        }
        let slice = &self.src[range.clone()];
        let (mut start, end) = if slice == text {
            (range.start, range.end)
        } else if let Some(off) = slice.find(text) {
            // Escapes: the event text is a substring of its source range.
            (range.start + off, range.start + off + text.len())
        } else {
            // Entity references (`&amp;`): the source differs from the text; not prose.
            return;
        };
        if self.on_directive_line(start) {
            return;
        }
        // A step identifier at the start of a source line inside a paragraph.
        let line_start = self.src[..start].rfind('\n').map(|p| p + 1).unwrap_or(0);
        let at_line_start = self.src[line_start..start].chars().all(|c| c.is_whitespace() || c == '>');
        if at_line_start
            && let Some(mlen) = list_marker(&self.src[start..end])
            && !self.src[start..].starts_with(['-', '*', '+'])
        {
            let kind_ok = self.cur.as_ref().is_none_or(|b| b.kind != BlockKind::Heading);
            if kind_ok {
                self.start(BlockKind::ListItem);
                start += mlen;
            }
        }
        if start >= end {
            return;
        }
        self.ensure_block();
        let b = self.cur.as_mut().unwrap();
        match b.segments.last_mut() {
            Some(last) if last.end == start => last.end = end,
            _ => b.segments.push(Span::new(start, end)),
        }
    }
}

pub fn blocks(src: &str) -> Vec<Block> {
    let opts = Options::ENABLE_TABLES
        | Options::ENABLE_STRIKETHROUGH
        | Options::ENABLE_TASKLISTS
        | Options::ENABLE_FOOTNOTES
        | Options::ENABLE_YAML_STYLE_METADATA_BLOCKS;
    let mut b = Builder {
        src,
        directive_lines: directives::directive_line_ranges(src),
        out: Vec::new(),
        cur: None,
        item_depth: 0,
        skip_depth: 0,
    };
    for (ev, range) in Parser::new_ext(src, opts).into_offset_iter() {
        match ev {
            Event::Start(tag) => match tag {
                Tag::Paragraph => {
                    let keep = b.cur.as_ref().is_some_and(|c| c.kind == BlockKind::ListItem && c.segments.is_empty());
                    if !keep {
                        b.start(if b.item_depth > 0 && b.cur.is_none() {
                            BlockKind::ListItem
                        } else {
                            BlockKind::Paragraph
                        });
                    }
                }
                Tag::Heading { .. } => b.start(BlockKind::Heading),
                Tag::Item => {
                    b.item_depth += 1;
                    b.start(BlockKind::ListItem);
                }
                Tag::List(_) | Tag::BlockQuote(_) | Tag::Table(_) | Tag::FootnoteDefinition(_) => b.flush(),
                Tag::TableCell => b.start(BlockKind::Paragraph),
                Tag::CodeBlock(_) | Tag::HtmlBlock | Tag::MetadataBlock(_) | Tag::Image { .. } => {
                    b.skip_depth += 1;
                }
                _ => {}
            },
            Event::End(tag) => match tag {
                TagEnd::Paragraph | TagEnd::Heading(_) | TagEnd::TableCell => b.flush(),
                TagEnd::Item => {
                    b.flush();
                    b.item_depth = b.item_depth.saturating_sub(1);
                }
                TagEnd::CodeBlock | TagEnd::HtmlBlock | TagEnd::MetadataBlock(_) | TagEnd::Image => {
                    b.skip_depth = b.skip_depth.saturating_sub(1);
                }
                _ => {}
            },
            Event::Text(t) => b.text(range, &t),
            Event::Code(_) if b.skip_depth == 0 && !b.on_directive_line(range.start) => {
                b.ensure_block();
                b.cur.as_mut().unwrap().atoms.push(Span::new(range.start, range.end));
            }
            _ => {}
        }
    }
    b.flush();
    b.out
}

#[cfg(test)]
mod tests {
    use super::*;

    fn texts(src: &str) -> Vec<(BlockKind, Vec<&str>)> {
        blocks(src).into_iter().map(|b| (b.kind, b.segments.iter().map(|s| &src[s.start..s.end]).collect())).collect()
    }

    #[test]
    fn code_fence_and_html_skipped() {
        let src = "Remove the lid.\n\n```\nlet x = 1;\n```\n\n<div>html block</div>\n\nInstall it <b>now</b>.\n";
        assert_eq!(
            texts(src),
            vec![
                (BlockKind::Paragraph, vec!["Remove the lid."]),
                (BlockKind::Paragraph, vec!["Install it ", "now", "."]),
            ]
        );
    }

    #[test]
    fn inline_code_is_atomic() {
        let src = "Run `make all` now.";
        let b = blocks(src);
        assert_eq!(b.len(), 1);
        assert_eq!(b[0].atoms, vec![Span::new(4, 14)]);
        assert_eq!(texts(src), vec![(BlockKind::Paragraph, vec!["Run ", " now."])]);
    }

    #[test]
    fn heading_and_list_items() {
        let src = "# Remove the Unit\n\n- The tire\n- The **tube**\n\n1. Open the valve.\n";
        assert_eq!(
            texts(src),
            vec![
                (BlockKind::Heading, vec!["Remove the Unit"]),
                (BlockKind::ListItem, vec!["The tire"]),
                (BlockKind::ListItem, vec!["The ", "tube"]),
                (BlockKind::ListItem, vec!["Open the valve."]),
            ]
        );
    }

    #[test]
    fn links_images_front_matter() {
        let src = "---\ntitle: Foo bar\n---\n\nSee [the manual](http://x.y/z) and ![alt words](a.png) here.\n";
        assert_eq!(texts(src), vec![(BlockKind::Paragraph, vec!["See ", "the manual", " and ", " here."])]);
    }

    #[test]
    fn merged_text_events_and_escapes() {
        let src = "Use snake_case and \\*stars\\* here.";
        let b = texts(src);
        assert_eq!(b.len(), 1);
        let joined: String = b[0].1.concat();
        assert!(joined.contains("snake_case"), "{joined}");
        assert!(joined.contains("stars"), "{joined}");
    }

    #[test]
    fn blockquote_table_and_nested_list() {
        let src = "> Quoted para.\n\n| A col | B col |\n|---|---|\n| one | two |\n\n- outer\n  - inner\n";
        assert_eq!(
            texts(src),
            vec![
                (BlockKind::Paragraph, vec!["Quoted para."]),
                (BlockKind::Paragraph, vec!["A col"]),
                (BlockKind::Paragraph, vec!["B col"]),
                (BlockKind::Paragraph, vec!["one"]),
                (BlockKind::Paragraph, vec!["two"]),
                (BlockKind::ListItem, vec!["outer"]),
                (BlockKind::ListItem, vec!["inner"]),
            ]
        );
    }

    #[test]
    fn paren_steps_in_paragraph() {
        let src = "If the MWP is stopped:\n(a) Remove the cap.\n(b) Open the valves.\n";
        assert_eq!(
            texts(src),
            vec![
                (BlockKind::Paragraph, vec!["If the MWP is stopped:"]),
                (BlockKind::ListItem, vec!["Remove the cap."]),
                (BlockKind::ListItem, vec!["Open the valves."]),
            ]
        );
    }

    #[test]
    fn directive_lines_not_prose() {
        let src = "# plainstep-disable 1.1\n\nText here.\n\n// plainstep-enable\n";
        assert_eq!(texts(src), vec![(BlockKind::Paragraph, vec!["Text here."])]);
    }
}
