# inflect

English plurals and singulars of nouns, as Laravel's `Str::plural` and `Str::singular` give them: irregular words
(`person`/`people`), uncountable words (`sheep`, `information`), and suffix rules (`category`/`categories`,
`analysis`/`analyses`), with the word's case kept (`Person` → `People`, `PERSON` → `PEOPLE`). Its design is CeeSafe's
ADR 0411 (`spec/decisions/0411-english-plurals.md` in CeeSafe/CeeSafe). It depends on `regex`; no C.

The rules are those of pluralize.js as the Rust crate `pluralizer` 0.6.0 holds them, and the package gives the same
answers as that crate on every word of its table (below).

```ceesafe
import inflect.Inflect;
import inflect.Inflector;

let table = Inflect.plural("Category")!;            // "Categories"
let model = Inflect.singular("people")!;            // "person"
let label = Inflect.pluralize("item", 3, true)!;    // "3 items"

var words = Inflector.english()?;                   // a set of rules of one's own
words.addIrregular("cactus", "cacti")?;
words.addUncountable("feedback")?;
```

## API

- `Inflect`: `plural(word)`, `singular(word)`, `pluralize(word, count, include)` (singular when `count` is 1, plural
  otherwise; with `include`, the count and a space before it), `isPlural(word)`, `isSingular(word)`. They use one
  shared English `Inflector`, made at the first call. Each returns `Result<…, AllocError>`.
- `Inflector`: `english()` makes a set of the English rules, which can be changed with `addIrregular(singular,
  plural)`, `addPlural(pattern, replacement)`, `addSingular(pattern, replacement)`, `addUncountable(word)` and
  `addUncountablePattern(pattern)`; a rule added later is tried first. A pattern is in `regex`'s syntax and a
  replacement may name groups as `$1`; a pattern `regex` refuses is `InflectError.BadPattern`. Its `plural`,
  `singular`, `pluralize`, `isPlural` and `isSingular` are those of `Inflect`.

## Differences from pluralizer

- `regex`'s `\w`, `\d`, `\s` and `\b` are ASCII, where Rust's are Unicode; no rule depends on them for a word in the
  table.
- Upper and lower case are the simple case mappings of `Unicode`, one character for one: Rust's `to_uppercase` maps
  `ß` to `SS`.

## Files

- `src/inflect.cee`: the inflector; `src/rules.cee`: the rules, written by `tools/gen_rules.py` from pluralizer's
  `src/constants.rs`.
- `tests/cases.txt`: 3856 words, each with its plural and singular by pluralizer 0.6.0, written by
  `tools/gen_cases.py` with the Rust program in `tools/oracle` (pluralizer's own test words, each also in upper and
  title case, and `tools/words.txt`: Laravel model and table names and other English nouns).

## Tests

`ceesafec test` (7 tests: the table, plural and singular, and the API) passes natively. In the interpreter each table
test takes about 8 minutes, so `ceesafec test --interp --timeout 900 --jobs 1`: run side by side, one of them once
stopped with exit status 1 and no message, and alone each passes. `ceesafec test --sweep alloc` on the API tests
finds no failure: every failed allocation comes back as an error.

## Licence

GPL-2.0-only with the OpenSSL exception, as the rest of CeeSafeLibs. The rules in `src/rules.cee` are taken from
pluralize (MIT, Copyright (c) 2013 Blake Embrey) through pluralizer (MIT, Copyright (c) 2022 Kenneth Gómez); their
notices are in `NOTICE`.
