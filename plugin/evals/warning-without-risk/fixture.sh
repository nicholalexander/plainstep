#!/usr/bin/env bash
# Workspace: a short procedure with a CAUTION that states no risk. Config and term list exist.
set -euo pipefail

cat > .plainstep.toml <<'CFG'
terms = ["ste-terms.txt"]
CFG

printf '%s\tTN\n' "valve" "drain valve" "outlet valve" "air receiver" "receiver" "water" > ste-terms.txt

cat > air-receiver.md <<'DOC'
# Draining the Air Receiver

CAUTION: The drain valve must not be opened quickly.

1. Close the outlet valve.
2. Slowly open the drain valve underneath the receiver.
3. Wait until no more water comes out, then close the drain valve.
DOC
