//! Corpus acceptance tests, in two layers.
//!
//! 1. Default (`cargo test`): `tests/fixtures/corpus.tsv`, an original, hand-written set of
//!    labelled pairs (format in its header). Each `good` text must give no errors and no warnings,
//!    and no finding at all of the row's rule. Each `bad` text must give a finding of the row's rule
//!    that overlaps the row's target, at the rule's default severity or above. Coverage floors
//!    keep the corpus from shrinking. Technical nouns and verbs: `tests/fixtures/corpus_terms.txt`.
//! 2. Opt-in (`-- --ignored`): the example sentences of the ASD-STE100 specification. They are
//!    ASD's text and are not distributed. Extract them from your own copy of the specification
//!    (`cargo run -p extract -- <PDF>` writes `data/examples.tsv`; or set `PLAINSTEP_SPEC_EXAMPLES`
//!    to the file), then run `cargo test --test it -- --ignored --nocapture`.

use plainstep::lexicon::{Dictionary, TermKind, TermList};
use plainstep::rules::{Status, catalog};
use plainstep::{Config, Diagnostic, InputFormat, Linter, Mode, Severity};
use std::collections::{BTreeMap, BTreeSet};
use std::path::{Path, PathBuf};

// ---------------------------------------------------------------------------------------------
// Layer 1: the original corpus
// ---------------------------------------------------------------------------------------------

const CORPUS: &str = include_str!("../fixtures/corpus.tsv");
const CORPUS_TERMS: &str = include_str!("../fixtures/corpus_terms.txt");

/// Minimum pairs for every rule that the linter checks (status deterministic or heuristic).
const MIN_PAIRS_PER_RULE: usize = 6;
/// Higher floors for the rules with the most ways to go wrong.
const RULE_FLOORS: &[(&str, usize)] = &[
    ("STE-1.1", 100),
    ("STE-1.2", 15),
    ("STE-1.4", 8),
    ("STE-1.14", 15),
    ("STE-2.1", 8),
    ("STE-3.1", 8),
    ("STE-3.2", 8),
    ("STE-3.4", 10),
    ("STE-3.5", 8),
    ("STE-3.6", 8),
    ("STE-4.2", 10),
    ("STE-5.1", 6),
    ("STE-6.3", 6),
    ("STE-9.3", 10),
];
/// STE-1.1 rows per part-of-speech tag, and distinct headwords (targets) in STE-1.1 rows.
const POS_FLOORS: &[(&str, usize)] = &[("n", 20), ("v", 35), ("adj", 20), ("adv", 10), ("prep", 6), ("conj", 5)];
const MIN_HEADWORDS_1_1: usize = 100;
const MIN_PAIRS: usize = 300;

const POS_TAGS: &[&str] = &["n", "v", "adj", "adv", "prep", "conj", "pron"];

#[derive(Debug)]
struct Pair {
    line: usize,
    rule: String,
    tags: Vec<String>,
    /// Text in `bad` that the expected finding must overlap; `None` for "-" (anywhere).
    target: Option<String>,
    good: String,
    bad: String,
}

impl Pair {
    fn has(&self, tag: &str) -> bool {
        self.tags.iter().any(|t| t == tag)
    }
    fn mode(&self) -> Mode {
        if self.has("procedural") {
            Mode::Procedural
        } else if self.has("descriptive") {
            Mode::Descriptive
        } else {
            Mode::Auto
        }
    }
    fn format(&self) -> InputFormat {
        if self.has("md") { InputFormat::Markdown } else { InputFormat::Plain }
    }
    fn pos(&self) -> Option<&str> {
        self.tags.iter().map(String::as_str).find(|t| POS_TAGS.contains(t))
    }
    /// The severity the bad text's finding must reach.
    fn min_severity(&self) -> Severity {
        if self.has("warning") {
            return Severity::Warning;
        }
        catalog().iter().find(|m| m.id == self.rule).and_then(|m| m.default_severity).unwrap_or(Severity::Info)
    }
}

fn unescape(s: &str) -> String {
    s.replace("\\n", "\n")
}

fn corpus() -> Vec<Pair> {
    let mut out = Vec::new();
    for (i, l) in CORPUS.lines().enumerate() {
        if l.starts_with('#') || l.trim().is_empty() {
            continue;
        }
        let f: Vec<&str> = l.split('\t').collect();
        assert!(f.len() == 5 || f.len() == 6, "corpus.tsv:{}: expected 5 or 6 tab-separated fields: {l}", i + 1);
        let tags = if f[1] == "-" { Vec::new() } else { f[1].split(',').map(|t| t.trim().to_string()).collect() };
        out.push(Pair {
            line: i + 1,
            rule: f[0].to_string(),
            tags,
            target: (f[2] != "-").then(|| f[2].to_string()),
            good: unescape(f[3]),
            bad: unescape(f[4]),
        });
    }
    out
}

struct Linters {
    auto: Linter,
    procedural: Linter,
    descriptive: Linter,
}

impl Linters {
    fn new() -> Linters {
        let make = |mode| {
            let cfg = Config { mode, ..Config::default() };
            Linter::new(cfg, TermList::parse(CORPUS_TERMS))
        };
        Linters { auto: make(Mode::Auto), procedural: make(Mode::Procedural), descriptive: make(Mode::Descriptive) }
    }
    fn lint(&self, p: &Pair, src: &str) -> Vec<Diagnostic> {
        let l = match p.mode() {
            Mode::Auto => &self.auto,
            Mode::Procedural => &self.procedural,
            Mode::Descriptive => &self.descriptive,
        };
        l.lint(src, p.format())
    }
}

fn show(d: &[Diagnostic], src: &str) -> String {
    if d.is_empty() {
        return "    (no findings)".to_string();
    }
    d.iter()
        .map(|d| {
            let text = src.get(d.span.start..d.span.end).unwrap_or("");
            format!("    {} [{}] '{}': {}", d.severity.letter(), d.rule, text, d.message)
        })
        .collect::<Vec<_>>()
        .join("\n")
}

/// Byte ranges of `target` in `src`, ignoring ASCII case.
fn target_ranges(src: &str, target: &str) -> Vec<(usize, usize)> {
    let (hay, needle) = (src.to_ascii_lowercase(), target.to_ascii_lowercase());
    hay.match_indices(&needle).map(|(i, m)| (i, i + m.len())).collect()
}

fn checked_rule_ids() -> Vec<&'static str> {
    catalog().iter().filter(|m| matches!(m.status, Status::Deterministic | Status::Heuristic)).map(|m| m.id).collect()
}

#[test]
fn corpus_is_well_formed() {
    let pairs = corpus();
    let checked = checked_rule_ids();
    let mut problems = Vec::new();
    let mut seen_bad = BTreeMap::new();
    for p in &pairs {
        let at = format!("corpus.tsv:{} [{}]", p.line, p.rule);
        if !checked.contains(&p.rule.as_str()) {
            problems.push(format!("{at}: not a deterministic or heuristic rule ID"));
        }
        for t in &p.tags {
            if !POS_TAGS.contains(&t.as_str()) && !matches!(t.as_str(), "procedural" | "descriptive" | "md" | "warning")
            {
                problems.push(format!("{at}: unknown tag '{t}'"));
            }
        }
        if p.good == p.bad || p.good.trim().is_empty() || p.bad.trim().is_empty() {
            problems.push(format!("{at}: good and bad must be different and not empty"));
        }
        if let Some(t) = &p.target
            && target_ranges(&p.bad, t).is_empty()
        {
            problems.push(format!("{at}: target '{t}' is not in the bad text: {}", p.bad));
        }
        if p.rule == "STE-1.1" && (p.pos().is_none() || p.target.is_none()) {
            problems.push(format!("{at}: STE-1.1 rows need a part-of-speech tag and a target"));
        }
        if let Some(prev) = seen_bad.insert(p.bad.clone(), p.line) {
            problems.push(format!("{at}: bad text repeats line {prev}: {}", p.bad));
        }
    }
    assert!(problems.is_empty(), "{} corpus format problems:\n{}", problems.len(), problems.join("\n"));
}

#[test]
fn good_texts_have_no_errors_or_warnings() {
    let linters = Linters::new();
    let mut failures = Vec::new();
    for p in corpus() {
        let d = linters.lint(&p, &p.good);
        if d.iter().any(|d| d.severity >= Severity::Warning || d.rule == p.rule) {
            failures.push(format!("corpus.tsv:{} [{}] good: {}\n{}", p.line, p.rule, p.good, show(&d, &p.good)));
        }
    }
    assert!(failures.is_empty(), "{} good texts have findings:\n{}", failures.len(), failures.join("\n"));
}

#[test]
fn bad_texts_trigger_their_rule() {
    let linters = Linters::new();
    let mut failures = Vec::new();
    for p in corpus() {
        let d = linters.lint(&p, &p.bad);
        let ranges = p.target.as_deref().map(|t| target_ranges(&p.bad, t));
        let min = p.min_severity();
        let hit = d.iter().any(|d| {
            d.rule == p.rule
                && d.severity >= min
                && ranges.as_ref().is_none_or(|r| r.iter().any(|&(a, b)| d.span.start < b && a < d.span.end))
        });
        if !hit {
            let want = p.target.as_deref().map(|t| format!(" on '{t}'")).unwrap_or_default();
            failures.push(format!(
                "corpus.tsv:{} expected [{}]{want} at {} or above in: {}\n{}",
                p.line,
                p.rule,
                min.as_str(),
                p.bad,
                show(&d, &p.bad)
            ));
        }
    }
    assert!(failures.is_empty(), "{} bad texts miss their rule:\n{}", failures.len(), failures.join("\n"));
}

#[test]
fn corpus_covers_every_checked_rule() {
    let pairs = corpus();
    let mut by_rule: BTreeMap<&str, usize> = BTreeMap::new();
    let mut by_pos: BTreeMap<&str, usize> = BTreeMap::new();
    let mut headwords = BTreeSet::new();
    for p in &pairs {
        *by_rule.entry(p.rule.as_str()).or_default() += 1;
        if p.rule == "STE-1.1" {
            *by_pos.entry(p.pos().unwrap_or("?")).or_default() += 1;
            headwords.insert(p.target.as_deref().unwrap_or("").to_ascii_lowercase());
        }
    }
    println!("pairs: {}, by rule: {by_rule:?}", pairs.len());
    println!("STE-1.1 by part of speech: {by_pos:?}, headwords: {}", headwords.len());
    let mut short = Vec::new();
    for id in checked_rule_ids() {
        let floor = RULE_FLOORS.iter().find(|(r, _)| *r == id).map_or(MIN_PAIRS_PER_RULE, |&(_, n)| n);
        let n = by_rule.get(id).copied().unwrap_or(0);
        if n < floor {
            short.push(format!("{id}: {n} pairs (min {floor})"));
        }
    }
    for &(pos, floor) in POS_FLOORS {
        let n = by_pos.get(pos).copied().unwrap_or(0);
        if n < floor {
            short.push(format!("STE-1.1 ({pos}): {n} pairs (min {floor})"));
        }
    }
    if headwords.len() < MIN_HEADWORDS_1_1 {
        short.push(format!("STE-1.1: {} distinct headwords (min {MIN_HEADWORDS_1_1})", headwords.len()));
    }
    if pairs.len() < MIN_PAIRS {
        short.push(format!("{} pairs in total (min {MIN_PAIRS})", pairs.len()));
    }
    assert!(short.is_empty(), "corpus coverage below the floor:\n{}", short.join("\n"));
}

// ---------------------------------------------------------------------------------------------
// Layer 2 (opt-in): the specification's own examples
// ---------------------------------------------------------------------------------------------

/// Technical nouns that the specification's STE examples use without a (TN) marker.
const SPEC_EXTRA_TERMS: &str = include_str!("../fixtures/spec_examples_terms.txt");

/// Minimum share of Non-STE examples that must get at least one finding.
const RECALL_FLOOR: f64 = 0.90;

struct Example {
    headword: String,
    pos: String,
    approved: bool,
    ste: String,
    non_ste: String,
}

/// `data/examples.tsv`, or the file in `PLAINSTEP_SPEC_EXAMPLES`, read at run time.
fn spec_examples() -> Vec<Example> {
    let path = std::env::var_os("PLAINSTEP_SPEC_EXAMPLES")
        .map(PathBuf::from)
        .unwrap_or_else(|| Path::new(env!("CARGO_MANIFEST_DIR")).join("data/examples.tsv"));
    let text = std::fs::read_to_string(&path).unwrap_or_else(|e| {
        panic!(
            "cannot read the specification examples at {}: {e}\n\
             These tests need the example sentences from your own copy of ASD-STE100 Issue 9.\n\
             Extract them with `cargo run -p extract -- <path to the PDF>` (writes data/examples.tsv),\n\
             or set PLAINSTEP_SPEC_EXAMPLES to an examples file. Then run\n\
             `cargo test --test it -- --ignored --nocapture`.",
            path.display()
        )
    });
    text.lines()
        .filter(|l| !l.starts_with('#') && !l.trim().is_empty())
        .map(|l| {
            let f: Vec<&str> = l.split('\t').collect();
            Example {
                headword: f[0].to_string(),
                pos: f.get(1).unwrap_or(&"").to_string(),
                approved: f.get(2) == Some(&"1"),
                ste: f.get(3).unwrap_or(&"").to_string(),
                non_ste: f.get(4).unwrap_or(&"").to_string(),
            }
        })
        .collect()
}

/// Technical nouns/verbs named in the dictionary's alternatives ("DEFECT (TN)", "WITH A BOLT [TN]").
fn dictionary_terms(dict: &Dictionary) -> TermList {
    let mut t = TermList::new();
    for e in dict.entries() {
        for a in &e.alternatives {
            match a.pos.as_str() {
                "TN" => t.add(&a.word, TermKind::Noun),
                "TV" => t.add(&a.word, TermKind::Verb),
                _ => {}
            }
            // Bracketed context: "(WITH A BOLT [TN] OR BOLTS [TN])"
            let up = a.word.as_str();
            for (i, _) in up.match_indices("[TN]") {
                let before = up[..i].trim_end();
                let word = before.rsplit(|c: char| !c.is_alphanumeric() && c != '-').next().unwrap_or("");
                if !word.is_empty() {
                    t.add(word, TermKind::Noun);
                }
            }
        }
    }
    t
}

fn spec_linter() -> Linter {
    let dict = Dictionary::embedded();
    let mut terms = dictionary_terms(dict);
    terms.merge(TermList::parse(SPEC_EXTRA_TERMS));
    Linter::new(Config::default(), terms)
}

/// "THE PUMP IS INSTALLED. DO THE TEST." -> "The pump is installed. Do the test."
/// Units and identifiers that are not all-caps in the source ("800 kPa", "36L7") are kept.
fn sentence_case(s: &str) -> String {
    let mut out = String::with_capacity(s.len());
    let mut start = true;
    for word in s.split_inclusive(' ') {
        let all_caps = word.chars().any(char::is_alphabetic) && !word.chars().any(char::is_lowercase);
        let w =
            if all_caps && !word.chars().any(|c| c.is_ascii_digit()) { word.to_lowercase() } else { word.to_string() };
        if start {
            let mut c = w.chars();
            if let Some(f) = c.next() {
                out.extend(f.to_uppercase());
                out.push_str(c.as_str());
            }
        } else {
            out.push_str(&w);
        }
        let t = word.trim_end();
        start = t.ends_with('.') || t.ends_with('?') || t.ends_with('!') || t.ends_with(':');
    }
    out
}

#[test]
#[ignore = "needs data/examples.tsv from your own copy of ASD-STE100 (cargo run -p extract -- <PDF>), then: cargo test --test it -- --ignored"]
fn spec_ste_examples_in_sentence_case_have_no_errors() {
    let linter = spec_linter();
    let mut failures = Vec::new();
    let mut n = 0;
    for e in spec_examples().iter().filter(|e| !e.ste.is_empty()) {
        n += 1;
        let src = sentence_case(&e.ste);
        let errs: Vec<String> = linter
            .lint(&src, InputFormat::Plain)
            .iter()
            .filter(|d| d.severity == Severity::Error)
            .map(|d| format!("{}: {}", d.rule, d.message))
            .collect();
        if !errs.is_empty() {
            failures.push(format!("[{}] {src}\n    {}", e.headword, errs.join("\n    ")));
        }
    }
    println!("sentence-case STE examples: {n}, with errors: {}", failures.len());
    if std::env::var("CORPUS_VERBOSE").is_ok() {
        for f in &failures {
            println!("FAIL {f}");
        }
    }
    assert!(
        failures.is_empty(),
        "{} sentence-case STE examples produce errors. First:\n{}",
        failures.len(),
        failures.iter().take(15).cloned().collect::<Vec<_>>().join("\n")
    );
}

#[test]
#[ignore = "needs data/examples.tsv from your own copy of ASD-STE100 (cargo run -p extract -- <PDF>), then: cargo test --test it -- --ignored"]
fn spec_ste_examples_have_no_errors_and_non_ste_recall() {
    let linter = spec_linter();
    let ex = spec_examples();
    let mut failures: Vec<String> = Vec::new();
    let mut by_rule: BTreeMap<&str, usize> = BTreeMap::new();
    let mut ste_count = 0;
    let (mut non_total, mut non_hit) = (0usize, 0usize);
    let (mut non_err, mut non_specific) = (0usize, 0usize);
    let mut misses: Vec<String> = Vec::new();

    for e in &ex {
        if !e.ste.is_empty() {
            ste_count += 1;
            let d = linter.lint(&e.ste, InputFormat::Plain);
            let errs: Vec<_> = d.iter().filter(|d| d.severity == Severity::Error).collect();
            for x in &errs {
                *by_rule.entry(x.rule).or_default() += 1;
            }
            if !errs.is_empty() {
                failures.push(format!(
                    "[{}] {}\n    {}",
                    e.headword,
                    e.ste,
                    errs.iter().map(|d| format!("{}: {}", d.rule, d.message)).collect::<Vec<_>>().join("\n    ")
                ));
            }
        }
        if !e.non_ste.is_empty() {
            non_total += 1;
            let d = linter.lint(&e.non_ste, InputFormat::Plain);
            if d.iter().any(|d| d.severity == Severity::Error) {
                non_err += 1;
            }
            // A finding other than "not in the dictionary" (which a term list could silence).
            if d.iter().any(|d| d.severity >= Severity::Warning && !d.message.contains("not in the STE dictionary")) {
                non_specific += 1;
            }
            if d.iter().any(|d| d.severity >= Severity::Warning) {
                non_hit += 1;
            } else {
                misses.push(format!("[{}] {}", e.headword, e.non_ste));
            }
        }
    }
    let recall = non_hit as f64 / non_total.max(1) as f64;
    println!("STE examples: {ste_count}, with errors: {}", failures.len());
    println!("errors by rule: {by_rule:?}");
    let pct = |n: usize| n as f64 * 100.0 / non_total.max(1) as f64;
    println!("Non-STE examples: {non_total}, flagged: {non_hit}, recall: {:.1}%", recall * 100.0);
    println!("  with an error: {non_err} ({:.1}%)", pct(non_err));
    println!("  with a finding other than an unknown word: {non_specific} ({:.1}%)", pct(non_specific));
    if std::env::var("CORPUS_VERBOSE").is_ok() {
        for f in &failures {
            println!("FAIL {f}");
        }
        for m in &misses {
            println!("MISS {m}");
        }
    }
    assert!(
        failures.is_empty(),
        "{} STE examples produce errors (CORPUS_VERBOSE=1 to list). First:\n{}",
        failures.len(),
        failures.iter().take(15).cloned().collect::<Vec<_>>().join("\n")
    );
    assert!(recall >= RECALL_FLOOR, "Non-STE recall {:.1}% < {:.0}%", recall * 100.0, RECALL_FLOOR * 100.0);
    // Measured 96.6% on Issue 9; keep a small margin.
    assert!(pct(non_specific) >= 95.0, "specific-finding recall fell to {:.1}%", pct(non_specific));
}

/// Diagnostic statistic (no hard floor): in each Non-STE example of a not-approved single-word
/// headword, is the headword itself (or an inflection of it) flagged at warning level or above?
#[test]
#[ignore = "needs data/examples.tsv from your own copy of ASD-STE100 (cargo run -p extract -- <PDF>), then: cargo test --test it -- --ignored"]
fn spec_non_ste_examples_flag_their_own_headword() {
    let linter = spec_linter();
    let (mut total, mut hit) = (0usize, 0usize);
    let mut misses: BTreeMap<String, Vec<String>> = BTreeMap::new();
    for e in spec_examples().iter().filter(|e| !e.approved && !e.non_ste.is_empty() && !e.headword.contains(' ')) {
        let stem: String = e.headword.chars().take(e.headword.chars().count().clamp(3, 5)).collect();
        let lower = e.non_ste.to_lowercase();
        // Byte ranges of words that start with the headword's stem.
        let mut ranges = Vec::new();
        let mut pos = 0;
        for w in lower.split(|c: char| !c.is_alphanumeric() && c != '\'' && c != '-') {
            if !w.is_empty() && w.starts_with(&stem) {
                ranges.push((pos, pos + w.len()));
            }
            pos += w.len() + 1;
        }
        if ranges.is_empty() {
            continue; // the example rewrites the sentence without the headword
        }
        total += 1;
        let d = linter.lint(&e.non_ste, InputFormat::Plain);
        let flagged = d.iter().any(|d| {
            d.severity >= Severity::Warning && ranges.iter().any(|&(a, b)| d.span.start < b && a < d.span.end)
        });
        if flagged {
            hit += 1;
        } else {
            misses.entry(e.pos.clone()).or_default().push(format!("[{}] {}", e.headword, e.non_ste));
        }
    }
    let pct = hit as f64 * 100.0 / total.max(1) as f64;
    println!("own-headword recall: {hit}/{total} ({pct:.1}%)");
    for (pos, v) in &misses {
        println!("  misses ({pos}): {}", v.len());
        if std::env::var("CORPUS_VERBOSE").is_ok() {
            for m in v {
                println!("    {m}");
            }
        }
    }
}
