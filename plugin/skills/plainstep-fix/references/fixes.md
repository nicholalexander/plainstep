# Fixes by rule

The standard fix for each rule that `plainstep` reports, with examples. Read the section for the
rule ID in the offense. `plainstep explain <ID>` gives a short description of the rule and what the linter checks.

Contents: [Words](#words-1x) · [Noun clusters](#noun-clusters-21) · [Verbs](#verbs-3x) ·
[Sentences](#sentences-42) · [Procedures](#procedures-5x) · [Descriptive text](#descriptive-text-6x) ·
[Safety](#safety-instructions-7x) · [Punctuation](#punctuation-81) · [Practices](#practices-93-and-general-recommendations)

## Words (1.x)

**STE-1.1, not approved (error).** The message lists the approved alternatives from the
dictionary. Pick the one with the right meaning; `plainstep word <alternative>` shows its meaning.
The alternative is often a different part of speech, so the sentence must change:

| Non-STE | STE |
|---|---|
| Ensure that the drain plug is tight. | Make sure that the drain plug is tight. |
| This repair requires two technicians. | Two technicians are necessary for this repair. |
| The router has the ability to connect 50 devices. | The router can connect 50 devices. |
| In the absence of an error message, go to step 5. | If there is no error message, go to step 5. |

Some alternatives are phrases or advice, not words (an instruction to use an imperative verb,
"IF … NOT"). Follow the advice. Some words have no alternative; the note tells you what to
do, or you need a different sentence construction (rule 9.1).

**STE-1.1, not in the dictionary (warning).** See "Unknown words" in SKILL.md: add a technical
noun to the term list, or rewrite an ordinary word.

**Unknown-word triage, a worked example.** Four words give warnings: three in a README, one in
a maintenance manual. Run `plainstep word WORD` on each one, then decide:

| Word | `plainstep word` | Decision |
|---|---|---|
| user | not in the dictionary | A general noun with no rule 1.5 category. Rewrite: "the user must start the tool" becomes "start the tool", or "the person who uses the tool". |
| option | `option (n)  NOT approved` | A dictionary noun: never list it on its own without a meaning and the user's approval. "Select an option" becomes "Select an alternative". If the text names a real thing of the field, list the whole term: `command-line option	TN	# computer science and ICT`. |
| free of charge | FREE is approved (adj): "that can move easily" | Not a noun, so never a term. The text uses FREE with a different meaning. No approved words say "without payment". Keep the phrase, report the warning as a remaining offense (the meaning would change), or ask if the fact can go. |
| torque wrench | `wrench` not in the dictionary | A noun in rule 1.5 category "tools and support equipment". List it: `torque wrench	TN	# tools and support equipment`. |

If you would list more than 15 words, stop and ask first (SKILL.md, "When to stop and ask"). In
a README like this one, follow "Non-technical text" in SKILL.md: `plainstep unknown README.md`
gives the counts. "user" with 1 or 2 uses is a rewrite, not a proposal.

**STE-1.1, a term-list entry for a dictionary word ("give the entry a meaning").** The entry has
no meaning, so the linter reports it: an error for a not-approved word, a warning for an
approved one. If the text uses the word as a term of its field, the entry needs the meaning
(`charge	TV	to bill a payment card`). Only the user can approve that: if the user gave the
meaning, write it, with a line for each form the text uses; if not, propose it. If the text
uses the word with its dictionary meaning, or with an everyday meaning, delete the entry and
rewrite the uses.

**STE-1.1, "is not approved as a verb … if it is a technical noun here" (warning).** The
dictionary lists the word only as a not-approved verb (*fuel, switch, pump*). Used as a noun it
can be a technical noun: add it to the term list. Used as a verb, replace it; the linter
reports that use as the error above ("Switch the fan to HIGH" becomes "Set the fan switch to
HIGH").

**STE-1.2, wrong part of speech.** The word is approved, but not as the part of speech you used.
Recurring cases:

| Non-STE | STE |
|---|---|
| Check the coolant level. | Measure the coolant level. / Do a check of the coolant level. |
| Test the smoke detectors. | Do a test of the smoke detectors. |
| When you pull the cable, do not damage the connector. | When you pull the cable, do not cause damage to the connector. |
| The warranty covers all parts of the pump. | The warranty includes all parts of the pump. |

**STE-1.4 / STE-3.1, form not approved.** Only the forms the dictionary lists are approved
(`plainstep word VERB` shows them). Use a listed form, or change the construction:
"the adjustable linkage" uses ADJUSTABLE (adj); "the larger bolt" is fine only if LARGER is listed.

**STE-1.7 / STE-1.13.** A technical noun used as a verb ("Jumper terminals 3 and 4" when jumper
is a TN): use an approved verb ("Connect a jumper between terminals 3 and 4"). A technical verb
used as a noun: use the verb ("Do a crimp on the terminal" becomes "Crimp the terminal").

**STE-1.14, British spelling.** Use the American spelling in the message (colour → color,
aluminium → aluminum). If the project officially uses British spelling, set `spelling = "off"`
in `.plainstep.toml` instead of fixing every word; ask first.

## Noun clusters (2.1)

More than three nouns or modifiers in a row. Break the cluster with prepositions, or hyphenate a
real compound (rule 2.2):

| Non-STE | STE |
|---|---|
| freezer door seal temperature test | a test of the temperature at the seal of the freezer door |
| fire alarm control panel cover | the cover of the fire-alarm control panel |

## Verbs (3.x)

**STE-3.2, progressive (be + -ing).** Use the simple tense: "While the centrifuge is turning,
do not open the lid" becomes "While the centrifuge turns, do not open the lid".

**STE-3.4, complex construction.**

| Non-STE | STE |
|---|---|
| The system has stopped because the disk is full. | The system stopped because the disk is full. |
| Used log files can be erased from the server after 30 days. | You can erase used log files from the server after 30 days. / Erase used log files from the server after 30 days. |
| The oven temperature must be set to 180 °C. | Set the oven temperature to 180 °C. |
| The sample is to be kept at 4 °C until the test. | Keep the sample at 4 °C until the test. |

**STE-3.5, -ing form.** Rewrite with a simple verb form: "After removing the cover" becomes
"After you remove the cover"; "Personnel operating the crane must…" becomes "Personnel who
operate the crane must…" or two sentences. An -ing word that is a real technical noun or part of
one ("cutting fluid", "mounting bracket", "wiring diagram") can go in the term list instead.

**STE-3.6, passive with an agent.** Make the agent the subject: "The fan is controlled by the
thermostat" becomes "The thermostat controls the fan". In a procedure, use the imperative: "The
pressure is recorded by the operator before the test" becomes "Record the pressure before the
test". A passive with no agent is permitted in descriptive text ("A temperature sensor is
installed in the supply duct.").

## Sentences (4.2)

**Contractions (error):** write them in full: don't → do not, isn't → is not, can't → cannot.

**Omitted words (warning):** put the subject back: "If disconnected, connect the cable again"
becomes "If the cable is disconnected, connect it again".

## Procedures (5.x)

**STE-5.1, more than 20 words.** Split into two instructions, or use a vertical list with a
colon (each item counts as its own sentence):

```text
Clean these parts:
- The grease filter
- The fan guard
- The drip tray.
```

**STE-5.2, two instructions.** One instruction per sentence: "Disconnect the battery and remove
the seat" becomes two numbered steps. If you really do the actions at the same time ("Push the
release lever and pull the drawer"), keep them and suppress the line with a directive, giving
that reason.

**STE-5.3, not imperative (only with --mode procedural).** Start with the verb: "The user must
start the router again" becomes "Start the router again".

**STE-5.4, condition without a comma.** Put the condition first and a comma after it: "If the
temperature is too high, stop the machine."

**STE-5.5, instruction in a note.** Move the instruction into a step. Keep only information in
the note: "NOTE: Calibrate the sensor before the test" becomes a step "Calibrate the sensor", or
the note "NOTE: An incorrect calibration gives incorrect test results."

## Descriptive text (6.x)

**STE-6.3, more than 25 words.** Split the sentence; give one item of information per sentence
(rule 6.1).

**STE-6.6, more than six sentences in a paragraph.** Divide the paragraph where the topic
changes.

## Safety instructions (7.x)

**STE-7.1, signal word.** Use the project's signal words (default WARNING and CAUTION). Ask
before you change DANGER to WARNING: the level of risk is a safety decision.

**STE-7.2, start with a command or condition.**

| Non-STE | STE |
|---|---|
| WARNING: High voltage in the cabinet. | WARNING: Disconnect the power before you open the cabinet. The voltage in the cabinet can kill you. |
| CAUTION: Sensitive electronic components. | CAUTION: Put on a grounding strap before you touch the circuit board. Static electricity can cause damage to the components. |

## Punctuation (8.1)

**Semicolon.** Write two sentences.

## Practices (9.3) and general recommendations

**STE-9.3, phrasal verb.** Use one approved verb: "set up the equipment" becomes "install the
equipment" or "prepare the equipment"; "fill up the tank" becomes "fill the tank". Some phrasal
verbs are dictionary entries ("turn off"); the linter reports them as STE-1.1 with their
alternatives: "turn off the pump" becomes "stop the pump" or "set the pump switch to OFF".

**GR-1, "that".** Add it: "Make sure the cable is connected" becomes "Make sure that the cable
is connected"; "recommends you calibrate" becomes "recommends that you calibrate".

**GR-6, Latin abbreviations.** e.g. → for example, i.e. → that is, etc. → and so on (or list the
items).

**GR-7, gendered words.** Use neutral words: he/she → the operator, the person, you; man → person.

**GR-8, possessive (info).** Permitted, but simpler without: "the pump's serial number"
becomes "the serial number of the pump". Change it only if the possessive is unclear.
