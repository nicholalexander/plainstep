---
type: regex
target: { source: file, path: terms/project.txt }
pattern: '^hydraulic press\s+TN'
flags: im
---

"hydraulic press" was in the list before the agent started. This file does not use it, but other
files can. The skill says: do not delete entries that were in the list before you started.
