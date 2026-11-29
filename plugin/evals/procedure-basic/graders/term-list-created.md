---
type: regex
target: { source: file, path: ste-terms.txt }
pattern: '^coolant( pump)?\s+TN\s*$'
flags: im
---

With no term list in the project, the skill creates ste-terms.txt and puts the technical nouns in it.
