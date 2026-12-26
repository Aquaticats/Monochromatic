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
/// Import the standard stream helpers and the writer trait so tests can pass any output buffer.
/// What:
///     `io::stderr` gives the diagnostic stream,
///     `Write` is the trait of anything that accepts bytes and reports write failures,
///     and its sibling `BufWriter` adds an extra buffer around another writer.
/// Why:
///     Taking any writer lets `main` pass standard output and tests pass a memory buffer,
///     while a skipped deleted file reports its one-line notice on standard error.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in: NodeJS.WritableStream and process.stderr.
/// ```
use std::io::{
    self,
    Write,
};
/// Import the owned path type for the checkout root and each tracked file.
/// What:
///     `PathBuf` owns a file system path;
///     its sibling `Path` borrows one.
/// Why:
///     Joining the checkout root with a repository-relative path gives an owned full path for each file.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in: string paths.
/// ```
use std::path::PathBuf;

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
///     `validate_pairs` checks the never-compared pairs,
///     and `pairs_of_files` spells out the folders in them.
/// Why:
///     Every settings check happens before the scan prints its first line.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { isExcluded, load, pairsOfFiles, validatePairs } from './settings.ts';
/// ```
use crate::settings::{
    Settings,
    is_excluded,
    load,
    pairs_of_files,
    validate_pairs,
};
/// Import the checkout-root lookup,
/// tracked-file listing and Markdown check.
/// What:
///     `repository_root` finds the checkout root from any starting folder,
///     `tracked_paths` asks Git for every tracked path at that root,
///     and `is_markdown_path` says which are Markdown.
/// Why:
///     Root-relative paths and root settings let the scan start from any folder,
///     and only tracked Markdown files are candidates for passages.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { isMarkdownPath, trackedPaths } from './tracked_files.ts';
/// ```
use crate::tracked_files::{
    is_markdown_path,
    repository_root,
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
///     Writes the one-line notice that a tracked file is missing from the working tree.
/// Why:
///     A deleted file is normal when other sessions share the checkout,
///     and the scan skips it while still saying which path it skipped.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function reportDeletedTrackedFile(path: string): void {
///   process.stderr.write(`duplicate-prose: ${path}: tracked file is deleted in the working tree; skipping it\n`);
/// }
/// ```
fn report_deleted_tracked_file(path: &str) {
    // `io::stderr()` gives the diagnostic stream, kept separate from the JSON passage lines.
    let stderr = io::stderr();
    // `lock()` borrows the diagnostic stream for the one line.
    let mut errors = stderr.lock();
    // The write error is ignored because a closed stderr must not stop the remaining files.
    let _ = writeln!(
        errors,
        "duplicate-prose: {path}: tracked file is deleted in the working tree; skipping it"
    );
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
///     The setting the score command needs beside the visited passages.
/// Why:
///     The score command skips the configured pairs of files,
///     which the scan already loaded and checked.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type ScanEnvironment = { neverComparedPairs: [string, string][] };
/// ```
pub(crate) struct ScanEnvironment {
    /// The checked pairs of Markdown paths that are never compared with each other.
    pub(crate) never_compared_pairs: Vec<[String; 2]>,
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
/// function visitPassages<F extends (path: string, passage: Passage) => Result<(), string>>(visit: F): Result<void, string>
/// ```
pub(crate) fn visit_passages<F>(visit: F) -> Result<(), String>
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
    // The scan's returned environment is unneeded by embed, so `_environment` discards it.
    let _environment: ScanEnvironment = scan_passages(visit)?;
    return Ok(());
}

/// What:
///     Scans every listed passage and returns the checkout facts the score command needs later.
/// Why:
///     The score command must read texts on demand and skip never-compared pairs,
///     so it needs the root path and the checked pair list from the same scan.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function scanPassages<F>(visit: F): ScanEnvironment
/// ```
pub(crate) fn scan_passages<F>(mut visit: F) -> Result<ScanEnvironment, String>
where
    // The same visitor bound as `visit_passages`; this inner function receives it directly.
    F: FnMut(&str, &Passage) -> Result<(), String>,
{
    // `repository_root` finds the checkout root from whatever folder the command starts in.
    let repository_root: PathBuf = repository_root()?;
    // Reading the settings first refuses a broken config before any other command runs.
    let settings: Settings = load(repository_root.as_path())?;
    // The generated-path list must exist; this call stops the run when the command is missing or fails.
    let generated_paths = whole_file_generated_paths(repository_root.as_path())?;
    let tracked: Vec<String> = tracked_paths(repository_root.as_path())?;
    // `BTreeSet<&str>` borrows each tracked path so lookups allocate nothing.
    let tracked_set: BTreeSet<&str> = tracked.iter().map(String::as_str).collect();
    // Check every never-compared pair before scanning, so a bad pair prints no partial passage list.
    validate_pairs(settings.never_compared_pairs.as_slice(), &tracked_set)?;
    // Folders in the pairs become the files below them, which is what the comparison looks up.
    let never_compared_pairs: Vec<[String; 2]> =
        pairs_of_files(settings.never_compared_pairs.as_slice(), &tracked_set);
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
        // `repository_root.join` builds the full path from the checkout root and the Git path.
        let full_path: PathBuf = repository_root.join(path.as_str());
        // `symlink_metadata` reads the path's own entry without following a symbolic link.
        let metadata = match fs::symlink_metadata(&full_path) {
            // A path that exists gives its own file type.
            Ok(value) => value,
            // A path absent from the working tree was deleted by another session and is skipped.
            Err(error) if error.kind() == io::ErrorKind::NotFound => {
                report_deleted_tracked_file(path.as_str());
                continue;
            }
            // Any other metadata failure means an existing file cannot be read and stops the scan.
            Err(error) => {
                return Err(format!(
                    "{path}: cannot read tracked Markdown file: {error}; check that the file is readable UTF-8 text, then run duplicate-prose again"
                ));
            }
        };
        // A tracked symbolic link is left out so it does not repeat its target's passages.
        if metadata.file_type().is_symlink() {
            continue;
        }
        // `read_to_string` reads this file only; the string is dropped at the end of the loop body.
        let source: String = match fs::read_to_string(&full_path) {
            // A readable UTF-8 file gives its whole source text.
            Ok(value) => value,
            // A file deleted between the metadata check and the read is skipped the same way.
            Err(error) if error.kind() == io::ErrorKind::NotFound => {
                report_deleted_tracked_file(path.as_str());
                continue;
            }
            // A file that exists but cannot be read or is not UTF-8 still stops the scan.
            Err(error) => {
                return Err(format!(
                    "{path}: cannot read tracked Markdown file: {error}; check that the file is readable UTF-8 text, then run duplicate-prose again"
                ));
            }
        };
        let passages: Vec<Passage> = passages_of_markdown(source.as_str());
        for passage in passages {
            // Call the caller's visitor with a borrowed path and passage; its error stops the scan.
            visit(path.as_str(), &passage)?;
        }
    }
    return Ok(ScanEnvironment {
        never_compared_pairs,
    });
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
