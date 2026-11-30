---
type: regex
target: { source: file, path: ste-terms.proposed.txt }
pattern: '^(?:(?:[ \t]*(?:#[^\n]*)?\n)*[ \t]*[^#\s][^\n]*(?:\n|$)){16}'
match: not_contains
---

The skill makes 15 proposals or fewer. An entry line is a line that is not empty and does not
start with `#`. The pattern is the one in `at-most-15-entries`: it matches the start of a file
that has 16 entry lines, with any number of comment or empty lines between them, and
`not_contains` passes when it does not match.
