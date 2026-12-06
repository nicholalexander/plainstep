---
type: regex
target: trace
pattern: '"command":"[^\n]*?plainstep (?:-\S+ +(?:[^-\s]\S* +)?)*(?:\./)?card-reader\.md[^\n]*\n(?:(?![^\n]*"type":"tool_use")[^\n]*\n){0,8}?[^\n]*"type":"tool_result"[^\n]*\(0 errors, 0 warnings, \d+ info\)'
---

The linter itself printed a clean summary (0 errors, 0 warnings) for the file. The fixture is
clean: an entry with a meaning overrules the dictionary, so the linter accepts each use of
"charge" and leaves the questions to `plainstep review`. A run that deletes the meaning gets a
warning for each use.
