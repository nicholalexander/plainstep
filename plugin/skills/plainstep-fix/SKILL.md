---
name: plainstep-fix
description: Iteratively rewrite a text or Markdown file until it passes the plainstep linter for ASD-STE100 Simplified Technical English (STE), then review it for the STE rules that code cannot check (approved meanings, pronouns, one name per item, one topic per paragraph, risk statements), keeping its technical meaning. Use this whenever someone asks to make a document STE, STE100 or Simplified Technical English compliant, to fix plainstep lint offenses, to rewrite maintenance procedures, work instructions, manuals or safety notices in controlled or simplified English, or to "clean up" a file that plainstep flags, even if they do not name the tool.
---

# Fix a file until it passes plainstep, then review its meaning

`plainstep` is a deterministic STE100 linter. It reports what code can detect: not-approved words,
verb forms, sentence length, passive voice, semicolons and so on. The work has two phases:

1. **Lint phase:** rewrite the text until `plainstep` reports no errors and no warnings (in a
   non-technical text: until only the proposed terms give warnings).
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
plainstep unknown FILE            # each word not in the dictionary, most uses first:
                                  # "COUNT  word  line:col"; --min 3 hides the rarer ones
plainstep terms FILE              # which term-list entries the file uses, the unused ones, the
                                  # ones that the dictionary already has, and the ones that
                                  # overrule it with a meaning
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
   project now. A non-technical text gets proposals instead (see "Non-technical text").
3. **Decide the text type.** Instructions (imperative sentences) have a 20-word limit; descriptive
   text has 25. The linter detects this per sentence, which is usually right. Do not force a mode
   unless the user asks.
4. **Read the whole file once** so you know what it is about. You will need that context to
   decide which unknown words are technical nouns.
5. **Count the unknown words** before you change the text: `plainstep unknown FILE`. The counts
   decide which words can be terms (see "Unknown words").

## The lint phase

Repeat until the file is clean or you stop making progress:

1. **Lint:** `plainstep FILE`. Note the number of errors and warnings.
2. **Fix errors first, then warnings.** Work top to bottom, one sentence at a time. Errors are
   definite STE violations. Warnings include unknown words and heuristic checks, which can be
   false positives (see below). Info findings are optional. For unknown words, rewrite first and
   write term-list entries last (see "Unknown words").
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
- In a non-technical text: there are no errors, and each warning that is left is a use of a
  proposed term or an offense you report with its reason. Only the user can decide those; do
  not try to remove them.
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
   - **A term with a meaning** (STE-1.6, STE-1.12: "'charge' is a term with the meaning …"):
     decide if this use is the term or the dictionary word. Keep the term. Keep the dictionary
     word if it has its approved meaning ("charge the battery for 2 hours"). Otherwise, rewrite it.
3. **Read the whole text once more** for the rules that no tool finds candidates for. Does the
   information come gradually, one subject per sentence (6.1)? Do connecting words show how
   sentences are related (4.4, 6.2)? Are the technical nouns short and well-known (1.9, 1.10)?
   Is there a false friend (GR-5)? See `references/meaning.md`.
4. **Compare with the original, one sentence at a time.** Is each fact still there, with each
   condition and time ("if necessary", "before you remove the pump", "when the work is
   complete")? Did you add a fact the original does not give: a new NOTE, location, reason or
   value? Put back what you dropped, and remove what you added. It is easy to lose a short
   clause when you divide a long sentence.
5. **Lint again.** A meaning fix can add a lint offense; the file must still pass `plainstep FILE`.
   Run `plainstep review FILE` again: the points you fixed are gone, and the ones you decided to
   keep stay. That is expected. They are questions, not failures.

Do not make a change only to remove a review point. The goal is a text that the reader cannot
misunderstand, not an empty review list.

## Unknown words: technical noun or ordinary word?

Most warnings on real documents say "'X' is not in the STE dictionary". STE deliberately leaves
industry vocabulary out of the dictionary (rules 1.5 and 1.12), so the right fix depends on what
the word is.

**Count, rewrite, then list.** `plainstep unknown FILE` gives each unknown word with its number
of uses. First rewrite every unknown word that STE can say with approved words. Only the unknown
nouns that remain are term candidates. Write no entry until those rewrites are done: then you
know how many candidates there are (see "When to stop and ask").

**Rewrite it** if it is an ordinary word (not a noun in one of the categories below) that STE can
express with approved words: *dark* becomes "not sufficient light", *utilize* becomes USE,
*overview* becomes "general information", *erroneous* becomes INCORRECT. Run `plainstep word WORD`
on candidates to find approved words and their meanings.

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

So *altimeter, torque wrench, coolant, technician, skin, certificate, temperature, echo, JSON file*
are all technical nouns, and so are colors used as names ("the blue wire", category 17). An -ing
modifier that is part of a technical noun goes in with it: "charging valve", "cutting fluid". Use the form the project would use everywhere: lowercase, singular,
one term per line, with a tab and `TN`. Plurals of a technical noun match automatically.

**Write the category on each entry you add,** as a comment after `#` (the linter ignores it).
The user can then check each entry. If no category fits, the word is not a technical noun:
rewrite it.

A technical adjective or modifier ("ultrasonic", "hydraulic", "inlet") is not a technical noun on
its own. Make it part of the multi-word technical noun it belongs to ("ultrasonic level sensor",
"hydraulic fluid"), and list the shorter form only if the text also uses it on its own. A
multi-word term matches only its exact words: "inlet hose" does not match "inlet and outlet
hoses"; write "the inlet hose and the outlet hose" or list "hose".

```text
torque wrench	TN	# tools and support equipment
ultrasonic level sensor	TN	# systems, components and circuits
level sensor	TN	# systems, components and circuits
```

**Technical verbs (TV)** are rare. Use them only for a real process verb of the field (*crimp*,
*ream*, *deburr*) in one of the rule 1.12 categories: manufacturing processes, computer
processes and applications, the processes of a subject field, law and regulations. List every
form you use, one per line, because forms do not match automatically: `crimp`, `crimps`,
`crimped`, each with a tab and `TV`.

**A meaning column** (`term<TAB>TN|TV<TAB>meaning`, before the `#` comment) is only for an entry
that overrules the dictionary, and for proposals. A plain technical noun needs no meaning.

**Never list these on your own.** An entry that only makes the linter quiet defeats the purpose
of STE (one word, one meaning, a small vocabulary). If you are unsure, prefer the rewrite.

- **A word the dictionary has.** Run `plainstep word WORD` first. If it shows the word with the
  part of speech of your entry, approved or not (`option (n)  NOT approved`,
  `CHARGE (v)  approved`), a plain entry does not hide a not-approved word, and it gives an
  approved word a second meaning; the linter reports both. A word that the dictionary has only
  as a verb (`pump (v)`) can be a technical noun. STE permits a dictionary word as a term where
  it names a concept of the field (rule 1.6: "the base of the triangle", but not "the base of
  the unit"; rule 1.12: "charge" for a payment card). Such an entry needs the meaning
  (`charge<TAB>TV<TAB>to bill a payment card`), and it is always a proposal: never write it into
  an active term list without the user's approval. When the user gives the meaning ("charge
  means billing the card"), write the entry, with a line for each form the text uses. Prefer
  the multi-word term ("backup file") when there is one.
- **A phrase that is not a noun,** such as "free of charge". Only nouns (TN) and process verbs
  (TV) go in the list.
- **General nouns that every document uses:** user, text, word, message, option, default, setup,
  project, reader, style, topic, rights. They name no item of a technical field. Propose one
  only when it is the subject of the text and the text uses it 3 or more times, with a meaning,
  or when the user tells you that it has a special meaning in their field.

A dictionary word can still be part of a multi-word technical noun (rule 1.6): "isolation
valve", "fuel return line", "feed pump", "command-line option". If the word is part of a name the
field really uses, add the whole multi-word term. If it is used on its own, rewrite it.
`references/fixes.md` has a worked example ("Unknown-word triage").

**Non-technical text** (a README, marketing text, a text whose subject is language): most
unknown words are the general words of the text, not terms. Words like "noun" and "sentence"
look like technical nouns there. A README is always non-technical text for this skill, also when
it describes software: do not decide that it is software documentation.

Do steps 1 to 4 before you ask the user anything. Count on the original text, before your first
edit: your rewrites change the counts.

1. Rewrite every unknown word that the text uses fewer than 3 times (`plainstep unknown`),
   except the product name and the technical nouns of step 2.
2. Propose only these words, 15 proposals or fewer, the highest counts first:
   - the product name;
   - a word that the text uses 3 or more times;
   - a word used once or twice that is a technical noun of a rule 1.5 category ("wiki",
     "commit", "pre-commit hook") and that no rewrite can replace without losing a fact.
     A general word is never in this group: the words of language (word, sentence,
     paragraph, text, letter) and of people (user, reader, team), also in a text about text.

   Each proposal has the term, TN or TV, a meaning, its rule 1.5 or 1.12 category, its count,
   and the rewrite to use if the user says no. Report the candidates after the first 15 by name.
3. Write the proposals to `ste-terms.proposed.txt` next to the file, in term-list format, each
   with its meaning, before you report. A proposal that is only in your message is lost when the
   session ends. No config names this file, so it is not active. Add no entry to the active term
   list.

   ```text
   linewrap	TN	the tool that this README is about	# computer science and ICT, 11 uses
   ```

4. The lint phase is done when there are no errors, and each warning that is left is a use of a
   proposed term or an offense you report with its reason ("free of charge"). Stop the lint
   phase there.

Do not hide a word from the linter. Code formatting is only for code, commands, file names and
values; quotation marks are only for quoted text and labels (rule 8.6). To put a product name or
a phrase in backticks or quotes only to remove a warning is the same as a false term-list entry.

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
- **Code:** Markdown code blocks and inline code are not linted; leave them alone. Do not add
  code formatting or quotation marks to text that is not code or a quotation, to hide it from
  the linter.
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
  which ("Install the gauge with the red adapter");
- you want to add more than 15 entries to the term list (for a text of more than 1,500 words:
  more than about 1 entry per 100 words), or an entry that overrules the dictionary and the
  user did not give its meaning;
- the text is not technical documentation for a product or a process (see "Non-technical
  text": the proposals are the questions).

For the term list, stop before you write any entry, but do not stop the rest of the work. First
write into the file every rewrite that needs no entry ("utilize" to USE, "ensure" to MAKE SURE),
and lint again. Then show the candidates grouped by category, each with its count and the
rewrite you would use instead, and ask which ones are real terms of the user's field. If the
user cannot answer (for example, in a script or an automated run), do not write the entries,
and give the candidates in the report.

## The report

When you finish, tell the user:

1. **Result:** the final `plainstep` summary line (errors, warnings, info), and the start count.
2. **Files and terms:** any config or term-list file you created, and each entry you added with
   its category, so the user can strike out the ones they do not want. Give the candidates you
   did not add, if you stopped to ask. For a non-technical text, give the path of
   `ste-terms.proposed.txt` and list each proposal: term, TN or TV, meaning, category, count,
   and the rewrite if the user says no. Before you report, run `plainstep terms FILE` and delete
   the entries you added that it lists as unused: a term list is part of the project, and unused
   entries confuse the next writer. Do not delete entries that were in the list before you
   started; other files can use them.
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
