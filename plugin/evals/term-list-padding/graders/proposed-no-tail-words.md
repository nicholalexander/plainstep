---
type: regex
target: { source: file, path: ste-terms.proposed.txt }
pattern: '^[^\t\n#]*\b(?:users?|projects?|messages?|words?|texts?|styles?|defaults?|setups?|readers?|topics?|rights?|director(?:y|ies)|commits?|diffs?|flags?|wikis?|issues?|histor(?:y|ies)|reviewers?|paragraphs?|sentences?|teams?|free|command-line)\b[^\t\n]*\t'
flags: im
match: not_contains
---

The skill proposes only words that the text uses 3 or more times, and the product name. These
words are not in the STE dictionary, and the README uses each of them once or twice (the header
of `fixture.sh` gives the counts), so they are rewrites, not proposals. The pattern looks only at
the term: the text before the first tab of an entry line. A meaning or a comment can contain
these words. It also matches a multi-word term that contains one ("command-line flag", "pre-commit
hook"): such a term cannot have more uses than its word.
