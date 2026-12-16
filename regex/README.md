# regex

Regular expressions in the common syntax of Rust's [regex](https://github.com/rust-lang/regex) crate, matched in
linear time: a Pike VM that runs every thread of the pattern side by side, one step per character, so no pattern and
no text can make it backtrack. Matching is UTF-8 aware (`.` and `[^a]` take a whole character), offsets are bytes. It
has no dependencies and no C. Its design is CeeSafe's ADR 0369
(`spec/decisions/0369-regular-expressions.md` in CeeSafe/CeeSafe).

```ceesafe
import regex.Regex;

let date = Regex.compile("(?P<year>\\d{4})-(?P<month>\\d{2})")?;   // Result<Regex, RegexError>
date.isMatch(text)?;                                 // Result<bool, AllocError>
match (date.find(text)?) {                           // Match<r>?: start, end (bytes) and text
    Some(m) => { use(m.text); }
    null => {}
}
var all = date.findAll(text)?;                       // Matches<r>: for (m in all) { … }
match (date.captures(text)?) {                       // Captures<r>?
    Some(c) => { let year = c.name("year"); let month = c.get(2); }   // Match<r>?: null if the group took no part
    null => {}
}
let shown = date.replaceAll(text, "$month/${year}")?;   // String; replace does the first match only
for (piece in Regex.compile(",\\s*")?.split(text)?) { … }
let literal = Regex.escape("1+1=2")?;                // "1\+1=2"
```

The matches borrow the text (`StringView<r>`), not the `Regex`: a `Regex` holds its compiled program in an `Arc`, so
`clone` is cheap and it can be shared by threads (`Thread.spawn(move () => other.isMatch(t)!)`).

## API

- `Regex.compile(pattern) -> Result<Regex, RegexError>`. `RegexError` has a `kind` (`RegexErrorKind`, with
  `message()`) and the byte `offset` in the pattern where the problem is; `describe(out)` writes `unclosed group at
  offset 1`. Running out of memory while compiling is `OutOfMemory`.
- `isMatch(text)`, `find(text)`, `findAt(text, start)`, `findAll(text)`, `captures(text)`, `capturesAt(text, start)`,
  `capturesAll(text)` (a `Vector<Captures<r>>`), `replace`, `replaceAll`, `split(text)`. Each search allocates its
  working memory once, when it starts, and returns `Result<…, AllocError>`; the iterators then allocate nothing a
  match. `findAt` and `capturesAt` look at the text before `start` (`\b`, `^` and `(?m)^` see it), as Rust's
  `find_at` does; a `start` past the end gives null, one inside a character panics.
- `captureCount()` (group 0 included), `groupIndex(name)`, `groupName(index)`, `pattern()`.
- `Captures.get(index)`, `name(name)`, `length()`, `expand(replacement, out)`. A repeated group keeps its last
  repetition, as in Rust.
- Replacement text: `$1`, `$name` (the longest run of letters, digits and `_`), `${name}` or `${1}`, and `$$` for a
  dollar. A group that does not exist or took no part becomes empty, as in Rust: write `${1}a`, not `$1a`, which is
  the group called `1a`.

## Syntax

- Literals; any character as itself, UTF-8 included. `.` is any character but `\n` (`(?s)`: any).
- Classes: `[abc]`, `[a-z]`, `[^…]`, with `\d \w \s` and their negations inside, `[]a]` and `[^]a]` for a `]`, `-`
  first or last as itself, and the POSIX classes `[[:alpha:]]` `[[:^digit:]]` (alnum alpha ascii blank cntrl digit
  graph lower print punct space upper word xdigit).
- `\d \D \w \W \s \S` are **ASCII**: `[0-9]`, `[0-9A-Za-z_]`, `[\t\n\v\f\r ]`, as Rust's `(?-u)` forms. `\b \B` are
  ASCII word boundaries. Rust makes these Unicode by default.
- Anchors: `^` and `$` are the start and end of the text (`\A` and `\z` too); with `(?m)` they are also the start and
  end of each line (`\n`). `$` does not match before a final `\n`, as in Rust (unlike Python's and PCRE's `$`).
- Alternation `a|b`; groups `( )`, `(?: )`, named `(?P<name> )` and `(?<name> )`; names are `[_A-Za-z][_A-Za-z0-9]*`
  and must be unique.
- Repetition `* + ? {n} {n,} {n,m}`, each with a lazy form (`*?`, `{2,5}?`). A repetition of a repetition (`a**`) is
  refused.
- Flags `(?i)` case-insensitive, `(?m)` multi-line, `(?s)` dot matches `\n`, `(?U)` swaps greedy and lazy; turned
  off with `-` (`(?i-s)`), for the rest of the group, or for a group alone (`(?i:a)b`).
- Escapes: `\n \t \r \f \v \a`, `\x7F`, `\x{10FFFF}`, `é`, `\u{E9}`, `\U0001F600`, and any ASCII punctuation or
  space escaped as itself (`\.`, `\-`, `\ `).
- Case-insensitive matching uses simple Unicode case folding for ASCII, Latin-1, Latin Extended-A, Latin Extended
  Additional, Greek (final sigma, accented and archaic letters included) and Cyrillic, with the odd ones `ſ`/`s`,
  `K` (Kelvin) /`k`, `Å` (Angstrom) /`å` and `µ`/`μ`. Other scripts compare exactly. `\d \w \s` stay ASCII under
  `(?i)` (so `(?i)\w` does not match the Kelvin sign, which Rust's ASCII `\w` does not either).

Matching is leftmost-first, as in Rust, Perl and Python: of the matches that start leftmost, the one the pattern
prefers (the first alternative, the greedy or lazy choice). One match follows another where it ended, and an empty
match where the last one ended is skipped: `a*` in `baaab` gives 0..0, 1..4, 5..5, as in Rust.

## Left out

- Look-around `(?= )` `(?! )` `(?<= )` `(?<! )` and backreferences `\1`: refused with their own error kinds
  (`UnsupportedLookAround`, `UnsupportedBackreference`). They cannot be matched in linear time, and Rust leaves them
  out too.
- Unicode classes `\p{L}` `\pN` (`UnsupportedUnicodeClass`), and the Unicode meaning of `\d \w \s \b`.
- Nested classes and set operations `[a[b]]` `[a&&b]` `[a--b]` `[a~~b]` (`UnsupportedClassSyntax`).
- The flags `x` (verbose), `u` and `R` (CRLF), and `\<` `\>` `\b{start}`-style boundaries.
- Full case folding (`ß` and `SS`) and folding outside the scripts above.
- A DFA or literal prefilter: every search runs the VM. On a 1 MB text a literal takes about 25 ms, `\b\w+\b` about
  60 ms (a native build from ceesafec 0.95.100 on Linux): slower than Rust's crate, which has DFAs and
  prefilters, but linear.
- One quirk of Rust's crate is not copied: groups inside a `{0}` repetition keep their numbers (Rust drops trailing
  ones).

**Limits.** 128 nested groups (`NestingTooDeep`), a count of at most 100000 in `{n,m}` (`RepetitionCountTooLarge`)
and 100000 instructions once repetitions are written out (`PatternTooLarge`: `(a{1000}){1000}` is refused). The
parser and compiler recurse once a level, so the nesting limit bounds their stack; the VM keeps its stack on the
heap. A search's memory is two
sets of the program's states with a row of group positions each.

## Tests

`ceesafec test` runs 25 tests:

- **A table of 300 cases** (`tests/cases.txt`) of matches with their groups, replacements, splits and refused
  patterns. `tools/gen_cases.py` writes it with Python's `re` as the oracle (with `re.ASCII`, `$` as `\Z` and Rust's
  rule for successive matches), plus hand-written lines for what Python does differently (`(a*)*b`, `(?U)`, `\z`,
  POSIX classes) and patterns refused here that Python or Rust take. Each match line is also checked through
  `findAll`, `isMatch` and `find`.
- **Rust's crate agrees**: `tools/rust-oracle` runs the same table against `regex` 1.x (`cargo run --release --
  ../../tests/cases.txt`): 300 cases, none differ. `tools/fuzz/run.sh SEED COUNT` compares random patterns and texts
  with Rust's crate; about 200000 cases from two generators found no difference beyond the refusals listed above.
- **Linear time**: the VM counts the states it visits, and the tests require at most (length + 1) × states for
  `(a*)*b`, `(a+)+b`, `(a|aa)*b`, `(a?){50}a{50}b`, `(.*)*b` on 10000 `a`s, unanchored searches on 20000, and an
  e-mail-like pattern on a long text.
- **The API by hand**: byte offsets in UTF-8, `findAt`'s view of the text before, groups by index and name, the last
  repetition, route constraints and CORS origin patterns, replacement and splitting, `escape`, clones, flags and
  folding (Kelvin, long s, final sigma), every error kind and its offset, 128 nested groups, a `Regex` in another
  thread.

All pass natively and with `ceesafec test --interp` (about 8 minutes: the table and the 10000-character linear
tests are slow in the interpreter). `ceesafec test --sweep alloc` finds no failure: no panic, crash or leak at any
failed allocation.
