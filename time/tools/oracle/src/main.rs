//! Writes the cases `time`'s tests compare against, as Jiff 0.2.46 answers them, reading the system's tz database
//! (`TZDIR` or /usr/share/zoneinfo). Usage: `cargo run --release -- OUT_DIR`. Lines are tab-separated; see the README.
use jiff::civil::DateTime;
use jiff::fmt::strtime;
use jiff::tz::{TimeZone, TimeZoneDatabase};
use jiff::{RoundMode, Span, Timestamp, Unit, Zoned, ZonedRound};
use std::fmt::Write as _;
use std::io::Write;

struct Rng(u64);
impl Rng {
    fn next(&mut self) -> u64 {
        self.0 ^= self.0 << 13;
        self.0 ^= self.0 >> 7;
        self.0 ^= self.0 << 17;
        self.0
    }
    fn below(&mut self, n: u64) -> u64 {
        self.next() % n
    }
    fn range(&mut self, lo: i64, hi: i64) -> i64 {
        lo + self.below((hi - lo + 1) as u64) as i64
    }
}

const UNITS: [(Unit, &str); 10] = [
    (Unit::Year, "year"),
    (Unit::Month, "month"),
    (Unit::Week, "week"),
    (Unit::Day, "day"),
    (Unit::Hour, "hour"),
    (Unit::Minute, "minute"),
    (Unit::Second, "second"),
    (Unit::Millisecond, "millisecond"),
    (Unit::Microsecond, "microsecond"),
    (Unit::Nanosecond, "nanosecond"),
];

const MODES: [(RoundMode, &str); 9] = [
    (RoundMode::Ceil, "ceil"),
    (RoundMode::Floor, "floor"),
    (RoundMode::Expand, "expand"),
    (RoundMode::Trunc, "trunc"),
    (RoundMode::HalfCeil, "halfCeil"),
    (RoundMode::HalfFloor, "halfFloor"),
    (RoundMode::HalfExpand, "halfExpand"),
    (RoundMode::HalfTrunc, "halfTrunc"),
    (RoundMode::HalfEven, "halfEven"),
];

/// Zones with DST, odd offsets, or history, for the arithmetic cases.
const ZONES: [&str; 16] = [
    "America/New_York",
    "America/Chicago",
    "Europe/London",
    "Europe/Paris",
    "Australia/Lord_Howe",
    "Asia/Kolkata",
    "America/St_Johns",
    "Pacific/Apia",
    "Africa/Casablanca",
    "America/Santiago",
    "Asia/Tehran",
    "Europe/Dublin",
    "Pacific/Chatham",
    "UTC",
    "America/Sao_Paulo",
    "Antarctica/Troll",
];

fn span_text(s: &Span) -> String {
    format!("{s}")
}

/// ADR 0390 writes a year before 0 with four digits (`-0044`), Jiff with six (`-000044`).
fn years(text: String) -> String {
    match text.strip_prefix("-00") {
        Some(rest) if rest.len() > 4 && rest.as_bytes()[4] == b'-' => format!("-{rest}"),
        _ => text,
    }
}

fn result<T: std::fmt::Display, E>(r: Result<T, E>) -> String {
    match r {
        Ok(v) => years(v.to_string()),
        Err(_) => "ERR".to_string(),
    }
}

fn random_zoned(rng: &mut Rng, tz: &TimeZone) -> Zoned {
    // Mostly near now, sometimes far, sometimes right at a transition.
    let secs = match rng.below(4) {
        0 => rng.range(-2_208_988_800, 4_102_444_800),
        1 => rng.range(1_500_000_000, 2_000_000_000),
        _ => {
            let base = Timestamp::from_second(rng.range(946_684_800, 2_000_000_000)).unwrap();
            match tz.following(base).next() {
                Some(t) => t.timestamp().as_second() + rng.range(-7200, 7200),
                None => base.as_second(),
            }
        }
    };
    let nanos = if rng.below(3) == 0 { rng.below(1_000_000_000) as i32 } else { 0 };
    Timestamp::new(secs, nanos).unwrap().to_zoned(tz.clone())
}

fn random_span(rng: &mut Rng) -> Span {
    let mut s = Span::new();
    let neg = rng.below(3) == 0;
    let sg = |v: i64| if neg { -v } else { v };
    for (k, _) in UNITS.iter().enumerate() {
        if rng.below(4) != 0 {
            continue;
        }
        let v = match k {
            0 => rng.range(0, 30),
            1 => rng.range(0, 40),
            2 => rng.range(0, 60),
            3 => rng.range(0, 400),
            4 => rng.range(0, 100),
            5 => rng.range(0, 5000),
            6 => rng.range(0, 200000),
            _ => rng.range(0, 5_000_000),
        };
        s = match k {
            0 => s.years(sg(v)),
            1 => s.months(sg(v)),
            2 => s.weeks(sg(v)),
            3 => s.days(sg(v)),
            4 => s.hours(sg(v)),
            5 => s.minutes(sg(v)),
            6 => s.seconds(sg(v)),
            7 => s.milliseconds(sg(v)),
            8 => s.microseconds(sg(v)),
            _ => s.nanoseconds(sg(v)),
        };
    }
    s
}

fn main() {
    let out = std::env::args().nth(1).expect("an output directory");
    let db = TimeZoneDatabase::from_dir(std::env::var("TZDIR").unwrap_or("/usr/share/zoneinfo".into())).unwrap();
    let mut rng = Rng(0x9E3779B97F4A7C15);

    // Offsets: every zone, every transition from 1900 to 2100 and the second before it, and random instants.
    let mut zones = String::new();
    let mut names: Vec<String> = db.available().map(|n| n.to_string()).collect();
    names.sort();
    let start = Timestamp::from_second(-2_208_988_800).unwrap();
    let end = Timestamp::from_second(4_102_444_800).unwrap();
    for name in &names {
        let Ok(tz) = db.get(name) else { continue };
        let mut instants: Vec<i64> = vec![];
        for t in tz.following(start) {
            if t.timestamp() > end {
                break;
            }
            instants.push(t.timestamp().as_second() - 1);
            instants.push(t.timestamp().as_second());
        }
        for _ in 0..16 {
            instants.push(rng.range(-8_000_000_000, 8_000_000_000));
        }
        for s in instants {
            let ts = Timestamp::from_second(s).unwrap();
            let info = tz.to_offset_info(ts);
            writeln!(
                zones,
                "{name}\t{s}\t{}\t{}\t{}",
                info.offset().seconds(),
                info.abbreviation(),
                info.dst().is_dst() as u8
            )
            .unwrap();
        }
    }
    std::fs::write(format!("{out}/zones.txt"), zones).unwrap();

    // The same for the database Jiff bundles (jiff-tzdb, the release's main data), for the tzdata package: its
    // release on the first line.
    let mut bundled = format!("{}\n", jiff_tzdb::VERSION);
    let mut tzdb_names: Vec<&str> = jiff_tzdb::available().collect();
    tzdb_names.sort();
    for name in tzdb_names {
        let (canonical, bytes) = jiff_tzdb::get(name).unwrap();
        let tz = TimeZone::tzif(canonical, bytes).unwrap();
        let mut instants: Vec<i64> = vec![];
        for t in tz.following(start) {
            if t.timestamp() > end {
                break;
            }
            instants.push(t.timestamp().as_second() - 1);
            instants.push(t.timestamp().as_second());
        }
        for k in 0..8 {
            instants.push(-4_000_000_000 + k * 1_234_567_891);
        }
        for s in instants {
            let info = tz.to_offset_info(Timestamp::from_second(s).unwrap());
            writeln!(
                bundled,
                "{name}\t{s}\t{}\t{}\t{}",
                info.offset().seconds(),
                info.abbreviation(),
                info.dst().is_dst() as u8
            )
            .unwrap();
        }
    }
    std::fs::write(format!("{out}/bundled.txt"), bundled).unwrap();

    // Arithmetic, differences, rounding and the day and month edges.
    let mut ops = String::new();
    for i in 0..6000 {
        let tz = db.get(ZONES[i % ZONES.len()]).unwrap();
        let a = random_zoned(&mut rng, &tz);
        let span = random_span(&mut rng);
        writeln!(ops, "plus\t{a}\t{}\t{}", span_text(&span), result(a.checked_add(span))).unwrap();
        let b = if rng.below(2) == 0 {
            random_zoned(&mut rng, &tz)
        } else {
            match a.checked_add(random_span(&mut rng)) {
                Ok(b) => b,
                Err(_) => continue,
            }
        };
        let (unit, uname) = UNITS[rng.below(10) as usize];
        let until = a.until((unit, &b)).map(|s| span_text(&s));
        writeln!(ops, "until\t{a}\t{b}\t{uname}\t{}", result(until)).unwrap();
        let (unit, uname) = UNITS[3 + rng.below(7) as usize];
        let (mode, mname) = MODES[rng.below(9) as usize];
        writeln!(ops, "round\t{a}\t{uname}\t{mname}\t{}", result(a.round(ZonedRound::new().smallest(unit).mode(mode))))
            .unwrap();
        writeln!(
            ops,
            "edges\t{a}\t{}\t{}\t{}\t{}",
            result(a.start_of_day()),
            result(a.end_of_day()),
            result(a.first_of_month()),
            result(a.last_of_month())
        )
        .unwrap();
        writeln!(ops, "format\t{a}\t%Y-%m-%d %H:%M:%S %Z %Q %:z\t{}", a.strftime("%Y-%m-%d %H:%M:%S %Z %Q %:z")).unwrap();
    }
    std::fs::write(format!("{out}/zoned.txt"), ops).unwrap();

    // Reading by pattern: formatted text read back, and texts changed so that some fail.
    let patterns = [
        ("date", "%Y-%m-%d"),
        ("date", "%d/%m/%Y"),
        ("date", "%-d %B %Y"),
        ("date", "%a, %d %b %Y"),
        ("date", "%A %e %b %y"),
        ("date", "%Y %j"),
        ("date", "%F"),
        ("date", "%m/%d/%y"),
        ("time", "%H:%M"),
        ("time", "%I:%M %p"),
        ("time", "%T.%f"),
        ("time", "%H%M%S"),
        ("dateTime", "%Y-%m-%dT%H:%M:%S"),
        ("dateTime", "%d.%m.%Y %H:%M"),
        ("dateTime", "%b %e %Y %l:%M:%S %P"),
        ("offsetDateTime", "%Y-%m-%dT%H:%M:%S%z"),
        ("offsetDateTime", "%Y-%m-%d %H:%M:%S %:z"),
        ("offsetDateTime", "%s"),
        ("zoned", "%Y-%m-%d %H:%M:%S %Q"),
        ("zoned", "%Y-%m-%d %H:%M %:z %Q"),
        ("zoned", "%F %T %z"),
    ];
    let mut parse = String::new();
    for i in 0..4000 {
        let (kind, pattern) = patterns[i % patterns.len()];
        let tz = db.get(ZONES[rng.below(ZONES.len() as u64) as usize]).unwrap();
        let z = random_zoned(&mut rng, &tz);
        let mut text = z.strftime(pattern).to_string();
        match rng.below(8) {
            0 => text = text.to_uppercase(),
            1 => text = text.replacen(' ', "   ", 1),
            2 if !text.is_empty() => {
                let k = rng.below(text.len() as u64) as usize;
                if text.is_char_boundary(k) && text.is_char_boundary(k + 1) {
                    text.remove(k);
                }
            }
            3 => text.push('0'),
            4 => text = format!(" {text}"),
            _ => {}
        }
        if text.contains('\t') || text.contains('\n') {
            continue;
        }
        let got = match kind {
            "date" => result(strtime::parse(pattern, &text).and_then(|t| t.to_date())),
            "time" => result(strtime::parse(pattern, &text).and_then(|t| t.to_time())),
            "dateTime" => result(strtime::parse(pattern, &text).and_then(|t| t.to_datetime())),
            "offsetDateTime" => match strtime::parse(pattern, &text) {
                Ok(t) => match (t.to_timestamp(), t.offset()) {
                    (Ok(ts), off) => {
                        let off = off.unwrap_or(jiff::tz::Offset::UTC);
                        format!("{}", ts.to_zoned(TimeZone::fixed(off)).datetime()) + &off_text(off.seconds())
                    }
                    _ => "ERR".to_string(),
                },
                Err(_) => "ERR".to_string(),
            },
            _ => result(strtime::parse(pattern, &text).and_then(|t| t.to_zoned_with(&db))),
        };
        writeln!(parse, "{kind}\t{pattern}\t{text}\t{got}").unwrap();
    }
    // Fixed cases that probe the rules.
    for (kind, pattern, text) in [
        ("date", "%Y-%m-%d", "2024-02-30"),
        ("date", "%Y-%m-%d", "2024-2-3"),
        ("date", "%Y-%m-%d", " 2024- 2- 3"),
        ("date", "%Y%m%d", "20240203"),
        ("date", "%d %B %Y", "3 february 2024"),
        ("date", "%d %b %Y", "3 Febr 2024"),
        ("date", "%a %Y-%m-%d", "Mon 2024-06-03"),
        ("date", "%a %Y-%m-%d", "Tue 2024-06-03"),
        ("date", "%A %Y-%m-%d", "mon 2024-06-03"),
        ("date", "%y-%m-%d", "68-01-01"),
        ("date", "%y-%m-%d", "69-01-01"),
        ("date", "%Y-%m-%d", "-0044-03-15"),
        ("date", "%Y-%m-%d", "+2024-03-15"),
        ("date", "%Y %j", "2024 366"),
        ("date", "%Y %j", "2023 366"),
        ("date", "%m/%d", "03/15"),
        ("time", "%H:%M:%S", "23:59:60"),
        ("time", "%I %p", "12 AM"),
        ("time", "%I %p", "12 pm"),
        ("time", "%H %p", "13 am"),
        ("time", "%M", "30"),
        ("time", "%H:%M:%S.%f", "10:00:00.1234567891"),
        ("time", "%H:%M:%S%.f", "10:00:00"),
        ("time", "%Z", "EST"),
        ("time", "%H:%M", "10:00 "),
        ("time", "%H:%M ", "10:00"),
        ("time", "%H:%M", "10:5"),
        ("time", "%3H", "007"),
        ("time", "%-H", "07"),
        ("zoned", "%Y-%m-%d %H:%M %Q", "2024-03-10 02:30 America/New_York"),
        ("zoned", "%Y-%m-%d %H:%M %Q", "2024-11-03 01:30 America/New_York"),
        ("zoned", "%Y-%m-%d %H:%M %z %Q", "2024-11-03 01:30 -0500 America/New_York"),
        ("zoned", "%Y-%m-%d %H:%M %z %Q", "2024-11-03 01:30 -0600 America/New_York"),
        ("zoned", "%Y-%m-%d %H:%M %Q", "2024-11-03 01:30 +05:30"),
        ("zoned", "%Y-%m-%d %H:%M %Q", "2024-11-03 01:30 Nowhere/Special"),
        ("zoned", "%Y-%m-%d %H:%M", "2024-11-03 01:30"),
        ("zoned", "%s %Q", "1700000000 Europe/Paris"),
        ("offsetDateTime", "%Y-%m-%d %H:%M %z", "2024-11-03 01:30 +053045"),
        ("offsetDateTime", "%Y-%m-%d %H:%M %:z", "2024-11-03 01:30 +05:30:45"),
        ("offsetDateTime", "%Y-%m-%d %H:%M %z", "2024-11-03 01:30 +05"),
    ] {
        let got = match kind {
            "date" => result(strtime::parse(pattern, text).and_then(|t| t.to_date())),
            "time" => result(strtime::parse(pattern, text).and_then(|t| t.to_time())),
            "offsetDateTime" => match strtime::parse(pattern, text).and_then(|t| {
                let off = t.offset().unwrap_or(jiff::tz::Offset::UTC);
                t.to_timestamp().map(|ts| (ts, off))
            }) {
                Ok((ts, off)) => {
                    format!("{}", ts.to_zoned(TimeZone::fixed(off)).datetime()) + &off_text(off.seconds())
                }
                Err(_) => "ERR".to_string(),
            },
            _ => result(strtime::parse(pattern, text).and_then(|t| t.to_zoned_with(&db))),
        };
        writeln!(parse, "{kind}\t{pattern}\t{text}\t{got}").unwrap();
    }
    std::fs::write(format!("{out}/parse.txt"), parse).unwrap();

    // RFC 9557 and spans as text.
    let mut texts = String::new();
    for text in [
        "2024-03-10T02:30:00[America/New_York]",
        "2024-11-03T01:30:00[America/New_York]",
        "2024-11-03T01:30:00-05:00[America/New_York]",
        "2024-11-03T01:30:00-06:00[America/New_York]",
        "2024-11-03T01:30:00-04:00[America/New_York]",
        "2024-11-03T06:30:00Z[America/New_York]",
        "2024-11-03T06:30:00z[Europe/Paris]",
        "2024-06-01T12:00:00+05:30[+05:30]",
        "2024-06-01T12:00:00[-03:00]",
        "2024-06-01T12:00:00.123456789+02:00[Europe/Berlin]",
        "2024-06-01T12:00+02:00[Europe/Berlin]",
        "2024-06-01 12:00:00+02:00[Europe/Berlin]",
        "2024-06-01t12:00:00+02:00[!Europe/Berlin]",
        "2024-06-01T12:00:00+02:00[Europe/Berlin][u-ca=iso8601]",
        "2024-06-01T12:00:00+02:00[Europe/Berlin][foo=bar]",
        "2024-06-01T12:00:00+02:00[Europe/Berlin][!foo=bar]",
        "2024-06-01T12:00:00+02:00",
        "2024-06-01T12:00:00+0200[Europe/Berlin]",
        "2024-06-01T12:00:00+02[Europe/Berlin]",
        "2024-06-01T12:00:60+02:00[Europe/Berlin]",
        "1850-01-01T00:00:00[Europe/Amsterdam]",
        "2024-06-01T12:00:00+02:00[Nowhere/Special]",
        "2024-02-30T12:00:00[UTC]",
        "2024-06-01T12:00:00[UTC]",
    ] {
        writeln!(texts, "zoned\t{text}\t{}", result(text.parse::<Zoned>())).unwrap();
    }
    for text in [
        "P1Y2M3DT4H5M6S", "P1Y", "-P1D", "PT0S", "P0D", "PT1.5H", "PT1.5M", "PT0.25S", "PT1.123456789S",
        "PT1.1234567891S", "P1W", "p1y2m", "+P1D", "P", "PT", "P1D2Y", "PT1H2H", "P1.5D", "PT1H1.5M", "PT1.5H1M",
        "P19998Y", "P19999Y", "PT175307616H", "P1Y1W", "-PT36H", "P1DT", "PT10000000000S",
    ] {
        writeln!(texts, "span\t{text}\t{}", result(text.parse::<Span>())).unwrap();
    }
    std::fs::write(format!("{out}/text.txt"), texts).unwrap();
    let _ = std::io::stdout().flush();
    let _ = DateTime::default();
}

fn off_text(s: i32) -> String {
    if s == 0 {
        return "Z".to_string();
    }
    let sign = if s < 0 { '-' } else { '+' };
    let a = s.abs();
    let mut t = format!("{sign}{:02}:{:02}", a / 3600, a / 60 % 60);
    if a % 60 != 0 {
        t += &format!(":{:02}", a % 60);
    }
    t
}
