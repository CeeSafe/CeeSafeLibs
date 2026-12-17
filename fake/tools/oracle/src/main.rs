//! The oracle for `fake`: Laravel for Rust 0.3.0's `Faker` methods (laravel-rust-database's `model/faker.rs`,
//! copied here without Laravel's types) over `fake` 5.1.0 and rand 0.10.5, printed for a run of seeds.
//!
//!   cargo run --release > ../../tests/cases.txt
//!
//! Each line is `seed<TAB>method<TAB>value`; text has `\n` written as `\n`, floats are their bits in hex.
use std::collections::{HashMap, HashSet};

use fake::faker::address::en::{BuildingNumber, CityName, CountryCode, CountryName, PostCode, StateName, StreetName};
use fake::faker::company::en::CompanyName;
use fake::faker::internet::en::Username;
use fake::faker::lorem::en::{Paragraph, Sentence, Word};
use fake::faker::name::en::{FirstName, LastName, Name};
use fake::Fake;
use rand::rngs::StdRng;
use rand::{Rng, RngExt, SeedableRng};

const EMAIL_DOMAINS: [&str; 3] = ["example.com", "example.org", "example.net"];
const ALPHANUMERICS: &[u8] = b"abcdefghijklmnopqrstuvwxyzABCDEFGHIJKLMNOPQRSTUVWXYZ0123456789";
const CROCKFORD: &[u8] = b"0123456789ABCDEFGHJKMNPQRSTVWXYZ";

struct Faker {
    rng: StdRng,
    unique: HashMap<&'static str, HashSet<String>>,
}

fn email_part(name: &str) -> String {
    name.chars().filter(char::is_ascii_alphanumeric).map(|c| c.to_ascii_lowercase()).collect()
}

impl Faker {
    fn new(seed: u64) -> Self {
        Faker { rng: StdRng::seed_from_u64(seed), unique: HashMap::new() }
    }
    fn name(&mut self) -> String { Name().fake_with_rng(&mut self.rng) }
    fn first_name(&mut self) -> String { FirstName().fake_with_rng(&mut self.rng) }
    fn last_name(&mut self) -> String { LastName().fake_with_rng(&mut self.rng) }
    fn user_name(&mut self) -> String { Username().fake_with_rng(&mut self.rng) }
    fn email(&mut self) -> String {
        let first = email_part(FirstName().fake_with_rng::<&str, _>(&mut self.rng));
        let last = email_part(LastName().fake_with_rng::<&str, _>(&mut self.rng));
        let domain = self.pick(&EMAIL_DOMAINS);
        format!("{first}.{last}@{domain}")
    }
    fn word(&mut self) -> String { Word().fake_with_rng(&mut self.rng) }
    fn words(&mut self, count: usize) -> String { (0..count).map(|_| self.word()).collect::<Vec<_>>().join(" ") }
    fn slug(&mut self) -> String { format!("{}-{}-{}", self.word(), self.word(), self.word()) }
    fn sentence(&mut self) -> String { Sentence(4..11).fake_with_rng(&mut self.rng) }
    fn paragraph(&mut self) -> String { Paragraph(3..7).fake_with_rng(&mut self.rng) }
    fn paragraphs(&mut self, count: usize) -> String {
        (0..count).map(|_| self.paragraph()).collect::<Vec<_>>().join("\n\n")
    }
    fn number(&mut self, low: i128, high: i128) -> i128 { self.rng.random_range(low..=high) }
    fn decimal(&mut self, low: i64, high: i64, scale: u32) -> String {
        let factor = 10_i128.pow(scale);
        let v = self.rng.random_range(i128::from(low) * factor..=i128::from(high) * factor);
        if scale == 0 {
            return v.to_string();
        }
        let sign = if v < 0 { "-" } else { "" };
        let a = v.unsigned_abs();
        let f = factor as u128;
        format!("{sign}{}.{:0width$}", a / f, a % f, width = scale as usize)
    }
    fn float(&mut self, low: f64, high: f64) -> f64 { self.rng.random_range(low..=high) }
    fn boolean(&mut self, percent: u8) -> bool { self.rng.random_ratio(u32::from(percent.min(100)), 100) }
    fn pick<'a, T>(&mut self, items: &'a [T]) -> &'a T { &items[self.rng.random_range(0..items.len())] }
    fn between(&mut self, first: i64, last: i64) -> i64 { self.rng.random_range(first..=last) }
    fn date_offset(&mut self, days: i32) -> i32 { self.rng.random_range(0..=days) }
    fn company(&mut self) -> String { CompanyName().fake_with_rng(&mut self.rng) }
    fn city(&mut self) -> String { CityName().fake_with_rng(&mut self.rng) }
    fn state(&mut self) -> String { StateName().fake_with_rng(&mut self.rng) }
    fn postal_code(&mut self) -> String { PostCode().fake_with_rng(&mut self.rng) }
    fn country(&mut self) -> String { CountryName().fake_with_rng(&mut self.rng) }
    fn country_code(&mut self) -> String { CountryCode().fake_with_rng(&mut self.rng) }
    fn street_address(&mut self) -> String {
        let b: String = BuildingNumber().fake_with_rng(&mut self.rng);
        let s: String = StreetName().fake_with_rng(&mut self.rng);
        format!("{b} {s}")
    }
    fn phone_number(&mut self) -> String {
        format!("({}) 555-{:04}", self.number(201, 980), self.number(100, 199))
    }
    fn url(&mut self) -> String { format!("https://{}.{}", self.word(), self.pick(&EMAIL_DOMAINS)) }
    fn ipv4(&mut self) -> String {
        format!("{}.{}", self.pick(&["192.0.2", "198.51.100", "203.0.113"]), self.number(1, 254))
    }
    fn ipv6(&mut self) -> String {
        let r = &mut self.rng;
        format!(
            "2001:db8:{:x}:{:x}:{:x}:{:x}:{:x}:{:x}",
            r.random::<u16>(), r.random::<u16>(), r.random::<u16>(),
            r.random::<u16>(), r.random::<u16>(), r.random::<u16>()
        )
    }
    fn uuid(&mut self) -> String {
        let mut b = [0_u8; 16];
        self.rng.fill_bytes(&mut b);
        b[6] = (b[6] & 0x0f) | 0x40;
        b[8] = (b[8] & 0x3f) | 0x80;
        let h: String = b.iter().map(|x| format!("{x:02x}")).collect();
        format!("{}-{}-{}-{}-{}", &h[0..8], &h[8..12], &h[12..16], &h[16..20], &h[20..32])
    }
    fn ulid(&mut self, ms: u64) -> String {
        let random = (u128::from(self.rng.next_u64()) << 16) | u128::from(self.rng.next_u32() & 0xffff);
        let value = (u128::from(ms) << 80) | random;
        (0..26).map(|i| CROCKFORD[((value >> (125 - 5 * i)) & 31) as usize] as char).collect()
    }
    fn alphanumeric(&mut self, length: usize) -> String {
        (0..length).map(|_| ALPHANUMERICS[self.rng.random_range(0..ALPHANUMERICS.len())] as char).collect()
    }
    fn claim(&mut self, method: &'static str, value: &str) -> bool {
        self.unique.entry(method).or_default().insert(value.to_owned())
    }
    fn unique_text(&mut self, method: &'static str, make: fn(&mut Faker) -> String, vary: fn(String, usize) -> String) -> String {
        for _ in 0..10 {
            let v = make(self);
            if self.claim(method, &v) {
                return v;
            }
        }
        let v = make(self);
        (2..).map(|n| vary(v.clone(), n)).find(|v| self.claim(method, v)).unwrap()
    }
    fn unique_number(&mut self, low: i128, high: i128) -> Option<i128> {
        for _ in 0..10 {
            let n = self.number(low, high);
            if self.claim("number", &n.to_string()) {
                return Some(n);
            }
        }
        (low..=high).find(|n| self.claim("number", &n.to_string()))
    }
    fn unique_alphanumeric(&mut self, length: usize) -> Option<String> {
        for _ in 0..1000 {
            let t = self.alphanumeric(length);
            if self.claim("alphanumeric", &t) {
                return Some(t);
            }
        }
        None
    }
}

fn main() {
    let mut out = String::new();
    let mut put = |seed: u64, method: &str, value: String| {
        out.push_str(&format!("{seed}\t{method}\t{}\n", value.replace('\n', "\\n")));
    };
    let mut seeds: Vec<u64> = (0..60).collect();
    seeds.extend([1_000_003, 0xcbf2_9ce4_8422_2325, u64::MAX, 1 << 63, 42_424_242_424_242]);
    for &seed in &seeds {
        let mut f = Faker::new(seed);
        for _ in 0..4 {
            put(seed, "name", f.name());
            put(seed, "firstName", f.first_name());
            put(seed, "lastName", f.last_name());
            put(seed, "userName", f.user_name());
            put(seed, "email", f.email());
            put(seed, "word", f.word());
            put(seed, "words 3", f.words(3));
            put(seed, "slug", f.slug());
            put(seed, "sentence", f.sentence());
            put(seed, "paragraph", f.paragraph());
            put(seed, "integer 1 100", f.number(1, 100).to_string());
            put(seed, "integer -5 5", f.number(-5, 5).to_string());
            put(seed, "integer 0 0", f.number(0, 0).to_string());
            put(seed, "integer min max", f.number(i64::MIN.into(), i64::MAX.into()).to_string());
            put(seed, "integer 0 4294967296", f.number(0, 4_294_967_296).to_string());
            put(seed, "decimal 1 99 2", f.decimal(1, 99, 2));
            put(seed, "decimal -1000 1000 4", f.decimal(-1000, 1000, 4));
            put(seed, "decimal 0 9223372036854775807 18", f.decimal(0, i64::MAX, 18));
            put(seed, "float 0 5", format!("{:016x}", f.float(0.0, 5.0).to_bits()));
            put(seed, "float -1000000 1000000", format!("{:016x}", f.float(-1e6, 1e6).to_bits()));
            put(seed, "boolean 50", f.boolean(50).to_string());
            put(seed, "boolean 0", f.boolean(0).to_string());
            put(seed, "boolean 100", f.boolean(100).to_string());
            put(seed, "boolean 7", f.boolean(7).to_string());
            put(seed, "pick 3", f.pick(&["a", "b", "c"]).to_string());
            put(seed, "pick 7", f.pick(&["0", "1", "2", "3", "4", "5", "6"]).to_string());
            put(seed, "between 1700000000 1700086400", f.between(1_700_000_000, 1_700_086_400).to_string());
            put(seed, "between -3 -1", f.between(-3, -1).to_string());
            put(seed, "dateOffset 30", f.date_offset(30).to_string());
            put(seed, "company", f.company());
            put(seed, "city", f.city());
            put(seed, "state", f.state());
            put(seed, "postalCode", f.postal_code());
            put(seed, "country", f.country());
            put(seed, "countryCode", f.country_code());
            put(seed, "streetAddress", f.street_address());
            put(seed, "phoneNumber", f.phone_number());
            put(seed, "url", f.url());
            put(seed, "ipv4", f.ipv4());
            put(seed, "ipv6", f.ipv6());
            put(seed, "uuid", f.uuid());
            put(seed, "ulid 1700000000000", f.ulid(1_700_000_000_000));
            put(seed, "alphanumeric 12", f.alphanumeric(12));
        }
        put(seed, "paragraphs 2", f.paragraphs(2));
        put(seed, "words 0", f.words(0));
    }
    // unique(): numbered values once a list runs short, and numbers and strings that run out.
    for seed in [7_u64, 8] {
        let mut f = Faker::new(seed);
        for _ in 0..260 {
            let v = f.unique_text("word", Faker::word, |w, n| format!("{w}{n}"));
            put(seed, "unique word", v);
        }
        for _ in 0..30 {
            let v = f.unique_text("email", Faker::email, |e, n| match e.split_once('@') {
                Some((l, d)) => format!("{l}.{n}@{d}"),
                None => format!("{e}.{n}"),
            });
            put(seed, "unique email", v);
            let v = f.unique_text("name", Faker::name, |x, n| format!("{x} {n}"));
            put(seed, "unique name", v);
            let v = f.unique_text("first_name", Faker::first_name, |x, n| format!("{x} {n}"));
            put(seed, "unique firstName", v);
            let v = f.unique_text("last_name", Faker::last_name, |x, n| format!("{x} {n}"));
            put(seed, "unique lastName", v);
            let v = f.unique_text("user_name", Faker::user_name, |x, n| format!("{x}{n}"));
            put(seed, "unique userName", v);
            let v = f.unique_text("slug", Faker::slug, |x, n| format!("{x}-{n}"));
            put(seed, "unique slug", v);
            let v = f.unique_text("company", Faker::company, |x, n| format!("{x} {n}"));
            put(seed, "unique company", v);
            let v = f.unique_text("phone_number", Faker::phone_number, |x, n| format!("{x} x{n}"));
            put(seed, "unique phoneNumber", v);
            let v = f.unique_text("url", Faker::url, |x, n| format!("{x}/{n}"));
            put(seed, "unique url", v);
        }
        for _ in 0..12 {
            let v = f.unique_number(1, 10).map(|n| n.to_string()).unwrap_or_else(|| "none".into());
            put(seed, "unique integer 1 10", v);
        }
        for _ in 0..64 {
            let v = f.unique_alphanumeric(1).unwrap_or_else(|| "none".into());
            put(seed, "unique alphanumeric 1", v);
        }
    }
    print!("{out}");
}
