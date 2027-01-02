#![allow(dead_code)]
//! What:
//!     Reads the stand-in's call log either as text or as one word list per call.
//! Why:
//!     These helpers stood as copies in the tests of this package and are kept here once.

/// Import a type the helpers in this module use.
use std::fs;
/// Import a type the helpers in this module use.
use std::path::Path;

/// Read the stand-in's call log,
/// or empty text when it was never called.
pub(crate) fn calls_log(state: &Path) -> String {
    return fs::read_to_string(state.join("calls.jsonl")).unwrap_or_default();
}

/// Read the stand-in's call log as one word list per call.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const calls = (state) => readFileSync(join(state, 'calls.jsonl'), 'utf8').trim().split('\n').filter(Boolean).map(JSON.parse);
/// ```
pub(crate) fn calls_of(state: &Path) -> Vec<Vec<String>> {
    let text: String = fs::read_to_string(state.join("calls.jsonl")).unwrap_or_default();
    let mut calls: Vec<Vec<String>> = Vec::new();
    for line in text.lines() {
        if line.is_empty() {
            continue;
        }
        calls.push(
            serde_json::from_str::<Vec<String>>(line).expect("each call line must be a JSON array"),
        );
    }
    return calls;
}
