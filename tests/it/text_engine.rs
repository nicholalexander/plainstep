//! Integration tests for the text engine: Markdown position mapping and speed.

use plainstep::Mode;
use plainstep::source::InputFormat;
use plainstep::source::line_index::LineIndex;
use plainstep::text::{Document, ParseOptions, TokenKind, parse};
use std::time::{Duration, Instant};

fn parse_with(src: &str, format: InputFormat) -> Document {
    let is_verb = |w: &str| matches!(w, "remove" | "install" | "open" | "do" | "make");
    parse(src, &ParseOptions { format, mode: Mode::Auto, is_imperative_verb: &is_verb })
}

#[test]
fn markdown_list_item_word_position() {
    let src = "# Valve removal\n\nSome text with `code`.\n\n```\nRemove nothing here.\n```\n\n- First step.\n- Open the “bleed” valve **quickly**.\n";
    let doc = parse_with(src, InputFormat::Markdown);
    let li = LineIndex::new(src);
    let mut found = None;
    doc.for_each_sentence(&mut |s| {
        for t in &s.tokens {
            if t.text == "quickly" {
                found = Some(t.span);
            }
        }
        assert!(!s.tokens.iter().any(|t| t.text == "nothing"), "code block was linted");
    });
    let span = found.expect("word inside list item");
    assert_eq!(&src[span.start..span.end], "quickly");
    // Line 10 is "- Open the “bleed” valve **quickly**."; the curly quotes are 3 bytes
    // each but one column each.
    assert_eq!(li.position(span.start), (10, 28));
    let bleed = doc.paragraphs.iter().flat_map(|p| &p.sentences).flat_map(|s| &s.tokens).find(|t| t.text == "“bleed”");
    assert_eq!(bleed.map(|t| t.kind), Some(TokenKind::Quoted));
}

#[test]
fn plain_text_spans_match_source() {
    let src = "  NOTE: The crate weighs 35 kg.\n\n1. Turn the adjustment knob (4).\n";
    let doc = parse_with(src, InputFormat::Plain);
    doc.for_each_sentence(&mut |s| {
        for t in &s.tokens {
            assert_eq!(&src[t.span.start..t.span.end], t.text);
        }
    });
    let li = LineIndex::new(src);
    let knob = doc.paragraphs[1].sentences[0].tokens.iter().find(|t| t.text == "knob").unwrap();
    assert_eq!(li.position(knob.span.start), (3, 24));
    assert_eq!(doc.paragraphs[0].label.as_deref(), Some("NOTE"));
}

fn corpus(bytes: usize) -> String {
    let paras = [
        "Turn the adjustment knob (4) on the No. 3 hinge. Make sure that the oil is at 40 °C.\n",
        "If the valve is open, close it. The crate weighs 35 kg, e.g. with the “Main Menu” lid.\n",
        "WARNING: DO NOT TOUCH THE WIRES. THEY ARE HOT AND CAN BURN YOU.\n",
        "The pump has three main parts:\n  - The motor\n  - The impeller (refer to www.example.com/a.b).\n",
    ];
    let mut s = String::with_capacity(bytes + 200);
    let mut i = 0;
    while s.len() < bytes {
        s.push_str(paras[i % paras.len()]);
        s.push('\n');
        i += 1;
    }
    s
}

/// Parse time of `src`. Every corpus paragraph is under 200 bytes, so a parse that drops
/// text shows up as too few paragraphs.
fn parse_time(src: &str, format: InputFormat) -> Duration {
    let start = Instant::now();
    let doc = parse_with(src, format);
    let elapsed = start.elapsed();
    assert!(doc.paragraphs.len() > src.len() / 200, "{format:?}: only {} paragraphs", doc.paragraphs.len());
    elapsed
}

/// The fastest of three runs of each size, interleaved (small, large, small, ...): a scheduler
/// stall on a busy machine slows some of the six runs, not all three of one size.
fn best_of_3(mut small: impl FnMut() -> Duration, mut large: impl FnMut() -> Duration) -> (Duration, Duration) {
    (0..3).map(|_| (small(), large())).fold((Duration::MAX, Duration::MAX), |(s, l), (a, b)| (s.min(a), l.min(b)))
}

/// Debug-build guard against super-linear behaviour. For 8 times the input, linear code
/// takes about 8 times as long and quadratic code about 64 times; the limit is 24 times.
/// The small time is floored at 1 ms so that timer resolution cannot fail the check.
fn assert_scales_linearly(what: &str, small: Duration, large: Duration) {
    eprintln!("{what}: {small:?} for 1x input, {large:?} for 8x input");
    let limit = small.max(Duration::from_millis(1)) * 24;
    assert!(large < limit, "{what}: 8x the input took {large:?} against {small:?} for 1x (limit {limit:?})");
}

/// 1 MB of text must tokenize and segment quickly. A release build does it in about 60 ms on a
/// laptop; the limit is 1 s, so that a slow, shared CI machine does not fail the test. A debug
/// build is too slow to parse 1 MB in a quick test run, so there the test only checks that
/// parse time grows linearly, on 4 KB and 32 KB.
#[test]
fn one_megabyte_is_fast() {
    for format in [InputFormat::Plain, InputFormat::Markdown] {
        if cfg!(debug_assertions) {
            let (small, large) = (corpus(4 << 10), corpus(32 << 10));
            let (t_small, t_large) = best_of_3(|| parse_time(&small, format), || parse_time(&large, format));
            assert_scales_linearly(&format!("{format:?}"), t_small, t_large);
        } else {
            let src = corpus(1 << 20);
            let elapsed = parse_time(&src, format);
            eprintln!("{format:?}: 1 MB parsed in {elapsed:?}");
            assert!(elapsed.as_millis() < 1000, "{format:?}: 1 MB took {elapsed:?} (limit 1 s)");
        }
    }
}

#[test]
fn unmatched_quotes_and_parens_stay_linear() {
    // Many unmatched openers in one block must not be quadratic.
    let run = |n: usize| {
        let src = "“ ( ".repeat(n);
        let start = Instant::now();
        let doc = parse_with(&src, InputFormat::Plain);
        let elapsed = start.elapsed();
        assert!(doc.paragraphs.len() <= 1);
        elapsed
    };
    if cfg!(debug_assertions) {
        let (small, large) = best_of_3(|| run(1_000), || run(8_000));
        assert_scales_linearly("unmatched openers", small, large);
    } else {
        assert!(run(50_000).as_secs() < 5);
    }
}

#[test]
fn odd_inputs_do_not_panic() {
    let cases = [
        "",
        "(",
        ")",
        "“",
        "’",
        "'",
        "\"",
        "No.",
        "et",
        "et al",
        "e.",
        "a.m",
        "10",
        "10 ",
        "-",
        "±",
        "°",
        "...",
        "…",
        "( ( ) ) ) (",
        "“‘’”",
        "it’",
        "s’",
        "@",
        "a@b",
        "a@b.",
        "http://",
        "www.",
        "1,",
        "1,00",
        "1.",
        ".5",
        "WARNING:",
        "NOTE: ",
        "- ",
        "(a)",
        "1.",
        "# ",
        "> ",
        "**",
        "`x`",
        "[a](b)",
        "![a](b)",
        "<!-- x -->",
        "| a |\n|---|\n",
        "---\n---\n",
        "\r\n\r\n",
        "Ünïcödé “quotes” and ’apostrophes’ — dashes – 10 µm Ω",
        "C = ",
        "= 3",
        "PSU No.",
        "A No. 1",
        "10 degrees",
        "5 m/",
        "5 m/s/",
        "\u{a0}No.\u{a0}1",
    ];
    for c in cases {
        for f in [InputFormat::Plain, InputFormat::Markdown] {
            let doc = parse_with(c, f);
            doc.for_each_sentence(&mut |s| {
                for t in &s.tokens {
                    assert!(t.span.start <= t.span.end && t.span.end <= c.len(), "{c:?}");
                    assert_eq!(&c[t.span.start..t.span.end], t.text, "{c:?}");
                }
            });
        }
    }
}
