# validate

The formats behind Laravel for Rust's validation rules: e-mail addresses (`email`), IP addresses and networks (`ip`,
`ipv4`, `ipv6`, trusted proxies), MAC addresses (`mac_address`), UUIDs (`uuid`, with versions, and new v4 and v7),
ULIDs (`ulid`, and new ones), hex colours (`hex_color`), file types by content (`image`, `mimes`, uploads) and MIME
types by extension. The formats answer as Laravel for Rust 0.3.0 does: its checks over the crates it uses, compared
on 12,088 cases; file types as the crate `infer` 0.19.0, and MIME types as the npm package mime-types 3.0.2. The rules, their order and their messages stay in the
port. It is part of CeeSafe's ADR 0409 (`spec/decisions/0409-validation-formats.md` in CeeSafe/CeeSafe). Depends on
`idna`; no C.

```ceesafe
import validate.Email;
import validate.IpAddress;
import validate.IpNetwork;
import validate.Uuid;
import validate.FileType;
import validate.MimeTypes;

Email.isValid("ana@bücher.example");                     // true
let ip = IpAddress.parse("2001:db8::1");                  // IpAddress?
let proxies = IpNetwork.parse("10.0.0.0/8")!;
proxies.contains(borrow ip!);                             // false
Uuid.isValid(text, Some(7));                              // Laravel's uuid(7)
let id = Uuid.v7(Clock.unixMillis())?;
let kind = FileType.sniff(firstBytes);                    // FileType?: mime() "image/png", extension() "png"
MimeTypes.forPath("report.PDF");                          // "application/pdf"
```

## API

- `Email.isValid(text)`: laravel-rust-http's `valid_email`. No control characters; split at the last `@`; a local
  part of at most 64 bytes, without white space or parentheses unless quoted, that is a dot-atom or a quoted
  string as the crate `email_address` reads them (its non-ASCII characters counted as letters); a domain that
  `idna`'s ToASCII accepts with every check (`IdnaOptions.strict()`, the crate `idna`'s `domain_to_ascii_strict`),
  without a trailing dot; at most 254 bytes with the domain in ASCII.
- `Ipv4.parse`, `Ipv6.parse` and `IpAddress.parse` read as Rust's `std::net` does: four decimal parts without
  leading zeros; IPv6 groups of one to four hex digits, `::` once, IPv4 at the end, no brackets or zone. `octets`,
  `groups`, `toU32`, `isV4`, `bytes`, and `toString` (RFC 5952 for IPv6).
- `IpNetwork.parse("10.0.0.0/8")` (an address alone is a network of one), `prefixLength()`, `contains(ip)`.
- `MacAddress.parse` and `isValid`: `00:1a:2b:3c:4d:5e`, `00-1A-…` or `001a.2b3c.4d5e`; `bytes`, `toString`.
- `HexColor.isValid`: `#` and 3, 4, 6 or 8 hex digits, one trailing newline allowed (PHP's `$`).
- `Uuid.parse` (hyphenated, simple, braced and URN, as the crate `uuid`'s `try_parse`), `Uuid.isValid(text,
  version)` (the rule: hyphenated; version 0 is nil, 1 to 8 need RFC 9562's variant), `version()`,
  `isRfcVariant()`, `isNil()`, `Uuid.v4()`, `Uuid.v7(millis)` (lib/std's `Random`), `toString()`.
- `Ulid.parse` and `isValid` (26 characters of Crockford's base 32 in either case, the first at most `7`),
  `millis()`, `Ulid.create(millis)`, `toString()`.
- `FileType.sniff(bytes)`: the type of a file from its first bytes (8 KiB is enough), as `infer::get` decides it: the
  same 96 types in the same order (programs, books, images, video, audio, fonts, office documents, archives, text),
  each with the length `infer` requires. Word, Excel and PowerPoint's binary files are told apart by the root
  entry's class id, read only if the file opens as the crate `cfb` 0.7.3 opens it (header, DIFAT, FAT, directory
  entries and tree, MiniFAT; the order of names in the tree is not checked); Office Open XML and OpenDocument by
  their first zip entries. `mime()`, `extension()`, `kind()` (`FileKind`: `App`, `Archive`, `Audio`, `Book`, `Doc`,
  `Font`, `Image`, `Text`, `Video`) and `isImage()`. The signatures are written from the formats; `infer`'s code is
  not taken (ADR 0409 §4).
- `MimeTypes`, from mime-db 1.54.0's list (`src/mime_db.cee`, written by `tools/gen_mime_db.py db.json`): 1,239
  extensions of 1,015 types. `forExtension("PDF")` and `forPath("a/report.pdf")` are mime-types' `lookup` (an
  extension in any ASCII case; for a path, Node's `extname` of `"x." + path`, so `.htaccess` and `README` have
  none), choosing among types that share an extension by its `mimeScore`; `extensions(type)` (all, the usual one
  first) and `extension(type)` are its `extensions` and `extension`, the type read up to a `;` or white space, in
  any case. White space there is ASCII only, and so is case folding (mime-types uses JavaScript's).

## Tests

`tests/cases.txt` holds 12,088 answers printed by the Rust program in `tools/oracle` (`cargo run --release -j 2 >
../../tests/cases.txt`), which runs laravel-rust-http 0.3.0's checks, copied as they are (MIT), over email_address
0.2.10, idna 1.1.0, uuid 1.29.3, ulid 1.2.1 and `std::net`: 1,511 inputs (local parts by domains, addresses, MAC
addresses, colours, ULIDs and UUIDs, and 600 of them changed by one character) through each check. All agree.

`FileType` and `MimeTypes` are compared with data made where the tests run (ADR 0409 Q4): `tools/oracle`'s `sniff`
(`cargo run --release -j 2 --bin sniff -- ../../out/sniff.txt`) builds 5,149 file beginnings (a sample of each of
infer's types written from its signature, compound files made by `cfb` for each class id and both versions, Office
Open XML and OpenDocument archives laid out as zip writes them; then each cut short, changed in a byte or a bit,
and random bytes) and prints `infer::get`'s answer for each; `tools/oracle/mime_types.js` prints mime-types 3.0.2's
answers for every extension and type of the list in several spellings and for awkward paths (22,980 lines). All
agree. Without the files those tests print `SKIPPED` (shown with `--show-output`) and pass; with
`CEESAFELIBS_REQUIRE_ORACLE` set they fail. `tools/oracle_data.sh validate` at the repository's root installs the
oracles, regenerates `src/mime_db.cee` (which must not change), writes the files and runs the tests.

`ceesafec test` passes natively and with `--interp`; `--sweep alloc` on the round-trip test and on
`sniffCompoundFiles` (three compound files of the corpus) finds no failure.

## Licence

GPL-2.0-only with the OpenSSL exception, as the rest of CeeSafeLibs. `src/mime_db.cee` is generated from mime-db's
`db.json`, under the MIT licence; its notice is in [LICENSE.mime-db](LICENSE.mime-db).
