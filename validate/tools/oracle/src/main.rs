//! The oracle for `validate`: prints, for a few thousand inputs, what Laravel for Rust 0.3.0's format checks say,
//! one line per input and check: the input's UTF-8 in hex, the check, and the answer.
//!
//!     cargo run --release -j 2 > ../../tests/cases.txt
//!
//! The checks below are laravel-rust-http 0.3.0's (MIT; src/validation/addresses.rs and text.rs), copied as they
//! are, over the crates it uses: email_address 0.2.10, idna 1.1.0, uuid 1.29.3, ulid 1.2.1 and Rust's std::net.

use email_address::EmailAddress;
use std::net::{IpAddr, Ipv4Addr, Ipv6Addr};

fn valid_email(value: &str) -> bool {
    if value.chars().any(char::is_control) {
        return false;
    }
    let Some((local, domain)) = value.rsplit_once('@') else {
        return false;
    };
    let quoted = local.starts_with('"') && local.ends_with('"');
    if local.len() > 64 || (!quoted && local.chars().any(|c| c.is_whitespace() || matches!(c, '(' | ')'))) {
        return false;
    }
    let Ok(domain) = idna::domain_to_ascii_strict(domain) else {
        return false;
    };
    if local.len() + 1 + domain.len() > 254 || domain.ends_with('.') {
        return false;
    }
    let local: String = local.chars().map(|c| if c.is_ascii() { c } else { 'a' }).collect();
    EmailAddress::is_valid_local_part(&local)
}

fn hex_color(text: &str) -> bool {
    let text = text.strip_suffix('\n').unwrap_or(text);
    text.strip_prefix('#')
        .is_some_and(|s| matches!(s.len(), 3 | 4 | 6 | 8) && s.bytes().all(|b| b.is_ascii_hexdigit()))
}

fn ulid(text: &str) -> bool {
    text.len() == 26 && matches!(text.as_bytes()[0], b'0'..=b'7') && ulid::Ulid::from_string(text).is_ok()
}

fn mac_address(s: &str) -> bool {
    let (width, separator) = match s.len() {
        17 if matches!(s.as_bytes()[2], b':' | b'-') => (3, s.as_bytes()[2]),
        14 if s.as_bytes()[4] == b'.' => (5, b'.'),
        _ => return false,
    };
    s.bytes().enumerate().all(|(i, b)| if i % width == width - 1 { b == separator } else { b.is_ascii_hexdigit() })
}

fn valid_uuid(s: &str, version: Option<u8>) -> bool {
    s.len() == 36
        && uuid::Uuid::try_parse(s).is_ok_and(|uuid| match version {
            None => true,
            Some(0) => uuid.is_nil(),
            Some(version) => {
                (1..=8).contains(&version)
                    && uuid.get_variant() == uuid::Variant::RFC4122
                    && uuid.get_version_num() == usize::from(version)
            }
        })
}

struct Lcg(u64);

impl Lcg {
    fn next(&mut self) -> usize {
        self.0 = self.0.wrapping_mul(6364136223846793005).wrapping_add(1442695040888963407);
        (self.0 >> 33) as usize
    }
    fn pick<'a>(&mut self, items: &[&'a str]) -> &'a str {
        items[self.next() % items.len()]
    }
}

const LOCALS: &[&str] = &[
    "ana", "Ana.Lima", "a+tag", "a..b", ".a", "a.", "\"quoted name\"", "\"a\\\"b\"", "\"\"", "\"", "josé", "a b",
    "a(b)", "!#$%&'*+-/=?^_`{|}~", "a@b", "", "x", "user\tname", "名前", "a,b", "a;b", "a\\b", "\"a@b\"", "a[b]",
    "0123456789012345678901234567890123456789012345678901234567890123",
    "01234567890123456789012345678901234567890123456789012345678901234", "a\u{7f}", "ü", "a\u{a0}b", "\"a b\"",
];
const DOMAINS: &[&str] = &[
    "example.com", "bücher.example", "EXAMPLE.COM", "example.com.", "localhost", "a_b.example", "-a.example",
    "a-.example", "xn--bcher-kva.example", "xn--a.example", "例え.jp", "[127.0.0.1]", "127.0.0.1", "", "a..b",
    "ab--c.example", "ex ample.com", "faß.de", "\u{200d}.example", "الاسم.example", "a.b.c.d.e", "x.y",
    "123456789012345678901234567890123456789012345678901234567890123.com",
    "1234567890123456789012345678901234567890123456789012345678901234.com", "ｅｘａｍｐｌｅ.com", "a。b", "é.example",
];
const IPS: &[&str] = &[
    "127.0.0.1", "0.0.0.0", "255.255.255.255", "256.0.0.1", "1.2.3", "1.2.3.4.5", "01.2.3.4", "1.2.3.04", "1.02.3.4",
    " 1.2.3.4", "1.2.3.4 ", "1..3.4", "0x1.2.3.4", "::", "::1", "2001:db8::1", "2001:DB8:0:0:0:0:0:1", "1:2:3:4:5:6:7:8",
    "1:2:3:4:5:6:7:8:9", "1::2::3", "::ffff:1.2.3.4", "::ffff:1.2.3", "1:2:3:4:5:6:1.2.3.4", "1:2:3:4:5:6:7:1.2.3.4",
    "fe80::1%eth0", "[::1]", "12345::", "::12345", ":1:2:3:4:5:6:7", "1:2:3:4:5:6:7:", "1::", "::1.2.3.4", "abcd::",
    "g::1", "1:2:3:4:5:6::7", "1:2:3:4:5:6:7::", "::0:0:0:0:0:0:0", "::0:0:0:0:0:0:0:0", "0000::", "00000::", "",
    "1.2.3.4/24", "::ffff:01.2.3.4", "1:2:3:4::5:1.2.3.4", "::1.2.3.256",
];
const OTHERS: &[&str] = &[
    "#fff", "#FFF", "#ffff", "#fffff", "#ffffff", "#ffffffff", "#fffffffff", "fff", "#ggg", "#fff\n", "#fff\n\n", "#",
    "00:1A:2b:3C:4d:5E", "00-1A-2B-3C-4D-5E", "00:1A-2B:3C:4D:5E", "001A.2B3C.4D5E", "001a.2b3c.4d5e", "00:1A:2B:3C:4D",
    "00:1A:2B:3C:4D:5G", "001A2B3C4D5E", "00 1A 2B 3C 4D 5E", "0:1A:2B:3C:4D:5E:",
    "01ARZ3NDEKTSV4RRFFQ69G5FAV", "01arz3ndektsv4rrffq69g5fav", "7ZZZZZZZZZZZZZZZZZZZZZZZZZ", "8ZZZZZZZZZZZZZZZZZZZZZZZZZ",
    "01ARZ3NDEKTSV4RRFFQ69G5FA", "01ARZ3NDEKTSV4RRFFQ69G5FAVX", "01ARZ3NDEKTSV4RRFFQ69G5FAI", "01ARZ3NDEKTSV4RRFFQ69G5FAL",
    "01ARZ3NDEKTSV4RRFFQ69G5FAO", "01ARZ3NDEKTSV4RRFFQ69G5FAU", "00000000000000000000000000",
    "550e8400-e29b-41d4-a716-446655440000", "550E8400-E29B-41D4-A716-446655440000", "550e8400e29b41d4a716446655440000",
    "{550e8400-e29b-41d4-a716-446655440000}", "urn:uuid:550e8400-e29b-41d4-a716-446655440000",
    "00000000-0000-0000-0000-000000000000", "ffffffff-ffff-ffff-ffff-ffffffffffff", "550e8400-e29b-11d4-a716-446655440000",
    "550e8400-e29b-71d4-a716-446655440000", "550e8400-e29b-81d4-a716-446655440000", "550e8400-e29b-91d4-a716-446655440000",
    "550e8400-e29b-41d4-c716-446655440000", "550e8400-e29b-41d4-0716-446655440000", "550e8400-e29b-41d4-a716-44665544000g",
    "550e8400-e29b-41d4-a716+446655440000", "550e8400e-29b-41d4-a716-446655440000", "550e8400-e29b-41d4-a71644-6655440000",
    "01900000-0000-7000-8000-000000000000", "550e8400-e29b-31d4-b716-446655440000", "550e8400-e29b-51d4-9716-446655440000",
    "550e8400-e29b-61d4-8716-446655440000", "550e8400-e29b-21d4-a716-446655440000", "550e8400-e29b-01d4-a716-446655440000",
];

fn emit(input: &str) {
    let hex: String = input.bytes().map(|b| format!("{b:02x}")).collect();
    let hex = if hex.is_empty() { "-".to_owned() } else { hex };
    let ok = |b: bool| if b { "yes" } else { "no" };
    println!("{hex}\temail\t{}", ok(valid_email(input)));
    println!("{hex}\tip\t{}", ok(input.parse::<IpAddr>().is_ok()));
    println!("{hex}\tipv4\t{}", ok(input.parse::<Ipv4Addr>().is_ok()));
    println!("{hex}\tipv6\t{}", ok(input.parse::<Ipv6Addr>().is_ok()));
    println!("{hex}\tmac\t{}", ok(mac_address(input)));
    println!("{hex}\thexColor\t{}", ok(hex_color(input)));
    println!("{hex}\tulid\t{}", ok(ulid(input)));
    let versions: Vec<String> = [None, Some(0), Some(1), Some(4), Some(7), Some(8), Some(9)]
        .iter()
        .map(|v| ok(valid_uuid(input, *v)).to_owned())
        .collect();
    println!("{hex}\tuuid\t{}", versions.join(","));
}

fn main() {
    let mut inputs: Vec<String> = Vec::new();
    for local in LOCALS {
        for domain in DOMAINS {
            inputs.push(format!("{local}@{domain}"));
        }
    }
    inputs.extend(IPS.iter().map(|s| (*s).to_owned()));
    inputs.extend(OTHERS.iter().map(|s| (*s).to_owned()));
    let mut rng = Lcg(409);
    let pieces: Vec<&str> = LOCALS.iter().chain(DOMAINS).chain(IPS).chain(OTHERS).copied().collect();
    for _ in 0..600 {
        // A known input with one change: a character dropped, doubled or swapped for another.
        let base: Vec<char> = rng.pick(&pieces).chars().collect();
        let mut s = base.clone();
        let edits = [":", ".", "-", "@", "a", "F", "0", "9", " ", "ü", "%", "\"", "\\", "#", "[", "]"];
        if !s.is_empty() {
            let at = rng.next() % s.len();
            match rng.next() % 3 {
                0 => {
                    s.remove(at);
                }
                1 => s.insert(at, s[at]),
                _ => s[at] = rng.pick(&edits).chars().next().unwrap(),
            }
        }
        inputs.push(s.into_iter().collect());
    }
    for input in &inputs {
        emit(input);
    }
}
