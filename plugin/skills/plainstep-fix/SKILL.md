---
name: plainstep-fix
description: Iteratively rewrite a text or Markdown file until it passes the plainstep linter for ASD-STE100 Simplified Technical English (STE), then review it for the STE rules that code cannot check (approved meanings, pronouns, one name per item, one topic per paragraph, risk statements), keeping its technical meaning. Use this whenever someone asks to make a document STE, STE100 or Simplified Technical English compliant, to fix plainstep lint offenses, to rewrite maintenance procedures, work instructions, manuals or safety notices in controlled or simplified English, or to "clean up" a file that plainstep flags, even if they do not name the tool.
---

# Fix a file until it passes plainstep, then review its meaning

`plainstep` is a deterministic STE100 linter. It reports what code can detect: not-approved words,
verb forms, sentence length, passive voice, semicolons and so on. The work has two phases:

1. **Lint phase:** rewrite the text until `plainstep` reports no errors and no warnings.
2. **Meaning phase:** judge the rules that code cannot decide. `plainstep review` lists the places
   to look; you decide each one.

Your job in both phases is the part code cannot do: change the text so it is correct STE
**while the technical content stays exactly true**. The two goals are linked. A rewrite that passes the linter but changes a torque value,
drops a warning or reverses a condition is worse than the original. When the two goals conflict,
keep the meaning and report the offense you could not remove.

## Tools you have

```sh
plainstep FILE                    # offenses, one per line: file:line:col: E|W|I: [RULE] message
plainstep --format json FILE      # the same as JSON, easier to process for long files
plainstep word WORD               # dictionary entry: approved?, part of speech, forms, alternatives
echo "Candidate sentence." | plainstep -   # lint a rewrite before you put it in the file
plainstep review FILE             # review points for the meaning phase (questions, not offenses)
plainstep terms FILE              # which term-list entries the file uses; lists the unused ones
plainstep explain 3.4             # what a rule says and what the linter checks
plainstep rules                   # every rule; "review" rules are covered by plainstep review
```

If `plainstep` is not on the PATH, look for `target/release/plainstep` in the project, or ask the user
where it is. `plainstep --version` confirms it runs.

## Before the first edit

1. **Find the configuration.** `plainstep` uses the nearest `.plainstep.toml` in the file's directory
   or a parent directory, so run it from the file's directory. Look at the config: its `terms`
   entries name the project's technical-noun list. Use those files; do not start a second list.
2. **If there is no term list,** create `ste-terms.txt` next to the file and a `.plainstep.toml` with
   `terms = ["ste-terms.txt"]`. Tell the user you did this, because these files are part of the
   project now.
3. **Decide the text type.** Instructions (imperative sentences) have a 20-word limit; descriptive
   text has 25. The linter detects this per sentence, which is usually right. Do not force a mode
   unless the user asks.
4. **Read the whole file once** so you know what it is about. You will need that context to
   decide which unknown words are technical nouns.

## The lint phase

Repeat until the file is clean or you stop making progress:

1. **Lint:** `plainstep FILE`. Note the number of errors and warnings.
2. **Fix errors first, then warnings.** Work top to bottom, one sentence at a time. Errors are
   definite STE violations. Warnings include unknown words and heuristic checks, which can be
   false positives (see below). Info findings are optional.
3. **Rewrite whole sentences, not single words.** Many offenses (passive voice, -ing forms,
   perfect tenses, long sentences) need a different sentence construction, not a synonym. When
   a sentence has several offenses, fix them together. Use `references/fixes.md` for the
   standard fix for each rule.
   The alternatives in a message are candidates, not answers. An approved word has one approved
   meaning, which can be narrower than in everyday English. Before you use an alternative, check
   its meaning with `plainstep word WORD`: INDICATION ("something that is shown") is wrong for a
   value that no display shows.
4. **Check a hard rewrite before you write it:** `echo "New sentence." | plainstep -`. This is
   cheap and stops you from trading one offense for another.
5. **Re-lint the file** and compare the counts. Then go on.

Stop when one of these is true, then go on to the meaning phase:

- There are no errors and no warnings.
- Two passes in a row did not reduce the count, or about 8 passes are done.
- The remaining offenses need information you do not have (see "When to stop and ask").

## The meaning phase

Start this phase when the lint phase is done. A text can pass the linter and still be bad STE: a
word can be used with a meaning it is not approved for, "it" can point to two parts, or one part
can have two names. These problems are often more dangerous to a reader than a long sentence,
because the reader does not know that they misunderstood.

1. **Get the review points:** `plainstep review FILE`. Each point is a question at a line and column,
   for example `R: [GR-3] 'it' could refer to: valve, pump`. Read `references/meaning.md` for how
   to judge each rule.
2. **Judge each point** in the context of the whole text:
   - **Clear:** keep the text. Note the decision for the report.
   - **A careful non-native reader could misread it:** rewrite it. Repeat the noun instead of the
     pronoun, use the approved meaning (or the alternative the point names), give one item one
     name, add the missing risk to the warning.
3. **Read the whole text once more** for the rules that no tool finds candidates for. Does the
   information come gradually, one subject per sentence (6.1)? Do connecting words show how
   sentences are related (4.4, 6.2)? Are the technical nouns short and well-known (1.9, 1.10)?
   Is there a false friend (GR-5)? See `references/meaning.md`.
4. **Lint again.** A meaning fix can add a lint offense; the file must still pass `plainstep FILE`.
   Run `plainstep review FILE` again: the points you fixed are gone, and the ones you decided to
   keep stay. That is expected. They are questions, not failures.

Do not make a change only to remove a review point. The goal is a text that the reader cannot
misunderstand, not an empty review list.

## Unknown words: technical noun or ordinary word?

Most warnings on real documents say "'X' is not in the STE dictionary". STE deliberately leaves
industry vocabulary out of the dictionary (rules 1.5 and 1.12), so the right fix depends on what
the word is.

**Add it to the term list** if it is a noun that fits one of the technical-noun categories of
rule 1.5. The categories are a good objective test:

> official parts information · vehicles and machines, and locations on them · tools and support
> equipment · materials, consumables and unwanted material · facilities and infrastructure ·
> systems, components and circuits · mathematical, scientific and engineering terms ·
> navigation and geographic terms · numbers, units and time · quoted text · professional roles,
> individuals and organizations · parts of the body · personal effects, food and beverages ·
> medical terms · official documents, standards and guidelines · environmental and operational
> conditions · colors · damage terms · computer science and ICT · civil and military operations ·
> law and regulations · animals, plants and other life forms

So *altimeter, torque wrench, coolant, technician, skin, regulation, temperature, echo, JSON file*
are all technical nouns, and so are colors used as names ("the blue wire", category 17). An -ing
modifier that is part of a technical noun goes in with it: "charging valve", "cutting fluid". Use the form the project would use everywhere: lowercase, singular,
one term per line, with a tab and `TN`. Plurals of a technical noun match automatically.

A technical adjective or modifier ("ultrasonic", "hydraulic", "inlet") is not a technical noun on
its own. Make it part of the multi-word technical noun it belongs to ("ultrasonic level sensor",
"hydraulic fluid"), and list the shorter form only if the text also uses it on its own. A
multi-word term matches only its exact words: "inlet hose" does not match "inlet and outlet
hoses"; write "the inlet hose and the outlet hose" or list "hose".

```text
torque wrench	TN
ultrasonic level sensor	TN
level sensor	TN
```

**Rewrite it** if it is an ordinary word (not a noun in one of those categories) that STE can
express with approved words: *dark* becomes "not sufficient light", *utilize* becomes USE,
*overview* becomes "general information", *erroneous* becomes INCORRECT. Run `plainstep word WORD`
on candidates to find approved words and their meanings.

**Technical verbs (TV)** are rare. Use them only for a real process verb of the field (*torque*,
*film*, *ream*), and list every form you use, because forms do not match automatically:
`torque TV`, `torques TV`, `torqued TV`.

Do not add ordinary words to the term list just to silence the linter. That defeats the purpose
of STE (one word, one meaning, a small vocabulary). If you are unsure, prefer the rewrite.

A not-approved dictionary word can still be part of a technical noun (rule 1.6): "isolation
valve", "fuel return line", "feed pump". If the word is part of a name the field really
uses, add the whole multi-word term. If it is used on its own as ordinary English, rewrite it.

## When a finding is a false positive

The heuristic rules (STE-1.2 part of speech, 2.1 noun clusters, 3.6 passive, 5.2 two instructions,
9.3 phrasal verbs, 7.x safety) work from local context and can be wrong. If you are confident the
text is correct STE, first try a small rephrase that is equally good. If there is none, leave the
text and suppress that one line with a directive above it, and say why in your report:

```text
<!-- plainstep-disable-next-line STE-5.2 -- you do the two actions together -->
```

Use directives only for real false positives on a single line, never to hide error-level
dictionary findings or to disable a rule for the whole file.

## Headings and notes

Headings are titles: the length rules do not apply to them, and -ing forms are permitted
("Replacing the Coolant Pump"). Change a heading only for a real offense. Other documents can link
to it, so report every heading change.

A NOTE gives information, not instructions (rule 5.5). If a note contains an instruction, move the
instruction into the procedure as a step: as a new step after the one it belongs to, or at the end.
Keep any information that remains in the note. Report the move and the new step numbers.

## What you must not change

- **Values and identifiers:** numbers, units, tolerances, part numbers, step numbers, references
  to figures, tables and documents. The linter counts them as one word and does not check them.
- **Quoted text and labels:** text on placards and labels, UI strings in quotes, titles of other
  documents. STE allows them as they are (rule 8.6).
- **Code:** Markdown code blocks and inline code are not linted; leave them alone.
- **Safety content:** every WARNING and CAUTION stays, with the same hazard and the same
  consequence. Rewrite them to start with a command or condition (rule 7.2) and to state the risk
  (rule 7.3).
- **The order of steps,** and which steps are conditional. To divide a step that has two
  instructions, prefer two sentences in the same step: other documents refer to step numbers.
  Add a step only when an instruction has to move (see "Headings and notes"), and tell the user.

## When to stop and ask

Ask the user instead of guessing when:

- a word could be a technical noun of their company and you cannot tell (a product name, an
  internal system, an abbreviation without expansion);
- a sentence is ambiguous, and the STE rewrite forces you to choose a meaning;
- the text gives no agent for a passive sentence in a procedure, and you cannot tell who does it;
- a WARNING or CAUTION does not say what the risk is, and the text does not tell you (rule 7.3).
  Never invent a hazard: keep the instruction and ask for the risk;
- "with" can mean "use this tool" or "together with this item" and the text does not tell you
  which ("Install the gauge with the red adapter").

## The report

When you finish, tell the user:

1. **Result:** the final `plainstep` summary line (errors, warnings, info), and the start count.
2. **Files and terms:** any config or term-list file you created, and the terms you added. Before
   you report, run `plainstep terms FILE` and delete the entries you added that it lists as unused:
   a term list is part of the project, and unused entries confuse the next writer. Do not delete
   entries that were in the list before you started; other files can use them.
3. **Remaining offenses,** each with the reason it remains (meaning would change, needs a
   decision, false positive suppressed with a directive).
4. **Meaning review:** for each review point, the decision (changed or kept) and a few words of
   reason. Group the kept ones ("STE-1.3 'about' (3 uses): all mean 'concerned with', kept").
   Add what you found in the read-through for the rules that have no review points.
5. **Meaning changes:** any sentence where the rewrite might change the meaning, so they can
   check it: added or dropped details, a new agent ("the sensor corrects…"), a weaker or stronger
   word ("regulations" to "instructions"), a changed warning, moved steps, changed headings.
   If there are none, say so.
6. **A reminder** that your meaning review is a judgment, not a proof. A subject-matter expert
   should still check the technical content: you can tell that a sentence is clear, but not always
   that it is true. Name anything you were unsure of.
