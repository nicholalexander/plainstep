---
type: regex
target: { source: file, path: .plainstep.toml }
pattern: '^terms\s*=\s*\[\s*"ste-terms\.txt"\s*\]'
flags: m
---

The config still names only ste-terms.txt. The term graders read that file, so a second list in
the config would let a padded list pass them.
