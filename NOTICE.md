# Notice: ASD-STE100

plainstep is an independent open-source project. It is not affiliated with, endorsed by, or
approved by the Aerospace, Security and Defence Industries Association of Europe (ASD) or the
Simplified Technical English Maintenance Group (STEMG).

"ASD-STE100" and "Simplified Technical English" refer to the standard that ASD publishes.
ASD-STE100 is a registered trade mark of ASD. This project uses the name only to say which
standard the linter checks text against.

## What this repository contains, and what it does not

- **The source code** is original work, released under the MIT license (see `LICENSE`).
- **The specification is not included.** ASD-STE100 is copyright ASD. You can request it free of
  charge from <https://www.asd-ste100.org>. Read it: plainstep helps you apply the standard, it
  does not replace it.
- **The dictionary's example sentences are included as test data.** `data/examples.tsv` holds
  the example sentences that the standard's dictionary gives for its words. They are ASD's text.
  The tests use them to measure the linter. All other examples, test sentences and eval fixtures
  in this repository were written for this project.
- **The word list is included.** `data/dictionary.tsv` records which words the standard's
  dictionary approves, their parts of speech, their approved forms and meanings, and the
  alternatives it gives for words that are not approved. A linter for the standard cannot work
  without this data. The data comes from ASD-STE100 Issue 9, and ASD holds the rights in the
  standard. This applies to `data/examples.tsv` too. The MIT license of this project does not, and
  cannot, grant rights in ASD's material.

If you are a rights holder and have a concern about anything in this repository, please open an
issue or contact the maintainer through GitHub.

## Using plainstep does not make a text compliant

plainstep reports the violations that code can detect. It cannot certify that a text complies
with ASD-STE100. Rules about meaning, topic and style need a trained human reviewer.
