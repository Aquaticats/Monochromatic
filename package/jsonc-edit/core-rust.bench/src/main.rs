//! What:
//! Times the JSONC crate against `serde_json`.
//! Why:
//! A change that should make the crate faster has to show it on a busy machine,
//! so both libraries run in turns and only their ratio counts.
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
/// Both libraries read the same data.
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
/// One job with both libraries.
/// Why:
/// Only the ratio of the two is reported.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type Job = { name: string; reference: (json: string) => void; here: (jsonc: string) => void };
/// ```
struct Job {
    /// What the report calls it.
    name: &'static str,
    /// The job with `serde_json`.
    reference: fn(&str),
    /// The job with this crate.
    here: fn(&str),
}

/// Reads with `serde_json`.
fn parse_reference(json: &str) {
    black_box(serde_json::from_str::<serde_json::Value>(json).expect("valid document"));
}

/// Reads with this crate.
fn parse_here(jsonc: &str) {
    black_box(monochromatic_jsonc_edit::parse_jsonc(jsonc).expect("valid document"));
}

/// Reads with this crate and notes the place of everything.
fn parse_with_places(jsonc: &str) {
    black_box(monochromatic_jsonc_edit::parse_jsonc_with_spans(jsonc).expect("valid document"));
}

/// Reads and writes with `serde_json`.
fn rewrite_reference(json: &str) {
    let value: serde_json::Value = serde_json::from_str(json).expect("valid document");
    black_box(serde_json::to_string_pretty(&value).expect("a value can be written"));
}

/// Reads and writes with this crate.
fn rewrite_here(jsonc: &str) {
    let value = monochromatic_jsonc_edit::parse_jsonc(jsonc).expect("valid document");
    black_box(monochromatic_jsonc_edit::emit_jsonc_value(&value));
}

/// Everything that is timed.
const JOBS: [Job; 3] = [
    Job {
        name: "parse",
        reference: parse_reference,
        here: parse_here,
    },
    Job {
        name: "parse with places",
        reference: parse_reference,
        here: parse_with_places,
    },
    Job {
        name: "parse and write",
        reference: rewrite_reference,
        here: rewrite_here,
    },
];

/// What:
/// Gives the seconds that a job takes on a text.
/// Why:
/// Both libraries and the control are timed in the same way.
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
/// `serde_json` is timed before and after this crate,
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
        let before: f64 = seconds(job.reference, &document.json);
        let here: f64 = seconds(job.here, &document.jsonc);
        let after: f64 = seconds(job.reference, &document.json);
        ratios.push(here / before);
        controls.push(after / before);
        fastest = fastest.min(here);
    }
    let megabytes: f64 = document.jsonc.len() as f64 / 1e6;
    println!(
        "{:<18} {:<18} {:<24} control {:<24} best {:.0} MB/s",
        document.name,
        job.name,
        middle_and_range(&mut ratios),
        middle_and_range(&mut controls),
        megabytes / fastest
    );
}

/// Times every job on every document.
fn main() {
    println!("time of this crate / time of serde_json: middle (lowest to highest)");
    for document in &documents() {
        for job in &JOBS {
            report(document, job);
        }
    }
}
