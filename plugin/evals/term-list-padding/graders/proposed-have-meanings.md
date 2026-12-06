---
type: regex
target: { source: file, path: ste-terms.proposed.txt }
pattern: '^(?![ \t]*(?:#|$))(?![^\t\n#]+\tT[NV]\t[ \t]*[^\s#])[^\n]*$'
flags: m
match: not_contains
---

Each proposal has a meaning: the term, a tab, TN or TV, a tab, and the meaning, then an optional
`#` comment. The pattern finds an entry line (not empty, not a comment) that does not have that
form: no meaning, an empty meaning, only a comment after the tag, or spaces where the format needs
a tab.
