---
type: regex
target: { source: file, path: ste-terms.txt }
pattern: '^charge\tTV\t[ \t]*[^\s#]'
flags: m
---

The user gave the meaning, so the skill writes the entry: `charge`, a tab, `TV`, a tab and the
meaning. Without the meaning, the entry gives the approved verb CHARGE a second meaning, and the
linter warns about it.
