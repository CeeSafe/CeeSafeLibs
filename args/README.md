# args

A command-line parser that reads a command line as clap 4 does and writes clap's messages and help. Laravel for
Rust parses each artisan command's input with clap, so a port that uses `args` answers `serve -p`, `migrate
--pretend --force` or `make:model User --forc` in the same words. The design is CeeSafe's ADR 0408
(`spec/decisions/0408-a-command-line-parser.md` in CeeSafe/CeeSafe). No dependencies and no C.

```ceesafe
import args.Arg;
import args.Command;

var command = Command.create("posts:publish", "Publish draft posts.")?;
command.argument(Arg.named("ids").many().required().help("The posts to publish"))?;
command.option(Arg.named("force").short('f').flag().help("Publish even if not reviewed"))?;
command.option(Arg.named("min-votes").valueName("VOTES").defaultValue("0"))?;
command.option(Arg.named("status").choices(["draft", "published"][..]))?;
match (command.parse(arguments)) {
    Ok(matches) => {
        let ids = matches.values("ids")?;              // Vector<StringView>
        let force = matches.flag("force");             // bool
        let votes = matches.parse<i64>("min-votes")?;  // i64?, through FromArg
    }
    Err(e) => {
        // e.describe() is clap's text; e.isDisplay() is true for --help and --version.
    }
}
```

## API

- `Command.create(name, about)`, then `argument(arg)` for positional arguments in order, `option(arg)`,
  `subcommand(command)`, `include(group)` (the arguments of another command, as clap's `flatten`), `version(text)`
  (adds `-V`/`--version`), `setWidth(n)` (help and messages wrap at `n`; 100 unless set, clap's default without a
  terminal), `environment(name, value)` (the variables `env` reads, in place of the process's: for tests).
  `parse(arguments)` takes the words after the program's name and gives `Result<Matches, ArgError>`; `help()` gives
  the help clap prints for `--help`.
- `Arg.named(id)` and its builders: `short(c)`, `long(name)` (an option's long name is its id unless set),
  `alias(name)` (clap's `visible_alias`), `flag()`, `count()`, `many()` (an option given again adds a value; the
  last positional argument takes all that remain), `trailing()` (the last positional argument takes the rest of the
  line, options and `--` included, as clap's `trailing_var_arg`), `required()`, `valueName(name)`,
  `defaultValue(text)`, `choices(values)`, `requires(id)`, `conflictsWith(id)`, `env(name)`, `hidden()`, `global()`
  (given to every subcommand, and read at every level), `help(text)`.
- `Matches`: `values(id)`, `value(id)` (the last), `flag(id)`, `count(id)`, `isPresent(id)` (given on the line or by
  the environment, not only by a default), `parse<T>(id)` (through `interface FromArg`, implemented for the integer
  types, `f64`, `bool` and `String`, with Rust's messages: `invalid digit found in string`), `subcommandName()`,
  `subcommand()`, `describe(out, indent)` (every argument, one line each).
- `ArgError`: `errorKind()` (`Unknown`, `MissingValue`, `MissingRequired`, `Invalid`, `NotAChoice`, `Conflict`,
  `UnexpectedValue`, `Help`, `Version`, `Alloc`), `describe()` (the whole text, ending in a line break), and
  `isDisplay()` (help or version: print to stdout and exit 0, as clap does).
- `Shell.split(line)`: the words of a line as Python's `shlex.split` and the `shlex` crate give them, or null for an
  open quote; for `app.command("migrate --force")` in tests.

## What it follows

clap 4.6 with the settings Laravel for Rust's commands get: `allow_negative_numbers`, no `help` subcommand, help
without colour. The parse is clap's `Parser`, step for step: `--name value`, `--name=value`, `-n value`,
`-nvalue`, `-n=value`, grouped flags `-abc`, a lone `-` as a value, `--` ending options, a subcommand only where no
value is awaited, the pending value of an option resolved when the next one starts. Then the environment, the
defaults, and the `Validator`: conflicts before required arguments, arguments that `requires` names, the positional
arguments before a missing one. Errors carry clap's tips (`a similar argument exists: '--force'` by Jaro similarity
above 0.7, `to pass '-x' as a value, use '-- -x'`, `'status --short' exists`) and its usage lines, the smart ones
naming what was given. Help sorts options as clap does and wraps as its `wrap_help` does, moving help to the next
line when it would not fit.

Not in this version: argument groups, `last`, `require_equals`, delimiters, inferred long names and subcommands,
subcommand aliases, `--help` long help, colour, and `help` as a subcommand.

## Files

- `src/command.cee` (declarations, usage and help), `src/parser.cee` (parse and validation), `src/arg.cee`,
  `src/matches.cee`, `src/error.cee`, `src/text.cee` (width, clap's line wrapper, Jaro), `src/shell.cee`.
- `tests/declarations.txt`: eleven commands (artisan's `serve`, `migrate`, `make:model`, and `cp`, `tag`, `exec`, a
  `git` with nested subcommands and global options, and one whose text needs wrapping).
- `tests/cases.in`: 384 lines, each a command line for one of them at a width (help at 40, 50, 60, 80, 100, 120 and
  200 columns), or a line for `Shell.split`; `tests/cases.txt`: what clap 4.6.10 and shlex 2.0.1 make of each,
  written by the Rust program in `tools/oracle`:

  ```
  cd tools/oracle && cargo build --release
  cd ../../tests && ../tools/oracle/target/release/args-oracle declarations.txt < cases.in > cases.txt
  ```

## Tests

`ceesafec test` (8 tests: the table and the API) passes, natively and with `--interp`. The table compares every
case's matches, message or help with clap's, byte for byte. `ceesafec test --sweep alloc` on the API tests finds no
failure: every failed allocation comes back as an `Alloc` error.

## Licence

This package is available under either of two licences, at your choice: the GNU General Public License, version 2 only
([COPYING](../COPYING)), as the rest of CeeSafeLibs, or the MIT licence ([LICENSE-MIT](LICENSE-MIT)). In SPDX terms,
`GPL-2.0-only OR MIT`.

The parse, the messages and the help layout follow clap, `Shell.split` follows shlex, and the likeness of words follows
strsim. Those parts keep the notices of their authors: pass on [LICENSE-THIRD-PARTY](LICENSE-THIRD-PARTY) too.
