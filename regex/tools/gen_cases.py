#!/usr/bin/env python3
"""Writes tests/cases.txt: the expected results of the cases below, computed with Python's `re` as the oracle.

Run it from the package's directory (`python3 tools/gen_cases.py`); the tests (tests/table_tests.cee) read the file
with `embedText`. Python's `re` and Rust's `regex` agree on what these cases match where the patterns are written in
their common syntax; where the two differ, this script makes Python do what Rust does:

- A pattern is translated: `(?<name>` to `(?P<name>`, `\\z` to `\\Z`, `\\x{…}` to `\\U…`, and `$` outside a class to
  `\\Z` unless the pattern turns on `m` (Python's `$` also matches before a newline at the end; Rust's does not).
- `\\d`, `\\w`, `\\s` and `\\b` are ASCII in this package, so Python gets `re.ASCII` (except for the cases marked as
  Unicode case folding, which use none of them).
- Successive matches follow Rust's rule, not Python's: after a match, the search goes on where it ended, and an empty
  match where the last one ended is skipped (Python 3.7+ reports it). `finditer`, `sub` and `split` are rebuilt on
  `Pattern.search(text, pos)`, which sees the text before `pos` as Rust's searches do.
- Offsets are bytes of UTF-8, as the package reports them, not Python's code points.

Python's backtracking and Rust's automata also give different groups for a repeated group that can match the empty
text (`(a*)*b`); those cases are in RUST_ONLY with their results written out, as Rust's `regex` 1.x gives them.
tools/rust-oracle checks every line of the file, these included, against Rust's `regex`.

Line format (fields separated by a tab; `%t`, `%n`, `%r`, `%xHH` and `%%` inside a field):
  M  pattern  text  matches       every match: its groups as `start-end` or `_`, joined by `,`; matches joined by
                                  `;`; `none` for no match
  R  pattern  text  replacement  replaceAll's result  replace's result
  S  pattern  text  count  piece…
  E  pattern                      must not compile
  X  pattern                      must not compile here, though Rust's `regex` reads it
"""

import re
import sys

# (pattern, [texts]): every match of the pattern in each text, with its groups.
MATCHES = [
    # literals
    ("a", ["", "a", "b", "bab", "aaa"]),
    ("abc", ["abc", "xabcx", "ab", "abcabc", "aabcc"]),
    ("héllo", ["héllo", "hello", "xhéllo"]),
    ("日本", ["日本語", "本日本", "日"]),
    ("😀+", ["a😀😀b", "😀"]),
    (r"\x41\x{1F600}\u00e9", ["A😀é", "a😀é"]),
    (r"\n\t\r\f\v\a", ["\n\t\r\f\v\a"]),
    (r"\.\+\*\?\(\)\|\[\]\{\}\^\$\\\-\/\#\&\~", [".+*?()|[]{}^$\\-/#&~"]),
    (r"a\ b", ["a b"]),
    # the empty pattern and empty branches
    ("", ["", "ab", "日"]),
    ("a|", ["ab", "b", ""]),
    ("|a", ["ab"]),
    ("()", ["xy"]),
    # .
    (".", ["", "a", "\n", "a\nb", "é日😀"]),
    ("a.c", ["abc", "a\nc", "a日c", "ac"]),
    ("(?s)a.c", ["a\nc", "abc"]),
    ("(?s:.)\n.", ["\n\na", "x\n\n"]),
    # classes
    ("[abc]", ["xbz", "", "cab"]),
    ("[a-c]+", ["xaabbccdd", "abcabc"]),
    ("[^a-c]+", ["abcxyzabc", "日本a"]),
    ("[a-cx-z0-2]+", ["--ab01yz3c--"]),
    ("[]a]+", ["a]]a["]),
    ("[^]a]+", ["a]xy]"]),
    ("[a-]+", ["-a-b"]),
    ("[-a]+", ["-a-b"]),
    (r"[\]\[\\\-^]+", ["x][\\-^y"]),
    ("[.*+?]+", ["a.*+?b"]),
    ("[é-ë]+", ["eéêëì"]),
    ("[^\n]+", ["ab\ncd"]),
    (r"[\x00-\x1F]+", ["a\x01\x02b"]),
    (r"[\u{1F600}-\u{1F64F}]+", ["a😀😃b"]),
    ("[a-zA-Z_][a-zA-Z0-9_]*", ["  _foo1 = bar2"]),
    # Perl classes (ASCII)
    (r"\d+", ["abc123def4", "٣", ""]),
    (r"\D+", ["ab12cd"]),
    (r"\w+", ["hello_world 42 é"]),
    (r"\W+", ["a, b!c"]),
    (r"\s+", ["a \t\n\r\f\vb"]),
    (r"\S+", ["  ab  cd "]),
    (r"[\d\s]+", ["a1 2b"]),
    (r"[^\d\s]+", ["a1 2bc"]),
    (r"[\w-]+", ["foo-bar baz"]),
    (r"[^\W\d]+", ["ab12cd_"]),
    # anchors
    ("^a", ["a", "ba", "aa", "\na"]),
    ("a$", ["a", "ab", "aa", "a\nb"]),
    ("^$", ["", "a"]),
    ("^", ["", "abc"]),
    ("$", ["", "abc"]),
    ("^abc$", ["abc", "abcd", "xabc"]),
    (r"\Aab\z", ["ab", "abab"]),
    ("(?m)^a", ["a\na\nba"]),
    ("(?m)a$", ["a\nba\nab"]),
    ("(?m)^$", ["", "\n", "a\n\nb"]),
    ("(?m)^", ["a\nb\n"]),
    ("(?m)$", ["a\nb\n"]),
    ("(?m)^[a-z]+$", ["one\ntwo2\nthree"]),
    (r"(?m)\Aa", ["a\na"]),
    (r"(?m)a\z", ["a\na"]),
    # word boundaries
    (r"\bfoo\b", ["foo", "foobar", "a foo b", "_foo", "foo."]),
    (r"\b", ["ab cd", ""]),
    (r"\B", ["ab cd"]),
    (r"\Bo\B", ["foo bob o"]),
    (r"\b\w+\b", ["it's a dog-eat-dog"]),
    (r"\bé", ["é aé"]),
    # alternation: leftmost-first, not longest
    ("a|ab", ["ab"]),
    ("ab|a", ["ab"]),
    ("cat|dog|bird", ["a dog and a cat", "birds"]),
    ("(a|ab)(c|bcd)(d*)", ["abcd"]),
    ("samwise|sam", ["samwise"]),
    ("sam|samwise", ["samwise"]),
    ("a(b|c|)d", ["abd ad acd aed"]),
    ("x(?:y|z)+", ["xyzzyx"]),
    # groups
    ("(a)(b)(c)", ["abc"]),
    ("(a(b(c)))", ["abc"]),
    ("(a)|(b)", ["ab"]),
    ("(a)?b", ["b", "ab"]),
    ("(a)*", ["aaa", "b"]),
    ("(ab)+", ["ababab"]),
    ("(a|b)*c", ["abac"]),
    ("((a)|b)+", ["ab"]),
    ("(?:a(b))+", ["abab"]),
    ("(?P<year>\\d{4})-(?P<month>\\d{2})", ["on 2026-12-16 and 1999-01-31"]),
    ("(?<word>[a-z]+)(?<num>\\d*)", ["abc12 de"]),
    ("(\\w+)@(\\w+)\\.com", ["mail ann@example.com, bob@test.com"]),
    # greedy and lazy quantifiers
    ("a*", ["", "aaa", "baaab", "b"]),
    ("a+", ["baaab", ""]),
    ("a?", ["aab"]),
    ("a*?", ["aa"]),
    ("a+?", ["aaa"]),
    ("a??", ["aa"]),
    ("a*b", ["aaab", "b", "aaa"]),
    ("a*?b", ["aaab"]),
    ("<.*>", ["<a><b>"]),
    ("<.*?>", ["<a><b>"]),
    ("<.+?>", ["<><ab>"]),
    ("(a+)(a*)", ["aaaa"]),
    ("(a+?)(a*)", ["aaaa"]),
    ("(a*?)(a*?)b", ["aab"]),
    ("(a|b)*?c", ["abc"]),
    # counted repetition
    ("a{3}", ["aa", "aaa", "aaaaaaa"]),
    ("a{2,}", ["a", "aa", "aaaaa"]),
    ("a{2,3}", ["aaaaaaa"]),
    ("a{2,3}?", ["aaaaaaa"]),
    ("a{0}", ["a"]),
    ("a{0,1}", ["aa"]),
    ("(ab){2}", ["ababab"]),
    ("(a|b){2,3}", ["abbab"]),
    ("[0-9]{3}-[0-9]{4}", ["call 555-1234 now", "55-12345"]),
    ("x{1,3}?y", ["xxxy"]),
    ("(?:ab){1,2}?c", ["ababc"]),
    # case-insensitive
    ("(?i)abc", ["ABC", "aBc", "xAbCx"]),
    ("(?i)[a-c]+", ["xABCabcd"]),
    ("(?i)[^a]+", ["bAac"]),
    ("a(?i:b)c", ["aBc", "ABc", "abC"]),
    ("(?i)a(?-i:b)c", ["AbC", "ABC"]),
    ("(?i)hello world", ["HELLO WORLD"]),
    ("(?im)^abc$", ["x\nABC\ny"]),
    # several flags
    ("(?ms)^a.b$", ["a\nb", "x\na\nb\n"]),
    ("(?s:a.)(?m:^b)", ["a\nb"]),
    # matches next to each other, empty ones
    ("", ["abc"]),
    ("a*", ["aaa"]),
    ("b*", ["abab"]),
    ("(?:)", ["日本"]),
    ("x*", ["日x本"]),
    ("a|b*", ["abba"]),
    (r"\b|a", ["a a"]),
    # longer texts
    (r"[a-z]+@[a-z]+\.[a-z]{2,}", ["contact: alice@example.org; bob@mail.co, x@y.z"]),
    (r"(\d+)\.(\d+)\.(\d+)", ["version 1.2.3 and 10.20.30"]),
    (r"^/users/(\d+)/posts/([a-z-]+)$", ["/users/42/posts/hello-world", "/users/x/posts/y"]),
    (r"^https?://([a-z0-9.-]+)(:\d+)?$", ["https://example.com", "http://a.b:8080", "ftp://x"]),
]

# Unicode case folding: no ASCII flag, and none of \d \w \s \b.
FOLDING = [
    ("(?i)é", ["É", "é", "e"]),
    ("(?i)straße", ["STRAßE", "STRASSE"]),
    ("(?i)σ", ["Σ", "ς", "σ"]),
    ("(?i)привет", ["ПРИВЕТ", "Привет"]),
    ("(?i)k", ["K", "k", "\u212a"]),
    ("(?i)[à-ö]+", ["ÀÉÖ"]),
    ("(?i)ā", ["Ā", "ā", "a"]),
    ("(?i)ÿ", ["Ÿ"]),
]

# (pattern, text, replacement): replaceAll and replace.
REPLACEMENTS = [
    ("a", "banana", "o"),
    ("a", "xyz", "o"),
    ("(\\w+) (\\w+)", "hello world foo bar", "$2 $1"),
    ("(?P<first>\\w+)\\s+(?P<last>\\w+)", "Ada Lovelace", "${last}, ${first}"),
    ("(\\d+)", "a1b22c333", "<$1>"),
    ("(\\d+)", "a1b22", "${1}0"),
    ("(\\d+)", "a1", "$1a"),  # `$1a` is the group called "1a", which does not exist
    ("(\\d+)", "a1", "$$1"),
    ("(\\d+)", "a1", "$"),
    ("(\\d+)", "a1", "${"),
    ("(\\d+)", "a1", "$9"),
    ("x*", "abc", "-"),
    ("", "abc", "-"),
    ("a|(b)", "ab", "[$1]"),
    ("\\s+", "  a  b  ", " "),
    ("日", "日本日", "月"),
    ("[aeiou]", "education", ""),
]

# (pattern, text): the pieces of split.
SPLITS = [
    (",", "a,b,,c"),
    (",", ""),
    (",", ","),
    (",", "abc"),
    ("\\s*,\\s*", "a , b,c ,d"),
    ("", "abc"),
    ("x*", "axbc"),
    ("\\d", "a1b2c3"),
    ("-", "日-本-語"),
]

# Patterns that both refuse.
ERRORS = [
    "(", ")", "a)", "(a", "[a", "[z-a]", "*", "+a", "?", "a|*", "(*)", "a{2,1}", "[", "\\",
    "(?P<1a>x)", "(?P<n>a)(?P<n>b)", "(?P=n)", "(?P<>a)",
]

# Patterns Rust refuses and Python reads: look-around and backreferences, which need backtracking.
RUST_REFUSES = ["(?<=a)b", "(?=a)", "(?!a)", "(?<!a)b", "(a)\\1"]

# Patterns this package refuses and Rust reads (`X` lines): a quantifier after a quantifier (Python refuses it too),
# Unicode classes, nested classes and set operations, verbose mode, `\<`, and counts above 100000.
NOT_HERE = ["a**", "a{1}{0}", "\\p{L}", "[a[b]]", "[a&&b]", "(?x)a", "\\<", "x{100001}"]

# Cases Python's backtracking answers otherwise: the groups Rust's `regex` 1.x gives.
RUST_ONLY = [
    "M\t(a*)*b\taab\t0-3,0-2",
    "M\t(a*)+b\taab\t0-3,0-2",
    "M\t(a|)*b\taab\t0-3,1-2",
    "M\t(a?)*\taa\t0-2,1-2",
    "M\t(a??)*\ta b\t0-0,0-0;1-1,1-1;2-2,2-2;3-3,3-3",
    "M\t( |[a-z]??)*\ta b\t0-0,0-0;1-3,2-3",
    "M\t\\b{2}x\tx\t0-1",
    "M\t(?i)[^\\W]+\tkK é\t0-2",
    "M\ta(?i)b\taB AB ab\t0-2;6-8",
    "M\t(?U)a+\taaa\t0-1;1-2;2-3",
    "M\t(?U)a+?\taaa\t0-3",
    "M\t[[:alpha:]]+\tab1cd\t0-2;3-5",
    "M\t[[:^digit:][:space:]]+\tab1 cd\t0-2;3-6",
    "M\t(?i)[[:upper:]]+\taBc1\t0-3",
    "M\t[[:xdigit:]]+\tfoo0x1aFg\t0-1;3-4;5-8",
    "M\ta$\ta\\n\tnone".replace("\\n", "%n"),
    "M\t\\x{e9}\\u{E9}\\U000000e9\téééx\t0-6",
    "E\ta{,3}",
    "E\ta{",
    "E\tx{a}",
    "E\t\\q",
]


def escape_field(s):
    out = []
    for ch in s:
        if ch == "%":
            out.append("%%")
        elif ch == "\t":
            out.append("%t")
        elif ch == "\n":
            out.append("%n")
        elif ch == "\r":
            out.append("%r")
        elif ord(ch) < 0x20 or ord(ch) == 0x7F:
            out.append("%%x%02X" % ord(ch))
        else:
            out.append(ch)
    return "".join(out)


def to_python(pattern):
    """The pattern in Python's syntax, as Rust means it."""
    multiline = re.search(r"\(\?[a-zA-Z-]*m", pattern) is not None
    out = []
    i = 0
    in_class = False
    while i < len(pattern):
        c = pattern[i]
        if c == "\\" and i + 1 < len(pattern):
            n = pattern[i + 1]
            if n == "z":
                out.append(r"\Z")
                i += 2
                continue
            if n in "xuU" and i + 2 < len(pattern) and pattern[i + 2] == "{":
                close = pattern.index("}", i)
                out.append("\\U%08x" % int(pattern[i + 3:close], 16))
                i = close + 1
                continue
            out.append(pattern[i:i + 2])
            i += 2
            continue
        if in_class:
            if c == "]" and not (out and out[-1] in ("[", "[^")):
                in_class = False
            out.append(c)
        elif c == "[":
            in_class = True
            if pattern[i + 1:i + 2] == "^":
                out.append("[^")
                i += 2
                continue
            out.append("[")
        elif c == "$" and not multiline:
            out.append(r"\Z")
        elif pattern.startswith("(?<", i) and pattern[i + 3:i + 4] not in ("=", "!"):
            out.append("(?P<")
            i += 3
            continue
        else:
            out.append(c)
        i += 1
    return "".join(out)


def byte_offsets(text):
    offsets = [0]
    for ch in text:
        offsets.append(offsets[-1] + len(ch.encode("utf-8")))
    return offsets


def rust_matches(rx, text):
    """The matches one after another, by Rust's rule."""
    pos = 0
    last_end = None
    while pos <= len(text):
        m = rx.search(text, pos)
        if m is None:
            return
        if m.start() == m.end() and m.end() == last_end:
            pos += 1
            continue
        yield m
        last_end = m.end()
        pos = m.end()


def spans(m, offsets):
    groups = []
    for g in range(rx_groups(m) + 1):
        s, e = m.span(g)
        groups.append("_" if s < 0 else "%d-%d" % (offsets[s], offsets[e]))
    return ",".join(groups)


def rx_groups(m):
    return m.re.groups


def expand(m, replacement):
    """Rust's expansion of `$1`, `${name}` and `$$`."""
    out = []
    i = 0
    names = m.re.groupindex
    while i < len(replacement):
        c = replacement[i]
        if c != "$":
            out.append(c)
            i += 1
            continue
        if replacement[i + 1:i + 2] == "$":
            out.append("$")
            i += 2
            continue
        name = ""
        after = i + 1
        if replacement[i + 1:i + 2] == "{":
            close = replacement.find("}", i + 2)
            if close >= 0:
                name = replacement[i + 2:close]
                after = close + 1
        else:
            j = i + 1
            while j < len(replacement) and (replacement[j].isascii() and (replacement[j].isalnum() or replacement[j] == "_")):
                j += 1
            name = replacement[i + 1:j]
            after = j
        if not name:
            out.append("$")
            i += 1
            continue
        index = int(name) if name.isdigit() else names.get(name)
        if index is not None and index <= m.re.groups and m.group(index) is not None:
            out.append(m.group(index))
        i = after
    return "".join(out)


def replace(rx, text, replacement, limit):
    out = []
    last = 0
    for count, m in enumerate(rust_matches(rx, text)):
        if limit and count >= limit:
            break
        out.append(text[last:m.start()])
        out.append(expand(m, replacement))
        last = m.end()
    out.append(text[last:])
    return "".join(out)


def split(rx, text):
    pieces = []
    last = 0
    for m in rust_matches(rx, text):
        pieces.append(text[last:m.start()])
        last = m.end()
    pieces.append(text[last:])
    return pieces


def compile_py(pattern, ascii_flag=True):
    return re.compile(to_python(pattern), re.ASCII if ascii_flag else 0)


def main():
    lines = []
    for table, ascii_flag in ((MATCHES, True), (FOLDING, False)):
        for pattern, texts in table:
            rx = compile_py(pattern, ascii_flag)
            for text in texts:
                offsets = byte_offsets(text)
                found = [spans(m, offsets) for m in rust_matches(rx, text)]
                lines.append("\t".join(["M", escape_field(pattern), escape_field(text), ";".join(found) or "none"]))
    for pattern, text, replacement in REPLACEMENTS:
        rx = compile_py(pattern)
        lines.append("\t".join(["R", escape_field(pattern), escape_field(text), escape_field(replacement),
                                escape_field(replace(rx, text, replacement, 0)),
                                escape_field(replace(rx, text, replacement, 1))]))
    for pattern, text in SPLITS:
        rx = compile_py(pattern)
        pieces = split(rx, text)
        lines.append("\t".join(["S", escape_field(pattern), escape_field(text), str(len(pieces))]
                               + [escape_field(p) for p in pieces]))
    for pattern in ERRORS:
        try:
            compile_py(pattern)
        except re.error:
            lines.append("E\t" + escape_field(pattern))
            continue
        sys.exit("Python compiles %r" % pattern)
    for pattern in RUST_REFUSES:
        lines.append("E\t" + escape_field(pattern))
    for pattern in NOT_HERE:
        lines.append("X\t" + escape_field(pattern))
    lines.extend(RUST_ONLY)
    with open("tests/cases.txt", "w", encoding="utf-8") as f:
        f.write("# Generated by tools/gen_cases.py: do not edit.\n")
        f.write("\n".join(lines) + "\n")
    print("%d cases" % len(lines))


if __name__ == "__main__":
    main()
