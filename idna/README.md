# idna

Internationalised domain names: UTS #46 (Unicode IDNA Compatibility Processing) with its own Normalization Form C,
and RFC 3492's Punycode. `bücher.example` becomes `xn--bcher-kva.example` and back. Processing is
non-transitional, as the WHATWG URL Standard and the Rust crate `idna` do it (`faß.de` is `xn--fa-hia.de`). The data
is Unicode 17.0.0's, the version of lib/core's `Unicode`. It is part of CeeSafe's ADR 0409
(`spec/decisions/0409-validation-formats.md` in CeeSafe/CeeSafe), with `url` and `validate` on it. No dependencies
and no C.

```ceesafe
import idna.Idna;
import idna.IdnaOptions;

let ascii = Idna.toAscii("bücher.example", IdnaOptions.strict())?;   // Result<String, IdnaError>
let shown = Idna.toUnicode("xn--bcher-kva.example", IdnaOptions.url())?;
```

## API

- `Idna.toAscii(domain, options)`: UTS #46's ToASCII. Mapping (case folding, full-width forms, `。` as `.`, the
  ignored code points removed), NFC, the labels split at `.`, `xn--` labels decoded and checked, the others checked,
  then the labels that are not ASCII encoded as `xn--` Punycode.
- `Idna.toUnicode(domain, options)`: ToUnicode, the same without encoding and without the length checks.
- `IdnaOptions`: `checkHyphens`, `checkBidi`, `checkJoiners`, `useStd3AsciiRules`, `verifyDnsLength`.
  `IdnaOptions.strict()` turns every check on: the `idna` crate's `domain_to_ascii_strict`, which Laravel for Rust's
  `email` rule uses. `IdnaOptions.url()` is the URL Standard's (`beStrict` false): Bidi and joiners only.
- `IdnaError`, the first error found: `Disallowed` (P1, V6), `Std3` (U1), `Punycode` (P4: not Punycode, not ASCII,
  or decoding to nothing or to ASCII only), `NotNormalized` (V1), `Hyphens` (V2, V3, V4), `CombiningMark` (V5),
  `Joiners` (RFC 5892's CONTEXTJ, C1 and C2), `Bidi` (RFC 5893, B1 to B6), `DnsLength` (A4: an empty label, a
  trailing dot included, a label over 63 bytes or a name over 253), `OutOfMemory`.
- `Punycode.encode(codePoints, mut out)` (false on overflow) and `Punycode.decode(text)` (null when invalid).
- `Nfc.normalize(codePoints)`: NFC, kept here until a normalization package takes it (ADR 0409, question 3).

## Files

- `src/tables.cee` is written by `tools/gen_idna.py --ucd DIR --idna DIR` from Unicode 17.0.0's
  IdnaMappingTable.txt, UnicodeData.txt (whose SHA-256 it checks), DerivedNormalizationProps.txt,
  DerivedBidiClass.txt and DerivedJoiningType.txt: the mapping table as 5,131 ranges (runs mapped at one distance,
  and alternating case pairs, are one range each), the combining classes, the full canonical decompositions, the
  primary composites, the marks, and the Bidi classes and joining types as ranges. The generator's docstring
  describes the layout.
- `src/idna.cee` (processing and the checks), `src/nfc.cee`, `src/punycode.cee`.

## Tests

The generator also copies Unicode's IdnaTestV2.txt and NormalizationTest.txt to `out/`, where the tests read them;
they are not committed (ADR 0409). The files are at https://www.unicode.org/Public/17.0.0/ and in
unicode-org/unicodetools (`unicodetools/data/ucd/17.0.0/`, `unicodetools/data/idna/17.0.0/`):

```sh
python3 -I tools/gen_idna.py --ucd unicodetools/data/ucd/17.0.0 --idna unicodetools/data/idna/17.0.0
ceesafec test
```

All 6,389 lines of IdnaTestV2.txt agree for ToUnicode and ToASCII with every check on (an error where the file has a
status, the same text where it has none; ToUnicode's X4_2 ignored, as the `idna` crate does), and all 100,170
normalizations of NormalizationTest.txt. A third test has examples (STD3, hyphens, lengths, the URL options,
Punycode and its overflow). Without the files the first two print `SKIPPED` (shown with `ceesafec test
--show-output`) and pass, since `ceesafec test` has no skipped outcome for a native test; with
`CEESAFELIBS_REQUIRE_ORACLE` set they fail. `tools/oracle_data.sh idna` at the repository's root fetches the data,
generates the files and runs the tests with it set. All three pass natively (in
seconds) and with `--interp` given `--timeout 900` (about eight minutes); `--sweep alloc` on the examples finds no
failure.

## Licence

GPL-2.0-only with the OpenSSL exception, as the rest of CeeSafeLibs. `src/tables.cee` is generated from Unicode's
data, under the Unicode licence v3 (© 1991-2025 Unicode, Inc.).
