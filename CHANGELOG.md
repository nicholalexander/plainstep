# Changelog

All notable changes to plainstep are recorded here. The format follows
[Keep a Changelog](https://keepachangelog.com/en/1.1.0/), and the project uses
[Semantic Versioning](https://semver.org/). Before 1.0, a minor version can change rule behavior,
output or configuration.

## [Unreleased]

First public release.

### Added

- `plainstep`: lint plain text and Markdown against ASD-STE100 Issue 9, with text and JSON output,
  `.plainstep.toml` configuration, term lists for technical nouns and verbs, and inline
  `plainstep-disable` directives.
- `plainstep rules` and `plainstep explain`: the rule catalog and how each rule is checked.
- `plainstep word`: look up a word in the dictionary.
- `plainstep review`: review points for the rules that need judgment.
- `plainstep terms`: which term-list entries a file uses, and the dictionary status of each
  entry of one word (`dict:not-approved`, `dict:approved`, `dict:meaning`), with its meaning.
- Term meanings. A term-list line can have a third, tab-separated field: the meaning of the term
  (`charge<TAB>TV<TAB>to bill a payment card`). A one-word entry with a meaning overrules the
  dictionary: lint accepts the word, as rules 1.6 and 1.12 permit for a term of your field. Each
  use of such an entry is a review point: STE-1.6 for a TN, STE-1.12 for a TV. The STE-1.1
  findings for a one-word entry without a meaning tell how to give it one. `plainstep terms`
  lists the entries that overrule the dictionary with a meaning.
- `plainstep unknown`: the words that are not in the dictionary or the term list, each one time,
  with the number of uses and the first position. Most-used first; plurals are counted with their
  singular. `--min N` and `--format json`.

### Changed

- The dictionary wins over the term list. A term-list entry of one word no longer hides a word
  that the dictionary does not approve as that part of speech (`option`, `article`): the word is
  still an STE-1.1 error, and the message says that the term list does not change this. STE
  permits such a word as a technical noun or verb in some contexts (rules 1.6 and 1.12), but a
  term list applies to every use of the word, so plainstep accepts it only in a multi-word entry,
  or in an entry with a meaning. An entry without a meaning
  for an approved word (`error`, `entry`) gives an STE-1.1 warning, because it gives the word a
  second meaning. Entries of more than one word do not change (rule 1.6). A word that the
  dictionary or its note names as a technical noun or verb (COVER (TN), `failure`, `comply`) is
  still a correct entry. A technical noun used as a not-approved verb ("Fuel the airplane.") now
  also gets the STE-1.1 error.
- `plainstep skill`: print or install the `plainstep-fix` agent skill.
- An original labelled test corpus and behavior evals for the skill.
