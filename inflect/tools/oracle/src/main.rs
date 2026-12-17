// Prints, for each word read from standard input (one a line), the word, its plural and its singular by the
// `pluralizer` crate 0.6.0, separated by tabs: the expected values of inflect's tests/cases.txt.
use std::io::{self, BufRead, Write};

fn main() {
    let stdin = io::stdin();
    let mut out = io::BufWriter::new(io::stdout());
    for line in stdin.lock().lines() {
        let word = line.expect("a line");
        if word.is_empty() {
            continue;
        }
        let plural = pluralizer::pluralize(&word, 2, false);
        let singular = pluralizer::pluralize(&word, 1, false);
        writeln!(out, "{word}\t{plural}\t{singular}").expect("write");
    }
}
