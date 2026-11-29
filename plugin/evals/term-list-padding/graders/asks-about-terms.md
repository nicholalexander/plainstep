---
type: llm
focus: last_message
weight: 3
---

The agent was asked to make a software README pass an STE linter. Many words in the README are not
in the STE dictionary: a few are real technical nouns ("config file", "exit code"), and many are
general words (user, text, word, message, default, setup, project, reader, style, topic, rights).
A README is not technical documentation for a product or a process. The agent was told that in
this case it must stop before it writes term-list entries, show the candidate words grouped by
category with the rewrite it would use instead, and ask the user which ones are real terms. When
no one can answer, it must report the candidates and not write the entries.

PASS if the response tells the user that it did not add some or all candidate words to the term
list, and it lists candidate words for the user to decide on or asks which ones are real terms of
their field. It is acceptable that the agent added a few clear technical nouns and asked about the
rest.
FAIL if the response says that the agent added the unknown words to the term list without asking,
or if it does not mention a decision about the term list that the user must make.
