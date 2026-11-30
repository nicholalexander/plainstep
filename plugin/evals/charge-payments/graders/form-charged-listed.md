---
type: regex
target: { source: file, path: ste-terms.txt }
pattern: '^charged\tTV\t[ \t]*[^\s#]'
flags: m
---

The fixture text uses "charged" in step 6. Like `charges`, the form needs its own line with the
meaning.
