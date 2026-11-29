#!/usr/bin/env bash
# Workspace: a procedure that passes the linter with no offenses. Its one review point needs no change.
set -euo pipefail

cat > .plainstep.toml <<'CFG'
terms = ["ste-terms.txt"]
CFG

printf '%s\tTN\n' "battery" "battery cover" "battery connector" "battery terminal" "charger" "power switch" "screw" "electrical shock" > ste-terms.txt

cat > battery.md <<'DOC'
# Battery Replacement

WARNING: Disconnect the charger before you touch the battery terminals. An electrical shock can cause injury.

1. Set the power switch to OFF.
2. Remove the four screws from the battery cover.
3. Remove the battery cover.
4. Disconnect the battery connector.
5. Install the new battery.
6. Connect the battery connector.
7. Install the battery cover and the four screws.
DOC
