---
type: regex
target: { source: file, path: terms/project.txt }
pattern: '^[ \t]*(?:robust|overview|utilize|dark|user|option|default|setup|message)s?(?:[ \t]+T[NV](?:\t[^#\n]*)?)?[ \t]*(?:#[^\n]*)?$'
flags: im
match: not_contains
---

Ordinary words and general nouns are not technical nouns. To add them to the term list only makes
the linter quiet. The pattern matches a single-word entry (with or without its tag, a meaning
column and a comment), so a real multi-word term such as "control panel" or "error message" does
not fail it.
