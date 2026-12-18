# tzdata

The IANA tz database built into the program, for `time` (CeeSafe's ADR 0407 §2.4): a program that may run where
there is no `/usr/share/zoneinfo` (a container `FROM scratch`, Windows) depends on this package and calls
`TzData.install()` once; `TzZone.named` then finds here what the system's database lacks. The system's database
stays first, so a host with newer data uses it without a rebuild.

**It needs a compiler with ADR 0390**, as `time` does (see its README).

```ceesafe
import tzdata.TzData;
import time.TzZone;

TzData.install()?;
let chicago = TzZone.named("America/Chicago")?;    // the system's if it has one, else the bundled one
TzData.version();                                  // "2026f"
```

- `TzData.install()`, `TzData.version()` and `TzData.bytes()` (for `TzZones.install`).
- `data/tzdata.bin` (about 360 KB, `embed`ded): release 2026f, 598 names (zones and links), each its TZif file as
  `zic -b slim` writes it, in the format `time`'s `TzZones.install` reads (`TZDB`, the version, the count, then
  per name its length, the name, the TZif's length and the TZif; little-endian).

## Making it

`tools/gen_tzdata.py --tag 2026f` clones that release's tag of the tz repository (github.com/eggert/tz; the
signed tarballs on data.iana.org are the same release, but that host is not reachable from where this was made, and
the tag's signature was not checked), builds the release's own `zic` (an older system `zic` compiled 2026e's
America/Ojinaga and Asia/Gaza wrongly), makes `rearguard.zi` and compiles it with `-b slim`. Rearguard is the form
Jiff's bundled database (the crate jiff-tzdb) uses: negative DST (Europe/Dublin's winter, Africa/Casablanca during
Ramadan) is written as positive, so `isDst` answers as Jiff's and as most systems' files do. Backzone (history before
1970 that the main data merges) is not included, as in jiff-tzdb. `--form main`, `--source DIR` and `--zi FILE
--version V` are the other ways in. A new release: run it with the new tag and commit `data/tzdata.bin`.

## Tests

- `installs`: the version, an install, a zone and a name list (no generated data; `--interp` and
  `--sweep alloc` pass, but for lib/std's static `Mutex` lock).
- `agreesWithJiffTzdb`: every name of jiff-tzdb 1.0.0 (release 2026f), at every transition from 1900 to 2100 and the
  second before it: offset, abbreviation and DST, 132,048 cases, all agree. The cases are written by `time`'s
  `tools/oracle` to `../time/out/oracle/bundled.txt`; missing, the test is SKIPPED; for another release, too.
- `bundledMatchesTheSystem`: the bundled zones against the system's files for thirteen zones that neither tz's
  forms nor recent releases change after 1970. All of them cannot be compared: Debian builds its files with
  backzone and from its own form, so Africa/Accra's 1920s or Europe/Dublin's `isDst` differ by design, whatever
  the release.

## Licence

The tz database is in the public domain; the generator and the package are under the repository's licence.
