//! What:
//!     Runs the `passages` command:
//!     checks the settings and the generated-path list,
//!     reads one tracked Markdown file at a time,
//!     and either prints each passage as one JSON line or hands it to a visitor.
//! Why:
//!     Reading one file and printing each line as it is found keeps memory small
//!     and starts output before the scan finishes;
//!     the visitor lets `embed` read the same passages in the same order without a second scan.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // listPassages(output: Writer): void
//! // visitPassages(visit: (path: string, passage: Passage) => void): void
//! ```

/// Import the derive that turns a passage record into JSON.
/// What:
///     `Serialize` is the trait behind the derive that writes struct fields as JSON members;
///     its sibling `Deserialize` reads JSON into a Rust type.
/// Why:
///     Each printed line is one JSON object with exactly path,
/// startLine,
/// endLine and text.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in: JSON.stringify(record).
/// ```
use serde::Serialize;
/// Import the set that keeps tracked paths for pair validation.
/// What:
///     `BTreeSet` is a sorted set of borrowed strings;
///     its sibling `HashSet` is unordered and `Vec` keeps duplicates.
/// Why:
///     Pair validation asks membership for each path of a configured pair.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in: new Set(paths).
/// ```
use std::collections::BTreeSet;
/// Import file reading for one Markdown source at a time.
/// What:
///     `std::fs::read_to_string` reads one whole UTF-8 file into an owned `String`.
///     Its sibling `read` returns raw bytes for non-text files.
/// Why:
///     Markdown is UTF-8 text and its parser needs the whole file text for byte offsets.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { readFileSync } from 'node:fs';
/// ```
use std::fs;
/// Import the writer trait so tests can pass any output buffer.
/// What:
///     `Write` is the trait of anything that accepts bytes and reports write failures.
///     Its sibling `BufWriter` adds an extra buffer around another writer.
/// Why:
///     Taking any writer lets `main` pass standard output and tests pass a memory buffer.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in: NodeJS.WritableStream.
/// ```
use std::io::Write;

/// Import the generated-path list reader.
/// What:
///     `whole_file_generated_paths` runs `file-enforcer outputs` and returns the whole-file paths it names.
/// Why:
///     The scan leaves out generated whole files before it opens a Markdown file.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { wholeFileGeneratedPaths } from './generated_paths.ts';
/// ```
use crate::generated_paths::whole_file_generated_paths;
/// Import the passage extractor and its record.
/// What:
///     `passages_of_markdown` turns one source text into its passages,
///     and `Passage` carries the two line numbers and normalized text.
/// Why:
///     This module loops files and prints what the extractor returns.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { passagesOfMarkdown, type Passage } from './passages.ts';
/// ```
use crate::passages::{
    Passage,
    passages_of_markdown,
};
/// Import the settings loader,
/// pair checker and exclusion matcher.
/// What:
///     `load` reads the settings file,
///     `is_excluded` tests one path,
///     and `validate_pairs` checks the never-compared pairs.
/// Why:
///     Every settings check happens before the scan prints its first line.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { isExcluded, load, validatePairs } from './settings.ts';
/// ```
use crate::settings::{
    Settings,
    is_excluded,
    load,
    validate_pairs,
};
/// Import the tracked-file listing and Markdown check.
/// What:
///     `tracked_paths` asks Git for every tracked path,
///     and `is_markdown_path` says which are Markdown.
/// Why:
///     Only tracked Markdown files are candidates for passages.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { isMarkdownPath, trackedPaths } from './tracked_files.ts';
/// ```
use crate::tracked_files::{
    is_markdown_path,
    tracked_paths,
};

/// What:
///     One stdout record with its fields named for JSON.
/// Why:
///     The command's output is a stream of JSON lines with stable member names.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type PassageRecord = { path: string; startLine: number; endLine: number; text: string };
/// ```
#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
struct PassageRecord<'a> {
    /// Repository-relative path of the Markdown file.
    path: &'a str,
    /// First line of the passage,
    /// counted from 1.
    start_line: usize,
    /// Last text line of the passage,
    /// counted from 1.
    end_line: usize,
    /// Passage text with line breaks joined by single spaces.
    text: &'a str,
}

/// What:
///     Scans every tracked Markdown file and writes one JSON line per passage to `output`.
/// Why:
///     This is the single library entry point behind `duplicate-prose passages`,
///     and it never collects more than one file's passages at a time.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function listPassages(output: Writable): void // throws a message naming the file and the fix
/// ```
pub fn list_passages<W: Write>(output: &mut W) -> Result<(), String> {
    // What:     `|path: &str, passage: &Passage| -> Result<(), String> { ... }` is a closure:
    //           an inline function with its parameters between vertical bars.
    //           `visit_passages` calls it once per passage, and `?` returns its error unchanged.
    // Why:      The JSON-line printing borrows `output` and needs no separate named function,
    //           while `visit_passages` stays shared with the embedding command.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // visitPassages((path, passage) => {
    //   const line = JSON.stringify({ path, startLine: passage.startLine, endLine: passage.endLine, text: passage.text });
    //   output.write(line + '\n');
    // });
    // ```
    visit_passages(|path: &str, passage: &Passage| -> Result<(), String> {
        let record: PassageRecord<'_> = PassageRecord {
            path,
            start_line: passage.start_line,
            end_line: passage.end_line,
            text: passage.text.as_str(),
        };
        // `serde_json::to_string` writes one compact JSON object with no line breaks.
        let line: String = serde_json::to_string(&record).map_err(|error| {
            return format!(
                "{path}: cannot encode a passage as JSON: {error}; report this defect with the file, then run duplicate-prose again"
            );
        })?;
        // `writeln!` adds the line break that makes the output JSON Lines.
        writeln!(output, "{line}").map_err(|error| {
            return format!(
                "standard output: cannot write a passage line: {error}; check that standard output is open and writable, then run duplicate-prose again"
            );
        })?;
        // What:     `Ok(())` is the success variant of `Result` with the unit value`()`,
        //           Rust's empty tuple that carries no data.
        //           This is the closure's tail expression, so it is the value returned to `visit_passages`.
        // Why:      The passage line was written and the scan may continue with the next passage.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // return;
        // ```
        return Ok(());
    })?;
    // Flush so a closed pipe or full disk reports its failure before the command ends.
    output.flush().map_err(|error| {
        return format!(
            "standard output: cannot flush the passage lines: {error}; check that standard output is open and writable, then run duplicate-prose again"
        );
    })?;
    return Ok(());
}

/// What:
///     Scans every tracked Markdown file and hands each passage to `visit` with its path.
/// Why:
///     The embedding command needs the same tracked,
///     generated and excluded filtering as `passages`,
///     one passage at a time,
///     without printing JSON lines to standard output.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function visitPassages<F extends (path: string, passage: Passage) => Result<(), string>>(visit: F): Result<(), string>
/// ```
pub(crate) fn visit_passages<F>(mut visit: F) -> Result<(), String>
where
    // What:     `F: FnMut(&str, &Passage) -> Result<(), String>` is a generic bound:
    //           the caller passes any callable that borrows a path and a passage and returns `Ok` or an error,
    //           and `FnMut` lets that callable keep mutable state (such as the embedding command's seen-text map).
    // Why:      One scan serves both commands, and the bound keeps the caller's closure inline with no boxed callback.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // // TS has no compile-time checked closure type parameter here; a function parameter covers it.
    // ```
    F: FnMut(&str, &Passage) -> Result<(), String>,
{
    // Reading the settings first refuses a broken config before any other command runs.
    let settings: Settings = load()?;
    // The generated-path list must exist; this call stops the run when the command is missing or fails.
    let generated_paths = whole_file_generated_paths()?;
    let tracked: Vec<String> = tracked_paths()?;
    // `BTreeSet<&str>` borrows each tracked path so lookups allocate nothing.
    let tracked_set: BTreeSet<&str> = tracked.iter().map(String::as_str).collect();
    // Check every never-compared pair before scanning, so a bad pair prints no partial passage list.
    validate_pairs(settings.never_compared_pairs.as_slice(), &tracked_set)?;
    for path in tracked.iter() {
        if !is_markdown_path(path.as_str()) {
            continue;
        }
        if generated_paths.contains(path) {
            continue;
        }
        if is_excluded(&settings, path.as_str()) {
            continue;
        }
        // `read_to_string` reads this file only; the string is dropped at the end of the loop body.
        let source: String = fs::read_to_string(path).map_err(|error| {
            return format!(
                "{path}: cannot read tracked Markdown file: {error}; check that the file exists and is readable, then run duplicate-prose again"
            );
        })?;
        let passages: Vec<Passage> = passages_of_markdown(source.as_str());
        for passage in passages {
            // Call the caller's visitor with a borrowed path and passage; its error stops the scan.
            visit(path.as_str(), &passage)?;
        }
    }
    return Ok(());
}

/// What:
///     The unit controls of listing that need no Git fixture.
/// Why:
///     They check output write failures through a writer that refuses.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // listing.test.ts
/// ```
#[cfg(test)]
#[path = "listing_tests.rs"]
mod tests;
