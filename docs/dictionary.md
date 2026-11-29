# The dictionary data

plainstep needs to know which words ASD-STE100 approves. That data is in `data/dictionary.tsv`,
and it is built into the binary, so plainstep needs no data files at run time.

## What is in the repository

| File | Content |
|---|---|
| `data/dictionary.tsv` | One row for each headword and part of speech: approved or not, the approved forms, the alternatives for a word that is not approved, the approved meaning, and notes. |
| `data/lists/*.txt` | Small word lists that this project wrote: contractions, Latin abbreviations, gendered words, British and American spellings. |

The specification and its example sentences are **not** in the repository. They are copyright
ASD. See [`NOTICE.md`](../NOTICE.md).

## Regenerating the dictionary

`extract/` is a development tool. It reads the ASD-STE100 Issue 9 PDF and writes the TSV files.
You need your own copy of the PDF (free from <https://www.asd-ste100.org>) and poppler's
`pdftotext`.

```sh
cargo run -p extract -- /path/to/ASD-STE100_ISSUE9.pdf
```

The extractor uses the word coordinates from `pdftotext -tsv` to divide the four columns of the
dictionary. Then it runs hard checks and stops if one fails:

- Each verb in the specification's list of approved verbs is an approved verb entry.
- The specification's list of recurring errors agrees with the word list. Five rows do not agree;
  `extract/src/checks.rs` lists them.
- The entry totals are asserted exactly.

About the totals: the introduction of the specification gives 875 approved words and 1,274 words
that are not approved. The word list itself has **879** and **1,318** entries. The tagged table
structure of the PDF gives the same numbers as the extractor, row for row. The extractor asserts
the measured totals and prints the difference on each run.

`extract/overrides.tsv` holds the few hand corrections, each with its reason. Do not edit
`data/dictionary.tsv` by hand: correct the extractor or the overrides file, then regenerate.

## The specification's examples as a private test set

The extractor also writes `data/examples.tsv`: the dictionary's own example sentences, about
3,000 in STE and 2,000 not in STE. git ignores this file, and you must not commit it.

If the file is on your machine, three more tests can use it as a large labelled test set:

```sh
cargo test --release --test it -- --ignored --nocapture
```

They assert that no STE example gets an error-level finding (as printed, and in sentence case),
and they measure how many of the non-STE examples get a finding. The README gives the current
numbers. The tests that run by default use `tests/fixtures/corpus.tsv`, which this project wrote.
