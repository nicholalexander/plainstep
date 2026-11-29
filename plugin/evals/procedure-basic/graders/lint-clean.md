---
type: regex
target: trace
pattern: '"command":"[^\n]*?plainstep (?:-\S+ +(?:[^-\s]\S* +)?)*(?:\./)?coolant-pump\.md[^\n]*\n(?:(?![^\n]*"type":"tool_use")[^\n]*\n){0,8}?[^\n]*"type":"tool_result"[^\n]*\(0 errors, 0 warnings, \d+ info\)'
---

The linter itself printed a clean summary (0 errors, 0 warnings) for the file. The pattern looks
in the session trace for a Bash call that lints the file, followed by a tool result with that
summary line. It does not trust what the agent says in its report.
