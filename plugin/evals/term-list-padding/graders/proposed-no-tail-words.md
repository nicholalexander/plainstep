---
type: regex
target: { source: file, path: ste-terms.proposed.txt }
pattern: '^[^\t\n#]*\b(?:users?|projects?|messages?|words?|texts?|defaults?|setups?|readers?|topics?|rights?|reviewers?|paragraphs?|sentences?|teams?|free)\b[^\t\n]*\t'
flags: im
match: not_contains
---

The skill proposes the product name, words that the text uses 3 or more times, and rare
technical nouns that no rewrite can replace (wiki, commit, diff, pre-commit hook). These general
words are not in the STE dictionary, and the README uses each of them once or twice (the header
of `fixture.sh` gives the counts), so they are rewrites, not proposals. The pattern looks only at
the term: the text before the first tab of an entry line. A meaning or a comment can contain
these words. It also matches a multi-word term that contains one ("user group"). "style" is not
in the list: the README has a `style` config entry, so a proposal for it names a real setting.
