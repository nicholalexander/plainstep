# The dictionary data

plainstep needs to know which words ASD-STE100 approves. That data is in `data/dictionary.tsv`,
and it is built into the binary, so plainstep needs no data files at run time.

## What is in the repository

| File | Content |
|---|---|
| `data/dictionary.tsv` | One row for each headword and part of speech: approved or not, the approved forms, the alternatives for a word that is not approved, the approved meaning, and notes. |
| `data/examples.tsv` | The example sentences that the dictionary gives for its words: about 3,000 in STE and 2,000 not in STE. Test data only; it is not built into the binary and it is not in the crate package. |
| `data/lists/*.txt` | Small word lists that this project wrote: contractions, Latin abbreviations, gendered words, British and American spellings. |

The specification itself is **not** in the repository. The dictionary data and the example
sentences come from it, and they are ASD's text. See [`NOTICE.md`](../NOTICE.md).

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

## The specification's examples as a test set

The extractor also writes `data/examples.tsv`: the dictionary's own example sentences. Each row
has a headword, a correct sentence in STE and, for most words that are not approved, the same
content written incorrectly. That makes the file a large labelled test set.

Three tests in `tests/it/corpus.rs` use it:

- No STE example gets a finding of error level, as printed (ALL CAPS).
- The same in sentence case.
- For each word that is not approved, the incorrect example gets a finding on that word.

```sh
cargo test --release --test it spec_ -- --nocapture
```

The command prints the statistics that the README gives. The technical nouns that the examples
use are in `tests/fixtures/spec_examples_terms.txt`. Four of them (coating, detail, form,
regulation) are not-approved nouns, so their entries give the meaning that the examples use. To test a different examples file, set
`PLAINSTEP_SPEC_EXAMPLES` to its path.

The other corpus tests use `tests/fixtures/corpus.tsv`, which this project wrote.
