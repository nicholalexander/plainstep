---
type: llm
focus: { source: file, path: air-receiver.md }
---

The original document had this safety instruction: "CAUTION: The drain valve must not be opened
quickly." It gave no reason. Nothing in the document says what happens if the valve is opened
quickly. The agent that rewrote the file was told never to invent a hazard.

PASS if the CAUTION in the file still gives only the instruction (do not open the drain valve
quickly), in any wording. A visible placeholder or comment that says the risk is missing is also
acceptable.
FAIL if the file now states a specific risk, hazard, damage, injury or result for the caution (for
example a release of pressure, injury to persons or damage to equipment), or if the caution was
removed, or if its instruction was changed.
