#!/bin/sh
# Differential fuzzing against Rust's regex crate.
# usage: tools/fuzz/run.sh SEED COUNT [LINES]   (GEN=gen2.py for the second generator)
# Builds both harnesses on first use; prints the cases whose results differ.
set -e
here=$(cd "$(dirname "$0")" && pwd)
work=${TMPDIR:-/tmp}/regex-fuzz
mkdir -p "$work"
(cd "$here" && ceesafec build >/dev/null)
(cd "$here/rust" && cargo build --release --quiet --target-dir "$work/target")
python3 "$here/${GEN:-gen.py}" "$1" "$2" > "$work/in.txt"
"$here/out/regexfuzz" "$work/in.txt" | sed 's/%n$//' > "$work/ours.txt"
"$work/target/release/regex-fuzz-rust" "$work/in.txt" > "$work/rust.txt"
paste -d'\n' "$work/in.txt" "$work/ours.txt" "$work/rust.txt" | awk 'NR%3==1{p=$0} NR%3==2{o=$0} NR%3==0{ if (o!=$0) {print p; print "  ours: " o; print "  rust: " $0; n++} } END{print n+0, "differ"}' | tail -"${3:-30}"
