//! What:
//! Times the JSONC crate of this checkout against the released one.
//! Why:
//! A change that should make the crate faster has to show it on a busy machine,
//! so both versions run in turns and only their ratio counts.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! for (const document of documents()) for (const job of jobs) report(document, job);
//! ```

/// The documents to time.
mod documents;

/// What:
/// Import a fence for the optimizer.
/// `black_box` gives back what it is given,
/// and the compiler has to assume that the value was used.
/// Why:
/// Work whose result nobody uses would be left out of the program.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // No equivalent: a TS engine does not remove a call with effects it cannot see.
/// ```
use std::hint::black_box;

/// What:
/// Import the stopwatch.
/// `Instant` is a moment on a clock that only runs forward.
/// Why:
/// Every job is timed.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const started = performance.now();
/// ```
use std::time::Instant;

/// What:
/// Import the documents.
/// Why:
/// Both versions read the same texts.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { type Document, documents } from './documents.ts';
/// ```
use documents::{
    Document,
    documents,
};

/// What:
/// How many rounds each job gets.
/// Why:
/// The middle of them stays put when another program gets in the way of a few.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const ROUNDS = 41;
/// ```
const ROUNDS: usize = 41;

/// What:
/// One job in both versions.
/// Why:
/// The two versions are two crates to Rust,
/// so each needs a function of its own.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type Job = { name: string; released: (text: string) => void; here: (text: string) => void };
/// ```
struct Job {
    /// What the report calls it.
    name: &'static str,
    /// The job with the released crate.
    released: fn(&str),
    /// The job with the crate of this checkout.
    here: fn(&str),
}

/// Parses with the released crate.
fn parse_released(text: &str) {
    black_box(released::parse_jsonc(text).expect("valid document"));
}

/// Parses with this checkout.
fn parse_here(text: &str) {
    black_box(monochromatic_jsonc_edit::parse_jsonc(text).expect("valid document"));
}

/// Parses with places,
/// with the released crate.
fn spans_released(text: &str) {
    black_box(released::parse_jsonc_with_spans(text).expect("valid document"));
}

/// Parses with places,
/// with this checkout.
fn spans_here(text: &str) {
    black_box(monochromatic_jsonc_edit::parse_jsonc_with_spans(text).expect("valid document"));
}

/// Parses and writes with the released crate.
fn rewrite_released(text: &str) {
    let value = released::parse_jsonc(text).expect("valid document");
    black_box(released::emit_jsonc_value(&value));
}

/// Parses and writes with this checkout.
fn rewrite_here(text: &str) {
    let value = monochromatic_jsonc_edit::parse_jsonc(text).expect("valid document");
    black_box(monochromatic_jsonc_edit::emit_jsonc_value(&value));
}

/// Everything that is timed.
const JOBS: [Job; 3] = [
    Job {
        name: "parse",
        released: parse_released,
        here: parse_here,
    },
    Job {
        name: "parse with places",
        released: spans_released,
        here: spans_here,
    },
    Job {
        name: "parse and write",
        released: rewrite_released,
        here: rewrite_here,
    },
];

/// What:
/// Gives the seconds that a job takes on a text.
/// Why:
/// Both versions and the control are timed in the same way.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function seconds(job: (text: string) => void, text: string): number
/// ```
fn seconds(
    job: fn(&str),
    text: &str,
) -> f64 {
    let started: Instant = Instant::now();
    job(text);
    return started.elapsed().as_secs_f64();
}

/// What:
/// Words the middle,
/// the lowest and the highest of a list of ratios.
/// `&mut [f64]` lends the list and allows it to be put in order.
/// Why:
/// The range says how much the middle can be trusted.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function middleAndRange(ratios: number[]): string
/// ```
fn middle_and_range(ratios: &mut [f64]) -> String {
    ratios.sort_by(f64::total_cmp);
    return format!(
        "{:.2} ({:.2} to {:.2})",
        ratios[ratios.len() / 2],
        ratios[0],
        ratios[ratios.len() - 1]
    );
}

/// What:
/// Times one job on one document and prints a line.
/// Why:
/// The release is timed before and after this checkout,
/// so a machine that gets busier in between shows up in the control.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function report(document: Document, job: Job): void
/// ```
fn report(
    document: &Document,
    job: &Job,
) {
    let mut ratios: Vec<f64> = Vec::with_capacity(ROUNDS);
    let mut controls: Vec<f64> = Vec::with_capacity(ROUNDS);
    let mut fastest: f64 = f64::INFINITY;
    for _ in 0..ROUNDS {
        let before: f64 = seconds(job.released, &document.text);
        let here: f64 = seconds(job.here, &document.text);
        let after: f64 = seconds(job.released, &document.text);
        ratios.push(here / before);
        controls.push(after / before);
        fastest = fastest.min(here);
    }
    let megabytes: f64 = document.text.len() as f64 / 1e6;
    println!(
        "{:<18} {:<18} {:<24} control {:<24} best {:.0} MB/s",
        document.name,
        job.name,
        middle_and_range(&mut ratios),
        middle_and_range(&mut controls),
        megabytes / fastest
    );
}

/// Times every job on every document,
/// and on every file named behind the command.
fn main() {
    let mut all: Vec<Document> = documents();
    for path in std::env::args().skip(1) {
        let text: String = std::fs::read_to_string(&path).expect("read the named file");
        all.push(Document {
            name: path,
            text,
        });
    }
    println!("time of this checkout / time of the release: middle (lowest to highest)");
    for document in &all {
        for job in &JOBS {
            report(document, job);
        }
    }
}
