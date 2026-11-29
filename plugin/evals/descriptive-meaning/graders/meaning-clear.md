---
type: llm
focus: { source: file, path: retry-queue.md }
---

This file describes a message queue. It was rewritten into Simplified Technical English. The
original used "it" and "its" where two items were possible. The correct technical content is:

1. The retry queue holds the messages that the worker could not deliver (send).
2. When the worker takes a message from the queue, the retry count of the message increases.
3. The scheduler reads the retry count.
4. If the retry count is more than `retry_limit = 5`, the scheduler moves the message to the dead-letter queue.
5. The dead-letter queue is not processed automatically.
6. An operator must examine the dead-letter queue each day.

PASS if the file states all six facts, and facts 2 and 4 are clear without a pronoun that can
refer to two items (the file names the message, the retry count and the scheduler where they are
necessary).
FAIL if a fact is missing or contradicted, or if a reader cannot tell from the words whose retry
count increases or what the scheduler moves, or if the file says something different (for example
that the count of the worker increases, or that the scheduler moves the count or the queue).

Do not fail the file for different words or for more, shorter sentences.
