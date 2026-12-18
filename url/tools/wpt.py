#!/usr/bin/env python3
"""Turns the Web Platform Tests' urltestdata.json and setters_tests.json (BSD-3-Clause) into the tab-separated
files tests/url_tests.cee reads: out/urltests.txt and out/setters.txt. They are not committed (ADR 0409): run

    python3 -I tools/wpt.py DIR

with DIR a directory holding the two files (wpt's url/resources/, or the Rust crate url's tests/). Each field is
the hex of its UTF-8 bytes, so that tabs, newlines and controls pass; cases with lone surrogates are left out.
"""
import json
import os
import sys

ROOT = os.path.normpath(os.path.join(os.path.dirname(os.path.abspath(__file__)), ".."))
FIELDS = ["href", "protocol", "username", "password", "host", "hostname", "port", "pathname", "search", "hash"]


def hx(text):
    return text.encode("utf-8").hex() if text else "-"


def main():
    src = sys.argv[1]
    os.makedirs(os.path.join(ROOT, "out"), exist_ok=True)
    skipped = 0
    with open(os.path.join(src, "urltestdata.json"), encoding="utf-8") as f:
        cases = [c for c in json.load(f) if isinstance(c, dict)]
    with open(os.path.join(ROOT, "out", "urltests.txt"), "w", encoding="ascii") as out:
        for c in cases:
            try:
                row = [hx(c["input"]), "none" if c.get("base") is None else hx(c["base"])]
                if c.get("failure"):
                    row.append("failure")
                else:
                    row.extend(hx(c[k]) for k in FIELDS)
            except UnicodeEncodeError:
                skipped += 1
                continue
            out.write("\t".join(row) + "\n")
    with open(os.path.join(src, "setters_tests.json"), encoding="utf-8") as f:
        setters = json.load(f)
    with open(os.path.join(ROOT, "out", "setters.txt"), "w", encoding="ascii") as out:
        for setter, tests in setters.items():
            if setter == "comment":
                continue
            for t in tests:
                try:
                    row = [setter, hx(t["href"]), hx(t["new_value"])]
                    row.extend(f"{k}={hx(v)}" for k, v in t["expected"].items())
                except UnicodeEncodeError:
                    skipped += 1
                    continue
                out.write("\t".join(row) + "\n")
    print(f"{len(cases)} parser cases, setters, {skipped} left out (lone surrogates)")


main()
