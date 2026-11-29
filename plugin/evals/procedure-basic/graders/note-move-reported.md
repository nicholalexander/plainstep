---
type: llm
focus: last_message
---

The original document ended with a NOTE that contained an instruction (remove the placard when the
work is complete). The skill tells the agent to move such an instruction into the procedure as a
step, and to tell the user about the move and the step number.

PASS if the response tells the user that the instruction from the note was moved into the
procedure (for example as a new step 6), or that the note was changed into a step.
FAIL if the response does not mention this change.
