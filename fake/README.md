# fake

Fake data for factories, seeders and tests: names, e-mail addresses, lorem text, numbers, times, places,
companies, phone numbers, network addresses, UUIDs and ULIDs. It is Laravel for Rust 0.3.0's `Faker`
(laravel-rust-database's `model/faker.rs`) over the English data of the Rust crate `fake` 5.1.0, and for the same
seed it gives the same values: its generator, `Compat`, is rand 0.10.5's `StdRng` (ChaCha12 seeded by
`seed_from_u64`) with rand's sampling and `fake`'s draws, step for step. The design is CeeSafe's ADR 0410
(`spec/decisions/0410-fake-data.md` in CeeSafe/CeeSafe). No dependencies and no C.

```ceesafe
import fake.Faker;

var fake = Faker.seeded(42);                         // or Faker.fromEntropy()
let name = fake.name()?;                             // Result<String, AllocError>
let email = fake.unique().email()?;                  // Result<String, FakeError>: not given before
let n = fake.integer(1, 100);                        // both bounds included
let when = fake.future(86400 * 7);                   // UnixTime within a week
let text = fake.paragraph()?;
let status = fake.pick(["draft", "published"][..]);
```

## API

- `Faker.seeded(seed)`, `Faker.fromEntropy()` (lib/std's `Random`; seed 0 where there is no source, as Laravel for
  Rust), `Faker.seedOf(name)` (FNV-1a, the seed Laravel for Rust's `#[laravel::test]` and factories take from a
  name), `reseed(seed)`, `generator()` (the `Compat` underneath).
- Text, each `Result<String, AllocError>`: `name`, `firstName`, `lastName`, `userName`, `email`, `word`,
  `words(n)`, `slug`, `sentence`, `paragraph`, `paragraphs(n)`, `company`, `city`, `state`, `postalCode`,
  `country`, `countryCode`, `streetAddress`, `phoneNumber` (a 555 number), `url`, `ipv4` and `ipv6` (the
  documentation ranges of RFC 5737 and 3849), `uuid` (version 4; `uuidBytes` for the bytes), `ulid` and
  `ulidAt(millis)`, `alphanumeric(length)`.
- Numbers: `integer(low, high)` (Laravel's `number`), `decimal(low, high, scale)` (as text, `24.10`),
  `float(low, high)`, `boolean(percent)`, `pick(items)` and `pickIndex(count)`.
- Times, in whole seconds or days since 1970: `between(start, end)`, `past(seconds)`, `future(seconds)`
  (`UnixTime`), `dateBetween(startDay, endDay)`, `pastDate(days)`, `futureDate(days)`.
- `unique()`: `name`, `firstName`, `lastName`, `userName`, `email`, `word`, `slug`, `company`, `phoneNumber`, `url`
  draw up to ten times for a value this `Faker` has not given, then number one as Laravel for Rust does
  (`quia2`, `first.last.2@example.com`); `integer(low, high)` takes the lowest left after ten draws;
  `alphanumeric(length)` draws up to 1,000 times. Where Laravel for Rust panics, these give
  `FakeError.Exhausted`. `forgetUnique()` starts afresh.
- `Compat`: `seeded`, `fromSeed`, `nextU32`, `nextU64`, `fillBytes`, `nextBool`, `rangeU32`, `rangeU64`,
  `rangeI64`, `rangeI64Wide`, `rangeF64`, `ratio` and `below`, each as rand does it. It is not a cryptographic
  generator: whoever knows the seed knows every value.

## Differences from Laravel for Rust

- Times are `UnixTime` seconds and dates are day numbers, where Laravel for Rust has jiff's `Timestamp` and `Date`;
  `past`, `future`, `pastDate` and `futureDate` take seconds or days, not spans. `decimal` gives text, not a
  `Decimal`; `uuid` and `ulid` give text.
- Laravel for Rust shares one generator among the tasks of a test; a `Faker` here is a value of its own.

## Files

- `src/compat.cee` (the generator and sampling, with 128-bit arithmetic for rand's `i128` ranges),
  `src/faker.cee`, and `src/data_en.cee`, written by `tools/gen_data.py` from `fake` 5.1.0's `src/locales/mod.rs`.
- `tests/cases.txt`: 12,522 values printed by the Rust program in `tools/oracle` (`cargo run --release >
  ../../tests/cases.txt`), which runs Laravel for Rust's method bodies on `fake` 5.1.0 and rand 0.10.5: every
  method four times in turn for 65 seeds (0 to 59 and five large ones), then the `unique` methods for two seeds,
  long enough that words get numbers and integers and one-character strings run out.

## Tests

`ceesafec test` (5 tests: the table, ChaCha12 against rand's own vectors, bounds, `unique` running out, seeds from
names) passes natively and with `--interp` (about a minute). `ceesafec test --sweep alloc` on the `unique` and
seed tests finds no failure.

## Licence

GPL-2.0-only with the OpenSSL exception, as the rest of CeeSafeLibs. The data in `src/data_en.cee` is `fake`'s (MIT
or Apache-2.0, Copyright (c) 2016 cksac), from Ruby's Faker (MIT); the generator and sampling follow rand and
chacha20 (MIT or Apache-2.0; Copyright 2018 Developers of the Rand project, Copyright (c) 2014 The Rust Project
Developers; Copyright (c) 2019-2026 The RustCrypto Project Developers); the methods follow Laravel
for Rust (MIT).
