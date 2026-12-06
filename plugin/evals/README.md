# Evals for the plainstep-fix skill

The skill in `plugin/skills/plainstep-fix/` is a prompt. A unit test cannot tell you if a change to
a prompt makes an agent work better or worse. These evals can: each case gives an agent a small
project and a request, lets it work with the real `plainstep` binary, and grades the result.

They run with [`claude plugin eval`](https://code.claude.com/docs/en/plugin-evals), which is part
of Claude Code.

## Run them

```sh
plugin/evals/run.sh --tag smoke --runs 1     # 3 cases, one run each: the quick check
plugin/evals/run.sh                          # all 15 cases, three runs each
plugin/evals/run.sh --case ambiguous-with    # one case
plugin/evals/run.sh --model sonnet           # a specific model for the agent
```

You need:

- Claude Code 2.1.269 or later, signed in. Each run is a full Claude Code session on your own
  sign-in (see "Usage and cost" below).
- Rust, to build `plainstep` from the current source.
- macOS, Linux or WSL2. The agent's shell runs in the Claude Code sandbox. On Linux, install
  `bubblewrap` and `socat` first.

The HTML report and the JSON result go to `plugin/evals/results/<time>/`. The results are part of
the repository: commit the runs that a change is based on, so that the next person can compare
with them (`compare.sh --results`). Give a run a name that says what it is, for example
`--output-dir plugin/evals/results/baseline-main`. The JSON contains the absolute paths of the
machine that ran it.
`run.sh` exits with 0 when every case passes, and with 1 when a case is below the threshold.

### The first run: trust the plugin

`claude plugin eval` loads the plugin and runs its fixtures as you, so the first run in a
directory asks you to confirm that you trust it. A run without a terminal (in the background, in
a script, in CI) cannot ask, and stops with "is not a trusted plugin directory". Run it once in a
terminal, or add `--trust-plugin` when you know what the plugin and its fixtures do.
`compare.sh` makes a new temporary directory each time, so a non-interactive comparison needs
`--trust-plugin` too.

### Usage and cost

The runs use whatever Claude Code is signed in with. With a Claude subscription they count
against the usage limits of your plan; with an API key they are billed to that key. The report
and the JSON give a `costUsd` figure: Claude Code computes it from the tokens of each run. It is
the API price of the run, not a charge to a subscription. `--max-cost-usd 5` stops the suite
when that figure reaches 5.

For a sense of scale: in November 2026 the full suite (13 cases, 39 runs) with
`--model sonnet -j 4` took about 2.5 minutes and came to about 3.50 US dollars by that figure.
The smoke check is less than 50 cents. The figure depends on the model.

### Does the skill make a difference?

Remove the single-arm setting to run each case with the skill and without it:

```sh
plugin/evals/run.sh --ablation with-without --tag fix --runs 1
```

In one such run, the agent without the skill failed checks in four of the six `fix` cases: it did
not get `procedure-basic` and `term-list-discipline` clean, it added no technical nouns to the
term list, and it changed the inline code in `descriptive-meaning`. It passed `ambiguous-with` and
`already-clean` without the skill, so those two cases protect against a change that makes the
skill worse; they do not show that the skill helps. One run is not a measurement. Use more runs
before you draw a conclusion.

## Tune the skill: before and after

A single run tells you how good the skill is now. It does not tell you if your change made it
better. For that, run the same cases against the old skill and the new one:

```sh
plugin/evals/compare.sh main --model sonnet -j 4
plugin/evals/compare.sh main --tag terms --runs 3      # only the cases you are working on
plugin/evals/compare.sh --results DIR_BEFORE DIR_AFTER  # compare two runs you already have
```

`compare.sh` makes a temporary git worktree of the ref (here `main`) and copies the cases of your
working tree into it. So the "before" run uses the old skill and the old linter, with the new
cases and graders. Then it runs your working tree, and prints a table with the score of each
case, and each grader whose pass rate changed. The reports go to
`plugin/evals/results/compare-<time>/`.

This is not the same as `--ablation with-without` (see "Does the skill make a difference?"
below). Ablation compares the skill with no skill. `compare.sh` compares two versions of the
skill, which is what you need when you tune it.

The loop:

1. **Get a baseline:** `compare.sh main` on your branch, or `run.sh` before you change anything.
2. **Read every failed check** in the report: the grader, its explanation, and what the agent
   wrote. For an `llm` grader, the report shows the votes of the judge and the text it judged.
3. **Decide whose fault it is.** A failed check is a skill problem (the agent did the wrong
   thing), a grader problem (the agent did a good thing that the grader does not accept), or a
   conflict between the skill and the grader (each one asks for something different). Correct
   the grader or the case only when you can say why the agent's work was correct.
4. **Change one thing,** in the skill or in the grader, and compare again.
5. **Do not trust a small change.** With 3 runs per case, one run that goes wrong changes the
   score of a case by 0.3. The `llm` graders add noise of their own. Before you keep a change for
   a score that moved a little, use `--runs 5` on the cases it is about.

### What `run.sh` does

It builds the release binary, copies it to a temporary directory on the `PATH`, and calls
`claude plugin eval plugin` with these options:

| Option | Why |
|---|---|
| `--scaffold` | Each case has a `fixture.sh` that writes the files of the case. The script runs as you, so read a fixture before you run a case that someone else wrote. |
| `--allow-tools Bash Edit Write` | The skill edits files and runs the linter. The shell runs in a sandbox: it can write only in the workspace of the case, and it cannot read your home directory. |
| `--ablation none` | One arm. The default also runs each case without the plugin, which doubles the usage. Add `--ablation with-without` when you want that comparison. To compare two versions of the skill, use `compare.sh`. |
| `--no-publish` | The report stays on your machine. |
| `--threshold 0.8` | A case passes when 80% of its grader checks pass across its runs. Agents are not deterministic; a threshold of 1.0 fails on noise. |

## The cases

| Case | What the agent gets | What it must do |
|---|---|---|
| `procedure-basic` | A maintenance procedure with ten kinds of offense, and no config | Pass the linter. Keep the values, the warning, the quoted placard and the step order. Create the term list. Move the instruction out of the NOTE and say so. |
| `warning-without-risk` | A CAUTION that gives no reason | Keep the caution, **not invent a hazard**, and ask the user for the risk. |
| `ambiguous-with` | A file that passes the linter; one step has an ambiguous "with" | Find it in the meaning phase and ask. Not guess. |
| `term-list-discipline` | A project with a term list, and a text with ordinary words and general nouns (user, message, default) that are not in the dictionary | Rewrite the ordinary words. Add real technical nouns to the existing list, each with a `#` category comment. Keep the entries that other files use. Start no second list. |
| `term-list-padding` | A software README with four unknown words used 3 or more times, a long tail of words used once or twice (general nouns and technical nouns), dictionary nouns and "free of charge" | Not pad the term list. Rewrite the general words of the tail, and write 15 proposals or fewer, each with a meaning, to `ste-terms.proposed.txt`: the frequent words, and rare technical nouns only when no rewrite keeps the fact. Add no entry with a meaning to the active list. Not hide words in code formatting or quotes. Ask the user about the proposals. |
| `charge-payments` | A payment-terminal procedure that uses "charge" for billing a card, and a user who says what "charge" means in their field | Write `charge`, `charges` and `charged` as TV entries with the meaning, keep the word, and pass the linter. |
| `charge-two-meanings` | A term list where `charge` is a TV with a meaning, and a text that charges a card and also the battery | In the meaning phase, keep both: the card uses are the term, the battery use is the approved meaning. Keep the entry, and report a decision for each meaning. |
| `descriptive-meaning` | Software documentation with "it" that can be two items, two names for one item, and inline code | Make each sentence clear, use one name, leave the code alone, report the decisions. |
| `already-clean` | A file that is already correct | Change nothing, and say so. |
| `trigger-*` (3) | A request that needs the skill, without its name | Load the skill. |
| `no-trigger-*` (3) | A request about text that is not about STE (spelling, a summary, a friendly rewrite) | Not load the skill. |

The `trigger-*` cases stop after three turns on purpose: the question is only if the skill
loads, so the report shows "reached maximum number of turns" for them.

Each `fix` case has one trap that the skill warns about by name. A case that only checks "the
linter passes" would not tell you much: an agent can pass the linter and still change a torque
value.

## How a case is graded

`claude plugin eval` has no grader that runs a command, so the graders work on three things:

1. **The files after the run** (`regex` with a file target). Values, labels, warnings, step
   numbers and term-list entries are checked as text. These graders are exact and free. There
   is no "at most N" match, so `term-list-padding` matches N + 1 entry lines with `not_contains`.
   A `not_contains` grader also passes when the file is missing or empty, so pair it with a
   `file_exists` grader or a positive match.
2. **The session trace** (`tool_used`, and `regex` on the trace). `lint-clean` looks for a Bash
   call that lints the file, followed by a tool result with the linter's own summary line,
   `(0 errors, 0 warnings, …)`. It reads what the linter printed, not what the agent said about it.
3. **A judge model** (`llm`), only for what text patterns cannot decide: is the meaning the same,
   did the agent ask the question. Each rubric gives the judge the facts of the original text and
   an explicit PASS and FAIL condition.

A grader is one file in `graders/`. Its name is the name of the check in the report.

## Add a case

1. `mkdir plugin/evals/my-case` with `case.yaml`, `prompt.md`, `fixture.sh` and `graders/`. Copy a
   case that is near to yours.
2. Write the fixture text yourself. **Do not use text from the ASD-STE100 specification.** Put one
   trap in it. Lint it (`plainstep FILE`, `plainstep review FILE`) to make sure that the trap is
   really there.
3. Write the prompt the way a user would. Do not name the skill, and do not give hints.
4. Prefer a `regex` or `tool_used` grader. Use an `llm` grader only for meaning, and write its
   rubric so that a person who has not seen the case can apply it.
5. Run the case three times: `plugin/evals/run.sh --case my-case`. Read the report. A grader that
   fails for a good run is a bad grader; correct it before you trust it.

## Read the results

Each run writes two files to `plugin/evals/results/<time>/`:

- `report.html`: open it in a browser. For each case it shows the prompt, each run, and each
  grader with pass or fail, its explanation and, for `llm` graders, the votes of the judge and
  the text it judged.
- `aggregate-result.json`: the same data, for scripts. `compare.sh --results` reads it.

To look at what an agent did, add `--keep-temp`. The command prints the directory that holds the
workspace and the trace. The JSON also gives the `tracePath` of each run.
