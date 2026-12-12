# i18n: the program's text in every language

A program's text lives in catalogs, one JSON file per language, next to its sources: `lang/en.json`, `lang/ar.json`.
`i18ngen` turns them into typed CeeSafe functions (`src/text.cee`), so code asks for a text by name:

```ceesafe
ui.label(UsersText.title(lang), …);                    // "User management" / "إدارة المستخدمين"
s.setMessage(CommonText.savedSuccessfully(lang), false);
let why = BranchesText.inUse(lang, table.view());      // a text with a parameter: a String
let rows = GridText.rows(lang, count);                  // a plural
let label = ZatcaregText.postal(lang)[k];               // a list
```

A misspelt name is a compile error, and `i18ngen` refuses catalogs that do not match: no text can be missing in a
language, have other parameters, or be a different kind.

## The packages

| Folder | Package | What |
|---|---|---|
| `i18n/` | `i18n` | `Lang` (the languages: code, direction, native name, plural rule), `Plural`, `I18n.param`. What a program links. |
| `i18n/gen/` | `i18n_gen` | `Catalogs.generate`: checks the catalogs and writes the code. A test dependency only. |
| `i18n/tool/` | `i18ngen` | The command. |

## Using it

A program depends on `i18n`, and its tests on `i18n_gen`:

```toml
[dependencies]
i18n = { git = "https://github.com/CeeSafe/CeeSafeLibs.git", rev = "<commit>", dir = "i18n" }

[test-dependencies]
i18n_gen = { git = "https://github.com/CeeSafe/CeeSafeLibs.git", rev = "<commit>", dir = "i18n/gen" }
```

(or `path = ".../CeeSafeLibs/i18n"` and `".../CeeSafeLibs/i18n/gen"` for a checkout beside the program's). The
generated `src/text.cee` imports `i18n`; the code that uses it does too, and passes a `Lang` around.

A test keeps the generated file honest, failing while it is older than the catalogs (`tests/text_test.cee`):

```ceesafe
import i18n;
import i18n_gen;

fn catalog(lang: Lang, text: StringView) -> CatalogFile {
    var name = String.create();
    let _ = name.append(lang.code());
    let _ = name.append(".json");
    var bytes = Vector<u8>.create();
    for (b in text.bytes()) {
        bytes.push(b);
    }
    return CatalogFile { lang: lang, name: name, bytes: bytes };
}

@test
fn theGeneratedTextIsUpToDate() -> Result<void, TestFailure> {
    var files = Vector<CatalogFile>.create();
    files.push(catalog(Lang.English, embedText("../lang/en.json")));
    files.push(catalog(Lang.Arabic, embedText("../lang/ar.json")));
    let code = match (Catalogs.generate(files, "lang/*.json")) {
        Ok(c) => c,
        Err(problems) => {
            for (p in problems) {
                Console.writeErrorLine(p.view());
            }
            return Check.isTrue(false, "the catalogs have problems");
        }
    };
    return Check.isTrue(code.view() == embedText("../src/text.cee"), "src/text.cee is stale: run i18ngen");
}
```

## A catalog

```json
{
  "users": {
    "_note": "a key starting with _ is a comment, for translators",
    "title": "User management",
    "inUse": "The branch is used by {table}",
    "rows": { "one": "{n} row", "other": "{n} rows" },
    "postal": ["Building No:", "Street:"]
  }
}
```

- **Areas** (`users`) become structs (`UsersText`). An area is a screen, named after its source file in camelCase
  (`account_card.cee` → `accountCard`); `common` holds what two screens or more say alike (`CommonText`). A library
  of widgets has its own catalog, with an area of its own for its shared texts.
- **Keys** (`title`) become functions: a-z first, then letters and digits; not a reserved word.
- **A text** is a string. `{name}` is a parameter (a `StringView` argument, in order of first use); `{{` and `}}` are
  braces. In a right-to-left language a parameter is isolated (FSI … PDI), so an invoice number or a table name keeps
  its own order in Arabic text: no need for `\u{2066}` by hand.
- **A plural** is an object of CLDR categories (`zero`, `one`, `two`, `few`, `many`, `other`); `other` is required.
  The function takes `n: i64`; `{n}` is the count. English uses `one` and `other`; Arabic all six
  (0 zero, 1 one, 2 two, 3–10 few, 11–99 many, 100–102 other, by the last two digits).
- **A list** is an array of texts, the same length in every language; the function returns an array.

English is the base: every other catalog has exactly its areas and keys.

## Changing text

1. Edit `lang/en.json` and `lang/ar.json` (and any other language's).
2. From the package's folder, run `i18ngen lang src/text.cee` (the tool is `i18n/tool/out/i18ngen` here).
   It prints each problem as `ar.json: users.inUse: names other parameters than English does`.
3. Build. `tests/text_test.cee` fails while `src/text.cee` is older than the catalogs.

Build the tool once with `ceesafec build` in `i18n/tool`. `i18ngen LANG_DIR OUT.cee --check` only says whether
`OUT.cee` is up to date (exit 1 when not); exit 2 means problems in the catalogs, each printed.

## Code conventions

- A screen gets the language once and passes `lang: Lang` down (never a `bool`).
- Layout direction is `lang.rtl()`: `row(lang)`, `startX(lang)`, `if (lang.rtl()) Key.Left else Key.Right`.
- What only decides Arabic or English data from the database (a procedure's `@Language`, names in Arabic or
  English) is `lang == Lang.Arabic`.
- No text in code: no `if (lang.rtl()) "…" else "…"`. Not text: language names in their own script (the language
  switch), arrows, and the sign-in screen's bilingual messages, shown before a language is chosen.

## Adding a language

1. In `i18n/src/lang.cee`, add the variant and fill in each method: `code`, `variantName`, `nativeName`, `rtl` and
   `plural`. CLDR has the plural rule at
   <https://www.unicode.org/cldr/charts/latest/supplemental/language_plural_rules.html>.
2. Add `lang/<code>.json` to each package, with every key, run `i18ngen`, and add the file to the stale test.

A language with no catalog shows English.
