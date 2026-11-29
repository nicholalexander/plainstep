//! All integration tests, built as one binary so that they link once.
//!
//! | Module | What it tests |
//! |---|---|
//! | `rules`, `review` | each rule and each review point through the public `Linter` |
//! | `cli` | the `plainstep` binary: arguments, config, output formats, exit codes |
//! | `corpus` | the labelled corpus in `tests/fixtures/corpus.tsv` |
//! | `perf`, `text_engine` | speed, position mapping and odd input |
//!
//! Run one module with `cargo test --test it corpus::`.

mod cli;
mod corpus;
mod perf;
mod review;
mod rules;
mod text_engine;
