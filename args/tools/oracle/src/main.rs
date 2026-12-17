//! The oracle for `args`: builds clap 4 commands from tests/declarations.txt (the same file the CeeSafe tests read)
//! and prints, for each line of tests/cases.in, what clap makes of it.
//!
//!   cargo run --release -- ../../tests/declarations.txt < ../../tests/cases.in > ../../tests/cases.txt
//!
//! A case is `DECLARATION WIDTH | COMMAND LINE` (split with shlex), or `shlex | LINE` for `Shell.split`.
use clap::{Arg, ArgAction, Command};
use std::io::{BufRead, Write};

fn attr<'a>(tokens: &'a [String], key: &str) -> Option<&'a str> {
    let prefix = format!("{key}=");
    tokens.iter().find_map(|t| t.strip_prefix(&prefix))
}

fn has(tokens: &[String], key: &str) -> bool {
    tokens.iter().any(|t| t == key)
}

fn leak(s: &str) -> &'static str {
    Box::leak(s.to_owned().into_boxed_str())
}

fn build_arg(kind: &str, tokens: &[String]) -> Arg {
    let name = leak(&tokens[1]);
    let mut arg = Arg::new(name);
    let attrs = &tokens[2..];
    if kind == "opt" {
        arg = arg.long(leak(attr(attrs, "long").unwrap_or(name)));
        if let Some(s) = attr(attrs, "short") {
            arg = arg.short(s.chars().next().unwrap());
        }
        if has(attrs, "flag") {
            arg = arg.action(ArgAction::SetTrue);
        } else if has(attrs, "count") {
            arg = arg.action(ArgAction::Count);
        } else if has(attrs, "many") {
            arg = arg.action(ArgAction::Append);
        } else {
            arg = arg.action(ArgAction::Set);
        }
        for a in attrs.iter().filter_map(|t| t.strip_prefix("alias=")) {
            arg = arg.visible_alias(leak(a));
        }
    } else {
        if has(attrs, "many") {
            arg = arg.num_args(1..).action(ArgAction::Append);
        }
        if has(attrs, "trailing") {
            arg = arg.num_args(1..).allow_hyphen_values(true).action(ArgAction::Append);
        }
    }
    if has(attrs, "required") {
        arg = arg.required(true);
    }
    if let Some(v) = attr(attrs, "default") {
        arg = arg.default_value(leak(v));
    }
    if let Some(v) = attr(attrs, "value") {
        arg = arg.value_name(leak(v));
    }
    if let Some(v) = attr(attrs, "choices") {
        let choices: Vec<&'static str> = v.split(',').map(leak).collect();
        arg = arg.value_parser(clap::builder::PossibleValuesParser::new(choices));
    }
    for r in attrs.iter().filter_map(|t| t.strip_prefix("requires=")) {
        arg = arg.requires(leak(r));
    }
    for r in attrs.iter().filter_map(|t| t.strip_prefix("conflicts=")) {
        arg = arg.conflicts_with(leak(r));
    }
    if let Some(v) = attr(attrs, "env") {
        arg = arg.env(leak(v));
    }
    if has(attrs, "hidden") {
        arg = arg.hide(true);
    }
    if has(attrs, "global") {
        arg = arg.global(true);
    }
    if let Some(v) = attr(attrs, "help") {
        arg = arg.help(leak(v));
    }
    arg
}

fn new_command(tokens: &[String]) -> Command {
    let mut c = Command::new(leak(&tokens[1]))
        .about(leak(&tokens[2]))
        .allow_negative_numbers(true)
        .disable_help_subcommand(true);
    if let Some(v) = attr(&tokens[3..], "version") {
        c = c.version(leak(v));
    }
    if has(&tokens[3..], "trailing") {
        c = c.trailing_var_arg(true);
    }
    c
}

/// Declarations in file order; a `sub` line's path names its parent chain.
fn load(path: &str) -> Vec<(String, Command)> {
    let text = std::fs::read_to_string(path).unwrap();
    let mut out: Vec<(String, Command)> = Vec::new();
    let mut path_stack: Vec<String> = Vec::new();
    for line in text.lines() {
        let line = line.trim();
        if line.is_empty() || line.starts_with('#') {
            continue;
        }
        let tokens = shlex::split(line).unwrap();
        match tokens[0].as_str() {
            "command" => {
                out.push((tokens[1].clone(), new_command(&tokens)));
                path_stack.clear();
            }
            "sub" => {
                // `sub PARENT/PATH NAME ABOUT`: "." is the top command.
                let parent: Vec<String> =
                    tokens[1].split('/').filter(|s| *s != ".").map(String::from).collect();
                let sub = new_command(&tokens[1..]);
                let (_, top) = out.last_mut().unwrap();
                let taken = std::mem::replace(top, Command::new("x"));
                *top = add_sub(taken, &parent, sub);
                path_stack = parent;
                path_stack.push(tokens[2].clone());
            }
            kind @ ("arg" | "opt") => {
                let arg = build_arg(kind, &tokens);
                let (_, top) = out.last_mut().unwrap();
                let taken = std::mem::replace(top, Command::new("x"));
                *top = add_arg(taken, &path_stack, arg);
            }
            other => panic!("unknown declaration {other}"),
        }
    }
    out
}

fn add_sub(c: Command, path: &[String], sub: Command) -> Command {
    if path.is_empty() {
        return c.subcommand(sub);
    }
    let rest = path[1..].to_vec();
    c.mut_subcommand(path[0].clone(), move |s| add_sub(s, &rest, sub))
}

fn add_arg(c: Command, path: &[String], arg: Arg) -> Command {
    if path.is_empty() {
        return c.arg(arg);
    }
    let rest = path[1..].to_vec();
    c.mut_subcommand(path[0].clone(), move |s| add_arg(s, &rest, arg))
}

fn print_matches(out: &mut String, c: &Command, m: &clap::ArgMatches, indent: &str) {
    for a in c.get_arguments() {
        let id = a.get_id().as_str();
        if id == "help" || id == "version" {
            continue;
        }
        let line = match a.get_action() {
            ArgAction::SetTrue => format!("{}", m.get_flag(id)),
            ArgAction::Count => format!("{}", m.get_count(id)),
            _ => match m.get_raw(id) {
                Some(vals) => vals.map(|v| v.to_string_lossy().into_owned()).collect::<Vec<_>>().join("|"),
                None => "-".to_owned(),
            },
        };
        out.push_str(&format!("{indent}{id}={line}\n"));
    }
    if let Some((name, sm)) = m.subcommand() {
        out.push_str(&format!("{indent}subcommand {name}\n"));
        let sc = c.find_subcommand(name).unwrap();
        print_matches(out, sc, sm, &format!("{indent}  "));
    }
}

fn main() {
    // The environment the `env=` declarations read: the CeeSafe tests give the same.
    std::env::set_var("ARGS_DATABASE", "pgsql");
    let path = std::env::args().nth(1).unwrap();
    let decls = load(&path);
    let stdin = std::io::stdin();
    let mut out = String::new();
    for line in stdin.lock().lines() {
        let line = line.unwrap();
        if line.trim().is_empty() || line.starts_with('#') {
            continue;
        }
        let (head, rest) = line.split_once(" |").unwrap_or((line.as_str(), ""));
        let rest = rest.strip_prefix(' ').unwrap_or(rest);
        out.push_str(&format!("### {line}\n"));
        if head == "shlex" {
            match shlex::split(rest) {
                Some(words) => {
                    for w in words {
                        out.push_str(&format!("[{w}]\n"));
                    }
                }
                None => out.push_str("error\n"),
            }
            continue;
        }
        let (name, width) = head.split_once(' ').unwrap();
        let width: usize = width.parse().unwrap();
        let cmd = decls.iter().find(|(n, _)| n == name).unwrap_or_else(|| panic!("no {name}")).1.clone();
        let cmd = cmd.term_width(width).max_term_width(width);
        let mut argv = vec![name.to_owned()];
        argv.extend(shlex::split(rest).unwrap());
        match cmd.clone().try_get_matches_from(argv) {
            Ok(m) => {
                out.push_str("ok\n");
                let mut built = cmd.clone();
                built.build();
                print_matches(&mut out, &built, &m, "");
            }
            Err(e) => {
                out.push_str(&format!("error {:?}\n", e.kind()));
                out.push_str(&e.render().to_string());
                if !out.ends_with('\n') {
                    out.push('\n');
                }
            }
        }
    }
    std::io::stdout().write_all(out.as_bytes()).unwrap();
}
