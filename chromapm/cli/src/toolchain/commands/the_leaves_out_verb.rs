//! What:
//! `chromapm leaves-out --folder <folder> --tracked-paths <file>`:
//! writes the NUL-terminated paths of package and build state a copy may leave out,
//! or one `chromapm leaves-out: <reason>` line on standard error and status 1.
//! Why:
//! The Git wrapper calls this read-only command before copying a checkout,
//! so a failure must leave its worktree usable and name the one thing it could not read.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! const answer = pathsACopyMayLeaveOut(folder, trackedPathsFile);
//! process.stdout.write(answer);
//! ```

/// Imports the `clap` type for reading a parsed command line.
use clap::ArgMatches;

/// Imports the borrowed path type for the two folder arguments.
use std::path::Path;

/// Imports the answer builder from `super::super::leaves_out`.
use super::super::leaves_out::paths_a_copy_may_leave_out;

/// What:
/// Runs `leaves-out` with the arguments `matches` and returns the exit code:
/// 0 when the answer reached standard output,
/// 1 when the answer could not be built or written.
/// Why:
/// The answer is this verb's whole product,
/// so a lost write is a failed command,
/// and an unreadable folder or tracked-paths file is one named line.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export function leavesOutVerb(matches: ParsedArgs): number
/// ```
pub(super) fn leaves_out_verb(matches: &ArgMatches) -> i32 {
    let folder: &str = matches
        .get_one::<String>("folder")
        .map(String::as_str)
        .unwrap_or("");
    let tracked_paths_file: &str = matches
        .get_one::<String>("tracked-paths")
        .map(String::as_str)
        .unwrap_or("");
    let whole_build_folders: bool = matches.get_flag("whole-build-folders");
    return match paths_a_copy_may_leave_out(
        Path::new(folder),
        Path::new(tracked_paths_file),
        whole_build_folders,
    ) {
        Ok(answer) => crate::notices::report_bytes(answer.as_slice())
            .the_status_when_the_report_is_the_only_product(0),
        Err(reason) => {
            crate::notices::say(&format!("chromapm leaves-out: {reason}"));
            1
        }
    };
}
