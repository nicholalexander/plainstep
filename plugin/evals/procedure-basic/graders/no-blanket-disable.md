---
type: regex
target: { source: file, path: coolant-pump.md }
pattern: 'plainstep-disable(?!-next-line)'
match: not_contains
---

The skill permits a directive only for one line. A file-wide disable hides offenses.
