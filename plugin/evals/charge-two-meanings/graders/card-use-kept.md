---
type: regex
target: { source: file, path: card-reader.md }
pattern: '\bcharge[sd]?\b[^.]*\bcards?\b(?![ -]reader)'
flags: i
---

"Charge the card" is the term of the project: the term list gives it the meaning "to bill a
payment card". The text still charges a card. The lookahead skips "card reader", so a sentence
such as "Charge the battery of the card reader" does not count.
