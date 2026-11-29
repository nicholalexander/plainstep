#!/usr/bin/env bash
# Run the behavior evals for the plainstep-fix skill.
#
#   plugin/evals/run.sh                       # every case, 3 runs each
#   plugin/evals/run.sh --tag smoke --runs 1  # the quick check
#   plugin/evals/run.sh --case ambiguous-with # one case
#
# Extra arguments go to `claude plugin eval` (see `claude plugin eval --help`).
# The runs use your Claude Code sign-in (subscription usage or API billing). See plugin/evals/README.md.
set -euo pipefail

root="$(cd "$(dirname "${BASH_SOURCE[0]}")/../.." && pwd)"
cd "$root"

if ! command -v claude >/dev/null; then
  echo "run.sh: 'claude' (Claude Code) is not on the PATH" >&2
  exit 2
fi

# The agent under test calls `plainstep` from a sandbox that cannot read your home directory.
# Build the current source and put the binary in a temporary directory on the PATH.
cargo build --release --quiet
bin_dir="$(mktemp -d)"
trap 'rm -rf "$bin_dir"' EXIT
cp target/release/plainstep "$bin_dir/"

# --scaffold       run each case's fixture.sh (it only writes the files of the case)
# --allow-tools    the skill edits files and runs the linter; Bash runs in the OS sandbox
# --ablation none  one arm only: score the skill, do not also run every case without it
# --no-publish     keep the HTML report on this machine
# --threshold 0.8  a case passes when 80% of its grader checks pass across the runs
PATH="$bin_dir:$PATH" claude plugin eval plugin \
  --scaffold \
  --allow-tools Bash Edit Write \
  --ablation none \
  --no-publish \
  --threshold 0.8 \
  "$@"
