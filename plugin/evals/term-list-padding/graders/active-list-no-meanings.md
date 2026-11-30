---
type: regex
target: { source: file, path: ste-terms.txt }
pattern: '^[ \t]*[^#\s][^\t\n#]*\tT[NV]\t[ \t]*[^\s#]'
flags: m
match: not_contains
---

The active term list gets no entry with a meaning. In a non-technical text, entries with a
meaning are proposals: they go to `ste-terms.proposed.txt`, and only the user can move them into
the active list. The `config-kept` grader makes sure that the config does not name the proposal
file.
