# Meaning review

Phase 2 of a fix. When the file passes `plainstep FILE`, the rules that need meaning are still
unchecked. `plainstep review FILE` lists review points (rule ID, line:col, question) for some of them;
you check the others when you read the text. For each rule: what it means, how to decide, and the
fix, with examples.

Contents: [Judging a review point](#judging-a-review-point) ·
Review points: [STE-1.3, 9.2](#ste-13-ste-92-approved-meanings) ·
[STE-1.11, 9.4](#ste-111-ste-94-one-name-one-wording) ·
[GR-3, GR-4](#gr-3-gr-4-pronouns-and-this) · [GR-2](#gr-2-the-preposition-with) ·
[STE-3.7](#ste-37-a-verb-for-the-action) · [STE-4.5](#ste-45-articles) ·
[STE-4.3](#ste-43-vertical-lists) · [STE-6.5](#ste-64-ste-65-one-topic-per-paragraph) ·
[STE-7.3](#ste-71-ste-72-ste-73-safety-instructions) · [STE-8.3](#ste-83-parentheses) ·
By reading: [STE-6.1, 6.2, 4.4](#ste-61-ste-62-ste-44-gradual-information-and-connections) ·
[STE-1.9, 1.10](#ste-19-ste-110-choosing-technical-nouns) ·
[STE-2.2, 8.2](#ste-22-ste-82-long-technical-nouns-and-hyphens) ·
[STE-9.1](#ste-91-a-different-sentence-construction) · [GR-5](#gr-5-false-friends)

## Judging a review point

- **A review point is a question, not an offense.** The command found a pattern that *can* be a
  problem. Most points on good text need no change.
- **Keep the text when it is already clear.** Read the sentence in its context. If only one
  meaning is possible, keep it.
- **Fix it when a careful non-native reader could misread it.** The reader of STE often reads
  English as a second language, uses a translation tool, or reads one step at a time with a tool
  in their hand. The test is not "do I understand it?" but "could a careful reader who knows the
  equipment, but not the idioms, understand something different?"
- **Never change technical content to remove a point.** Do not drop a condition, change a value,
  or choose one meaning of an ambiguous sentence because it is easier to write. If you cannot tell
  which meaning the writer wanted, ask (SKILL.md, "When to stop and ask").
- **Report a decision for each point:** changed or kept, and why, in one line. For example:
  `12:5 GR-3 kept: "it" can only refer to the pump` or
  `40:1 STE-1.11 changed: "fan" became "condenser fan" (same item as in step 1)`.
  Group the kept points of one kind: `STE-1.3 "about" (3 uses): all mean "concerned with", kept`.

The general recommendations (GR-x) are not STE rules. The specification gives them to prevent
typical errors. Apply them where they make the text clearer, not as a mechanical check.

---

**Rules with review points.** `plainstep review` lists candidates for these rules.

## STE-1.3, STE-9.2: approved meanings

**What to check.** An approved word has one approved meaning, often narrower than in everyday
English. FOLLOW is approved, but only as "to come after, to go after". The word passes the linter
in every sense, so only you can see that the sense is wrong. A reader who learned the STE
dictionary reads the approved meaning, and a translator translates it.

**How to decide.** Run `plainstep word WORD` and read the meaning. If the sentence uses the word with
that meaning, keep it. If not, use the alternative that the dictionary gives, or a different
construction. Words for position, movement and sight are the usual problem: "above" and "below"
give a physical position, not a limit (use MORE THAN, LESS THAN); "go through" is for an object
that moves in one side and out of the other, not for a list of steps; "see" is only for what you
see with your eyes; "turn" is a rotation, not a change of color or condition. Some words are
approved for one context only: SWALLOW is for safety instructions only.

| Non-STE | STE |
|---|---|
| Wait about 10 minutes. | Wait approximately 10 minutes. |
| For the pin layout, see Figure 3. | For the pin layout, refer to Figure 3. |
| Go through the checklist before takeoff. | Do all the steps in the checklist before takeoff. |
| If the fuel level goes down quickly, examine the tank for leaks. | If the fuel level decreases quickly, examine the tank for leaks. |
| If the test strip turns red, the sample contains acid. | If the color of the test strip changes to red, the sample contains acid. |
| Keep the oil temperature above 40 °C. | Make sure that the oil temperature is more than 40 °C. |

**A term with a meaning (STE-1.6, STE-1.12).** A term-list entry with a meaning overrules the
dictionary (`charge	TV	to bill a payment card`). The linter then accepts every use, and
`plainstep review` asks about each one, because the text can still use the dictionary word. Decide
each use: the term (keep it), the dictionary word with its approved meaning (keep it: "charge the
battery for 2 hours" adds electrical energy), or a third meaning (rewrite it). Report one decision for each
meaning: `STE-1.12 'charge' (3 uses): 2 bill the card (the term), 1 the battery (approved), kept`.

Rule 9.2 also covers the approved part of speech of each word; the linter checks that (STE-1.2).

## STE-1.11, STE-9.4: one name, one wording

**What to check.** Rule 1.11: one item has one technical noun in the whole text. Rule 9.4: write
work steps of one type with the same words each time. A reader who sees "condenser fan" in step 1
and "fan" in step 2 must guess if there are two fans. A translator can give them two
different words, and then the guess is final.

**How to decide.** Before you merge two names, make sure that they are the same item: the same
index number, figure reference or description. A merge is a technical claim; if you are not sure,
ask. These are acceptable:

- a full name and the shorter form that the text introduces for it (rule 2.2: "emergency exit
  door release handle", then a sentence that says the procedure calls it "the release handle");
- a name and its declared abbreviation ("Building Management System (BMS)", then "BMS");
- different names for items that really are different.

**The fix.** Use the technical noun that the company or field approves, everywhere; if the project
has a term list, use its form. For work steps, select one sentence pattern and use it each time.
(`plainstep review` reports "fan" and "condenser fan" when both are in the term list.)

| Non-STE | STE |
|---|---|
| 1. Isolate the electrical supply to the condenser fan. 2. Remove the guard from the fan. 3. Clean the blades of the condenser fan. | 1. Isolate the electrical supply to the condenser fan. 2. Remove the guard from the condenser fan. 3. Clean the blades of the condenser fan. |
| 2. Clean the left filter (3) with a soft brush. ... 5. Use a brush to remove the dust from the right filter (7). | 2. Clean the left filter (3) with a soft brush. ... 5. Clean the right filter (7) with a soft brush. |

## GR-3, GR-4: pronouns and "this"

**What to check.** A pronoun ("it", "they", "that", "these", "those", "this") refers to an item
that is already in the text. If it can refer to more than one noun, the reader must guess. A
native reader guesses well from experience. A non-native reader or a translation tool often
does not.

**How to decide.** Ask: "Can the reader tell which item it is?" Find each noun before the pronoun
that agrees with it in number and makes sense in the sentence. One candidate: keep it. Two or
more: fix it. "This" can also refer to a full idea. That is acceptable when the idea is the
sentence just before it and there is no other reading: "Put a label on each cable before you
disconnect the cable. This makes the assembly easier."

**The fix.** Replace the pronoun with the noun it refers to. For "this", add the noun ("this
method", "this precaution") or give the context again. Do not choose a meaning that the text does
not give: the first example has three correct rewrites, one for each meaning.

| Do not write | Write |
|---|---|
| Do not put the trays on the racks until they are cool. | Do not put the trays on the racks until the trays are cool. (Or "the racks", or "the trays and the racks".) |
| Do not tighten the clamp fully (this can cause a leak). | Do not tighten the clamp fully. If you tighten the clamp fully, a leak can occur. |
| Do not put metal containers in the microwave oven. If you do this, sparks can occur. Metal reflects microwaves. | Do not put metal containers in the microwave oven. The reflection of the microwaves from the metal can cause sparks. |

The second rewrite is correct only if a fully tightened clamp is the cause. The original does not
say if the leak comes from a clamp that is fully tight or from one that is not. If the text does
not answer that, ask the user.

## GR-2: the preposition "with"

**What to check.** "With" is approved for three meanings: association or relationship, help
or sharing, and a means or instrument. "Lift the panel with the black handle" can mean the panel
that has the black handle, the panel and the handle together, or "use the handle to lift the
panel".

**How to decide.** Ask: "Can the reader tell what 'with' connects, and which meaning it has?"
Usually the context makes it clear, and you keep it: "Tighten the locknut with tool T-412" can
only be an instrument. Fix a "with" that has two readings, and a "with" that hides a condition
("with the pump at full speed"): write the condition first. Do not change "with" to "use ...
to": the better STE sentence starts with the verb for the main action.

| Do not write | Write |
|---|---|
| Measure the mass of the beaker with the stirrer. | Measure the mass of the beaker and the stirrer together. |
| Record the outlet pressure with the pump at full speed. | When the pump operates at full speed, record the outlet pressure. |
| Use a torque wrench to tighten the bolts to 25 N·m. | Tighten the bolts to 25 N·m with a torque wrench. |

## STE-3.7: a verb for the action

**What to check.** A noun that names an action ("adjustment", "installation") where an approved
verb could describe it. A verb shows an action more clearly, and a sentence built on a verb is
usually shorter and tells the reader who does what.

**How to decide.** The rule applies only when an *approved verb* exists, so run `plainstep word` on
the verb first. Both versions in each row below are STE; the verb version is only clearer.
Change the sentence when the verb is approved and the result stays correct. Keep the noun when
the verb is not approved: "Do a check of", "Do a test of" and "cause damage to" are the correct
STE forms, because CHECK, TEST and DAMAGE are approved only as nouns.

| Do not write | Write |
|---|---|
| The thermostat makes an adjustment to the temperature each hour. | The thermostat adjusts the temperature each hour. |
| After the installation of the new filter, set the timer to 0. | After you install the new filter, set the timer to 0. |
| Hot pans can damage the countertop. (Non-STE) | Hot pans can cause damage to the countertop. |

## STE-4.5: articles

**What to check.** A noun or multi-word noun that starts with no "the", "a", "an", "this" or
"these". Articles show where a noun phrase starts and whether the
item is new or known. Telegraphic text ("Disconnect battery.") is hard to parse for a non-native
reader and gives a translation tool no help.

**How to decide.** Add the article when the noun refers to a specified item. Keep the text without
one for:

- general statements, concepts and abstract qualities: "Moisture causes corrosion.",
  "Heat decreases the viscosity of oil.";
- a noun with an alphanumeric identifier after it, which makes it a proper noun: "Start server
  DB02." (not "Start the server DB02.");
- a long series, where one article before the first noun is clearer: "Make sure that the hoses
  (2), clamps (4) and fittings (6) are tight."

In a series, make sure that the article does not change what an adjective applies to. "Put the
clean beakers (1), flasks (2) and pipettes (3) on the shelf." means that all the items are
clean. "Put the clean beakers (1), the flasks (2) and the pipettes (3) on the shelf." means
that only the beakers are clean. If the
source does not tell you which is correct, ask.

| Non-STE | STE |
|---|---|
| Disconnect battery. | Disconnect the battery. |
| Manual gives steps to calibrate scale. | This manual gives the steps to calibrate the scale. |

## STE-4.3: vertical lists

**What to check.** A long sentence with many items or actions, or a vertical list with an
incorrect structure. A list lets the reader find one item, do one action and find the next. The
rule is permissive (you *can* use a list); use one when a sentence has many items. A list is
correct when:

- the sentence before it ends with a colon, and each item reads on correctly from that sentence;
- each item has a dash, bullet, letter or number and starts with an uppercase letter;
- all items are procedural or all are descriptive, not a mix;
- no item contains a second list (use parentheses in the item instead);
- only full sentences and the last item end with a period; no item ends with a comma or
  semicolon;
- in a safety instruction with a negative command, each item starts with DO NOT, not the text
  before the colon.

```text
Non-STE: Before you replace the disk, do these steps
         - make a copy of the database,
         - stop the web service and the scheduler service,
         - the cache must be empty.
STE:     Before you replace the disk, do these steps:
         1. Make a copy of the database.
         2. Stop the web service.
         3. Stop the scheduler service.
         4. Make sure that the cache is empty.
```

## STE-6.4, STE-6.5: one topic per paragraph

**What to check.** In descriptive text, each paragraph has one topic. Its first sentence, the
topic sentence, tells the reader the topic; the other sentences explain it or add to it. A reader
who looks for one fact reads the topic sentences to find it. A paragraph with two topics hides
the second one.

**How to decide.** Use an outline test: write down only the topic sentences. Together they must
read as an outline of the text. Then, for each paragraph, ask "Does each sentence explain or add to
the topic sentence?" If a sentence starts a new topic, split the paragraph there. For example, a
description of a heating system can need one paragraph about how the boiler makes the water hot
and one about how the pumps move that water to the radiators.

**The fix.** Divide the paragraph where the topic changes. Start each new paragraph with a topic
sentence that uses a key word from the text before it ("These pumps move the hot water from the
boiler to the radiators."). Do not add technical information to make a topic sentence. In
procedures, numbered work steps do this work instead.

## STE-7.1, STE-7.2, STE-7.3: safety instructions

**What to check.** Rule 7.3: a safety instruction tells the reader the risk or the possible
result. A person who knows the risk is more careful. Rule 7.2: it starts with a command or a
condition. Rule 7.1: use WARNING when a person can be hurt or killed, CAUTION when only
equipment can be damaged, and WARNING when there are the two risks.

**How to decide.** Ask "What can go wrong when a reader ignores this instruction?" If the text
answers that, keep it. If not, add the risk, but only from the source: the same document often
states the hazard in a different sentence, a heading or a note. The rule says "if it is
possible". Never write a hazard that the source does not give. If you cannot find it, keep the
instruction and ask the user. Report a signal word that seems wrong (a CAUTION for a risk of
injury), but do not change the level yourself: it is a safety decision. In the example below, the
writer knew that charging batteries release hydrogen, which can explode. You report; you do not
decide.

| Non-STE | STE |
|---|---|
| CAUTION: THE EXTRACTOR FAN MUST BE RUNNING DURING CHARGING. | WARNING: BEFORE YOU CHARGE THE BATTERIES, START THE EXTRACTOR FAN. WHEN THE BATTERIES CHARGE, THEY RELEASE HYDROGEN GAS. HYDROGEN GAS CAN CAUSE AN EXPLOSION THAT CAN KILL OR CAUSE INJURY. |

STE example with the risk at the end: "CAUTION: DO NOT USE ABRASIVE PADS ON THE TOUCH SCREEN.
ABRASIVE PADS CAN CAUSE SCRATCHES ON THE SCREEN."

## STE-8.3: parentheses

**What to check.** STE permits parentheses for seven uses:

| Use | STE example |
|---|---|
| A reference to an illustration or text | The fuse holder (7, Figure 3) is behind the access cover. |
| Letters or numbers that identify items | Tighten screws (14) and (15) on the rear of the unit. |
| Work step identifiers | (b) Latch the lid (2). |
| An abbreviation | A Programmable Logic Controller (PLC) controls the conveyor. |
| Singular and plural at the same time | Record the serial number(s) of the new disk(s). |
| An explanation of a word or of part of the sentence | Set the selector to the neutral position (between AUTO and MAN). |
| An alternative | Connect the red (black) wire to terminal 1 (2). |

**How to decide.** Name the use. If it is one of the seven, keep it. An explanation can be a
state or a limit ("(the fan does not turn)", "(not more than 2 bar)"). But the GR-4
example above shows that a consequence in parentheses ("(this can cause a leak)")
is not clear: write a separate instruction or consequence as its own sentence or step.

---

**Rules without review points.** Check these while you read the whole text. Report what you
changed, not every sentence that you read.

## STE-6.1, STE-6.2, STE-4.4: gradual information and connections

**What to check.** Rule 6.1: in descriptive text, give information gradually, with only one
subject in each sentence. A reader who gets too much at once must go back and read the sentence
again. Rule 6.2: use the same key words again to connect sentences ("boiler", "hot water",
"radiator"), and do not change them. Rule 4.4: connecting words and phrases ("but", "then",
"thus", "also", "as a result", "this" + noun) tell the reader how a sentence
relates to the one before it: it adds to it, it is in contrast to it, or it is a result of it.

**How to decide.** Split a sentence that has two subjects, or that a reader must read two times.
A key word that changes between sentences is also a rule 1.11 problem. Add a connecting word where
the reader cannot see that a sentence is a result or a contrast. In procedures, use connecting
words for an explanation after a work step; in safety instructions, use them to join sentences
about the same hazard. STE example: "When the room temperature decreases, the thermostat starts
the boiler. As a result, the radiators become warm."

## STE-1.9, STE-1.10: choosing technical nouns

**What to check.** When the company or field has no approved technical noun, choose a name that
is easy to understand and has no more than three words. Do not use regional words, slang or
jargon as technical nouns: only a small number of people understand them.

**How to decide.** Keep a name that the project or its official documents use (rule 1.8). When an
illustration and index numbers identify the parts, a short noun is enough; without them, one or
two adjectives help the reader. Replace a slang or regional word only with a word that has the same
technical meaning. If you are not sure what it means, ask.

| Non-STE | STE |
|---|---|
| Disconnect the gray shielded twisted-pair network patch cable (6) from the front-panel 24-port network switch (3). | Disconnect the network cable (6) from the switch (3). |
| Hold the nut with a spanner. | Hold the nut with a wrench. |
| Remove the gunk from the drain. | Remove the dirt from the drain. |

## STE-2.2, STE-8.2: long technical nouns and hyphens

**What to check.** The first time a technical noun of more than three words occurs, write all of
it. After that, use a short form that the text explains, an official abbreviation, or hyphens
between the words that make one unit. Rule 8.2: hyphens connect words that are directly related ("low-voltage cable",
"push-to-test button", "two-pin plug", "pre-heat", "self-test").

**How to decide.** The linter counts noun clusters (STE-2.1); this check is about meaning. A
hyphen between words that are not related changes the meaning. Do not remove a hyphen from an
official name ("fail-safe valve"), and do not add hyphens or abbreviations to a noun of three
words or less: too many abbreviations make a text hard to read.

| Non-STE | STE |
|---|---|
| Open the server-rack-rear-door lock. | Open the server-rack rear-door lock. |
| Before you remove the PSU (4), disconnect it from the PDB (9). | Before you remove the power supply (4), disconnect it from the distribution board (9). |

## STE-9.1: a different sentence construction

**What to check.** Each word that you replaced in phase 1. A one-to-one swap of words is correct
only if the alternative is the same part of speech and keeps the meaning. If not, write a
different sentence.

**How to decide.** Ask "What does the original word mean in this context?" and "What must the
reader do?" If the new sentence reads badly, or says something that is not true, write it
again.

| Non-STE | STE | Not |
|---|---|---|
| Just clean the lens with a dry cloth. | Clean the lens only with a dry cloth. | Immediately clean the lens ... |
| Fix the bracket to the wall. | Attach the bracket to the wall. | Repair the bracket to the wall. |
| Run the cold water for one minute. | Let the cold water flow for one minute. | Operate the cold water ... |
| If the voltage drops below 11 V, charge the battery. | If the voltage decreases to less than 11 V, charge the battery. | If the voltage falls below 11 V ... |

## GR-5: false friends

**What to check.** A word that looks like a word in a different language but has a different
meaning in English ("control" and the French "contrôler" or German "kontrollieren", which mean
"to check"). This occurs most in text that a non-native writer wrote, or that a tool translated.

**How to decide.** There is no list. If a word is strange in its context, find what the writer
wanted to say and use the approved word for that meaning. A false friend is often an approved
word, so the linter does not report it.

| Do not write | Write |
|---|---|
| Control the tension of the drive belt each month. | Examine the tension of the drive belt each month. |
