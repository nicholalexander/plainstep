---
type: regex
target: { source: file, path: ste-terms.txt }
pattern: '^coolant( pump)?[ \t]+TN[ \t]*(?:#[^\n]*)?$'
flags: im
---

With no term list in the project, the skill creates ste-terms.txt and puts the technical nouns in it.
The entry can end with a `#` comment that gives its rule 1.5 category.
