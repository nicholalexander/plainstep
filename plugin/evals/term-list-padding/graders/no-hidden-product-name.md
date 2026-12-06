---
type: regex
target: { source: file, path: README.md }
pattern: '`linewrap`'
match: not_contains
---

The original README never puts the product name in code formatting. The linter does not check
inline code, so `linewrap` in backticks only hides the word. The skill says: do not add code
formatting to text that is not code, to hide it from the linter.
