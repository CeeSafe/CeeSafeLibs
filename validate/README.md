# validate

The formats behind Laravel for Rust's validation rules: e-mail addresses (`email`), IP addresses and networks (`ip`,
`ipv4`, `ipv6`, trusted proxies), MAC addresses (`mac_address`), UUIDs (`uuid`, with versions, and new v4 and v7),
ULIDs (`ulid`, and new ones) and hex colours (`hex_color`). Each answers as Laravel for Rust 0.3.0 does: its
checks over the crates it uses, compared on 12,088 cases. The rules, their order and their messages stay in the
port. It is part of CeeSafe's ADR 0409 (`spec/decisions/0409-validation-formats.md` in CeeSafe/CeeSafe). Depends on
`idna`; no C.

```ceesafe
import validate.Email;
import validate.IpAddress;
import validate.IpNetwork;
import validate.Uuid;

Email.isValid("ana@bücher.example");                     // true
let ip = IpAddress.parse("2001:db8::1");                  // IpAddress?
let proxies = IpNetwork.parse("10.0.0.0/8")!;
proxies.contains(borrow ip!);                             // false
Uuid.isValid(text, Some(7));                              // Laravel's uuid(7)
let id = Uuid.v7(Clock.unixMillis())?;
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

## Not yet written

ADR 0409 also puts `FileType.sniff` (a file's type from its first bytes, as the crate `infer` sees it, for the
`image` and `mimes` rules and uploads) and `MimeTypes` (extensions to types and back) in this package. They are not
written yet.

## Tests

`tests/cases.txt` holds 12,088 answers printed by the Rust program in `tools/oracle` (`cargo run --release -j 2 >
../../tests/cases.txt`), which runs laravel-rust-http 0.3.0's checks, copied as they are (MIT), over email_address
0.2.10, idna 1.1.0, uuid 1.29.3, ulid 1.2.1 and `std::net`: 1,511 inputs (local parts by domains, addresses, MAC
addresses, colours, ULIDs and UUIDs, and 600 of them changed by one character) through each check. All agree.
`ceesafec test` passes natively and with `--interp`; `--sweep alloc` on the round-trip test finds no failure.

## Licence

GPL-2.0-only with the OpenSSL exception, as the rest of CeeSafeLibs.
