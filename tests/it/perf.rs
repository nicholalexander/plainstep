//! Throughput guard, on text built from the sentences of `tests/fixtures/corpus.tsv` (good and bad
//! texts repeated, with a paragraph break after every fifth sentence).
//!
//! - Release builds (`cargo test --release --test it perf`): lint about 1 MB in less than 2 s (about 0.2 s on a
//!   laptop; the limit leaves room for a slow, shared CI machine).
//! - Debug builds: lint about 25 KB and 100 KB, and make sure that the time increases
//!   approximately linearly. A quadratic step would make the larger input about 16 times slower,
//!   not 4. The bound is loose so that slow or busy CI machines do not make the test fail.

use plainstep::lexicon::TermList;
use plainstep::{Config, InputFormat, Linter};
use std::time::Instant;

const CORPUS: &str = include_str!("../fixtures/corpus.tsv");

/// The good and bad texts of the plain-text rows (Markdown rows are left out).
fn sentences() -> Vec<String> {
    CORPUS
        .lines()
        .filter(|l| !l.starts_with('#') && !l.trim().is_empty())
        .map(|l| l.split('\t').collect::<Vec<_>>())
        .filter(|f| f.len() >= 5 && !f[1].split(',').any(|t| t == "md"))
        .flat_map(|f| [f[3].replace("\\n", " "), f[4].replace("\\n", " ")])
        .collect()
}

/// About `bytes` bytes of text, five sentences in each paragraph.
fn build(sentences: &[String], bytes: usize) -> String {
    let mut src = String::with_capacity(bytes + 512);
    let mut n = 0;
    while src.len() < bytes {
        src.push_str(&sentences[n % sentences.len()]);
        src.push_str(if n % 5 == 4 { "\n\n" } else { " " });
        n += 1;
    }
    src
}

/// Shortest of `runs` timings, in seconds (the minimum is the least noisy estimate).
fn time(linter: &Linter, src: &str, runs: usize) -> f64 {
    (0..runs)
        .map(|_| {
            let start = Instant::now();
            let d = linter.lint(src, InputFormat::Plain);
            let secs = start.elapsed().as_secs_f64();
            assert!(!d.is_empty());
            secs
        })
        .fold(f64::INFINITY, f64::min)
}

#[test]
fn lint_time_is_linear_and_fast() {
    let s = sentences();
    assert!(s.len() > 500, "the corpus is too small to build the input: {} texts", s.len());
    let linter = Linter::new(Config::default(), TermList::new());

    if cfg!(debug_assertions) {
        let (small, large) = (build(&s, 25_000), build(&s, 100_000));
        let t_small = time(&linter, &small, 3);
        // Linear: about 4 times. The 0.05 s slack keeps timer noise on the small input harmless.
        let limit = 8.0 * t_small + 0.05;
        let mut t_large = time(&linter, &large, 1);
        if t_large >= limit {
            // One slow run can be the machine, not the code: measure again before failing.
            t_large = t_large.min(time(&linter, &large, 2));
        }
        println!("debug: {} bytes {t_small:.3} s, {} bytes {t_large:.3} s", small.len(), large.len());
        assert!(t_large < limit, "4 times the input took {:.1} times as long (limit 8)", t_large / t_small);
    } else {
        let src = build(&s, 1 << 20);
        let secs = time(&linter, &src, 1);
        println!("release: {} bytes, {secs:.3} s", src.len());
        assert!(secs < 2.0, "linting 1 MB took {secs:.2} s (limit 2 s)");
    }
}
