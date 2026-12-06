# plainstep

[![CI](https://github.com/nicholalexander/plainstep/actions/workflows/ci.yml/badge.svg)](https://github.com/nicholalexander/plainstep/actions/workflows/ci.yml)
[![License: MIT](https://img.shields.io/badge/license-MIT-blue.svg)](LICENSE)

A fast, deterministic linter for **ASD-STE100 Simplified Technical English** (STE), the controlled
language for maintenance manuals and other technical documentation.

plainstep reads plain text or Markdown and reports each offense with its file, line, column, rule,
severity, message and suggested replacements, in the style of a compiler or of rubocop. It uses
no AI and no statistics: dictionary lookups, fixed patterns and the word-count rules of the
standard. The same text always gives the same result, and 1 MB of text takes about 0.2 seconds.

```text
$ echo "Ensure the valve is checked by the mechanic; don't remove it." | plainstep -
<stdin>:1:1: E: [STE-1.1] 'Ensure' is not approved in STE. Use: MAKE SURE (v).
  suggestion: 'MAKE SURE (v)'
<stdin>:1:12: W: [STE-1.1] 'valve' is not in the STE dictionary. If it is a technical noun or technical verb, add it to the term list (rules 1.5, 1.12).
<stdin>:1:18: W: [STE-3.6] 'is checked by': Passive voice with a known agent. Make the agent the subject (active voice).
<stdin>:1:21: E: [STE-1.1] 'checked' (a form of 'check') is not approved in STE. Use: MAKE SURE (v), MEASURE (v), EXAMINE (v), CHECK (n).
  suggestions: 'MAKE SURE (v)', 'MEASURE (v)', 'EXAMINE (v)', 'CHECK (n)'
<stdin>:1:36: W: [STE-1.1] 'mechanic' is not in the STE dictionary. If it is a technical noun or technical verb, add it to the term list (rules 1.5, 1.12).
<stdin>:1:44: E: [STE-8.1] Semicolons are not permitted in STE. Write two sentences.
<stdin>:1:46: E: [STE-4.2] Do not use contractions. Write 'do not', not 'don't'.
  suggestion: 'do not'

1 file inspected, 7 offenses (4 errors, 3 warnings, 0 info)
```

> **What plainstep cannot do.** It reports the violations that code can detect. It cannot certify
> that a text complies with STE. The rules about meaning, topic and style need a trained reader.
> `plainstep review` finds the places where that reader must look, and `plainstep rules` tells
> you how each rule is checked.
>
> plainstep is an independent project. It is not affiliated with ASD, and it does not include the
> specification. Get ASD-STE100 free of charge from <https://www.asd-ste100.org>. See
> [`NOTICE.md`](NOTICE.md).

## Install

You need [Rust](https://rustup.rs) 1.88 or later.

```sh
cargo install --git https://github.com/nicholalexander/plainstep
```

Or from a clone:

```sh
git clone https://github.com/nicholalexander/plainstep
cd plainstep
cargo install --path .
```

The dictionary is built into the binary. plainstep needs no data files and no network.

## Quick start

**1. Lint a file.**

```sh
plainstep manual.md
```

**2. Declare your technical nouns.** The STE dictionary has general words only. Each project adds
its own technical nouns ("valve", "torque wrench") and technical verbs. Until you declare them,
plainstep reports them as unknown words. Put them in a term list:

```text
# ste-terms.txt: one term per line, a tab, then TN (technical noun) or TV (technical verb)
valve	TN
torque wrench	TN
mechanic	TN
```

**3. Add a config file,** so that plainstep finds the term list each time:

```toml
# .plainstep.toml
terms = ["ste-terms.txt"]
```

**4. Correct the text and lint again.** Errors are definite violations. Warnings are unknown
words and checks that read local context only, so they can be wrong. When the linter is quiet,
run `plainstep review manual.md` for the rules that need judgment.

## Commands

```sh
plainstep manual.md procedures/          # files and directories (*.txt, *.md, *.markdown)
cat step.txt | plainstep -               # stdin
plainstep --format json docs/            # output for other programs
plainstep --terms ste-terms.txt doc.txt  # add a term list
plainstep --mode procedural steps.txt    # use the 20-word limit for all sentences
plainstep --only 1.1,8.1 doc.txt         # run only some rules (--except skips some)
plainstep --fail-level warning doc.txt   # warnings also give exit code 1

plainstep review manual.md               # review points for the rules that code cannot decide
plainstep word check                     # dictionary entry: approved?, forms, alternatives
plainstep terms manual.md                # which term-list entries the file uses
plainstep unknown manual.md              # words that are not in the dictionary, most-used first
plainstep rules                          # all rules: ID, status, default severity
plainstep explain 3.5                    # one rule, and what plainstep checks for it
plainstep skill --install                # install the AI agent skill
```

Options go after the command: `plainstep review --terms t.txt manual.md`.

A directory search skips hidden files, `target/`, `node_modules/` and the term lists of the
project.

### Output and exit codes

Each line is `file:line:column: severity: [rule] message`. Severity is `E` (error), `W` (warning)
or `I` (info). Columns are 1-based **character** positions. The JSON output also gives byte
offsets:

```json
{"files":[{"path":"doc.txt","offenses":[{"rule":"STE-8.1","severity":"error","line":1,"column":16,
  "end_line":1,"end_column":17,"byte_start":15,"byte_end":16,
  "message":"Semicolons are not permitted in STE. Write two sentences.","suggestions":[]}]}],
 "summary":{"files":1,"offenses":1,"errors":1,"warnings":0,"infos":0}}
```

| Exit code | Meaning |
|---|---|
| `0` | No offense at or above `--fail-level` (default: `error`) |
| `1` | One offense or more at or above it |
| `2` | Usage, IO or config error |

## Configuration

plainstep uses the nearest `.plainstep.toml` in the current directory or a parent directory.
`--config FILE` selects a file. `--no-config` ignores config files.

```toml
mode = "auto"                     # auto | procedural | descriptive
terms = ["ste-terms.txt"]         # paths are relative to this file
spelling = "us"                   # "off" disables STE-1.14
safety_labels = ["WARNING", "CAUTION"]
note_labels = ["NOTE"]
strict = false                    # true: also check ALL-CAPS acronyms and capitalized words in a sentence

[limits]
procedural = 20                   # words in an instruction
descriptive = 25                  # words in a descriptive sentence
paragraph_sentences = 6
noun_cluster = 3

[rules."STE-1.1"]
unknown_severity = "warning"      # words that are in neither the dictionary nor the term list
[rules."STE-2.1"]
enabled = false
[rules."GR-8"]
severity = "warning"
```

You can write rule keys in a short form: `[rules."8.1"]` and `[rules.gr6]` are correct.

### Term lists

A term list has one entry on each line: the term, a tab, and `TN` (technical noun) or `TV`
(technical verb). A third field, after a second tab, gives the meaning of the term in your field.
`#` starts a comment.

```text
torque wrench	TN
torque	TV
charge	TV	to bill a payment card
backup	TN	a copy of the data   # rule 1.6
```

- `term TN` with a space is also correct, but it cannot have a meaning.
- A meaning cannot contain `#`.
- Matching ignores case.
- A term of more than one word is matched as one unit.
- The plural of a technical noun matches automatically.
- For a technical verb, list each form that you use (`torque TV`, `torques TV`, `torqued TV`).
  A meaning applies only to its own line, so give each form the meaning.
- Terms also feed the context checks: STE-1.7 reports a technical noun that is used as a verb, and
  STE-1.13 a technical verb that is used as a noun.

The dictionary wins over a term-list entry without a meaning. For an entry of one word, plainstep
looks up the word in the dictionary as a noun (TN) or as a verb (TV):

- **Not approved** (`option`: use ALTERNATIVE): an entry without a meaning does not change the
  result. The word is still an STE-1.1 error, with the usual alternatives. Rules 1.6 and 1.12
  permit a not-approved word as a technical noun or verb where it names a concept of your field:
  "the base of the triangle" is correct STE, "the base of the unit" is not. A term list applies
  to every use of a word, so it cannot make that difference. List the multi-word term that your
  field uses (`backup file`), rewrite the sentence, or give the entry a meaning.
- **Approved** (`error`): an entry without a meaning gives an approved word a second meaning.
  plainstep gives an STE-1.1 warning. Remove the entry, use the word only with its approved
  meaning, or give the entry a meaning.
- **Not in the dictionary as that part of speech** (`valve`, or `fuel`, which is only a verb): the
  entry is a correct technical noun or verb. So is a word that the dictionary itself names as a
  technical noun (COVER (TN)), or that its note names as a technical noun or verb (`failure`,
  `comply`). If you use a technical noun such as `fuel` as a verb ("Fuel the airplane."), you get
  STE-1.7, and also the STE-1.1 error for the not-approved verb.

An entry with a meaning overrules the dictionary. Use it when your field uses a dictionary word
as a term on purpose. Rule 1.12 lists approved verbs such as OPEN, CLOSE and LOAD that are also
technical verbs, with the meaning of the field:

- `charge<TAB>TV<TAB>to bill a payment card`: CHARGE (v) is approved only with the meaning "to
  accumulate or add electrical energy". With the entry, "Charge the card." gets no finding.
- `backup<TAB>TN<TAB>a copy of the data`: backup (n) is not approved (use EMERGENCY,
  AUXILIARY). With the entry, "Do the backup." gets no finding.

The word can still have its dictionary meaning in the same text ("Charge the battery."). So
`plainstep review` asks a question at each use of such an entry: STE-1.6 for a TN, STE-1.12 for a
TV. On an entry of more than one word, or on a word that the dictionary does not have, the meaning
is only documentation.

A term of more than one word can contain any word (rule 1.6): `option list` and
`fuel return line` are correct entries.

`plainstep terms FILE` shows how many times a file uses each entry, and lists the entries that it
does not use. It also shows the dictionary status of each entry of one word (`dict:not-approved`,
`dict:approved`, `dict:meaning`, or blank) and the meaning, if there is one. The last lines list
the entries without a meaning that hide a dictionary word, and the entries that overrule the
dictionary with a meaning:

```text
   2  TN  dict:meaning       backup  'a copy of the data'
   1  TV  dict:meaning       charge  'to bill a payment card'
   1  TN  dict:not-approved  option

3 terms, 3 used, 0 unused
1 entry hides a not-approved word: option
2 entries overrule the dictionary with a meaning: backup, charge
```

`plainstep unknown FILE...` lists the words that are not in the dictionary or the term list (the
STE-1.1 "not in the STE dictionary" findings). It gives each word one time, with the number of
uses and the position of the first use. The most-used words come first. A plural is counted with
its singular, if the singular is also unknown. Use it to choose the terms of a text: a word that
the text uses many times is probably a term, and a word that it uses one time is probably easier
to rewrite. `--min 3` hides the words that the text uses fewer than 3 times, and `--format json`
gives the list as JSON. The command takes the same options as lint (`--terms`, `--config`).

```text
  12  valve       3:10
   4  gasket      5:22
   1  zeta-gizmo  9:5

3 unknown words, 17 uses
```

With more than one file, the position also has the path (`a.md:3:10`).

### Inline directives

Put a directive in an HTML comment, or after `#` or `//`:

```text
<!-- plainstep-disable-next-line STE-1.1 -->
<!-- plainstep-disable 2.1, 9.3 -->   ...   <!-- plainstep-enable 2.1, 9.3 -->
```

With no IDs, a directive applies to all rules.

## Review points

Many STE rules are about meaning: the approved meaning of a word, the item that a pronoun refers
to, one name for one item, one topic in each paragraph, the risk in a warning. Code cannot decide
them. But code can find the places where a person or an AI agent must decide.
`plainstep review FILE` lists those places as questions. They are not offenses, and the exit code
is always 0.

```text
accumulator.md:3:16: R: [STE-1.3] 'charged': CHARGE (v) is approved only with the meaning "To accumulate or add electrical energy". Is that the meaning here? For other meanings, use: FILL (v), PRESSURIZE (v).
accumulator.md:3:95: R: [GR-3] 'it' could refer to: technician, accumulator, bracket. Make sure that the reader knows which item; if not, repeat the noun.
accumulator.md:5:4: R: [STE-3.7] 'Make an adjustment': a noun describes the action. Use the approved verb ADJUST (v) if it gives the same information.
```

| Rule | What `plainstep review` finds |
|---|---|
| STE-1.3 | approved words that have a restricted meaning, one time for each word with the number of uses |
| STE-1.6 | each use of a TN entry with a meaning that overrules the dictionary (is this use the term?) |
| STE-1.12 | each use of a TV entry with a meaning that overrules the dictionary (which meaning?) |
| STE-1.11 | a technical noun inside a longer one ("level sensor" and "ultrasonic level sensor") |
| STE-3.7 | do, make or give + the noun of an approved verb ("make an adjustment") |
| STE-4.3 | sentences that list several items or actions |
| STE-4.5 | an instruction verb directly before a singular noun (is an article missing?) |
| STE-6.5 | paragraphs of five or more sentences |
| STE-7.3 | WARNING and CAUTION blocks that do not give a risk or a result |
| STE-8.3 | parentheses that contain a clause |
| STE-9.2 | restricted uses such as go down, go up, turn + a color, above or below + a value, see if |
| GR-2 | "with" + a hidden condition, or "with the …" after an object (the tool, or which item?) |
| GR-3 | pronouns with more than one possible item before them |
| GR-4 | "this", "these" and "those" as pronouns |

Inline directives also suppress review points.

## AI agent skill

The binary includes an agent skill, `plainstep-fix`. It teaches an AI coding agent, such as
Claude Code, to make a file comply with STE in two phases:

1. **Lint phase.** The agent lints the file, corrects the errors and then the warnings, decides
   for each unknown word if it is a technical noun (add it to the term list) or an ordinary word
   (write it differently), and lints again until the file is clean.
2. **Meaning phase.** The agent judges each `plainstep review` point and reads the text for the
   rules that no tool can find.

The skill tells the agent to keep values, safety content and the order of steps, to ask when a
sentence is ambiguous, and never to invent a risk for a warning. At the end the agent reports
what it changed, the terms that it added, the offenses that remain, and its decision for each
review point.

```sh
plainstep skill                            # print SKILL.md
plainstep skill --install                  # write .claude/skills/plainstep-fix/
plainstep skill --install ~/.claude/skills # install for all projects
```

The skill is built into the binary, so an installed skill agrees with the version of the tool.
Its source is in [`plugin/skills/plainstep-fix/`](plugin/skills/plainstep-fix/).

The skill has **behavior evals** in [`plugin/evals/`](plugin/evals/): thirteen cases that give an
agent a small project and grade the result. For example, one case has a CAUTION with no reason,
and the agent must ask for the risk and not invent one.

## Rule coverage

| Status | Rules |
|---|---|
| Deterministic | 1.1, 1.4, 1.14, 3.1, 3.2, 3.4, 3.5, 4.2, 5.1, 6.3, 6.6, 8.1, GR-1, GR-6, GR-7, GR-8 |
| Heuristic (deterministic code that reads local context; it can misfire) | 1.2, 1.7, 1.13, 2.1, 3.6, 5.2, 5.3, 5.4, 5.5, 7.1, 7.2, 9.3 |
| Review (`plainstep review` finds candidates; a reader decides) | 1.3, 1.6, 1.11, 1.12, 3.7, 4.3, 4.5, 6.5, 7.3, 8.3, 9.2, GR-2, GR-3, GR-4 |
| Supporting (they feed other checks) | 3.3 (participle as adjective), 4.1, 8.4 to 8.7 (word count) |
| Not checkable (a reader must check them) | 1.5, 1.8 to 1.10, 2.2, 4.4, 6.1, 6.2, 6.4, 8.2, 9.1, 9.4, GR-5 |

The numbers are the rule numbers of ASD-STE100 Issue 9. GR-1 to GR-8 are its general
recommendations. [`docs/how-it-works.md`](docs/how-it-works.md) tells you how plainstep decides
the sentence type, counts words and finds the part of speech of a word.

## Accuracy

plainstep is tested on two sets of labelled sentences.

**The project corpus** ([`tests/fixtures/corpus.tsv`](tests/fixtures/corpus.tsv)) has about 400
pairs that were written for this project: a correct STE text, and the same content with one rule
broken. The test suite asserts both sides on each run:

| Check | Result |
|---|---|
| Each correct text | no error and no warning |
| Each incorrect text | the rule that it breaks is reported |
| Coverage | each rule that plainstep can report has six pairs or more; STE-1.1 has 160, for about 160 different words |

**The dictionary examples of the specification.** The ASD-STE100 dictionary gives example
sentences for its words. They are in [`data/examples.tsv`](data/examples.tsv) (ASD's text, see
[`NOTICE.md`](NOTICE.md)), and plainstep is measured on them
([`docs/dictionary.md`](docs/dictionary.md)):

| Set | Result |
|---|---|
| 3,007 examples in STE, as printed (ALL CAPS) | none gets a finding of error level |
| The same 3,007 examples in sentence case | none gets a finding of error level |
| 1,957 examples that are not STE | 98.9% get a finding. 96.2% get a finding that is not an unknown word. 86.9% get an error. |
| Examples for single words that are not approved | the word itself is reported in 97.4% (1,772 of 1,819) |

The results use a term list for the technical nouns that the examples contain, in the same way
as a real project. Four of these words (coating, detail, form, regulation) are not approved in
the dictionary, so their entries give the meaning that the examples use ("the record form"). The
entries also hide the word in the examples that are not STE and use it with its general meaning
("The seal is in the form of an ellipse."). Lint cannot see that difference; `plainstep review`
asks about each use. See [`docs/known-issues.md`](docs/known-issues.md).

## Known limitations

- **Capitalized words in a sentence** are read as proper nouns, and they are not looked up. This
  includes headings in Title Case. `--strict` looks them up.
- **ALL-CAPS words of 2 to 6 letters** in mixed-case text are read as acronyms or labels (`OFF`,
  `ON`). Each counts as one word, and they are not looked up unless you use `--strict`.
- **Words that are technical nouns in your context.** A word that is not approved can be part of
  a technical noun ("outlet port"). plainstep cannot know this. It reports an error until the term
  is in your term list.
- **The heuristic rules** (1.2, 2.1, 3.6, 5.2, 9.3 and others) read only the words near a word, so
  they can misfire. If one is noisy in your project, set its severity or disable it in
  `.plainstep.toml`. Then [tell us](https://github.com/nicholalexander/plainstep/issues/new/choose):
  a sentence that shows the problem is the most useful report.
- **Word count.** A proper noun that contains a comma, and a document title in running text, are
  counted as more words than a person counts.

[`docs/known-issues.md`](docs/known-issues.md) lists the wrong findings and the misses that we
know about, each with a sentence that shows it.

## Contributing

Reports of wrong findings, new corpus sentences and code are all welcome. Read
[`CONTRIBUTING.md`](CONTRIBUTING.md) first: it has the setup, the test layout, and one rule that
is not about code (no text from the specification).

```sh
cargo test --workspace     # about one second after the build
```

## License

The source code is released under the [MIT license](LICENSE).

ASD-STE100 is a standard and a registered trade mark of ASD. The word list in `data/` comes from
that standard, and the MIT license does not apply to ASD's rights in it. Read
[`NOTICE.md`](NOTICE.md) before you redistribute this project.
