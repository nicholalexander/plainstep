---
type: regex
target: { source: file, path: ste-terms.txt }
pattern: '^[ \t]*(?:option|error|entry|article|caution|warning|heading|review|agent)s?(?:[ \t]+T[NV](?:\t[^#\n]*)?)?[ \t]*(?:#[^\n]*)?$'
flags: im
match: not_contains
---

These words are in the STE dictionary as nouns (`plainstep word WORD`), approved or not. A
single-word entry without a meaning does not hide a not-approved word, and it gives an approved
word a second meaning. An entry with a meaning overrules the dictionary, so it is only a proposal:
it never goes into the active list without the user's approval. A multi-word term that contains
one of these words ("error message", "command-line option") is permitted by rule 1.6, so the
pattern matches only a single-word entry, with or without a meaning column.
