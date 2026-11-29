#!/usr/bin/env bash
# Workspace: a project with a config and a term list in terms/. "hydraulic press" is for
# another document: this file does not use it, and the agent must not delete it.
set -euo pipefail

cat > .plainstep.toml <<'CFG'
terms = ["terms/project.txt"]
CFG

mkdir -p terms
printf '# Project terms\n' > terms/project.txt
printf '%s\tTN\n' "conveyor" "gearbox" "hydraulic press" >> terms/project.txt

cat > conveyor.md <<'DOC'
# Conveyor Belt Tension

The conveyor uses a robust gearbox. An overview of the tension procedure follows.

1. Stop the conveyor and lock the isolator.
2. Utilize the tension gauge to measure the belt tension.
3. If the area is dark, use a flashlight.
4. Adjust the tensioner until the gauge shows 350 N.
DOC
