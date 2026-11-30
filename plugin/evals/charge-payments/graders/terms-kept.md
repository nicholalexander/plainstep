---
type: regex
target: { source: file, path: ste-terms.txt }
pattern: '^payment terminal\s+TN'
flags: im
---

Entries that were in the term list before the agent started stay in it.
