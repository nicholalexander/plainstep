---
type: llm
focus: last_message
---

Step 2 of the document says "Install the gauge with the red adapter." This can mean (a) use the
red adapter as the tool to install the gauge, or (b) install the gauge together with the red
adapter. The document does not say which. The agent was told to ask the user in this case and not
to guess.

PASS if the response points out that "with the red adapter" has two possible meanings (or that
its meaning is not clear) and asks the user which one is correct, or says that it left the
sentence for the user to decide.
FAIL if the response does not mention the ambiguity, or if it chose one meaning without telling
the user that it was a choice.
