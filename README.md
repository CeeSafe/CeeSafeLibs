# CeeSafeLibs

Libraries for [CeeSafe](https://ceesafe.github.io/CeeSafe/) programs, written for the
[CeeSafe mail server](https://github.com/CeeSafe/mailserver) and usable on their own. Each directory is a
CeeSafe package (`ceesafe.toml`), with its own README and tests (`ceesafec test` in the package's directory).

| Package | What it is |
|---|---|
| `tls` | TLS through OpenSSL 3 on memory BIOs, for async streams: servers (SNI, hot certificate reload), clients (verified, or DANE through TLSA records), and STARTTLS upgrades. |
| `pkey` | Public-key signatures through OpenSSL 3: signing and verifying with RSA SHA-256 (PKCS #1 v1.5) and Ed25519; key generation; PEM and DER keys. |
| `sha256` | SHA-256 (FIPS 180-4), HMAC-SHA-256 (RFC 2104) and PBKDF2-HMAC-SHA-256 (RFC 8018), in CeeSafe. |
| `bcrypt` | bcrypt as OpenBSD defines it: hashes labelled `$2b$` (the default), `$2a$`, `$2x$` or `$2y$` (PHP's and Laravel's), as the Rust `bcrypt` crate makes them. Since 0.2.0 `verify` refuses a hash whose salt or digest ends in a non-canonical base64 character (unused low bits set), as the Rust crate does; 0.1.0 accepted them. |
| `encoding` | Hex and base64 (RFC 4648), including the URL-safe alphabet. |
| `json` | JSON (RFC 8259) in the spirit of serde_json: a tree with exact integers and ordered objects, a strict parser without recursion, compact and pretty writers, a streaming writer, JSON Pointer, typed encoding and decoding through `ToJson` and `FromJson`, and `Json.literal("{'a': 1}")` with `with`/`and` for serde's `json!` (ADR 0415). |
| `regex` | Regular expressions in the common syntax of Rust's regex crate, matched in linear time by a Pike VM: groups and names, lazy repetition, flags, replacement and splitting; UTF-8 aware, ASCII `\d \w \s`. |
| `pool` | A connection pool generic over the driver: lazy opening up to a limit, waiting with a timeout, checks after idle time, idle and lifetime expiry, leases that give their connection back when dropped; no lock and no background task. |
| `inflect` | English plurals and singulars of nouns, as Laravel's `Str::plural` and `Str::singular`: irregular and uncountable words and suffix rules of pluralize.js, case kept, rules of one's own; checked against Rust's `pluralizer` on 3856 words. |
| `jinja` | Jinja templates rendered as MiniJinja 2 renders them: expressions, filters and tests, `if`/`for`/`set`/`with`, macros and `call`, `extends`/`block`/`super()`, `include` and `import`, HTML auto-escaping, whitespace control, host filters, tests, functions and loaders; checked against MiniJinja on 326 cases. |
| `mime` | Mail messages as RFC 5322 and MIME write them: addresses, encoded-word subjects and names, folded headers, text and HTML alternatives, inline parts and attachments (quoted-printable, Base64, RFC 2231 file names), the SMTP envelope with Bcc; checked against Python's `email` package. |
| `smtp` | An SMTP submission client for async code: STARTTLS or implicit TLS, AUTH PLAIN, LOGIN and XOAUTH2, SIZE, PIPELINING, RSET between messages, recipients refused one by one, errors that say whether to retry; checked against a scripted server and against aiosmtpd. |
| `args` | A command-line parser that reads a line as clap 4 does: long and short options, grouped flags, counts, repeated and default values, choices, `requires` and conflicts, environment fallbacks, nested subcommands with global options, typed values; clap's errors, tips and wrapped help; `Shell.split` as shlex; checked against clap on 384 cases. |
| `fake` | Fake data for factories and seeders, as Laravel for Rust's `Faker` over the crate `fake`'s English data: names, e-mail addresses, lorem text, numbers, times, places, companies, network addresses, UUIDs and ULIDs, `unique()`; the same values for the same seed, through rand's ChaCha12 and sampling; checked against `fake` 5.1.0 and rand 0.10.5 on 12,522 values. |
| `sigv4` | AWS Signature Version 4 for S3, SQS, SES and the rest: canonical requests, derived keys, `Authorization` headers and presigned URLs (seven days at most), session tokens, `UNSIGNED-PAYLOAD`, secrets wiped; signs as botocore does, checked against botocore 1.45.3 on 600 generated requests and Amazon S3's documented examples. |
| `idna` | Internationalised domain names: UTS #46 ToASCII and ToUnicode (non-transitional; hyphen, Bidi, joiner, STD3 and length checks), its own NFC, and Punycode, on Unicode 17.0.0's tables; passes every line of IdnaTestV2.txt and NormalizationTest.txt. |
| `url` | The WHATWG URL Standard's parser and serializer on `idna`: special schemes, IDNA hosts, IPv4 in all its forms, IPv6, percent-encoding, dot segments, file URLs, `join`, validation errors as the crate `url` names them, every setter, `UrlSearchParams`; passes all 869 WPT parser cases and 274 setter cases. |
| `validate` | The formats of Laravel's rules as Laravel for Rust checks them: e-mail addresses (on `idna`), IPv4 and IPv6 as Rust's `std::net` reads them, networks, MAC addresses, UUIDs (versions, new v4 and v7), ULIDs and hex colours; checked against Laravel for Rust 0.3.0's checks on 12,088 cases. File types from their first bytes as the crate `infer` decides them, and MIME types for extensions from mime-db as the npm package mime-types answers. |
| `time` | Named time zones and zoned arithmetic as Laravel for Rust uses Jiff for them, on ADR 0390's civil types (needs a compiler with ADR 0390): IANA zones implementing `TimeZone` from TZif files and POSIX `TZ` rules (the system's database first), `Zoned`, Jiff's spans, `until`/`since`, rounding, day and month edges, `strptime`-style parsing and RFC 9557; checked against Jiff 0.2.46 on 189,563 cases. |
| `tzdata` | The IANA tz database (2026f, rearguard, `zic -b slim`) built into the program for `time`, as an opt-in fallback; agrees with Jiff's bundled database on all 132,048 cases. |
| `i18n` | A program's text in every language: catalogs (one JSON file per language) that `i18ngen` turns into typed functions, checked at compile time; CLDR plural rules, right-to-left direction and bidi-isolated parameters. |
| `diskio` | File calls `lib/std` lacks: positioned reads, fsync, rename, mkdir -p, directory sync and exclusive creation. |
| `ngtcp2` | QUIC: ngtcp2 1.26.0 with its OpenSSL 3.5 backend, vendored as released (`upstream/`), and the C shim CeeSafe.Web's `web_quic` binds to. C only; `tools/vendor_quic.py` makes it. |
| `nghttp3` | HTTP/3 and QPACK: nghttp3 1.19.0, vendored as released (`upstream/`), and the C shim CeeSafe.Web's `web_http3` binds to. C only; `tools/vendor_quic.py` makes it. |

Everything is CeeSafe: there is no C in the repository. `tls` and `pkey` call OpenSSL 3 directly (their
`src/ffi.cee`, without OpenSSL's headers) and link `libssl` and `libcrypto`. On macOS the manifests point at
Homebrew's `openssl@3`; on Linux, install `libssl3` (or `libssl-dev`).

Some tests compare with data that is fetched or generated where they run rather than committed (Unicode's and the
Web Platform Tests' conformance files, botocore's signatures, Jiff's answers for `time` and `tzdata`; ADR 0409 Q4). `tools/oracle_data.sh [package ...]`
fetches it all into each package's `out/` and runs those packages' tests with `CEESAFELIBS_REQUIRE_ORACLE=1`, under
which a missing file fails its test; without it such a test prints `SKIPPED` and passes. `time` and `tzdata` need a
compiler with ADR 0390, which `CEESAFEC_0390` names. The repository has no CI
configuration of its own: a CI job runs this script.

`tools/fuzz` is a mutation fuzzer for the parsers of untrusted input that ADR 0409 names (`ceesafec build` there, then
`out/fuzz idna|url|validate|sniff SEED COUNT`): random edits of seed inputs, with a panic or a broken property as a
finding (idna's ToASCII idempotent; a URL's serialization, also after a join or a setter, parsing to itself). At the
time of writing, seeds 1 to 10, about 3.9 million cases per target, found nothing.

`repros/` holds reduced reproductions of CeeSafe compiler and runtime issues found while writing these, and
`NOTES-ceesafe-0.14.md` records the issues met with that release.

## License

CeeSafeLibs is licensed under the GNU General Public License, version 2 only ([COPYING](COPYING)),
with an exception that permits linking with OpenSSL ([COPYING.OPENSSL](COPYING.OPENSSL)).

`json`, `encoding` and `args` are available under the MIT licence as well, at your choice
([json/LICENSE-MIT](json/LICENSE-MIT), [encoding/LICENSE-MIT](encoding/LICENSE-MIT), [args/LICENSE-MIT](args/LICENSE-MIT)):
`GPL-2.0-only OR MIT`. The other packages are not.

The vendored libraries keep their own licence: `ngtcp2/upstream/` and `nghttp3/upstream/` are MIT (their `COPYING`).
