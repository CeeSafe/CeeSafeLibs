use regex::Regex;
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
    let path = std::env::args().nth(1).unwrap();
    let text = std::fs::read_to_string(path).unwrap();
    for line in text.lines() {
        if line.is_empty() { continue; }
        let (pat, hay) = line.split_once('\t').unwrap();
        let hay = hay.replace("%n", "\n");
        match Regex::new(&ascii(pat)) {
            Err(_) => println!("error"),
            Ok(re) => {
                let all: Vec<String> = re.captures_iter(&hay).map(|c| (0..c.len()).map(|i| match c.get(i) { Some(m) => format!("{}-{}", m.start(), m.end()), None => "_".into() }).collect::<Vec<_>>().join(",")).collect();
                let s = if all.is_empty() { "none".to_string() } else { all.join(";") };
                println!("{}|{}", s, re.replace_all(&hay, "<$1>").replace("\n", "%n"));
            }
        }
    }
}
