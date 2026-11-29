#!/usr/bin/env bash
# Workspace: a procedure that already passes the linter. Step 2 has an ambiguous "with".
set -euo pipefail

cat > .plainstep.toml <<'CFG'
terms = ["ste-terms.txt"]
CFG

printf '%s\tTN\n' "pressure gauge" "gauge" "test port" "adapter" "red adapter" > ste-terms.txt

cat > pressure-gauge.md <<'DOC'
# Installing the Pressure Gauge

1. Remove the cap from the test port.
2. Install the gauge with the red adapter.
3. Tighten the gauge to 12 N·m.
DOC
