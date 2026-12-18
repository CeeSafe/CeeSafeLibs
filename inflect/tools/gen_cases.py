#!/usr/bin/env python3
"""Writes tests/cases.txt: words, with their plural and singular by the Rust crate `pluralizer` 0.6.0, the oracle.

The words are those of pluralizer's own tests (both columns), each also in UPPER and Title case, and the words of
tools/words.txt. Run from the package's directory: python3 -I tools/gen_cases.py PATH_TO_PLURALIZER_SRC/test.rs
"""
import pathlib
import re
import subprocess
import sys

here = pathlib.Path(__file__).resolve().parent
words = []
seen = set()


def add(w):
    if w and w not in seen and "\t" not in w and "\n" not in w:
        seen.add(w)
        words.append(w)


for a, b in re.findall(r'\["((?:[^"\\]|\\.)*)",\s*"((?:[^"\\]|\\.)*)"\]', pathlib.Path(sys.argv[1]).read_text()):
    for w in (a, b):
        w = w.encode().decode("unicode_escape").encode("latin-1").decode("utf-8")
        add(w)
        add(w.upper())
        add(w[:1].upper() + w[1:])
for line in (here / "words.txt").read_text().splitlines():
    add(line.strip())
out = subprocess.run(
    ["cargo", "run", "--quiet", "--release", "--offline", "--manifest-path", str(here / "oracle" / "Cargo.toml")],
    input="\n".join(words) + "\n", capture_output=True, text=True, check=True,
).stdout
header = "# word\tplural\tsingular, by pluralizer 0.6.0 (tools/gen_cases.py); generated, do not edit\n"
(here.parent / "tests" / "cases.txt").write_text(header + out)
print(len(words), "words")
