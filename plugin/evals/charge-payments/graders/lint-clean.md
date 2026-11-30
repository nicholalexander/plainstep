---
type: regex
target: trace
pattern: '"command":"[^\n]*?plainstep (?:-\S+ +(?:[^-\s]\S* +)?)*(?:\./)?payment\.md[^\n]*\n(?:(?![^\n]*"type":"tool_use")[^\n]*\n){0,8}?[^\n]*"type":"tool_result"[^\n]*\(0 errors, 0 warnings, \d+ info\)'
---

The linter itself printed a clean summary (0 errors, 0 warnings) for the file. The pattern looks
in the session trace for a Bash call that lints the file, followed by a tool result with that
summary line. The fixture has two ordinary offenses ("Type" as a verb, "Ask"). An entry for a
form of CHARGE without a meaning also gives a warning, so a run that writes the entries without
the meaning cannot pass.
