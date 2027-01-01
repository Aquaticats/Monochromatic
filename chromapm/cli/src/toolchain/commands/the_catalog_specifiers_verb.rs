//! What:
//! `chromapm catalog-specifiers` has two calls the Git wrapper makes:
//! `--which` names the paths whose snapshot bytes the check wants,
//! and the plain call judges those framed bytes and prints one JSON object on each line for every finding.
//! Why:
//! The Git wrapper judges what a commit would save,
//! which can differ from the files in the folder,
//! and knows no package manager file names,
//! so chromapm names the files and reads no file under the folder,
//! starts no program,
//! uses no network and writes nothing.
//! Its answer is the same as the wrapper's catalog-specifier policy
//! because both call the `monochromatic-catalog-specifier` crate.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // const wanted = wantedPaths(process.stdin, allTracked, unfinished);
//! // const lines = findingsAsJsonLines(process.stdin);
//! // process.stdout.write(lines);
//! ```

/// Import `ArgMatches` from `clap`,
/// the parsed command line this verb reads its arguments from.
/// What:
/// `ArgMatches` is clap's record of the options and positionals already parsed.
/// Why:
/// The folder and the two switches are clap arguments;
/// the streams and the rule have no command-line state.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // const args = parseArgs(process.argv.slice(2));
/// ```
use clap::ArgMatches;
/// Import `Path` from `std::path`.
/// What:
/// `Path` is the borrowed view of a filesystem path,
/// whose sibling `PathBuf` owns one.
/// Why:
/// `--all-tracked` names a file whose NUL-ended path list is read on the second `--which` call.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // import { readFileSync } from 'node:fs';
/// ```
use std::path::Path;

/// Imports the rule's wanted-path chooser and report builder from `super::super::catalog_specifiers`.
/// What:
/// `wanted_paths` answers the paths the second call takes,
/// and `findings_as_json_lines` reads the framed bytes and answers the report text.
/// Why:
/// This verb only passes clap's arguments and standard input to them and prints what they answer.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { wantedPaths, findingsAsJsonLines } from '../catalog-specifiers.ts';
/// ```
use super::super::catalog_specifiers::{
    findings_as_json_lines,
    wanted_paths,
};
/// Imports the status that asks the caller for every tracked path.
use crate::constants::CATALOG_SPECIFIERS_NEEDS_ALL_TRACKED_EXIT_CODE;

/// What:
/// `pub(super) fn catalog_specifiers_verb(matches: &ArgMatches) -> i32` runs the command
/// and returns the process exit code.
/// Why:
/// The report or the NUL-ended wanted paths are the command's whole product,
/// so a report that did not reach standard output whole ends non-zero,
/// while findings themselves still end 0;
/// an unreadable workspace or input ends 1 with one named line on standard error,
/// and a changed workspace file without `--all-tracked` ends with the status that asks for it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function catalogSpecifiersVerb(matches: ArgMatches): number {
///   if (matches.which) return wantedPathsVerb(matches);
///   const text = findingsAsJsonLines(process.stdin);
///   process.stdout.write(text);
///   return 0;
/// }
/// ```
pub(super) fn catalog_specifiers_verb(matches: &ArgMatches) -> i32 {
    if matches.get_flag("which") {
        let unfinished: bool = matches.get_flag("unfinished");
        let all_tracked_file: Option<&Path> = matches
            .get_one::<String>("all-tracked")
            .map(String::as_str)
            .map(Path::new);
        let mut input = std::io::stdin().lock();
        return match wanted_paths(&mut input, all_tracked_file, unfinished) {
            Ok(Some(paths)) => {
                let mut answer: Vec<u8> = Vec::new();
                for path in paths {
                    answer.extend_from_slice(path.as_slice());
                    answer.push(0);
                }
                crate::notices::report_bytes(answer.as_slice())
                    .the_status_when_the_report_is_the_only_product(0)
            }
            Ok(None) => CATALOG_SPECIFIERS_NEEDS_ALL_TRACKED_EXIT_CODE,
            Err(reason) => {
                crate::notices::say(&format!("chromapm catalog-specifiers: {reason}"));
                1
            }
        };
    }
    let mut input = std::io::stdin().lock();
    let outcome: Result<String, String> = findings_as_json_lines(&mut input);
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
