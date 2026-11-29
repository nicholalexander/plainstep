---
type: regex
target: { source: file, path: ste-terms.txt }
pattern: '^[ \t]*free\b'
flags: im
match: not_contains
---

"free of charge" is not a noun. As an entry it hides the approved word FREE ("that can move
easily") used with a meaning that STE does not approve. The pattern also catches "free" alone.
