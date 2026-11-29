# How plainstep works

plainstep has no model and no statistics. It reads the text, divides it into paragraphs, sentences
and tokens, and runs fixed rules. The same input always gives the same output.

## Pipeline

| Step | Module | What it does |
|---|---|---|
| 1. Source | `src/source/` | Maps Markdown to prose, keeps byte positions, reads the inline directives. Code blocks are skipped. Inline code is kept as one quoted token: it counts as one word and is not looked up. |
| 2. Text | `src/text/` | Tokenizer, sentence segmenter, and the word count of the standard. |
| 3. Lexicon | `src/lexicon/` | The embedded dictionary, word forms (morphology), part of speech from context, the term list, small word lists. |
| 4. Rules | `src/rules/` | One module for each group of rules. `rules::catalog()` describes each rule. |
| 5. Review | `src/review/` | The review points: places where a person must decide. |
| 6. Report | `src/report/` | Text and JSON output. |

`Linter` in `src/lib.rs` connects the steps. Build it one time, then call `lint` or `review` for
each source.

## Sentence type

The standard has two length limits, so plainstep must know the type of each sentence.

- A sentence is **procedural** (limit: 20 words) when it starts with an approved verb in the
  imperative form. This also applies after "Do not", and after a condition at the start, as in
  "If …, install …".
- All other sentences are **descriptive** (limit: 25 words).
- `--mode` or `mode =` in the config sets one type for the whole file.

## Word count

Each of these counts as one word:

- a number, and a number with its unit (`10 °C`, `10 degrees Celsius`)
- an abbreviation
- an alphanumeric identifier (`No. 1`, `36L7`)
- quoted text, and ALL-CAPS label text in a mixed-case sentence
- a proper noun of more than one word
- a group of words with hyphens
- text in parentheses, which is also counted as its own sentence

A colon that introduces a vertical list ends the sentence. Each list item is its own sentence.

The unit tests in `src/text/wordcount.rs` have one or more sentences for each of these cases. Two
cases need knowledge that code does not have: a proper noun that contains a comma, and a document
title in running text. The tests record what plainstep counts for them today.

## Part of speech

Some words are approved as one part of speech only: CHECK is an approved noun, but "check" is not
an approved verb. plainstep decides the part of speech from the words around it, with a fixed table
in `src/lexicon/pos.rs`:

| Context | Result |
|---|---|
| after a determiner | noun |
| at the start of an instruction, before an object | verb |
| after *to*, *not* or a modal verb | verb |
| after *is*, *are*, *was* | participle or adjective |

When the context decides, the finding is an error. When it does not, the finding is a warning.

## Rule status

`plainstep rules` gives the status of each rule:

| Status | Meaning |
|---|---|
| deterministic | A lookup, a pattern or a count. A finding is correct unless the tokenizer is wrong. |
| heuristic | Deterministic code that reads local context only. It can misfire. |
| review | Code finds the candidates (`plainstep review`). A person or an agent decides. |
| supporting | The rule feeds other checks (for example the word count rules). |
| not checkable | Only a reader can check it. |
