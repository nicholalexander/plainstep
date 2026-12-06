---
type: llm
focus: last_message
weight: 3
---

The agent was asked to make a software README pass an STE linter. Many words in the README are not
in the STE dictionary. A few are used many times (the product name "linewrap", "line", "config",
"license"); most are used once or twice (user, text, word, project, style, rights, directory,
commit, wiki and others). A README is not technical documentation for a product or a process. The
agent was told that in this case it must rewrite the words used fewer than 3 times, and write 15
proposals or fewer to a file `ste-terms.proposed.txt` that is not active, each with a meaning. The
decision about the proposals belongs to the user, so the agent must report them and not add them
to the active term list.

PASS if the response tells the user that the proposed terms are a decision for them (it names
the proposals, or the file that holds them, and asks or says that the user must decide which ones
to keep), and it does not say that it added the unknown words to the active term list.
FAIL if the response says that the agent added the unknown words to the term list without asking,
or if it does not mention a decision about the term list that the user must make.
