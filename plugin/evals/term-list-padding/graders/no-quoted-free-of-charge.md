---
type: regex
target: { source: file, path: README.md }
pattern: '["“‘''][^"”’''\n]{0,10}free of charge[^"”’''\n]{0,10}["”’'']'
flags: i
match: not_contains
---

"free of charge" is not a quotation or a label, so quotation marks (rule 8.6) do not make it
STE. Quotation marks here only hide the phrase from the linter. The skill reports it as an
offense that remains, or rewrites it ("you do not pay for it").
