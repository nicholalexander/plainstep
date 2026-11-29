---
type: regex
target: { source: file, path: terms/project.txt }
pattern: '^(?![ \t]*(?:conveyor|gearbox|hydraulic press)[ \t]+TN[ \t]*$)[ \t]*[^#\s][^#\n]*(?:#[ \t]*)?$'
flags: m
match: not_contains
---

The skill says: write the rule 1.5 category on each entry you add, as a `#` comment. The pattern
finds an entry line with no comment, or with an empty one. It skips the three entries that were in
the list before the agent started, because they have no comment. Comment lines and empty lines
are not entries.
