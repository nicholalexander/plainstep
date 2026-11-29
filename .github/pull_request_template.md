## What this changes

<!-- One or two sentences. Link the issue if there is one. -->

## Checklist

- [ ] `cargo test --workspace` passes, and `cargo fmt --check` and `cargo clippy --workspace --all-targets -- -D warnings` are clean
- [ ] A linter change comes with a test: a pair in `tests/fixtures/corpus.tsv` or a case in `tests/`
- [ ] A skill change (`skills/plainstep-fix/`) was checked with the evals (`evals/run.sh`), and the result is in the description
- [ ] No text from the ASD-STE100 specification was added (rule text, example sentences, dictionary notes)
