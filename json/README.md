# json

JSON (RFC 8259) in the spirit of Rust's [serde_json](https://github.com/serde-rs/json): a tree (`JsonValue`) that keeps
integers exact and objects in insertion order, a strict parser that does not recurse, compact and pretty writers, a
streaming `JsonWriter` that needs no tree, and typed encoding and decoding through two interfaces, `ToJson` and
`FromJson`. It has no dependencies and no C.

```ceesafe
import json.Json;
import json.JsonValue;
import json.JsonWriter;

let doc = Json.parse(text)?;                     // Result<JsonValue, JsonError>; `text` is a Slice<u8>
match (doc.pointer("/servers/0/port")) {         // RFC 6901, with ~0 and ~1: a borrow JsonValue?
    Some(v) => { let port = v.asU64() ?? 80; }   // asStr, asBool, asU64, asI64, asF64: optionals
    null => {}
}
let name = doc.get("name");                      // get(key), at(index): borrow JsonValue?
var out = Vector<u8>.create();
doc.write(mut out)?;                             // compact; writePretty for serde_json's 2-space form

let cfg = Json.literal("{'name': 'edge', 'port': 8080}")!;     // serde's json!, below; panics on bad syntax
let reply = Json.literal("{'ok': false}")!.with("error", e)?;   // values go in through ToJson

var w = JsonWriter.pretty();                     // streaming: commas, colons and indentation are its business
w.beginObject()?;
w.key("name")?;
w.string("edge")?;
w.field("port", 8080u16)?;                       // any ToJson value
w.endObject()?;
let bytes = w.finish()?;                         // Incomplete unless one whole value was written

let config = Json.decode<Config>(text)?;         // FromJson, below; errors name the path
let encoded = Json.encodePretty(config)?;        // ToJson
```

## Behaviour

- **Numbers.** `JsonNumber` is `PosInt(u64)` for an integer from 0 up, `NegInt(i64)` for a negative one, and
  `Float(f64)` for the rest, as serde_json keeps them: `18446744073709551615` and `-9223372036854775808` stay exact.
  An integer beyond both ranges becomes a float. A number too large for an `f64` (`1e400`, a 400-digit integer) is
  `NumberOutOfRange`, as in serde_json; one too small becomes `0.0`. `-0` is the float `-0.0`, as in serde_json.
  Floats are written in serde_json's (ryu's) form: the shortest digits that read back as the same `f64`, with `.0`
  on integral values and an exponent from 10^16 up or below 10^-5 (`1.0`, `0.1`, `1e16`, `1.5e-7`, `0.00001`,
  `1e-6`, `-0.0`). NaN and the infinities cannot be written: the writer returns `NonFiniteNumber` and writes nothing,
  and `JsonValue.fromF64` turns them into `Null`, as serde_json's `From<f64>` does.
- **Strings.** The text must be UTF-8 (checked once, up front); a `\u` escape of half a surrogate pair without the
  other half is `LoneSurrogate`. Writing escapes `"`, `\` and the controls (`\n` `\r` `\t` `\b` `\f`, else `\u00XX`)
  and leaves the rest of UTF-8 as it is. `WriteOptions.asciiOnly` writes everything outside ASCII as `\uXXXX`, and
  `WriteOptions.escapeEndTag` writes `</` as `<\/` for JSON inside an HTML `<script>`. For bytes that may not be
  UTF-8, `JsonWriter.stringBytes` refuses them (`InvalidUtf8`, nothing written) and `stringLossy` writes each
  ill-formed sequence as U+FFFD.
- **Objects** keep insertion order (serde_json's `preserve_order`), and compare as maps (`equals` ignores the order).
  A key that is inserted again keeps its place and takes the new value. Lookups scan up to a dozen members and use a
  SipHash index, keyed from the system's random source, beyond. Parsing a duplicate key keeps the last value in the
  first one's place, as serde_json does; `ParseOptions.rejectDuplicateKeys` makes it `DuplicateKey`.
- **Strictness.** No comments, trailing commas, single quotes, NaN, infinities, leading zeros or `+`; whitespace is
  SP, TAB, LF and CR only; a byte-order mark is refused (`ExpectedValue`), as serde_json refuses it.
- **Limits.** `ParseOptions.defaults()` allows 128 nested arrays and objects (serde_json's limit) and 64 MiB of text.
  The parser keeps the open containers on the heap, so a deeper text is `DepthLimitExceeded` rather than a stack
  overflow, whatever `maxDepth` allows. Writing a tree recurses once per level and is limited by
  `WriteOptions.maxDepth` (128). `clone`, `equals` and dropping a tree also recurse once per level, which is
  harmless at the default depth; a tree parsed with a much larger `maxDepth`, or built by hand that deep, should be
  destroyed with `value.dispose()`, which takes it apart on the heap (the interpreter's stack does not hold a
  100000-level drop: repros/deep-drop-interpreter).
- **Errors.** `JsonError` has a `kind` (`JsonErrorKind`, an enum of reasons with a `message()`), the `line` and
  `column` (from 1, in bytes) and the byte `offset`; `describe` writes serde_json's `trailing comma at line 1 column
  4`. Allocation failure is `OutOfMemory` everywhere, never a panic. `JsonWriteError` says why a write failed, and the
  writer refuses misuse: a value in an object without its key (`ExpectedKey`), a key outside an object
  (`UnexpectedKey`), an end that does not match (`UnbalancedEnd`), a second value at the top (`AlreadyComplete`).

## Literals: `json!` without a macro

CeeSafe has no macros (ADR 0087); ADR 0415 gives serde_json's `json!` these stand-ins:

```ceesafe
r.assertJson(Json.literal("{'message': 'Not Found'}")!)?;     // Result<JsonValue, AllocError>
let page = Json.literal("""
    {"data": [{"name": "Taylor"}, {"name": "Abigail"}], "meta": {"page": 1}}
    """)!;
let refusal = Json.literal("{'ok': false}")!.with("error", error)?;   // with<T: ToJson>(key, borrow T)
let list = Json.literal("[1]")!.and(count)?;                          // and<T: ToJson>(borrow T)
let row = Json.value(user)?;                                          // serde_json::to_value
```

- **`Json.literal(text)`** parses the program's own text. Besides JSON it takes `'…'` strings and keys, with `\'`
  and JSON's escapes, so a one-line literal needs no backslashes (a raw `"""` literal must span lines); a `"` may
  sit in a `'…'` string and the other way round. Nothing else is relaxed: no comments, trailing commas or bare keys.
  `Json.parse` stays strict.
- **A syntax error or a duplicate key panics**: the text is the program's, so it is a bug, found the first time the
  line runs (a test of the route or handler finds it). The message gives the reason, the place in the literal and its
  first 40 bytes, since the panic's own location is in this package: `Json.literal: trailing comma at line 1 column
  9 in {'a': 1,}`. Only running out of memory is the `Err`; a package with `out-of-memory = "panic"` writes no `!`.
- **`Json.value(v)`** is the tree of any `ToJson` value, a program's struct included: what `Json.encode` writes, read
  back, but built directly by a `JsonWriter` that makes a tree instead of text, with the same checks
  (`NonFiniteNumber`, `UnbalancedEnd`, the depth limit). An `f32` reads as its shortest digits (`0.1f32` is `0.1`).
- **`with(key, v)`** sets a member of an object (a key it has keeps its place) and **`and(v)`** pushes onto an array;
  both take the value by `this` and give it back, so they chain, and panic on a value of the other kind. A value deep
  inside a literal goes in with `pointerMut`, or is built in its own chain and given to `with`.
- Text goes in as a `String` (or as a `JsonValue`): a `StringView` cannot meet the `ToJson` bound in ceesafec
  0.95.102.

| serde_json | here |
|---|---|
| `json!({ "a": 1 })` | `Json.literal("{'a': 1}")!` |
| `json!({ "ok": false, "error": error })` | `Json.literal("{'ok': false}")!.with("error", error)?` |
| `json!([1, n])` | `Json.literal("[1]")!.and(n)?` |
| `serde_json::to_value(&user)?` | `Json.value(user)?` |

## Typed encoding and decoding

`@derive` cannot make these yet ([DERIVE-PROPOSAL.md](DERIVE-PROPOSAL.md) proposes it), so a struct's impls are
written by hand, one line a field:

```ceesafe
struct Server {
    host: String;
    port: u16;
    weight: u32?;
    tags: Vector<String>;
}

impl ToJson for Server {
    fn toJson(borrow this, w: borrow mut JsonWriter) -> Result<void, JsonWriteError> {
        w.beginObject()?;
        w.field("host", this.host)?;
        w.field("port", this.port)?;
        w.optionalField("weight", this.weight)?;   // left out when null
        w.field("tags", this.tags)?;
        return w.endObject();
    }
}

impl FromJson for Server {
    fn fromJson(value: borrow JsonValue) -> Result<Server, DecodeError> {
        Decode.expectObject(value, "a server")?;
        return Ok(Server {
            host: Decode.field<String>(value, "host")?,              // MissingField if absent
            port: Decode.field<u16>(value, "port")?,                 // range-checked: 70000 is OutOfRange
            weight: Decode.optionalField<u32>(value, "weight")?,     // missing or null: null
            tags: Decode.field<Vector<String>>(value, "tags")?,
        });
    }
}
```

A decoding error names where it is: `$.servers[1].port: expected u16, found string` (`DecodeError.message()`;
`reason` is a `DecodeReason`). The library implements both interfaces for the integer types (range-checked on
decode; a float is never an integer), `bool`, `f64`, `f32`, `String` and `JsonValue`, and for `Vector<T>`, `T?` and
`HashMap<String, T>` (in the object's order) of any type that has them, so they nest: `Json.encode(servers)` takes a
`Vector<Server>`, and `Json.decode<HashMap<String, Vector<u8?>>>(text)` works.

- **Missing and `null`.** `Decode.field<u32?>` takes `null` and refuses an object without the member (`MissingField`);
  `Decode.optionalField<u32>` takes both. `w.field` writes a null `T?` as `null`, `w.optionalField` leaves it out.
- **No panic.** `Json.parse` and `Json.parseWith` are `@neverPanics` (CeeSafe's ADR 0439): the compiler shows that
  nothing they do or call can panic, so a server can parse untrusted text without the risk of aborting. One step is a
  claim the compiler cannot show, cutting the text between two positions the parser stood at, and `ceesafec audit`
  lists it.
- **Slices.** A `Slice<T>` is a view, which a `borrow T` parameter does not take: write one with `JsonWriter.slice` or
  `sliceField`.
- `Decode.fieldOr` and `Decode.denyUnknownFields` are serde's `default` and `deny_unknown_fields`.

**From 0.2.** The impls for containers need ceesafec 0.95.124 (CeeSafe's ADR 0449). They replace five functions of
`Decode`, with the same values and the same errors:

| 0.2 | 0.3 |
|---|---|
| `Decode.vectorField<T>(v, name)` | `Decode.field<Vector<T>>(v, name)` |
| `Decode.mapField<T>(v, name)` | `Decode.field<HashMap<String, T>>(v, name)` |
| `Decode.vector<T>(v)` | `Decode.value<Vector<T>>(v)` |
| `Decode.optional<T>(v)` | `Decode.value<T?>(v)` |
| `Decode.map<T>(v)` | `Decode.value<HashMap<String, T>>(v)` |

## For a program writing a config

`JsonWriter.pretty()` writes serde_json's `to_string_pretty` byte for byte: members in the order written, two spaces
an indent level, `": "` after a key, `[]` and `{}` for empty containers, and no newline at the end (add one when
writing a file). Strings from bytes that may not be UTF-8 go through `stringBytes` (an error, so nothing invalid is
written) or `stringLossy` (U+FFFD for each bad sequence); `keyBytes` is `stringBytes` for keys.

## Tests

`ceesafec test` checks: every kind of value; integers at u64 max and i64 min, `-0`, `1e400` and other overflows,
underflow, exponent forms and malformed numbers; every escape, surrogate pairs and lone surrogates; invalid UTF-8
and where it is reported; line and column of errors; the depth limit (128 levels pass, 129 and 100000 fail cleanly,
100000 parse when allowed); the input limit; duplicate keys both ways, small objects and indexed ones; exact
compact and pretty output; float output against ryu's form and the round trip of 4000 random floats; escape
options; lossy and strict byte strings; the streaming writer's checks; builders, accessors, `insert`/`remove` order
in a 1000-member object; JSON Pointer with RFC 6901's examples; equality and copies; typed decoding of a nested
config with every error path; containers in containers; a missing member against a `null` one; integer ranges of each type; literals (`tests/literal_tests.cee`): single quotes and
their escapes, the refusals and the panic's message, every JSONTestSuite file through `Json.literal` against
`Json.parse` (the same trees; the same refusals, but the two single-quote files it takes and the two duplicate-key
files it refuses), `Json.value` against `encode` then `parse` for a struct, scalars, a literal, 128 levels, NaN and
a misused writer, and `with`/`and` chains.

**JSONTestSuite.** `tests/JSONTestSuite/` holds its `test_parsing/` files and LICENSE (see its README for the
commit). `tests/suite_tests.cee` reads them with `Directory.list`: all 95 `y_` files parse, all 188 `n_` files are
refused, and each of the 35 `i_` files does what `tests/JSONTestSuite/i_results.txt` records (serde_json's outcomes:
5 accepted, 30 refused). It also writes each `y_` value compact and pretty and parses it back, and does the same for
400 generated values with every write option (`parse(write(v)) == v`).

All 50 tests pass natively and with `ceesafec test --interp` (which takes several minutes: the interpreter's float
printing and the 100000-level text are slow there). `ceesafec test --sweep alloc` finds no failure: no panic,
crash or leak in the library at any failed allocation (about 2800 runs; tests with many allocations are sampled).

## License

This package is available under either of two licences, at your choice: the GNU General Public License, version 2 only
([COPYING](../COPYING)), as the rest of CeeSafeLibs, or the MIT licence ([LICENSE-MIT](LICENSE-MIT)). In SPDX terms,
`GPL-2.0-only OR MIT`. `tests/JSONTestSuite/` is Nicolas Seriot's, under MIT (its `LICENSE`).
