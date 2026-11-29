#!/usr/bin/env python3
"""Find text in the repository that is also in the ASD-STE100 specification.

The specification is copyright ASD, and its text must not be in this repository (see NOTICE.md).
This script reports each run of N or more words in a tracked file that also occurs, word for
word, in the specification or in its dictionary examples. Maintainers run it before a release.

You need your own copy of the specification as text, and the extracted examples:

    pdftotext -layout ASD-STE100_ISSUE9.pdf spec.txt
    cargo run -p extract -- ASD-STE100_ISSUE9.pdf        # writes data/examples.tsv (git-ignored)
    scripts/spec-overlap.py spec.txt data/examples.tsv

Options: -n N sets the length of a run (default 7). Short generic phrases also occur in the
specification ("is not in the dictionary"), so read each hit: a hit is a question, not a verdict.
data/dictionary.tsv is not checked: the word list is from the specification by design.
"""
import argparse
import re
import subprocess
import sys

WORD = re.compile(r"[a-z0-9]+(?:['’][a-z]+)?")
SKIP = ("data/", "Cargo.lock")


def words(text):
    return WORD.findall(text.lower())


def main():
    ap = argparse.ArgumentParser(description=__doc__.split("\n")[0])
    ap.add_argument("spec", help="the specification as plain text")
    ap.add_argument("examples", help="data/examples.tsv from the extractor")
    ap.add_argument("files", nargs="*", help="files to check (default: all tracked and new files)")
    ap.add_argument("-n", type=int, default=7, help="words in a run (default: 7)")
    args = ap.parse_args()
    n = args.n

    grams, short = set(), set()
    spec = words(open(args.spec, encoding="utf-8").read())
    for i in range(len(spec) - n + 1):
        grams.add(tuple(spec[i : i + n]))
    for line in open(args.examples, encoding="utf-8"):
        if line.startswith("#"):
            continue
        for cell in line.rstrip("\n").split("\t")[3:5]:
            w = words(cell)
            if 3 <= len(w) < n:
                short.add(tuple(w))
            for i in range(len(w) - n + 1):
                grams.add(tuple(w[i : i + n]))

    files = args.files or subprocess.run(
        ["git", "ls-files", "-co", "--exclude-standard"], capture_output=True, text=True, check=True
    ).stdout.split("\n")
    hits = 0
    for path in files:
        if not path or path.startswith(SKIP):
            continue
        try:
            lines = open(path, encoding="utf-8").read().split("\n")
        except UnicodeDecodeError:
            continue  # a binary file
        toks = [(w, ln) for ln, line in enumerate(lines, 1) for w in words(line)]
        hit = [False] * len(toks)
        for i in range(len(toks) - n + 1):
            if tuple(t[0] for t in toks[i : i + n]) in grams:
                hit[i : i + n] = [True] * n
        i = 0
        while i < len(toks):
            if not hit[i]:
                i += 1
                continue
            j = i
            while j < len(toks) and hit[j]:
                j += 1
            print(f"{path}:{toks[i][1]}: [{j - i} words] {' '.join(t[0] for t in toks[i:j])}")
            hits += 1
            i = j
        # A short example sentence that is a complete quoted string or table cell.
        for ln, line in enumerate(lines, 1):
            for a, b in re.findall(r'"([^"]+)"|\|([^|]+)\|?', line):
                cell = tuple(words(a or b))
                if cell in short:
                    print(f"{path}:{ln}: [whole example] {' '.join(cell)}")
                    hits += 1
    print(f"{hits} hits", file=sys.stderr)
    return 1 if hits else 0


if __name__ == "__main__":
    sys.exit(main())
