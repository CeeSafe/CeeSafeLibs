# time

Named time zones, spans and zoned arithmetic, as Laravel for Rust uses Jiff for them: zones of the IANA tz database
that implement ADR 0390's `TimeZone`, the TZif and POSIX `TZ` reader (the system's database first, a bundled one
when a program opts in with `tzdata`), `Zoned` (an instant and its zone through arithmetic), Jiff's spans,
`until`/`since`, rounding, the day and month edges, `strptime`-style parsing and RFC 9557 text. It is CeeSafe's ADR
0407 (`spec/decisions/0407-dates-times-and-time-zones.md` in CeeSafe/CeeSafe), narrowed by the owner to build on ADR
0390: dates, times of day, civil date-times, offset date-times and weekdays are lib/core's, instants lib/std's
`UnixTime`. No C, no dependency.

**It needs a compiler with ADR 0390** (lib/core's `Date`, `TimeOfDay`, `DateTime`, `OffsetDateTime`, and lib/std's
`TimeZone`). At the time of writing that is CeeSafe's branch `claude/laravel-gaps-std-adrs`; ceesafec 0.95.102 does
not have it. `check`, `test` and `build` must use that compiler.

```ceesafe
import time.TzZone;
import time.Zoned;
import time.Span;
import time.Unit;
import time.Rounding;
import time.Parse;

let chicago = TzZone.named("America/Chicago")?;                     // Result<TzZone, TimeError>; a TimeZone
let at = Clock.now().inZone(borrow chicago)!;                        // ADR 0390: an OffsetDateTime
let now = Zoned.now(chicago.clone());
let later = now.plus(Span.create().months(1).days(2))?;              // calendar units on the civil date
let start = now.startOfDay()?;
let left = now.until(borrow later, Unit.Day)?.getDays();
let hour = now.round(Unit.Hour, Rounding.HalfExpand)?;
let z = Zoned.parse("2026-10-05T14:30:00-05:00[America/Chicago]")?;   // RFC 9557
let d = Parse.date("%d/%m/%Y", "29/02/2024")?;                       // a lib/core Date
let text = now.formatted("%B %-d, %Y %Z")?;                          // ADR 0390's directives, and %Z and %Q
```

## API

- `TzZone` (implements `TimeZone`; `clone` is cheap, the rules shared in an `Arc`, and it may go to other threads):
  `named(name)` (`TZDIR`, `/usr/share/zoneinfo`, `/usr/lib/zoneinfo`, `/usr/share/lib/zoneinfo`, then the bundled
  database; cached per process; `UTC` always; a name not found is matched again without case, as Jiff does),
  `system()` (`TZ` as a name, `:name`, a path or a POSIX rule; `/etc/localtime`; else UTC), `bundled(name)` (the
  bundled database alone), `fromTzif(name, bytes)`, `posix(rule)`, `fixed(seconds)`, `utc()`, `name()`,
  `abbreviationAt(at)`, `isDst(at)`, `transitions(from, to)`, `offsetAt(at)` and `resolve(local)` (RFC 9557's
  `compatible`). Names are checked (no `..`, no absolute paths, no odd characters) before a file is opened. TZif
  versions 1 to 4 with the POSIX footer for times after the last transition; every count and offset is checked.
- `TzZones`: `install(bytes)` (the `tzdata` package calls it), `bundledVersion()`, `names()` (the system's
  `tzdata.zi` and the bundled database's names, sorted: Laravel's `timezone` rule).
- `Zoned`: `of(at, zone)`, `now(zone)`, `fromDateTime(local, zone)`, `timestamp()`, `zone()`, `offsetDateTime()`,
  `dateTime()`, `date()`, `time()`, `offsetSeconds()`, `abbreviation()`, `inZone(zone)`, `clone()`, `compare`,
  `equals`, `plus(span)`, `minus(span)`, `until(other, largest)`, `since(other, largest)`, `round(unit, mode)`,
  `startOfDay()`, `endOfDay()`, `firstOfMonth()`, `lastOfMonth()`, `formatted(pattern)`, `parse(text)`, and
  `Display` as RFC 9557 (`2026-10-05T14:30:00-05:00[America/Chicago]`).
- `Span`: `create()`, then `years(n)` … `nanoseconds(n)` (panicking beyond Jiff's limits; `with(unit, n)` returns
  `OutOfRange`), `get(unit)` and `getYears()` … `getNanoseconds()`, `signum()`, `isZero()`, `isNegative()`,
  `negated()`, `parse(text)` and `Display` (ISO 8601 durations: `P1Y2M3DT4H5M6.5S`, `-P1D`, `PT0S`).
- `Unit` (`Year` … `Nanosecond`), `Rounding` (`Ceil`, `Floor`, `Expand`, `Trunc`, `HalfCeil`, `HalfFloor`,
  `HalfExpand`, `HalfTrunc`, `HalfEven`; `apply(quantity, increment)`).
- `Parse`: `date`, `time`, `dateTime`, `offsetDateTime` and `zoned`, each `(pattern, text)`.
- `TimeError`: `UnknownZone`, `BadZoneName`, `BadZoneData`, `OutOfRange`, `BadText`, `BadPattern`, `Io`,
  `MismatchedZones`, `BadUnit`, `OutOfMemory`.

## How it behaves (Jiff's rules)

- **Adding** a span adds years and months together on the civil date (the day clamped to the month's last), then
  weeks and days, resolves that civil time in the zone (`compatible`: a time skipped by a gap moves forward by the
  gap, a time that happens twice is the earlier), then adds hours and smaller units to the instant. So a day across
  a change to summer time is 23 hours, and 24 hours is not a day.
- **`until`** below a day is the exact time between the instants. In days or larger it is Temporal's
  `DifferenceZonedDateTime`: calendar units between the civil dates (with the end date moved back up to twice so
  that the remaining time keeps the sign), then the rest in hours down to nanoseconds; both times must be in the
  same zone (`MismatchedZones`).
- **`round`** below a day rounds the civil time and keeps the offset if the zone has it then, else resolves
  `compatible`; a day rounds by the zone's length of that day (23, 24 or 25 hours). Weeks and larger: `BadUnit`.
- `startOfDay`, `firstOfMonth` and `lastOfMonth` resolve `compatible`; `endOfDay` takes 23:59:59.999999999 and,
  where it happens twice, the later.
- **RFC 9557**: a zone annotation is required; with `Z` the instant is exact; with an offset the zone must have it at
  that civil time (an offset in minutes also matches one with seconds that rounds to it), else `BadText`; with none
  the civil time resolves `compatible`. `[!…]`, a fixed-offset zone `[+05:30]`, a second of 60 (read as 59), and
  tags (`[u-ca=iso8601]`; a critical unknown tag is refused) are read. Written, the offset is `±hh:mm`, rounded to
  the minute (an offset of local mean time before 1900 has seconds), and `UTC`'s is `+00:00`.
- **`strptime`**: the whole text must match; a number may have leading whitespace and up to its directive's width
  in digits (`%Y` 4 with an optional sign, `%j` 3, `%s` 19, `%u` and `%w` 1, the rest 2; a width in the
  directive raises it), at least one; names (`%a %A %b %B %h %p %P`) match without case; a space in the pattern
  matches any amount of whitespace; `%S` of 60 reads as 59; `%y` of 68 or less is 20xx; a weekday given must
  agree with the date; `%Q` reads a zone's name, or an offset when it starts with a sign; `%.f` an optional
  fraction. `%Z` is refused (`BadPattern`): an abbreviation names no single zone. Also `%F %T %R %D %k %l %n %t
  %%`, `%z` (`±hhmm`, seconds allowed) and `%:z`.

## Departures from ADR 0407 as written

- `Span` is built as Jiff's is, `Span.create().months(1).days(2)`, not `Span.months(1)`; its getters are
  `getMonths()` and so on, since a method cannot share a field's or another method's name. As in Jiff, a span has
  one sign: a negative value in any unit makes the whole span negative.
- `Zoned.format` is `formatted`, as ADR 0390 names it: `format` with a literal is the checked formatting of
  §26.31.
- Numbers are read as Jiff reads them (up to the width, not exactly the width), and `%Z` is refused, as Jiff does:
  the ADR says "with Jiff's strptime rules", and these are Jiff's rules.
- `Zoned` holds a `TzZone`; there is no `Zoned.withZone` for other `TimeZone`s. A fixed offset is
  `TzZone.fixed(seconds)`, a POSIX rule `TzZone.posix(rule)`.
- `TzZone.resolve` uses the offsets a day either side and checks each, as the interface's default does, not a
  binary search of the transitions; the answers are the same.
- The bundled database is built from tz's rearguard form, as Jiff's (jiff-tzdb) is: see `tzdata`'s README.
- Leap seconds, other calendars, localized names and Windows zone names are out, as the ADR says.

## Tests

`ceesafec test` (with an ADR 0390 compiler) runs six tests. `examples` needs no data; `mutatedZoneData` edits
the system's America/New_York TZif file 3,000 times (header counts often) and cuts seven POSIX rules at every
length, and every one reads or fails without a panic (the TZif reader's fuzzer, ADR 0407 §4). The others compare with
Jiff 0.2.46 (the crate Laravel for Rust uses), which `tools/oracle` (a Rust program; `cargo run --release --
out/oracle`) runs over the system's tz database and writes to `out/oracle/` (not committed; ADR 0409 Q4).
`tools/oracle_data.sh` at the repository's root builds and runs it (`CEESAFEC_0390=… tools/oracle_data.sh time`).
Without the files the tests print `SKIPPED` and pass, unless `CEESAFELIBS_REQUIRE_ORACLE` is set.

| Test | Cases | Against |
|---|---|---|
| `zonesAgainstJiff` | 107,472 | offset, abbreviation and DST of every zone at every transition from 1900 to 2100, the second before each, and random instants |
| `zonedAgainstJiff` | 78,000 | 6,000 random times in 16 zones (DST, half hours, 2011's lost day in Apia, Casablanca, Lord Howe, Troll): `plus` of random spans, `until` in a random unit, `round` in every mode, the four edges, `formatted` with `%Z %Q %:z`, and RFC 9557 written and read back |
| `parseAgainstJiff` | 4,040 | `Parse.*` of 21 patterns over formatted times, some upper-cased, spaced, cut or lengthened, and 40 cases on the rules |
| `textAgainstJiff` | 51 | RFC 9557 and ISO 8601 spans, read and written |

At the time of writing all agree. In the interpreter (`--interp`), `examples`, `mutatedZoneData`, `textAgainstJiff`
and `parseAgainstJiff` pass (the last in about nine minutes); `zonesAgainstJiff` and `zonedAgainstJiff` did not
finish within 20 minutes there and were stopped. `--sweep alloc` on `examples` finds no failure of the package's own
(the one left is lib/std's, making a static `Mutex`'s lock).

## Licence

As the repository. The algorithms follow Jiff's (MIT or Unlicense, by Andrew Gallant) and Temporal's; no code is
copied. The tz database is in the public domain.
