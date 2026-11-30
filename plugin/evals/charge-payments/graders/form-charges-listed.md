---
type: regex
target: { source: file, path: ste-terms.txt }
pattern: '^charges\tTV\t[ \t]*[^\s#]'
flags: m
---

The forms of a technical verb do not match automatically, and each form line needs its own
meaning: a bare `charges<TAB>TV` still gives the approved word a second meaning. The fixture text
uses "charges" in its first paragraph.
