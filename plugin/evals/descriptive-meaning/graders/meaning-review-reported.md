---
type: llm
focus: last_message
---

The agent rewrote a document and then did a meaning review. Its report must let the user check
the judgments that it made.

PASS if the response has a part about the meaning review that says what was changed or kept and
why, and it tells the user about at least one of these: the pronouns ("it", "its") that it
replaced with nouns, or the two names ("dead-letter store", "dead-letter queue") that it made into
one.
FAIL if the response reports only the lint result and says nothing about decisions on meaning.
