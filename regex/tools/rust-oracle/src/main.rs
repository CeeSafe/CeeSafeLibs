//! Checks every line of tests/cases.txt (written by tools/gen_cases.py) against Rust's `regex` crate, whose syntax
//! and semantics the package follows. `\d`, `\w`, `\s` and `\b` are ASCII in the package, Unicode in the crate by
//! default: they are rewritten as the crate's ASCII forms first.

use regex::Regex;

fn unescape(field: &str) -> String {
    let mut out = String::new();
    let mut chars = field.chars();
    while let Some(c) = chars.next() {
        if c != '%' {
            out.push(c);
            continue;
        }
        match chars.next() {
            Some('%') => out.push('%'),
            Some('t') => out.push('\t'),
            Some('n') => out.push('\n'),
            Some('r') => out.push('\r'),
            Some('x') => {
                let hex: String = chars.by_ref().take(2).collect();
                out.push(char::from_u32(u32::from_str_radix(&hex, 16).unwrap()).unwrap());
            }
            other => panic!("bad escape %{:?}", other),
        }
    }
    out
}

/// The pattern with the Perl classes and word boundaries made ASCII.
fn ascii(pattern: &str) -> String {
    let mut out = String::new();
    let mut in_class = false;
    let mut chars = pattern.chars().peekable();
    let mut class_start = false;
    while let Some(c) = chars.next() {
        if c == '\\' {
            let n = match chars.next() {
                Some(n) => n,
                None => {
                    out.push('\\');
                    break;
                }
            };
            let named = match n {
                'd' => Some("digit"),
                'w' => Some("word"),
                's' => Some("space"),
                'D' => Some("^digit"),
                'W' => Some("^word"),
                'S' => Some("^space"),
                _ => None,
            };
            match (named, n) {
                (Some(name), _) if in_class => out.push_str(&format!("[:{}:]", name)),
                (Some(name), _) => out.push_str(&format!("[[:{}:]]", name)),
                (None, 'b') => out.push_str("(?-u:\\b)"),
                (None, 'B') => out.push_str("(?-u:\\B)"),
                _ => {
                    out.push('\\');
                    out.push(n);
                }
            }
            class_start = false;
            continue;
        }
        if in_class {
            if c == ']' && !class_start {
                in_class = false;
            }
            if c == '[' && chars.peek() == Some(&':') {
                // a POSIX class: copied to its `:]`
                out.push(c);
                while let Some(d) = chars.next() {
                    out.push(d);
                    if d == ']' {
                        break;
                    }
                }
                class_start = false;
                continue;
            }
            class_start = false;
        } else if c == '[' {
            in_class = true;
            class_start = true;
            out.push(c);
            if chars.peek() == Some(&'^') {
                out.push(chars.next().unwrap());
            }
            continue;
        }
        out.push(c);
    }
    out
}

fn main() {
    let path = std::env::args().nth(1).unwrap_or_else(|| "../../tests/cases.txt".into());
    let text = std::fs::read_to_string(&path).unwrap();
    let mut failures = 0;
    let mut count = 0;
    for line in text.lines() {
        if line.starts_with('#') || line.is_empty() {
            continue;
        }
        count += 1;
        let fields: Vec<String> = line.split('\t').map(unescape).collect();
        let compiled = Regex::new(&ascii(&fields[1]));
        let got: String = match (fields[0].as_str(), &compiled) {
            ("E", Err(_)) | ("X", Ok(_)) => continue,
            ("E", Ok(_)) => "compiles".into(),
            ("X", Err(e)) => format!("refused: {}", e),
            (_, Err(e)) => format!("error {}", e),
            ("M", Ok(re)) => {
                let all: Vec<String> = re
                    .captures_iter(&fields[2])
                    .map(|c| {
                        (0..c.len())
                            .map(|i| match c.get(i) {
                                Some(m) => format!("{}-{}", m.start(), m.end()),
                                None => "_".into(),
                            })
                            .collect::<Vec<_>>()
                            .join(",")
                    })
                    .collect();
                if all.is_empty() { "none".into() } else { all.join(";") }
            }
            ("R", Ok(re)) => format!(
                "{}\t{}",
                re.replace_all(&fields[2], fields[3].as_str()),
                re.replace(&fields[2], fields[3].as_str())
            ),
            ("S", Ok(re)) => {
                let pieces: Vec<&str> = re.split(&fields[2]).collect();
                format!("{}\t{}", pieces.len(), pieces.join("\t"))
            }
            (kind, _) => panic!("unknown line kind {}", kind),
        };
        let want = match fields[0].as_str() {
            "M" => fields[3].clone(),
            "R" => format!("{}\t{}", fields[4], fields[5]),
            "S" => fields[3..].join("\t"),
            "X" => "compiles".into(),
            _ => "refused".into(),
        };
        if got != want {
            failures += 1;
            println!("{:?}\n  want {:?}\n  got  {:?}", line, want, got);
        }
    }
    println!("{} cases, {} differ from Rust's regex", count, failures);
    std::process::exit(if failures == 0 { 0 } else { 1 });
}
