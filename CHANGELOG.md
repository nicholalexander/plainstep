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
- `plainstep terms`: which term-list entries a file uses.
- `plainstep skill`: print or install the `plainstep-fix` agent skill.
- An original labelled test corpus and behavior evals for the skill.
