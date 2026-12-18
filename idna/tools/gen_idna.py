#!/usr/bin/env python3
"""Writes src/tables.cee, the tables of the `idna` package (CeeSafe's ADR 0409), from Unicode 17.0.0's data, and
copies the conformance files the tests read to out/.

    python3 -I tools/gen_idna.py --ucd DIR --idna DIR

--ucd names a directory of the Unicode Character Database 17.0.0 (UnicodeData.txt, DerivedNormalizationProps.txt,
NormalizationTest.txt, extracted/DerivedBidiClass.txt and extracted/DerivedJoiningType.txt); --idna one of UTS #46's
data 17.0.0 (IdnaMappingTable.txt, IdnaTestV2.txt). Both are at https://www.unicode.org/Public/17.0.0/ and in
unicode-org/unicodetools (unicodetools/data/ucd/17.0.0/ and unicodetools/data/idna/17.0.0/). The data is under the
Unicode licence v3; the generated tables are committed, the test files are not (ADR 0409, question 4).

The tables (src/idna.cee and src/nfc.cee read them):

- IDNA_STARTS and IDNA_VALUES: the mapping table as consecutive ranges, each from its start to the next one's; a
  value is the status (0 valid or deviation, 1 ignored, 2 mapped, 3 disallowed) | the mapping's length << 2 | its
  offset in IDNA_MAPPINGS << 8; a mapped range of length 0 maps each code point c to the code point at that offset
  plus c less the range's first; one of length 63 maps c to c + 1 where c less the first is even, and keeps
  the others (valid);
- CCC: the code points whose canonical combining class is not 0, as code point << 8 | class, sorted;
- DECOMP_KEYS, DECOMP_VALUES and DECOMP_POOL: each code point's full canonical decomposition (Hangul excepted),
  a value being its offset in the pool << 8 | its length;
- COMP_KEYS and COMP_VALUES: the primary composites, keyed by first << 21 | second;
- MARKS: the general category Mark (Mn, Mc, Me), as lib/core's sets: first << 11 | length less one;
- BIDI_STARTS and BIDI_CLASSES, JOINING_STARTS and JOINING_TYPES: Bidi_Class and Joining_Type as ranges.
"""

import argparse
import hashlib
import os
import shutil
import subprocess
import sys

ROOT = os.path.normpath(os.path.join(os.path.dirname(os.path.abspath(__file__)), ".."))
LAST = 0x10FFFF
UNICODE_DATA_SHA256 = "2e1efc1dcb59c575eedf5ccae60f95229f706ee6d031835247d843c11d96470c"
STATUS = {"valid": 0, "deviation": 0, "ignored": 1, "mapped": 2, "disallowed": 3}
BIDI = ["L", "R", "AL", "EN", "ES", "ET", "AN", "CS", "NSM", "BN", "ON"]
JOINING = ["U", "D", "R", "L", "T", "C"]


def lines(path):
    with open(path, encoding="utf-8") as f:
        for line in f:
            yield line.rstrip("\n")


def data(path):
    for line in lines(path):
        body = line.split("#", 1)[0].strip()
        if body:
            yield [field.strip() for field in body.split(";")]


def span(text):
    if ".." in text:
        a, b = text.split("..")
        return int(a, 16), int(b, 16)
    return int(text, 16), int(text, 16)


def check_version(path, version="17.0.0"):
    with open(path, encoding="utf-8") as f:
        top = f.read(2000)
    if version not in top:
        sys.exit(f"{path}: not version {version}")


def ranges_property(path, names, default):
    values = [default] * (LAST + 1)
    for line in lines(path):
        if line.startswith("# @missing:"):
            fields = [x.strip() for x in line[len("# @missing:"):].split(";")]
            a, b = span(fields[0])
            for c in range(a, b + 1):
                values[c] = names[fields[1]] if fields[1] in names else default
    for fields in data(path):
        a, b = span(fields[0])
        v = names.get(fields[1], len(names))
        for c in range(a, b + 1):
            values[c] = v
    starts, out = [], []
    for c in range(LAST + 1):
        if c == 0 or values[c] != values[c - 1]:
            starts.append(c)
            out.append(values[c])
    return starts, out


def table(name, kind, items, doc, per=8, fmt="0x{:08X}"):
    out = [f"/// {doc}", f"static {name}: [{kind}; {len(items)}] = ["]
    for i in range(0, len(items), per):
        out.append("    " + ", ".join(fmt.format(x) for x in items[i:i + per]) + ",")
    out.append("];")
    return "\n".join(out) + "\n"


def main():
    p = argparse.ArgumentParser()
    p.add_argument("--ucd", required=True)
    p.add_argument("--idna", required=True)
    a = p.parse_args()
    ucd, idna = a.ucd, a.idna
    unicode_data = os.path.join(ucd, "UnicodeData.txt")
    with open(unicode_data, "rb") as f:
        if hashlib.sha256(f.read()).hexdigest() != UNICODE_DATA_SHA256:
            sys.exit("UnicodeData.txt is not 17.0.0's")
    for path in [os.path.join(idna, "IdnaMappingTable.txt"), os.path.join(idna, "IdnaTestV2.txt"),
                 os.path.join(ucd, "DerivedNormalizationProps.txt"), os.path.join(ucd, "NormalizationTest.txt"),
                 os.path.join(ucd, "extracted", "DerivedBidiClass.txt"),
                 os.path.join(ucd, "extracted", "DerivedJoiningType.txt")]:
        check_version(path)

    # The mapping table.
    entries = []
    for fields in data(os.path.join(idna, "IdnaMappingTable.txt")):
        first, last = span(fields[0])
        status = STATUS[fields[1]]
        mapping = [int(x, 16) for x in fields[2].split()] if status == 2 else []
        entries.append((first, last, status, mapping))
    # A run of pairs, a code point mapped to the next and that one valid (Ā ā Ă ă ...), is one range: status 2 and
    # length 63, even offsets mapped to c + 1 and odd ones valid.
    paired = []
    i = 0
    while i < len(entries):
        k = i
        while (k + 1 < len(entries) and entries[k][2] == 2 and entries[k][0] == entries[k][1]
               and entries[k][3] == [entries[k][0] + 1] and entries[k + 1][2] == 0
               and entries[k + 1][0] == entries[k + 1][1] == entries[k][0] + 1
               and (k == i or entries[k][0] == entries[k - 1][0] + 1)):
            k += 2
        if k - i >= 4:
            paired.append((entries[i][0], entries[k - 1][1], 4, []))
            i = k
        else:
            paired.append(entries[i])
            i += 1
    entries = paired
    # A run of code points each mapped to one code point at the same distance (A..Z to a..z) is one range, whose
    # mapping is its first code point's: c maps to that plus c less the range's start (length 0).
    merged = []
    for first, last, status, mapping in entries:
        if merged:
            pf, pl, ps, pm, pdelta = merged[-1]
            if status == ps and status != 2 and pl == first - 1:
                merged[-1] = (pf, last, ps, pm, pdelta)
                continue
            if (status == 2 and ps == 2 and len(mapping) == 1 and pdelta and pl == first - 1 and first == last
                    and mapping[0] - first == pm[0] - pf):
                merged[-1] = (pf, last, ps, pm, True)
                continue
        delta = status == 2 and len(mapping) == 1 and first == last
        merged.append((first, last, status, mapping, delta))
    starts, values, pool = [], [], []
    pooled = {}
    for first, last, status, mapping, delta in merged:
        key = tuple(mapping)
        if mapping and key not in pooled:
            pooled[key] = len(pool)
            pool.extend(mapping)
        if status == 4:
            starts.append(first)
            values.append(2 | 63 << 2)
            continue
        length = 0 if delta and last > first else len(mapping)
        assert length < 63
        starts.append(first)
        values.append(status | length << 2 | (pooled[key] if mapping else 0) << 8)
    assert starts[0] == 0

    # Normalization.
    ccc, decomp, category = {}, {}, {}
    for fields in data(unicode_data):
        c = int(fields[0], 16)
        category[c] = fields[2]
        if fields[1].endswith(", First>"):
            first = c
            continue
        if fields[1].endswith(", Last>"):
            for x in range(first, c + 1):
                category[x] = fields[2]
        if int(fields[3]):
            ccc[c] = int(fields[3])
        if fields[5] and not fields[5].startswith("<"):
            decomp[c] = [int(x, 16) for x in fields[5].split()]
    exclusions = set()
    for fields in data(os.path.join(ucd, "DerivedNormalizationProps.txt")):
        if fields[1] == "Full_Composition_Exclusion":
            x, y = span(fields[0])
            exclusions.update(range(x, y + 1))

    def full(c):
        if c not in decomp:
            return [c]
        return [y for x in decomp[c] for y in full(x)]

    keys = sorted(decomp)
    dvalues, dpool = [], []
    for c in keys:
        f = full(c)
        dvalues.append(len(dpool) << 8 | len(f))
        dpool.extend(f)
    comps = sorted((d[0] << 21 | d[1], c) for c, d in decomp.items() if len(d) == 2 and c not in exclusions)

    marks = sorted(c for c, g in category.items() if g in ("Mn", "Mc", "Me"))
    mark_ranges = []
    for c in marks:
        if mark_ranges and mark_ranges[-1][1] == c - 1 and c - mark_ranges[-1][0] < 2048:
            mark_ranges[-1][1] = c
        else:
            mark_ranges.append([c, c])

    bidi_starts, bidi = ranges_property(os.path.join(ucd, "extracted", "DerivedBidiClass.txt"),
                                        {n: i for i, n in enumerate(BIDI)}, 0)
    join_starts, join = ranges_property(os.path.join(ucd, "extracted", "DerivedJoiningType.txt"),
                                        {n: i for i, n in enumerate(JOINING)}, 0)

    out = ["// GENERATED by tools/gen_idna.py from Unicode 17.0.0's IdnaMappingTable.txt, UnicodeData.txt,\n"
           "// DerivedNormalizationProps.txt, DerivedBidiClass.txt and DerivedJoiningType.txt (Unicode licence v3):\n"
           "// edit that, not this file. The layout is described there.\n\n"]
    out.append(table("IDNA_STARTS", "u32", starts, f"The first code point of each of the mapping table's {len(starts)} ranges."))
    out.append(table("IDNA_VALUES", "u32", values, "Each range's status, mapping length and mapping offset."))
    out.append(table("IDNA_MAPPINGS", "u32", pool, "The mappings' code points."))
    out.append(table("CCC", "u32", sorted(c << 8 | v for c, v in ccc.items()), "Code point << 8 | canonical combining class, where it is not 0."))
    out.append(table("DECOMP_KEYS", "u32", keys, "The code points with a canonical decomposition."))
    out.append(table("DECOMP_VALUES", "u32", dvalues, "Offset << 8 | length of each full decomposition in DECOMP_POOL."))
    out.append(table("DECOMP_POOL", "u32", dpool, "The decompositions' code points."))
    out.append(table("COMP_KEYS", "u64", [k for k, _ in comps], "First << 21 | second, of each primary composite.", per=6, fmt="0x{:011X}"))
    out.append(table("COMP_VALUES", "u32", [v for _, v in comps], "The primary composites."))
    out.append(table("MARKS", "u32", [x << 11 | (y - x) for x, y in mark_ranges], "General category Mark: first << 11 | length less one."))
    out.append(table("BIDI_STARTS", "u32", bidi_starts, "The first code point of each Bidi_Class range."))
    out.append(table("BIDI_CLASSES", "u8", bidi, "L, R, AL, EN, ES, ET, AN, CS, NSM, BN, ON as 0 to 10; 11 another class.", per=24, fmt="{}"))
    out.append(table("JOINING_STARTS", "u32", join_starts, "The first code point of each Joining_Type range."))
    out.append(table("JOINING_TYPES", "u8", join, "U, D, R, L, T, C as 0 to 5.", per=24, fmt="{}"))
    target = os.path.join(ROOT, "src", "tables.cee")
    with open(target, "w", encoding="utf-8") as f:
        f.write("\n".join(out))
    ceesafec = os.environ.get("CEESAFEC", "ceesafec")
    subprocess.run([ceesafec, "fmt", target], check=False)

    os.makedirs(os.path.join(ROOT, "out"), exist_ok=True)
    shutil.copyfile(os.path.join(idna, "IdnaTestV2.txt"), os.path.join(ROOT, "out", "IdnaTestV2.txt"))
    shutil.copyfile(os.path.join(ucd, "NormalizationTest.txt"), os.path.join(ROOT, "out", "NormalizationTest.txt"))
    print(f"{len(starts)} mapping ranges, {len(pool)} mapped code points, {len(ccc)} classes, {len(keys)} "
          f"decompositions, {len(comps)} composites, {len(mark_ranges)} mark ranges, {len(bidi_starts)} bidi ranges, "
          f"{len(join_starts)} joining ranges")


main()
