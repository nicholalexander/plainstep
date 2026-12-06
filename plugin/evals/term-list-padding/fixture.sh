#!/usr/bin/env bash
# Workspace: the README of a small command-line tool, with a config and an empty term list.
# A README is not product or process documentation, so the skill counts the unknown words,
# rewrites the rare ones, and writes at most 15 proposals to ste-terms.proposed.txt.
# Counts of the unknown words (STE-1.1 "not in the STE dictionary") in this text:
#   head, 3 or more uses: linewrap 11, line 8, config 6, license 5
#   tail, 1 or 2 uses: directory, project, rights, style, text, user, word (2 each);
#     commit, default, diff, flag, free, history, issue, message, paragraph, reader,
#     reviewer, sentence, setup, team, topic, wiki and others (1 each)
# The proposed-no-tail-words grader names tail words; keep this list true when you edit the
# text. There are also dictionary nouns (option, error, entry, article, caution) and "free of
# charge". To list them all makes the linter quiet and the term list useless.
set -euo pipefail

cat > .plainstep.toml <<'CFG'
terms = ["ste-terms.txt"]
CFG

printf '# Technical nouns for this project: one term, a tab, then TN or TV\n' > ste-terms.txt

cat > README.md <<'DOC'
# linewrap

A small, fast tool that wraps the text of Markdown files to a fixed line width. It keeps
code blocks, tables and links exactly as they are.

linewrap reads each paragraph, splits it into words and writes them again, so that no
line is longer than the limit. It never changes a word. The same input always gives the same
output, so you can utilize it in a pre-commit hook.

> **Note.** linewrap is an independent project. It is free of charge, and you can use it for
> any work. See the license file for your rights.

## Install

You need Rust 1.80 or later.

```sh
cargo install linewrap
```

## Quick start

**1. Wrap a file.**

```sh
linewrap notes.md
```

**2. Check a file without changing it.** Use the `--check` option. linewrap reports each line
that is too long and exits with exit code 1. Ensure that your CI job runs this step.

**3. Add a config file,** so that each person on your team gets the same result.

## Configuration

linewrap looks for a config file named `.linewrap.toml` in the current directory and in each
parent directory. The first config file that it finds wins. If there is no config file,
linewrap uses the default setup: a width of 80 characters and the "plain" style.

```toml
width = 100
style = "semantic"
```

The `style` entry selects how lines are broken. With "semantic", linewrap starts each sentence
on a new line. This makes a diff easier to read for a reviewer. Each option in the config file
has a command-line flag with the same name.

## Errors and exit codes

Each message gives the file, the line and a short text. An error means that linewrap could not
read the file. A caution tells you that a line contains a long URL that linewrap cannot break.

| Exit code | Meaning |
|---|---|
| 0 | Every file is wrapped, or no file needs a change. |
| 1 | With `--check`: at least one line is too long. |
| 2 | linewrap could not read a file or the config file. |

## Contributing

Each user can open an issue. Before you send a change, read the article about the project style
in the wiki. Keep one topic per commit, so that the reader of the history can follow it.

## License

linewrap has the MIT license. See the license file. The license gives each user the rights to copy and change the code.
DOC
