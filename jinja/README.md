# jinja

Templates in the syntax of Jinja, rendered as MiniJinja 2 renders them: `{{ }}` with filters and tests, `{% if %}`,
`{% for %}` with `loop`, `set`, `with`, `namespace()`, macros and `call`, `extends` and `block` with `super()`,
`include`, `import` and `from … import`, HTML auto-escaping, and whitespace control. For Laravel for Rust's views and
mail templates. Its design is CeeSafe's ADR 0405 (`spec/decisions/0405-a-template-engine.md` in CeeSafe/CeeSafe). It
depends on `json` (for `Value.fromJson`); no C.

```ceesafe
import jinja.Environment;
import jinja.AutoEscape;
import jinja.Undefined;
import jinja.Value;

var env = Environment.create();
env.setLoader(Box.create(ViewFinder.create(basePath)?)?);   // impl TemplateLoader: a name gives its source
env.setAutoEscape(AutoEscape.Html);
env.setUndefined(Undefined.SemiStrict);
env.addFilter("money", Box.create(Money {})?)?;              // impl Filter
env.addFunction("csrf_field", Box.create(CsrfField {})?)?;  // impl Function
let context = Value.fromJson(borrow data)?;                  // or a ValueMap built by hand
let html = env.render("users.index", borrow context)?;       // Result<String, TemplateError>
let text = env.renderString("Hello {{ name }}", borrow context)?;
```

## API

- `Environment`:
  - `create()`.
  - Settings:
    - `setLoader(Box<dyn TemplateLoader>)`.
    - `setAutoEscape(AutoEscape)`: `ByName` (the default) escapes `*.html`, `*.htm` and `*.xml`. The others are
      `Html` and `Off`.
    - `setUndefined(Undefined)`: `Lenient` (the default), `SemiStrict` or `Strict`.
    - `setSyntax(Syntax)`: `trimBlocks`, `lstripBlocks` and `keepTrailingNewline`, all off by default.
    - `setFuel(steps)`: a limit on the statements and loop iterations of one render; past it, `OutOfFuel`.
  - Adding to it:
    - `addGlobal(name, value)`.
    - `addFilter`, `addTest` and `addFunction`, each taking a name and a box.
    - `addTemplate(name, source)` parses the source once and keeps it. `removeTemplate(name)`.
  - Rendering:
    - `render(name, context)`, `renderString(source, context)`.
    - `template(name)` and `loadTemplate(name)` (which also keeps a loaded template), then
      `renderTemplate(template, context)`.
    - `evaluate(expression, context)` gives a `Value`.
  - Templates are looked for among the added ones first, then through the loader. A template the loader gives
    during a render is parsed once for that render.
- `Value`:
  - Variants: `Undefined`, `None`, `Bool`, `Int(i64)`, `Float(f64)`, `Str` (a string with a safe mark), `List`,
    `Map` (a `ValueMap`, in insertion order), and the template's own kinds (macros, namespaces, `loop`, `groupby`
    groups, functions).
  - Lists, maps and strings are shared through `Arc`, so `clone()` copies nothing.
  - Constructors: `string(text)`, `safeString(text)`, `fromString(text, safe)`, `list(vector)`, `map(valueMap)` and
    `fromJson(jsonValue)`.
  - Accessors: `text()`, `asInt()`, `asFloat()`, `isTrue()`, `length()`, `writeTo(out)` (as `{{ }}` prints it,
    unescaped) and `writeRepr(out)`.
- `Filter.apply(state, value, args)`, `Test.check(state, value, args)` and `Function.call(state, args)` each return
  a `Result` whose error is a `TemplateError`.
  - `State` gives `lookup(name)`, `templateName()`, `autoEscapes()` and `undefinedBehavior()`.
  - `Arguments` gives `count()`, `at(i)`, `named(name)`, `get(i, name)` and the named arguments by index.
  - A host's filter, test or function takes the place of a built-in one with the same name.
- `TemplateLoader.load(name)` gives the source, or `null` when there is no template by that name.
- `TemplateError`:
  - Fields and accessors: `kind` (an `ErrorKind`, whose `name()` is MiniJinja's: `SyntaxError`, `UndefinedError`,
    `InvalidOperation`, `TemplateNotFound`, `UnknownFilter`, …), `templateName()`, `line` and `detailText()`.
  - `describe(out)` writes `invalid operation: division by zero (in index.html line 3)`.
  - `describeWithSource(source, out)` also writes that line of the template.

The built-ins are MiniJinja's:

- Filters: `upper`, `lower`, `title`, `capitalize`, `trim`, `replace`, `split`, `lines`, `format`, `urlencode`,
  `length`, `count`, `join`, `first`, `last`, `min`, `max`, `sum`, `sort`, `reverse`, `unique`, `map`, `select`,
  `reject`, `selectattr`, `rejectattr`, `groupby`, `batch`, `slice`, `round`, `abs`, `int`, `float`, `items`,
  `dictsort`, `default`/`d`, `safe`, `escape`/`e`, `tojson`, `pprint`, `list`, `string`, `bool`, `attr` and
  `indent`. Also `truncate` and `wordcount`, which MiniJinja keeps in minijinja-contrib; they follow Jinja2's
  definitions.
- Tests: `defined`, `undefined`, `none`, `true`, `false`, `boolean`, `number`, `integer`, `float`, `string`,
  `sequence`, `mapping`, `iterable`, `callable`, `safe`, `odd`, `even`, `divisibleby`, `eq`, `ne`, `lt`, `le`, `gt`,
  `ge` (and their operator names), `in`, `startingwith`, `endingwith`, `lower`, `upper`, `filter` and `test`.
- Functions: `range`, `dict`, `namespace` and `debug`.

## Safety

- There is no `unsafe` and no C.
- The parser nests at most 200 deep. Includes, macro calls, blocks and recursive loops nest at most 500 deep; past
  that, an `InvalidOperation` "recursion limit exceeded". So a template cannot exhaust the stack.
- `range` gives at most 100,000 items.
- A fuel limit stops a render that runs too long.

## Differences from MiniJinja

- Integers are `i64`. An overflow is an `InvalidOperation`, where MiniJinja widens to `i128`.
- Not yet supported:
  - The `{% do %}` statement, which MiniJinja 2.24 refuses too, with a `SyntaxError`.
  - Methods on values (`dict.items()`), the `chain` and `zip` filters, and `Undefined.Chainable`.
  - Host objects computed lazily (ADR 0405's `Object`).
  - Passing the request to a function as `host: borrow dyn Any`. Values in `addGlobal`, and `State.lookup`, serve
    for now.
- A macro sees a copy of the variables visible where it was defined, and itself, rather than MiniJinja's closure.
  The difference shows only when a variable is set after the macro is defined.
- `{% autoescape %}` blocks and `{% filter %}` blocks are supported, although ADR 0405 left them out of the first
  version.

## Tests

- `tests/cases.in` has 326 cases, each with templates, a context and options. `tools/oracle` is a Rust program on
  MiniJinja 2.24.0, with the features `loader`, `json`, `loop_controls`, `urlencode` and `preserve_order`. It renders
  each case and writes `tests/cases.txt` with MiniJinja's output or error kind. The command, run from this
  directory, is `cargo run --offline --manifest-path tools/oracle/Cargo.toml -- tests/cases.in tests/cases.txt`.
- `tests/table_tests.cee` renders every case and compares. All 326 agree.
- `tests/api_tests.cee` checks the host API, loaders, errors with their lines, undefined behaviours, fuel, the
  recursion limit, nesting refused at parse time, a 100,000-item loop, `evaluate`, `truncate` and `wordcount`, and
  JSON values.
- `ceesafec test` passes, and so does `ceesafec test --interp` (about 40 seconds).
- `ceesafec test --sweep alloc` on the API tests finds no failure.

## Licence

GPL-2.0-only with the OpenSSL exception, as the rest of CeeSafeLibs. This package was written from the
documentation of Jinja and MiniJinja. MiniJinja (Apache-2.0) only runs as the oracle in `tools/oracle`, and none of
its code is here.
