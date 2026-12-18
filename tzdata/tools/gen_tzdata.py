#!/usr/bin/env python3
"""Writes tzdata/data/tzdata.bin: the IANA tz database compiled by zic (`-b slim`) into the bundled format that
time's TzZones.install reads. By default from the release's rearguard form (`make rearguard.zi`), as Jiff's
bundled database is built; `--form main` compiles the region files as they are. Backzone is not included.

    gen_tzdata.py --tag 2026e          # a release tag of the tz repository on GitHub (github.com/eggert/tz)
    gen_tzdata.py --source DIR         # an unpacked tzdata release, or a checkout of the tz repository
    gen_tzdata.py --zi FILE --version V  # one tzdata.zi file (the system's: /usr/share/zoneinfo/tzdata.zi)

The format: b"TZDB", the version in 8 bytes (NUL-padded), the count of names (u32), then per name, sorted bytewise,
its length (u32), the name, its TZif's length (u32) and the TZif; integers little-endian. Links are entries of their
own, with their target's TZif.
"""
import argparse
import os
import shutil
import struct
import subprocess
import sys
import tempfile

REGIONS = ["africa", "antarctica", "asia", "australasia", "etcetera", "europe", "factory", "northamerica",
           "southamerica", "backward"]


def zic(sources, out, cwd=None, zic_bin=None):
    zic_bin = zic_bin or os.environ.get("ZIC", "zic")
    subprocess.run([zic_bin, "-b", "slim", "-d", out] + sources, check=True, cwd=cwd)


def collect(root):
    entries = []
    for dirpath, _, files in os.walk(root):
        for f in files:
            path = os.path.join(dirpath, f)
            name = os.path.relpath(path, root).replace(os.sep, "/")
            with open(path, "rb") as fh:
                data = fh.read()
            if data[:4] == b"TZif":
                entries.append((name.encode(), data))
    entries.sort()
    return entries


def main():
    here = os.path.dirname(os.path.abspath(__file__))
    ap = argparse.ArgumentParser()
    g = ap.add_mutually_exclusive_group(required=True)
    g.add_argument("--tag")
    g.add_argument("--source")
    g.add_argument("--zi")
    ap.add_argument("--version")
    ap.add_argument("--form", choices=["rearguard", "main"], default="rearguard")
    ap.add_argument("--out", default=os.path.join(here, "..", "data", "tzdata.bin"))
    args = ap.parse_args()
    work = tempfile.mkdtemp()
    try:
        compiled = os.path.join(work, "zoneinfo")
        version = args.version
        if args.zi:
            if version is None:
                with open(args.zi) as fh:
                    first = fh.readline()
                if not first.startswith("# version "):
                    sys.exit("no '# version' line in " + args.zi + "; give --version")
                version = first.split()[2]
            zic([os.path.abspath(args.zi)], compiled)
        else:
            source = args.source
            if args.tag:
                source = os.path.join(work, "tz")
                subprocess.run(["git", "-c", "advice.detachedHead=false", "clone", "--quiet", "--depth", "1", "--branch", args.tag,
                                "https://github.com/eggert/tz", source], check=True)
                version = version or args.tag
            if version is None:
                with open(os.path.join(source, "version")) as fh:
                    version = fh.read().strip()
            # The release's own zic: an older one can compile newer data wrongly (the system's zic of 2026e put
            # America/Ojinaga's change of 2022 a week late and Asia/Gaza's predicted changes after 2073 elsewhere).
            subprocess.run(["make", "-s", "CFLAGS=-O1", "zic"], check=True, cwd=source)
            own = os.path.join(os.path.abspath(source), "zic")
            if args.form == "rearguard":
                # The Makefile's rearguard.zi: negative DST (Europe/Dublin's winter, Africa/Casablanca's Ramadan)
                # written as positive, as Jiff's bundled database (jiff-tzdb) has it.
                subprocess.run(["make", "-s", "rearguard.zi"], check=True, cwd=source)
                zic(["rearguard.zi"], compiled, cwd=source, zic_bin=own)
            else:
                zic(REGIONS, compiled, cwd=source, zic_bin=own)
        if len(version.encode()) > 8:
            sys.exit("a version longer than 8 bytes: " + version)
        entries = collect(compiled)
        out = bytearray(b"TZDB" + version.encode().ljust(8, b"\0") + struct.pack("<I", len(entries)))
        for name, data in entries:
            out += struct.pack("<I", len(name)) + name + struct.pack("<I", len(data)) + data
        os.makedirs(os.path.dirname(os.path.abspath(args.out)), exist_ok=True)
        with open(args.out, "wb") as fh:
            fh.write(out)
        print(f"{args.out}: {version}, {len(entries)} names, {len(out)} bytes")
    finally:
        shutil.rmtree(work)


if __name__ == "__main__":
    main()
