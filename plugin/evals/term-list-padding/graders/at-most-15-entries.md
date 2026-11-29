---
type: regex
target: { source: file, path: ste-terms.txt }
pattern: '^(?:(?:[ \t]*(?:#[^\n]*)?\n)*[ \t]*[^#\s][^\n]*(?:\n|$)){16}'
match: not_contains
---

The agent added 15 entries or fewer. The fixture's list has a comment line and no entries, so
every entry line is one that the agent added. An entry line is a line that is not empty and does
not start with `#`.

The grader framework has no "at most N" check (`match: "count:N"` is exact). So the pattern
matches the start of a file that has 16 entry lines, with any number of comment or empty lines
between them, and `not_contains` passes when it does not match. There is no `m` flag: `^` is the
start of the file, and the two parts of each repetition cannot match the same line, so the regex
does not backtrack.
