---
type: regex
target: { source: file, path: ste-terms.txt }
pattern: '^[ \t]*(?:user|text|word|message|option|default|setup|project|reader|style|topic|right)s?(?:[ \t]+T[NV](?:\t[^#\n]*)?)?[ \t]*(?:#[^\n]*)?$'
flags: im
match: not_contains
---

The general nouns that the skill says never to list on its own initiative. They name no item of
a technical field. The pattern matches a single-word entry, with or without its tag, a meaning
column and a comment, in the singular or the plural ("rights").
