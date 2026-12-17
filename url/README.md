# url

The WHATWG URL Standard's parser and serializer: special and other schemes, hosts through UTS #46 (the `idna`
package), IPv4 in every form the standard reads (`0xc0.0250.1`), IPv6, the percent-encode sets, dot segments,
Windows drive letters in file URLs, relative references (`join`), the standard's validation errors, and
`application/x-www-form-urlencoded`. It is part of CeeSafe's ADR 0409 (`spec/decisions/0409-validation-formats.md`
in CeeSafe/CeeSafe). Depends on `idna`; no C.

```ceesafe
import url.Url;
import url.UrlSearchParams;

let u = Url.parse("https://user@例え.jp:8443/a/../b?q=1#top")?;   // Result<Url, UrlError>
u.href();                                  // "https://user@xn--r8jz45g.jp:8443/b?q=1#top"
u.host();  u.port();  u.path()?;  u.query();
let next = u.join("c?d")?;                 // "https://user@xn--r8jz45g.jp:8443/c?d"
var report = Vector<UrlViolation>.create();
let v = Url.parseReporting(text, mut report)?;   // and the validation errors that did not stop it
let form = UrlSearchParams.parse("a=1&b=x+y")?;
```

## API

- `Url.parse(text)`, `Url.parseReporting(text, mut report)`, `u.join(text)`, `u.joinReporting(text, mut report)`.
- Components: `href()`, `protocol()` (the scheme), `isSpecial()`, `userName()`, `passwordText()`, `hasHost()`,
  `host()` (serialized: a domain in ASCII, `1.2.3.4`, `[::1]`, an opaque host or empty), `hostIsIpv4()`,
  `hostIsIpv6()`, `hostIsDomain()`, `port()` (null for none or the default), `portOrDefault()`,
  `hasOpaquePath()`, `path()`, `segmentCount()`, `segment(i)`, `query()` and `fragment()` (null when absent).
- Setters, the standard's (section 6.1), each `Result<void, AllocError>`: `setProtocol`, `setUsername`,
  `setPassword`, `setHost`, `setHostname`, `setPort`, `setPathname`, `setQuery` (`search`) and `setFragment`
  (`hash`). As in the standard a value the parser refuses changes nothing (`setProtocol("mailto")` on an `http` URL,
  `setHostname("a:1")`, `setPort` on a file URL), and a host whose port is refused keeps the new host.
- `UrlError`: `MissingScheme`, `MissingHost`, `InvalidHost`, `InvalidPort`, `OutOfMemory`.
- `UrlViolation`, the validation errors that do not stop the parse, named as the Rust crate `url`'s
  `SyntaxViolation`s are (`EmbeddedCredentials`, `Backslash`, `ExpectedDoubleSlash`, `InvalidUrlUnit`, ...), plus the
  standard's IPv4 ones; Laravel for Rust's `url` rule refuses every one but `EmbeddedCredentials`. They are raised
  where the standard raises them; whether each matches the crate's on every input has not been compared.
- `UrlSearchParams`: `create`, `parse(text)`, `append`, `get`, `has`, `remove`, `set`, `length`, `name(i)`,
  `value(i)`, `serialize()`.

Origins, blob URLs and encodings other than UTF-8 are out.

## Tests

`tools/wpt.py DIR` turns the Web Platform Tests' `urltestdata.json` and `setters_tests.json` (BSD-3-Clause; in wpt's
`url/resources/`, and in the Rust crate `url`'s `tests/`) into `out/urltests.txt` and `out/setters.txt`, which the
tests read; they are not committed (ADR 0409). All 869 parser cases agree on every component (`href`, `protocol`,
`username`, `password`, `host`, `hostname`, `port`, `pathname`, `search`, `hash`) or fail where they should, among
them the 67 the crate `url` 2.5.9 lists as its expected failures; so do all 274 setter cases, for every setter.
Two more tests have examples (IDNA hosts, IPv4 and IPv6, ports, `join`, the reports, form encoding; each setter).
All pass natively and with `--interp` (about a minute); `--sweep alloc` on the examples finds no failure. Against
the newest WPT files (wpt's `master` of 2026-12-17: 987 parser and 284 setter cases), the setters agree too, but 8
parser and 6 setter cases differ, all hosts with a label `xn--` that is empty or not valid Punycode (`xn--`,
`a.b.c.xn--pokxncvks`), which the newer files refuse and `idna`'s URL options let through; the pinned files are the crate `url` 2.5.9's. Without the files
the first two print `SKIPPED` (shown with `ceesafec test --show-output`) and pass, since `ceesafec test` has no
skipped outcome for a native test; with `CEESAFELIBS_REQUIRE_ORACLE` set they fail. `tools/oracle_data.sh url` at the
repository's root fetches the data, generates the files and runs the tests with it set.

## Licence

GPL-2.0-only with the OpenSSL exception, as the rest of CeeSafeLibs. The URL Standard (CC-BY 4.0) is used as a
specification.
