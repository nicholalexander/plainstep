# Contributing to plainstep

Thank you for helping. Reports of wrong findings are as useful as code: a linter is only as good
as its false-positive rate.

## The one rule that is not about code

**Do not add text from the ASD-STE100 specification.** The specification is copyright ASD. That
includes its rule text, its example sentences and its notes. The only ASD text in the repository
is the extracted data in `data/` (the word list and the dictionary's example sentences); do not
copy it into other files. Write your own sentences for tests, fixtures, examples and
documentation. Refer to a rule by its number ("STE-3.6", "rule 3.6"); do
not quote it. See [`NOTICE.md`](NOTICE.md).

## Setup

You need Rust 1.88 or later.

```sh
git clone https://github.com/nicholalexander/plainstep
cd plainstep
cargo test --workspace
```

## Before you open a pull request

```sh
cargo fmt --all
cargo clippy --workspace --all-targets -- -D warnings
cargo test --workspace
```

CI runs the same commands on Linux, macOS and Windows, and it runs the tests again in a release
build, where the speed tests assert their time limits.

## Tests

The suite takes about one second after the build. Keep it that way: no network, no sleeps, no
test that needs a tool outside the repository.

| Where | What it tests |
|---|---|
| `src/**` (`#[cfg(test)]`) | One module: the tokenizer, the segmenter, the word count, a rule. |
| `tests/it/rules.rs`, `review.rs` | Each rule and each review point through the public `Linter`. |
| `tests/it/cli.rs` | The binary: arguments, config discovery, output formats, exit codes. |
| `tests/it/corpus.rs` + `tests/fixtures/corpus.tsv` | The labelled corpus. Each good text must have no error and no warning. Each bad text must get the rule that it names. |
| `tests/it/perf.rs`, `text_engine.rs` | Speed and odd input. The time limits apply in release builds. |

The integration tests are one binary (`tests/it/`), so they link one time. Add a new file as a
module in `tests/it/main.rs`.

### A wrong finding

1. Add the sentence to `tests/fixtures/corpus.tsv`: the correct sentence in the `good` column, or
   the incorrect one in the `bad` column with the rule that must fire.
2. Run `cargo test --test it corpus`. It fails and shows the findings.
3. Correct the rule. Run the full suite: a change for one sentence must not break the others.

[`docs/known-issues.md`](docs/known-issues.md) lists wrong findings that are waiting for a fix.
Each one is a good first contribution. Remove the row when you correct it.

### A new rule or a changed message

- Add or update the entry in `rules::catalog()` (`src/rules/mod.rs`). `plainstep rules` and
  `plainstep explain` print it. Say what plainstep checks, in your own words.
- Messages are an interface. Scripts read the JSON output, and the agent skill reads the text. If
  you change the wording of a message, look for it in `plugin/skills/plainstep-fix/`.

## The agent skill and its evals

`plugin/skills/plainstep-fix/` is the skill that `plainstep skill` prints and installs. It is a
prompt, so you cannot unit-test it. Its tests are the evals in `plugin/evals/`: each case gives an
agent a small project and grades what the agent did.

If you change the skill or the linter, compare the evals before and after your change, and put
the table that `compare.sh` prints in the pull request:

```sh
plugin/evals/run.sh --tag smoke --runs 1    # quick check while you work
plugin/evals/compare.sh main                # all cases, main against your working tree
```

The evals run on your own Claude Code sign-in: with a subscription they use your plan's usage,
with an API key they are billed. Read [`plugin/evals/README.md`](plugin/evals/README.md) first,
including how to tune the skill with a before and after comparison. CI does not run them.

## Style

- `cargo fmt` decides the format (`rustfmt.toml`: 120 columns).
- No `unsafe` (the crate forbids it), and no new dependency without a good reason. The binary
  starts in a few milliseconds and that is a feature.
- User documentation is written in plain, short sentences. The project is about clear technical
  English, so its own text must be an example of it.

## Releases

Maintainers:

1. Run `scripts/spec-overlap.py` (it needs your copy of the specification) and read each hit.
2. Run `cargo package --list`. The crate ships the word list, not the test data: make sure that
   `data/examples.tsv` is not in the list.
3. Update `CHANGELOG.md`. Set the version in `Cargo.toml` and `plugin/.claude-plugin/plugin.json`.
4. Tag `vX.Y.Z`.
