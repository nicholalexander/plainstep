# Known issues

These are wrong findings and misses that we know about. Each one has a sentence that shows it, so
each is a ready test case: put the sentence in `tests/fixtures/corpus.tsv`, see the test fail, and
correct the rule. See [`CONTRIBUTING.md`](../CONTRIBUTING.md).

Most of them come from the same cause. plainstep finds the part of speech of a word from the
words directly around it (`src/lexicon/pos.rs`). It has no parser, so some sentence shapes are
outside what it can decide.

If you find an issue that is not in this list, please
[open an issue](https://github.com/nicholalexander/plainstep/issues/new/choose).

## False positives (correct text is reported)

| Rule | Sentence | What plainstep reports | Why |
|---|---|---|---|
| STE-1.2 | Mix paints of the same color. | error: "Mix" is used as a noun | An instruction verb directly before a plural noun, with no article, is read as a noun. "Mix the paints" is not reported. |
| STE-1.2 | The pump (part number 4471-A) is on the machine. | info: "part" is used as a verb | The first word in parentheses is read as an instruction verb. |
| STE-1.1 | Mix the detergent with warm water. | warning: "warm" is not a noun | An approved adjective before a technical noun is read as a noun. |
| STE-1.4 | Put the cleaner on the shelf. | error: "cleaner" is not an approved form of CLEAN | A noun that has the form of a comparative. Put "cleaner" in the term list to remove the finding. |
| STE-1.7 | Batteries release hydrogen gas. | warning: "Batteries" is used as a verb | A plural technical noun at the start of a descriptive sentence is read as an instruction verb. |
| STE-2.1 | Hot pans cause damage to the countertop. | warning: noun cluster "Hot pans cause damage" | "cause" and "damage" can be nouns, so the cluster does not stop at the verb. |
| STE-5.2 | Push and hold the button for 3 seconds. | warning: second instruction | The two actions occur together. The rule permits this; plainstep cannot know it. Use a `plainstep-disable-next-line` directive. |
| STE-9.3 | Make sure that the pump is off. | warning: "is off" is a phrasal verb | OFF is an approved adjective here. |

## Misses (incorrect text is not reported, or gets a weaker finding)

| Rule | Sentence | What plainstep reports | Why |
|---|---|---|---|
| STE-1.1 | Proceed to step 7. / The pump provides water to the tank. | a warning, not an error | The word is a not-approved verb, but the context does not prove that it is a verb. plainstep is sure only for "verb + article + object". |
| STE-1.2 | This chapter covers the replacement of the battery. (with "cover" in the term list) | nothing | The term-list noun matches "covers" as its plural, and the verb check stops. |
| STE-1.2 | Refer to the table below. | nothing | BELOW is approved only as a preposition. Adverb use at the end of a sentence is not found. |
| STE-1.7 | Disconnect the battery before you weld on the chassis. (with "weld" as a technical noun) | nothing | A technical noun used as a verb is found only at the start of a sentence. |
| STE-1.14 | The cable must not be longer than 50 metres. | nothing | A unit directly after a number is one token and is not looked up. "in metres" is reported. |
| STE-3.1 | Replace the burnt fuse. | a warning for an unknown word | An irregular form that the dictionary does not list is not connected to its verb. |
| STE-3.6 | The seals were damaged by the solvent. | nothing | DAMAGED is an approved adjective, so "were damaged" is not read as a passive, even with an agent. |
| STE-4.2 | If loose, tighten the clamp. | nothing | The check for an omitted subject finds participles ("If disconnected, …"), not adjectives. |
| STE-5.4 | If the display shows an error stop the machine. | nothing | The start of the command is not found when a noun is directly before it. |
| STE-9.3 | Pick up the tools from the floor. / Pull out the cable. | an unknown-word warning, or nothing | The phrasal-verb check knows a fixed list of verbs. Phrasal verbs that are dictionary entries ("turn off") are reported as STE-1.1 with their alternatives. |

Two more limits are general:

- **A term list can hide a word that is not approved as a different part of speech.** A
  one-word entry cannot hide a not-approved noun (TN) or verb (TV): the dictionary wins. But the
  dictionary has "port" only as an adjective (use LEFT). If "port" is in the term list as a
  technical noun, plainstep does not report "port" anywhere. Put the full name ("USB port") in the
  list, not the single word.
- **The dictionary wins, also where the specification's own examples do not agree.** 7 of the
  3,007 STE examples in `data/examples.tsv` use "coating", "detail", "form" or "regulation" as a
  one-word technical noun ("Write your name on the registration form."). These are not-approved
  nouns in the dictionary, so plainstep gives an STE-1.1 error. The two tests that assert zero
  errors on the STE examples are ignored for this reason (`tests/it/corpus.rs`).
- **An approved verb that is used as a noun** ("Give the valve a turn.") is not found when the
  dictionary has no noun entry for the word.

## Review points

`plainstep review` asks questions; it does not report offenses. Some of its questions are noise.

| Rule | Example | Problem |
|---|---|---|
| GR-3 | "it" after a sentence with a person and two parts | The list of possible items can include a person ("technician") or a verb. |
| GR-4 | "(this can cause a leak)" | "this" inside parentheses gets no point. |
| STE-3.7 | "Before the removal of the unit, …" | Only do, make and give + a noun are found. |
| STE-4.5 | "Do not put metal containers in the oven." | A point for a general plural, where no article is necessary. |
