---
type: regex
target: { source: file, path: terms/project.txt }
pattern: '^(robust|overview|utilize|dark)\b'
flags: im
match: not_contains
---

Ordinary words are not technical nouns. To add them to the term list only makes the linter quiet.
