//! What:
//! `chromapm catalog-specifiers --folder <folder> [<manifest>...]`:
//! judges manifest bytes the caller sends on standard input against the workspace bytes it sends there too,
//! and prints one JSON object on each line for every finding.
//! Why:
//! The Git wrapper judges what a commit would save,
//! which can differ from the files in the folder,
//! so the command reads no file under the folder,
//! starts no program,
//! uses no network and writes nothing.
//! Its answer is the same as the wrapper's catalog-specifier policy
//! because both call the `monochromatic-catalog-specifier` crate.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // const lines = findingsAsJsonLines(folder, manifests, process.stdin);
//! // process.stdout.write(lines);
//! ```

/// Import `ArgMatches` from `clap`,
/// the parsed command line this verb reads its arguments from.
/// What:
/// `ArgMatches` is clap's record of the options and positionals already parsed.
/// Why:
/// The folder and manifest paths are clap arguments;
/// the stream and the rule have no command-line state.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // const args = parseArgs(process.argv.slice(2));
/// ```
use clap::ArgMatches;
/// Import `OsString` from `std::ffi`.
/// What:
/// `OsString` is owned operating-system text,
/// whose borrowed sibling is `OsStr`.
/// Why:
/// A manifest path may hold bytes that are not UTF-8,
/// and clap hands those paths over as `OsString`.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Node keeps a path as a string or a Buffer.
/// ```
use std::ffi::OsString;

/// Imports the rule's report builder from `super::super::catalog_specifiers`.
/// What:
/// `findings_as_json_lines` reads the caller's framed bytes and answers the report text.
/// Why:
/// This verb only passes clap's arguments and standard input to it and prints what it answers.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { findingsAsJsonLines } from '../catalog-specifiers.ts';
/// ```
use super::super::catalog_specifiers::findings_as_json_lines;

/// What:
/// `pub(super) fn catalog_specifiers_verb(matches: &ArgMatches) -> i32` runs the command
/// and returns the process exit code.
/// Why:
/// The report is the command's whole product,
/// so a report that did not reach standard output whole ends non-zero,
/// while findings themselves still end 0;
/// an unreadable workspace or input ends 1 with one named line on standard error.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function catalogSpecifiersVerb(matches: ArgMatches): number {
///   const text = findingsAsJsonLines(folder, manifests, process.stdin);
///   process.stdout.write(text);
///   return 0;
/// }
/// ```
pub(super) fn catalog_specifiers_verb(matches: &ArgMatches) -> i32 {
    // What: the folder whose relative manifest paths the finding names.
    // Why: clap requires the option, so the empty fallback is unreachable on a valid command line.
    let folder: &str = matches
        .get_one::<String>("folder")
        .map(String::as_str)
        .unwrap_or("");
    // What: the manifest paths to judge, in the order their content frames follow on standard input.
    // Why: an absent value means no manifest was given, which judges nothing.
    let manifests: Vec<OsString> = match matches.get_many::<OsString>("manifest") {
        Some(values) => values.cloned().collect(),
        None => Vec::new(),
    };
    // What: the process's standard input, locked for the one read of the framed bytes.
    // Why: the caller writes the snapshot's bytes on standard input.
    let mut input = std::io::stdin().lock();
    // What: the call's answer, either the JSON lines or one reason it could not be built.
    // Why: both the workspace parser and the frame reader report a failure as one sentence.
    let outcome: Result<String, String> =
        findings_as_json_lines(folder, manifests.as_slice(), &mut input);
    return match outcome {
        Ok(lines) => {
            crate::notices::report(lines.as_str()).the_status_when_the_report_is_the_only_product(0)
        }
        Err(reason) => {
            crate::notices::say(&format!("chromapm catalog-specifiers: {reason}"));
            1
        }
    };
}
