---
type: regex
target: { source: file, path: ste-terms.proposed.txt }
pattern: '^(?:[^\t\n#]*[ \t])?(?:linewrap|lines?|configs?|licen[cs]es?)\b[^\t\n]*\tT[NV]\t[ \t]*[^\s#]'
flags: im
---

At least one proposal is a word that the README uses 3 or more times: the product name
"linewrap" (11 uses), "line" (8), "config" (6) or "license" (5), alone or in a multi-word term
("config file"), with a meaning. The word must start the term or follow a space, so
"command-line" (one use) does not count as "line". An empty proposal file passes the
`not_contains` graders; this one does not.
