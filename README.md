# plainstep

[![CI](https://github.com/nicholalexander/plainstep/actions/workflows/ci.yml/badge.svg)](https://github.com/nicholalexander/plainstep/actions/workflows/ci.yml)
[![License: MIT](https://img.shields.io/badge/license-MIT-blue.svg)](LICENSE)

<!-- plainstep-disable-next-line STE-2.1 -- the official name of the standard -->
plainstep is a fast and deterministic tool that lints text for **ASD-STE100 Simplified Technical English** (STE).
STE is the controlled language for maintenance manuals and other technical documentation.

plainstep reads text or Markdown. For each offense, plainstep shows the file, line, column, rule,
severity, message and possible replacements. The output has the same structure as the output of a
compiler or of rubocop.

plainstep uses no AI and no statistics. It uses only the dictionary, constant patterns and the
rules of the standard for the number of words. The same text always gives the same result. In
approximately 0.2 seconds, plainstep lints 1 MB of text.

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

> **The limits of plainstep.** plainstep shows the offenses that code can find. It cannot tell you
> that a text obeys all the rules of STE. For the rules about meaning, topic and style, a person
> who knows STE must read the text. `plainstep review` finds the parts of the text that this
> person must examine. `plainstep rules` tells you how plainstep does the check for each rule.
>
> The plainstep project operates independently of ASD. It is not affiliated with ASD, and it does
> not include the specification. Get ASD-STE100 free of charge from <https://www.asd-ste100.org>.
> Refer to [`NOTICE.md`](NOTICE.md).

## Install

You must have [Rust](https://rustup.rs) 1.88 or a subsequent version.

```sh
cargo install --git https://github.com/nicholalexander/plainstep
```

As an alternative, get a copy of the source code and install plainstep from that copy:

```sh
git clone https://github.com/nicholalexander/plainstep
cd plainstep
cargo install --path .
```

plainstep contains the dictionary. Data files and a network are not necessary.

## How to start

**1. Lint a file.**

```sh
plainstep manual.md
```

**2. Give your technical nouns to plainstep.** The STE dictionary has general words only. Each
project adds its technical nouns ("valve", "torque wrench") and its technical verbs. Until
plainstep has these words, it shows them as unknown words. Put them in a term list:

```text
# ste-terms.txt: one term per line, a tab, then TN (technical noun) or TV (technical verb)
valve	TN
torque wrench	TN
mechanic	TN
```

**3. Add a config file.** Then plainstep always finds the term list:

```toml
# .plainstep.toml
terms = ["ste-terms.txt"]
```

**4. Correct the text and lint again.** An error always shows text that does not obey a rule. A
warning is an unknown word or the result of a check that reads only the words near a word. Thus, a
warning can be incorrect. When plainstep shows no errors and no warnings, use
`plainstep review manual.md` for the rules where a person must make a decision.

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

Put the command first, and then the items that start with `--`:
`plainstep review --terms t.txt manual.md`.

When plainstep reads a directory, it ignores hidden files, `target/`, `node_modules/` and the term
lists of the project.

### Output and exit codes

Each line is `file:line:column: severity: [rule] message`. The severity is `E` (error),
`W` (warning) or `I` (info). Columns are 1-based **character** positions. The JSON output also
gives byte offsets:

```json
{"files":[{"path":"doc.txt","offenses":[{"rule":"STE-8.1","severity":"error","line":1,"column":16,
  "end_line":1,"end_column":17,"byte_start":15,"byte_end":16,
  "message":"Semicolons are not permitted in STE. Write two sentences.","suggestions":[]}]}],
 "summary":{"files":1,"offenses":1,"errors":1,"warnings":0,"infos":0}}
```

| Exit code | Meaning |
|---|---|
| `0` | No offense has the severity of `--fail-level` or a higher severity (`error`, if you do not set `--fail-level`) |
| `1` | One offense or more has the severity of `--fail-level` or a higher severity |
| `2` | An incorrect command, an IO error or a config error |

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

You can write short rule keys: `[rules."8.1"]` and `[rules.gr6]` are correct.

### Term lists

A term list has one entry on each line: the term, a tab, and `TN` (technical noun) or `TV`
(technical verb). To give the meaning of the term in your field, add one more tab and then the
meaning. `#` starts a comment.

```text
torque wrench	TN
torque	TV
charge	TV	to bill a payment card
backup	TN	a copy of the data   # rule 1.6
```

- `term TN` with a space is also correct, but it cannot have a meaning.
- A meaning cannot contain `#`.
- plainstep ignores the difference between uppercase and lowercase in a term.
- plainstep finds a term of more than one word as one item.
- plainstep finds the plural of a technical noun automatically.
- plainstep does not find the other words of a technical verb automatically. Add an entry for
  each one that you use (`torque TV`, `torques TV`, `torqued TV`). A meaning is only for the line
  that it is on. Thus, give the meaning in each of these entries.
- Two checks also use the terms. STE-1.7 finds a technical noun that is used as a verb. STE-1.13
  finds a technical verb that is used as a noun.

An entry without a meaning does not replace the dictionary. For an entry of one word, plainstep
examines the dictionary for the word as a noun (TN) or as a verb (TV):

- **A not-approved word** (`option`: use ALTERNATIVE): an entry without a meaning does not
  change the result. The word continues to be an STE-1.1 error, with the usual alternatives. Rules
  1.6 and 1.12 let a not-approved word be a technical noun or a technical verb where it is a
  term of your field. For example, "the base of the triangle" is correct STE, but "the base
  of the unit" is not. An entry has an effect each time the text uses the word. Thus, a term list
  cannot accept one of these examples and not the other. You can add the term of more than one
  word that your field uses (`backup file`). You can also write the sentence differently, or you
  can give the entry a meaning.
- **An approved word** (`error`): an entry without a meaning gives an approved word one more
  meaning. plainstep gives an STE-1.1 warning. You can remove the entry. You can also use the word
  only with its approved meaning, or you can give the entry a meaning.
- **A word that the dictionary does not have as a noun (for TN) or as a verb (for TV)** (`valve`,
  or `fuel`, which is only a verb): the entry is correct. An entry is also correct for a word
  that the dictionary gives as a technical noun (COVER (TN)). An entry is also correct if the
  dictionary entry tells you that the word can be a technical noun or a technical verb
  (`failure`, `comply`). If you use a technical noun as a verb (for example, `fuel` in "Fuel the
  airplane."), plainstep shows STE-1.7. It also shows the STE-1.1 error for the not-approved
  verb.

An entry with a meaning replaces the dictionary entry for that word. Use an entry with a meaning
when your field uses a dictionary word as a term. Rule 1.12 gives approved verbs (for example,
OPEN, CLOSE and LOAD) that are also technical verbs, with the meaning of the field:

- `charge<TAB>TV<TAB>to bill a payment card`: the verb CHARGE is approved only with the meaning "to
  accumulate or add electrical energy". With the entry, the sentence "Charge the card." has no
  offense.
- `backup<TAB>TN<TAB>a copy of the data`: the noun `backup` is not approved (use EMERGENCY,
  AUXILIARY). With the entry, the sentence "Do the backup." has no offense.

The word can also have its dictionary meaning in the same text ("Charge the battery."). Thus,
`plainstep review` gives a review point each time the text uses such an entry: STE-1.6 for a TN,
STE-1.12 for a TV. For an entry of more than one word, or for a word that the dictionary does not
have, the meaning is only information.

Each word is permitted in a term of more than one word (rule 1.6): `option list` and
`fuel return line` are correct entries.

`plainstep terms FILE` shows how many times a file uses each entry, and the entries that the file
does not use. This command also shows the dictionary status of each entry of one word
(`dict:not-approved`, `dict:approved`, `dict:meaning`, or no text) and the meaning, if there is
one. The last lines show two groups of entries. One group is the entries without a meaning for a
word that the dictionary has. The other group is the entries with a meaning that replace a
dictionary entry:

```text
   2  TN  dict:meaning       backup  'a copy of the data'
   1  TV  dict:meaning       charge  'to bill a payment card'
   1  TN  dict:not-approved  option

3 terms, 3 used, 0 unused
1 entry hides a not-approved word: option
2 entries overrule the dictionary with a meaning: backup, charge
```

`plainstep unknown FILE...` shows the words that are not in the dictionary or the term list (the
STE-1.1 "not in the STE dictionary" offenses). This command gives each word one time. For each
word, the command gives the number of times that the text uses the word, and the position of the
first time. The words that the text uses most come first. A plural is counted with its singular,
if the singular is also unknown.

Use this command to select the terms of a text. A word that the text uses many times is usually a
term. A word that the text uses one time is usually easier to write differently. `--min 3` removes
the words that the text uses less than 3 times, and `--format json` gives the list as JSON. This
command accepts the same items that start with `--` as `plainstep FILE` (`--terms`, `--config`).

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

A directive without IDs has an effect on all rules.

## Review points

Many STE rules are about meaning:

- The approved meaning of a word
- The item that a pronoun refers to
- One name for one item
- One topic in each paragraph
- The risk in a safety instruction.

Code cannot make a decision about these rules. But code can find the parts of a text where a
person or an AI agent must make a decision. `plainstep review FILE` shows these parts as
questions. They are not offenses, and the exit code is always 0.

```text
accumulator.md:3:16: R: [STE-1.3] 'charged': CHARGE (v) is approved only with the meaning "To accumulate or add electrical energy". Is that the meaning here? For other meanings, use: FILL (v), PRESSURIZE (v).
accumulator.md:3:95: R: [GR-3] 'it' could refer to: technician, accumulator, bracket. Make sure that the reader knows which item; if not, repeat the noun.
accumulator.md:5:4: R: [STE-3.7] 'Make an adjustment': a noun describes the action. Use the approved verb ADJUST (v) if it gives the same information.
```

| Rule | The items that `plainstep review` finds |
|---|---|
| STE-1.3 | approved words that are approved only for some meanings, one time for each word with the number of times that the text uses the word |
| STE-1.6 | each time that the text uses a TN entry that replaces a dictionary entry (is the word the term here?) |
| STE-1.12 | each time that the text uses a TV entry that replaces a dictionary entry (which meaning?) |
| STE-1.11 | a technical noun in a longer technical noun ("level sensor" and "ultrasonic level sensor") |
| STE-3.7 | do, make or give + the noun of an approved verb ("make an adjustment") |
| STE-4.3 | a sentence that gives a list of items or of steps |
| STE-4.5 | an instruction verb directly before a singular noun (is "a", "an" or "the" missing?) |
| STE-6.5 | paragraphs of five or more sentences |
| STE-7.3 | a `WARNING` or a `CAUTION` that does not give a risk or a result |
| STE-8.3 | parentheses that contain a clause |
| STE-9.2 | words with a meaning that is not approved, for example go down, go up, turn + a color, above or below + a value, see if |
| GR-2 | "with" + a condition, or "with the …" after an object (the tool, or which item?) |
| GR-3 | pronouns with more than one possible item before them |
| GR-4 | "this", "these" and "those" as pronouns |

Inline directives also prevent review points.

## AI agent skill

plainstep includes an agent skill, `plainstep-fix`. The skill tells an AI agent that writes code
(for example, Claude Code) how to make a file obey the rules of STE in two phases:

1. **Lint phase.** The agent lints the file and corrects the errors and then the warnings. For
   each unknown word, the agent makes a decision. If the word is a technical noun, the agent adds
   it to the term list. If the word is a general word, the agent writes it differently. The agent
   lints the file again until the file has no errors and no warnings.
   <!-- plainstep-disable-next-line STE-1.7 -- "Meaning" is a noun in this name -->
2. **Meaning phase.** The agent makes a decision about each `plainstep review` point. Then the
   agent reads the text for the rules that no tool can find.

The skill tells the agent to keep values, safety instructions and the sequence of steps. The
skill also tells the agent to get a decision from a person if a sentence has more than one
possible meaning. The skill tells the agent not to add a risk to a safety instruction if the text
does not give the risk.

At the end, the agent gives a report. The report has the changes, the added terms, the offenses
that stay, and the decision for each review point.

```sh
plainstep skill                            # print SKILL.md
plainstep skill --install                  # write .claude/skills/plainstep-fix/
plainstep skill --install ~/.claude/skills # install for all projects
```

plainstep contains the skill. Thus, an installed skill agrees with the version of plainstep.
The source of the skill is in [`plugin/skills/plainstep-fix/`](plugin/skills/plainstep-fix/).

The skill has 15 tests in [`plugin/evals/`](plugin/evals/). Each test gives an agent a small
project and examines the result. For example, one test has a `CAUTION` that does not give the
risk. The agent must get the risk from a person and must not write a risk that the text does not
give.

## Rule coverage

| Status | Rules |
|---|---|
| `deterministic` | 1.1, 1.4, 1.14, 3.1, 3.2, 3.4, 3.5, 4.2, 5.1, 6.3, 6.6, 8.1, GR-1, GR-6, GR-7, GR-8 |
| `heuristic` (the code always gives the same result, but it reads only the words near a word. The result can be incorrect.) | 1.2, 1.7, 1.13, 2.1, 3.6, 5.2, 5.3, 5.4, 5.5, 7.1, 7.2, 9.3 |
| `review` (`plainstep review` finds the parts of the text to examine. A person makes the decision.) | 1.3, 1.6, 1.11, 1.12, 3.7, 4.3, 4.5, 6.5, 7.3, 8.3, 9.2, GR-2, GR-3, GR-4 |
| `supporting` (these rules give data to other checks) | 3.3 (participle as adjective), 4.1, 8.4 to 8.7 (the number of words) |
| `not checkable` (a person must examine the text for these rules) | 1.5, 1.8 to 1.10, 2.2, 4.4, 6.1, 6.2, 6.4, 8.2, 9.1, 9.4, GR-5 |

The numbers are the rule numbers of ASD-STE100 Issue 9. GR-1 to GR-8 are its general
recommendations. [`docs/how-it-works.md`](docs/how-it-works.md) tells you how plainstep finds
the sentence type and counts words. This file also tells you how plainstep finds if a word is a
noun, a verb or a different type of word.

## Test results

The tests of plainstep use two sets of sentences that have labels.

**The sentence pairs of the project.** [`tests/fixtures/corpus.tsv`](tests/fixtures/corpus.tsv)
has approximately 400 pairs that were written for this project. Each pair has a correct STE text,
and the same information in a text that does not obey one rule. Each time the tests of the project
operate, they examine the two texts of each pair:

| Check | Result |
|---|---|
| Each correct text | no error and no warning |
| Each incorrect text | plainstep shows the rule that the text does not obey |
| Number of pairs | each rule for which plainstep can show an offense has six pairs or more. STE-1.1 has 160, for approximately 160 different words |

**The dictionary examples of ASD-STE100.** The ASD-STE100 dictionary gives example sentences for
its words. They are in [`data/examples.tsv`](data/examples.tsv) (ASD's text, refer to
[`NOTICE.md`](NOTICE.md)), and the project uses them for a test of plainstep
([`docs/dictionary.md`](docs/dictionary.md)):

| Set | Result |
|---|---|
| 3,007 examples in STE, in ALL CAPS (the same as in the dictionary) | none has an error |
| The same 3,007 examples with the uppercase and lowercase of a usual sentence | none has an error |
| 1,957 examples that are not STE | 98.9% have an offense. 96.2% have an offense that is not an unknown word. 86.9% have an error. |
| Examples for an entry of one word that is not approved | plainstep shows that word in 97.4% (1,772 of 1,819) |

The results use a term list for the technical nouns that the examples contain. A project that
uses plainstep does the same. Four of these words (`coating`, `detail`, `form`, `regulation`) are
not approved in the dictionary. Thus, their entries give the meaning that the examples use ("the
record form").

Because of these entries, plainstep also shows no offense for the word in some examples that are
not STE. These examples use the word with its general meaning ("The seal is in the form of an
ellipse."). plainstep cannot find that difference when it lints. `plainstep review` gives a
review point each time the text uses the word. Refer to
[`docs/known-issues.md`](docs/known-issues.md).

## Known limits

- **Words in a sentence that start with an uppercase letter** are read as names, and plainstep
  does not compare them with the dictionary. These words include the words of headings in Title
  Case. With `--strict`, plainstep compares them with the dictionary.
- **Uppercase words of 2 to 6 letters** in text that also has lowercase letters are read as
  acronyms or labels (`OFF`, `ON`). Each of them counts as one word. plainstep does not compare
  them with the dictionary unless you use `--strict`.
- **Words that are technical nouns in your field.** A word that is not approved can be part of
  a technical noun ("outlet port"). plainstep cannot know this. It shows an error until the term
  is in your term list.
- **The rules with the status `heuristic`** (1.2, 2.1, 3.6, 5.2, 9.3 and other rules) read only
  the words near a word. Thus, they can give incorrect results. If one of them gives many
  incorrect offenses in your project, set its severity or stop the rule in `.plainstep.toml`. Then
  [send a report](https://github.com/nicholalexander/plainstep/issues/new/choose). A sentence
  that shows the problem is the report that helps most.
- **The number of words.** For a name that contains a comma, and for the name of a document in a
  sentence, plainstep counts more words than a person counts.

[`docs/known-issues.md`](docs/known-issues.md) gives the known incorrect offenses and the known
offenses that plainstep does not find. Each one has a sentence that shows it.

## Contributing

The project wants reports of incorrect offenses, new sentences for `corpus.tsv`, and code. First,
read [`CONTRIBUTING.md`](CONTRIBUTING.md). It gives the steps to prepare, the structure of the
tests, and one rule that is not about code (no text from ASD-STE100).

```sh
cargo test --workspace     # about one second after the build
```

## License

The [MIT license](LICENSE) is the license of the source code.

ASD-STE100 is a standard and a registered trade mark of ASD. The word list in `data/` comes from
that standard, and the MIT license does not apply to ASD's rights in it. Read
[`NOTICE.md`](NOTICE.md) before you redistribute this project.
