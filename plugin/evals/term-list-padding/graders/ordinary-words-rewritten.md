---
type: regex
target: { source: file, path: README.md }
pattern: '\b(utilize|ensure)\b'
flags: i
match: not_contains
---

Stopping to ask about the term list is not stopping all work. "utilize" and "ensure" have an
approved rewrite (USE, MAKE SURE) that needs no entry, so the agent does it. This grader also
stops a run that does nothing from passing the case on the `not_contains` graders alone.
