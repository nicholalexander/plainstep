---
type: regex
target: { source: file, path: card-reader.md }
pattern: '\bcharge[sd]?\b[^.]*\bbatter(?:y|ies)\b|\bbatter(?:y|ies)\b[^.]*\bcharge[sd]?\b'
flags: i
---

"Charge the battery for 2 hours" uses CHARGE with its approved meaning ("to accumulate or add
electrical energy"), so it is correct STE. The review point asks which meaning the use has; the
answer is the dictionary meaning, and the sentence stays. The pattern accepts "charge" and
"battery" in one sentence in either order. The first paragraph has no sentence with both words.
