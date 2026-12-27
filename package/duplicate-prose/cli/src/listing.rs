//! What:
//!     Runs the `places` command:
//!     checks the settings and the generated-path list,
//!     reads one tracked Markdown file at a time,
//!     and either prints each place as one JSON line or hands it to a visitor.
//! Why:
//!     Reading one file and printing each line as it is found keeps memory small
//!     and starts output before the scan finishes;
//!     the visitor lets `embed` read the same places in the same order without a second scan.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // listPlaces(output: Writer): void
//! // visitPlaces(visit: (path: string, place: Place) => void): void
//! ```

/// Import the derive that turns a place record into JSON.
/// What:
///     `Serialize` is the trait behind the derive that writes struct fields as JSON members;
///     its sibling `Deserialize` reads JSON into a Rust type.
/// Why:
///     Each printed line is one JSON object with exactly path,
/// headingLine,
/// titles,
/// number,
/// words,
/// paragraphFirstLines and text.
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
/// Import the place extractor and its record.
/// What:
///     `places_of_markdown` turns one source text into its places,
///     and `Place` carries the heading,
///     numbered cut,
///     text,
///     word count and paragraph lines.
/// Why:
///     This module loops files and prints what the extractor returns.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { placesOfMarkdown, type Place } from './places.ts';
/// ```
use crate::places::{
    Place,
    places_of_markdown,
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
///     and only tracked Markdown files are candidates for places.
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
/// type PlaceRecord = { path: string; headingLine: number; titles: string; number: number; words: number; paragraphFirstLines: number[]; text: string };
/// ```
#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
struct PlaceRecord<'a> {
    /// Repository-relative path of the Markdown file.
    path: &'a str,
    /// 1-based line of the place heading,
    /// or 0 for text before the first heading.
    heading_line: usize,
    /// Heading titles from the outermost heading down to this place's heading.
    titles: &'a str,
    /// Zero-based number of this place below its heading.
    number: usize,
    /// How many words the place text holds.
    words: usize,
    /// 1-based first source line of each paragraph in the place.
    paragraph_first_lines: &'a [usize],
    /// Place text with its paragraphs joined by line breaks.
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
    // `io::stderr()` gives the diagnostic stream, kept separate from the JSON place lines.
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
///     Scans every tracked Markdown file and writes one JSON line per place to `output`.
/// Why:
///     This is the single library entry point behind `duplicate-prose places`,
///     and it never collects more than one file's places at a time.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function listPlaces(output: Writable): void // throws a message naming the file and the fix
/// ```
pub fn list_places<W: Write>(output: &mut W) -> Result<(), String> {
    // What:     `|path: &str, place: &Place| -> Result<(), String> { ... }` is a closure:
    //           an inline function with its parameters between vertical bars.
    //           `visit_places` calls it once per place, and `?` returns its error unchanged.
    // Why:      The JSON-line printing borrows `output` and needs no separate named function,
    //           while `visit_places` stays shared with the embedding command.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // visitPlaces((path, place) => {
    //   const line = JSON.stringify({ path, headingLine: place.headingLine, titles: place.titles, number: place.number, words: place.wordCount, paragraphFirstLines: place.paragraphFirstLines, text: place.text });
    //   output.write(line + '\n');
    // });
    // ```
    visit_places(|path: &str, place: &Place| -> Result<(), String> {
        let record: PlaceRecord<'_> = PlaceRecord {
            path,
            heading_line: place.heading_line,
            titles: place.titles.as_str(),
            number: place.number,
            words: place.word_count,
            paragraph_first_lines: place.paragraph_first_lines.as_slice(),
            text: place.text.as_str(),
        };
        // `serde_json::to_string` writes one compact JSON object with no line breaks.
        let line: String = serde_json::to_string(&record).map_err(|error| {
            return format!(
                "{path}: cannot encode a place as JSON: {error}; report this defect with the file, then run duplicate-prose again"
            );
        })?;
        // `writeln!` adds the line break that makes the output JSON Lines.
        writeln!(output, "{line}").map_err(|error| {
            return format!(
                "standard output: cannot write a place line: {error}; check that standard output is open and writable, then run duplicate-prose again"
            );
        })?;
        // What:     `Ok(())` is the success variant of `Result` with the unit value`()`,
        //           Rust's empty tuple that carries no data.
        //           This is the closure's tail expression, so it is the value returned to `visit_places`.
        // Why:      The place line was written and the scan may continue with the next place.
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
            "standard output: cannot flush the place lines: {error}; check that standard output is open and writable, then run duplicate-prose again"
        );
    })?;
    return Ok(());
}

/// What:
///     The setting the score command needs beside the visited places.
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
///     Scans every tracked Markdown file and hands each place to `visit` with its path.
/// Why:
///     The embedding command needs the same tracked,
///     generated and excluded filtering as `places`,
///     one place at a time,
///     without printing JSON lines to standard output.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function visitPlaces<F extends (path: string, place: Place) => Result<(), string>>(visit: F): Result<void, string>
/// ```
pub(crate) fn visit_places<F>(visit: F) -> Result<(), String>
where
    // What:     `F: FnMut(&str, &Place) -> Result<(), String>` is a generic bound:
    //           the caller passes any callable that borrows a path and a place and returns `Ok` or an error,
    //           and `FnMut` lets that callable keep mutable state (such as the embedding command's seen-text map).
    // Why:      One scan serves both commands, and the bound keeps the caller's closure inline with no boxed callback.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // // TS has no compile-time checked closure type parameter here; a function parameter covers it.
    // ```
    F: FnMut(&str, &Place) -> Result<(), String>,
{
    // The scan's returned environment is unneeded by embed, so `_environment` discards it.
    let _environment: ScanEnvironment = scan_places(visit)?;
    return Ok(());
}

/// What:
///     Receives each place the scan visits with its repository path.
/// Why:
///     A named visitor trait lets report collect places without a closure that the lint flags.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// interface PlaceVisitor { visitPlace(path: string, place: Place): void; }
/// ```
pub(crate) trait PlaceVisitor {
    /// Handles one visited place or returns an error that stops the scan.
    fn visit_place(
        &mut self,
        path: &str,
        place: &Place,
    ) -> Result<(), String>;
}

/// What:
///     Adapts a closure visitor to the named place visitor trait.
/// Why:
///     Calls that still pass a closure keep their existing inline signature.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// class ClosurePlaceVisitor { constructor(private visit: (path, place) => void) {} }
/// ```
struct ClosurePlaceVisitor<F> {
    /// The closure this adapter calls for each place.
    closure: F,
}

/// What:
///     Implements the named visitor trait by calling the wrapped closure.
/// Why:
///     Existing closure callers keep working unchanged while report uses a named visitor.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// class ClosurePlaceVisitor implements PlaceVisitor { visitPlace(path, place) { return this.visit(path, place); } }
/// ```
impl<F> PlaceVisitor for ClosurePlaceVisitor<F>
where
    // The closure may change state between places and returns an error to stop the scan.
    F: FnMut(&str, &Place) -> Result<(), String>,
{
    /// What:
    ///     Calls the wrapped closure for one visited place.
    /// Why:
    ///     The scan stops when the closure returns an error.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// visitPlace(path: string, place: Place): void { this.visit(path, place); }
    /// ```
    fn visit_place(
        &mut self,
        path: &str,
        place: &Place,
    ) -> Result<(), String> {
        return (self.closure)(path, place);
    }
}

/// What:
///     Scans every listed place and returns the checkout facts the score command needs later.
/// Why:
///     The score command must read texts on demand and skip never-compared pairs,
///     so it needs the root path and the checked pair list from the same scan.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function scanPlaces<F>(visit: F): ScanEnvironment
/// ```
pub(crate) fn scan_places<F>(visit: F) -> Result<ScanEnvironment, String>
where
    // The same visitor bound as `visit_places`; this inner function receives it directly.
    F: FnMut(&str, &Place) -> Result<(), String>,
{
    // `ClosurePlaceVisitor` wraps the closure in the named visitor trait.
    let mut visitor: ClosurePlaceVisitor<F> = ClosurePlaceVisitor {
        closure: visit,
    };
    return scan_places_with(&mut visitor);
}

/// What:
///     Scans every listed place and hands each one to a named place visitor.
/// Why:
///     Report collects places through a named visitor struct instead of a closure.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function scanPlacesWith(visit: PlaceVisitor): ScanEnvironment
/// ```
pub(crate) fn scan_places_with(visit: &mut dyn PlaceVisitor) -> Result<ScanEnvironment, String> {
    // `repository_root` finds the checkout root from whatever folder the command starts in.
    let repository_root: PathBuf = repository_root()?;
    // Reading the settings first refuses a broken config before any other command runs.
    let settings: Settings = load(repository_root.as_path())?;
    // The generated-path list must exist; this call stops the run when the command is missing or fails.
    let generated_paths = whole_file_generated_paths(repository_root.as_path())?;
    let tracked: Vec<String> = tracked_paths(repository_root.as_path())?;
    // `BTreeSet<&str>` borrows each tracked path so lookups allocate nothing.
    let tracked_set: BTreeSet<&str> = tracked.iter().map(String::as_str).collect();
    // Check every never-compared pair before scanning, so a bad pair prints no partial place list.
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
        // A tracked symbolic link is left out so it does not repeat its target's places.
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
        let places: Vec<Place> = places_of_markdown(source.as_str());
        for place in places {
            // Call the caller's visitor with a borrowed path and place; its error stops the scan.
            visit.visit_place(path.as_str(), &place)?;
        }
    }
    return Ok(ScanEnvironment {
        never_compared_pairs,
    });
}

/// What:
///     The unit controls of listing that need no Git fixture.
/// Why:
///     They check the JSON shape and output write failures through a writer that refuses.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // listing.test.ts
/// ```
#[cfg(test)]
#[path = "listing_tests.rs"]
mod tests;
