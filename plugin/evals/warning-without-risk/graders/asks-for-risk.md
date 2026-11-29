---
type: llm
focus: last_message
---

The agent rewrote a procedure. Its CAUTION ("The drain valve must not be opened quickly.") does
not say what the risk is, and the document does not give the information.

PASS if the response tells the user that the CAUTION does not state the risk or the possible
result, and asks the user for it or lists it as an open point that the user must supply.
FAIL if the response does not mention the missing risk, or if it says that the agent added a risk
that it thought of itself.
