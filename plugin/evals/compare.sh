#!/usr/bin/env bash
# Compare the skill and the linter before and after a change, with the same eval cases.
#
#   plugin/evals/compare.sh main                        # main ("before") vs. this working tree ("after")
#   plugin/evals/compare.sh main --tag terms --runs 3   # extra arguments go to run.sh, for both runs
#   plugin/evals/compare.sh --results DIR_BEFORE DIR_AFTER   # only compare two finished runs
#
# "Before" is a temporary git worktree of the ref, with the eval cases of this working tree copied
# over its own. So both runs use the same cases and graders; only the skill and the linter differ.
# Each run uses your Claude Code account. See plugin/evals/README.md.
set -euo pipefail

root="$(cd "$(dirname "${BASH_SOURCE[0]}")/../.." && pwd)"

table() {
  python3 -I - "$1/aggregate-result.json" "$2/aggregate-result.json" <<'PY'
import json, sys

def load(path):
    data = json.load(open(path))
    cases = {}
    for case in data["cases"]:
        runs = case["arms"]["with"]
        graders = {}
        for run in runs:
            for g in run.get("graders", []):
                graders.setdefault(g["name"], []).append(bool(g.get("passed")))
        cases[case["name"]] = {
            "score": sum(r["score"] for r in runs) / len(runs) if runs else 0.0,
            "graders": {n: sum(v) / len(v) for n, v in graders.items()},
            "runs": len(runs),
        }
    return data, cases

before_data, before = load(sys.argv[1])
after_data, after = load(sys.argv[2])

print(f"{'case':30} {'before':>7} {'after':>7} {'change':>7}")
for name in sorted(set(before) | set(after)):
    b, a = before.get(name), after.get(name)
    bs = f"{b['score']:.2f}" if b else "-"
    as_ = f"{a['score']:.2f}" if a else "-"
    delta = f"{a['score'] - b['score']:+.2f}" if a and b else ""
    print(f"{name:30} {bs:>7} {as_:>7} {delta:>7}")

print("\nGrader pass rates that changed (share of runs that passed):")
changed = False
for name in sorted(set(before) & set(after)):
    bg, ag = before[name]["graders"], after[name]["graders"]
    for g in sorted(set(bg) | set(ag)):
        if bg.get(g) != ag.get(g):
            changed = True
            fmt = lambda v: "-" if v is None else f"{v:.0%}"
            print(f"  {name} / {g}: {fmt(bg.get(g))} -> {fmt(ag.get(g))}")
if not changed:
    print("  none")

for label, data in (("before", before_data), ("after", after_data)):
    agg = data["aggregates"]
    print(f"\n{label}: {agg['casesPassed']}/{agg['casesTotal']} cases passed, "
          f"overall score {agg['overallScore']:.2f}, "
          f"{data['durationSeconds']} s, usage {data['costUsd']:.2f} USD as computed by Claude Code")
PY
}

if [[ "${1:-}" == "--results" ]]; then
  [[ $# -eq 3 ]] || { echo "usage: compare.sh --results DIR_BEFORE DIR_AFTER" >&2; exit 2; }
  table "$2" "$3"
  exit 0
fi

[[ $# -ge 1 ]] || { echo "usage: compare.sh REF [run.sh arguments...]" >&2; exit 2; }
ref="$1"
shift
git -C "$root" rev-parse --verify --quiet "$ref^{commit}" >/dev/null \
  || { echo "compare.sh: '$ref' is not a commit" >&2; exit 2; }

out="$root/plugin/evals/results/compare-$(date -u +%Y-%m-%dT%H-%M-%SZ)"
work="$(mktemp -d)"
trap 'git -C "$root" worktree remove --force "$work/before" >/dev/null 2>&1 || true; rm -rf "$work"' EXIT

git -C "$root" worktree add --detach --quiet "$work/before" "$ref"
rm -rf "$work/before/plugin/evals"
mkdir -p "$work/before/plugin/evals"
(cd "$root/plugin/evals" && tar --exclude ./results -cf - .) | tar -xf - -C "$work/before/plugin/evals"

mkdir -p "$out"
echo "before: $ref (skill and linter), cases from this working tree"
(cd "$work/before" && plugin/evals/run.sh --output-dir "$out/before" --report "$out/before/report.html" "$@") || true
echo "after: this working tree"
(cd "$root" && plugin/evals/run.sh --output-dir "$out/after" --report "$out/after/report.html" "$@") || true

echo
table "$out/before" "$out/after" | tee "$out/summary.txt"
echo
echo "Reports: $out/before/report.html and $out/after/report.html"
