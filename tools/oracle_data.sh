#!/bin/sh
# Fetches the conformance files and runs the oracles whose output the tests read from each package's out/, then
# runs those packages' tests with CEESAFELIBS_REQUIRE_ORACLE=1, so that a file still missing fails instead of being
# skipped. ADR 0409 Q4: the data is fetched where the tests run (as CI would), never committed.
#
#     tools/oracle_data.sh [package ...]      # default: sigv4 idna url validate time tzdata
#
# Needs git, curl, python3 (with venv), node with npm, and cargo; the network reaches GitHub, crates.io, PyPI
# and npm. Downloads go to
# out/oracle-data/ at the repository's root (ignored by git). CEESAFEC names the compiler (default ceesafec);
# time and tzdata need one with ADR 0390 (lib/core's civil types), named by CEESAFEC_0390 (default $CEESAFEC).
# Generators that also write committed files (idna's src/tables.cee, validate's src/mime_db.cee) must leave them unchanged: the script fails if
# git shows a change under a package's src/.
set -eu

ROOT=$(cd "$(dirname "$0")/.." && pwd)
WORK="$ROOT/out/oracle-data"
CEESAFEC=${CEESAFEC:-ceesafec}
CEESAFEC_0390=${CEESAFEC_0390:-$CEESAFEC}
TESTFLAGS=${TESTFLAGS:---cc clang --cflag -O0 --jobs 2}
mkdir -p "$WORK"

# Pinned sources.
UNICODETOOLS_COMMIT=2e3bb5013860aca6f16e24e29a46bcdd46327d28   # Unicode 17.0.0's UCD and IDNA files
URL_CRATE=2.5.9                                                 # its tests/ hold WPT's urltestdata.json, setters
BOTOCORE=1.45.3
MIME_TYPES=3.0.2                                                # over mime-db 1.54.0
MIME_DB=1.54.0

crate() { # name version -> $WORK/name-version
    if [ ! -d "$WORK/$1-$2" ]; then
        curl -fsSL "https://crates.io/api/v1/crates/$1/$2/download" -o "$WORK/$1-$2.crate"
        tar -xzf "$WORK/$1-$2.crate" -C "$WORK"
    fi
}

venv() { # a venv with botocore, for sigv4's oracle
    if [ ! -x "$WORK/venv/bin/python" ]; then
        python3 -m venv "$WORK/venv"
        PIP_DISABLE_PIP_VERSION_CHECK=1 "$WORK/venv/bin/pip" install -q "botocore==$BOTOCORE"
    fi
}

gen_idna() {
    ut="$WORK/unicodetools"
    if [ ! -d "$ut" ]; then
        git clone -q --filter=blob:none --no-checkout https://github.com/unicode-org/unicodetools "$ut"
        git -C "$ut" sparse-checkout set --no-cone /unicodetools/data/idna/17.0.0/ \
            /unicodetools/data/ucd/17.0.0/UnicodeData.txt /unicodetools/data/ucd/17.0.0/DerivedNormalizationProps.txt \
            /unicodetools/data/ucd/17.0.0/NormalizationTest.txt /unicodetools/data/ucd/17.0.0/extracted/DerivedBidiClass.txt \
            /unicodetools/data/ucd/17.0.0/extracted/DerivedJoiningType.txt
        git -C "$ut" checkout -q "$UNICODETOOLS_COMMIT"
    fi
    python3 -I "$ROOT/idna/tools/gen_idna.py" --ucd "$ut/unicodetools/data/ucd/17.0.0" \
        --idna "$ut/unicodetools/data/idna/17.0.0"
}

gen_url() {
    crate url "$URL_CRATE"
    python3 -I "$ROOT/url/tools/wpt.py" "$WORK/url-$URL_CRATE/tests"
}

gen_sigv4() {
    venv
    mkdir -p "$ROOT/sigv4/out"
    "$WORK/venv/bin/python" -I "$ROOT/sigv4/tools/oracle/sign.py" 600 > "$ROOT/sigv4/out/vectors.txt"
}

gen_validate() {
    if [ ! -d "$WORK/node/node_modules/mime-types" ]; then
        mkdir -p "$WORK/node"
        (cd "$WORK/node" && npm install --silent --no-save --prefix . "mime-types@$MIME_TYPES" "mime-db@$MIME_DB")
    fi
    python3 -I "$ROOT/validate/tools/gen_mime_db.py" "$WORK/node/node_modules/mime-db/db.json"
    mkdir -p "$ROOT/validate/out"
    NODE_PATH="$WORK/node/node_modules" node "$ROOT/validate/tools/oracle/mime_types.js" > "$ROOT/validate/out/mime_types.txt"
    (cd "$ROOT/validate/tools/oracle" && CARGO_TARGET_DIR="$WORK/validate-target" \
        cargo run -q --release -j 2 --bin sniff -- "$ROOT/validate/out/sniff.txt")
}

gen_time() { # Jiff 0.2.46 over the system's tz database, and over jiff-tzdb's for tzdata's test
    (cd "$ROOT/time/tools/oracle" && CARGO_TARGET_DIR="$WORK/time-target" cargo build -q --release -j 2)
    mkdir -p "$ROOT/time/out/oracle"
    "$WORK/time-target/release/time-oracle" "$ROOT/time/out/oracle"
}

gen_tzdata() { # its committed data/tzdata.bin is checked against time's out/oracle/bundled.txt
    [ -f "$ROOT/time/out/oracle/bundled.txt" ] || gen_time
}

packages=${*:-sigv4 idna url validate time tzdata}
for p in $packages; do
    echo "== $p: fetching and generating"
    "gen_$p"
done
if [ -n "$(git -C "$ROOT" status --porcelain -- '*/src/*')" ]; then
    git -C "$ROOT" status --short -- '*/src/*'
    echo "a generator changed a committed file" >&2
    exit 1
fi
for p in $packages; do
    echo "== $p: tests"
    compiler=$CEESAFEC
    case $p in time | tzdata) compiler=$CEESAFEC_0390 ;; esac
    # shellcheck disable=SC2086
    (cd "$ROOT/$p" && CEESAFELIBS_REQUIRE_ORACLE=1 "$compiler" test $TESTFLAGS)
done
