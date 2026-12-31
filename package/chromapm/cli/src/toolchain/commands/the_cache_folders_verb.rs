//! What:
//! `chromapm cache-folders [--folder <folder>]`:
//! one tab-separated line per cache,
//! store and build folder,
//! with its path percent-encoded.
//! Why:
//! The Git wrapper's guard and the doctor read this answer instead of naming a manager's folder.

/// Imports the owned operating-system text type.
use std::ffi::OsString;
/// Imports the borrowed path type for the optional folder.
use std::path::{
    Path,
    PathBuf,
};

/// Imports the parser the command line has already run.
use clap::ArgMatches;

/// Imports the folder rules and their report writer.
use super::super::cache_folders::{
    cache_folders,
    platform_this_build_runs_on,
    render_cache_folders,
};

/// Reads one environment variable as bytes.
fn environment_variable(name: &str) -> Option<OsString> {
    return std::env::var_os(name);
}

/// What:
/// Runs `cache-folders` and returns the exit code:
/// 0 when the report reached standard output whole,
/// 1 when it did not.
/// Why:
/// The report is the command's whole product,
/// so a lost write is a failure.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export function cacheFoldersVerb(matches: ParsedArgs): number;
/// ```
pub(super) fn cache_folders_verb(matches: &ArgMatches) -> i32 {
    let folder: Option<&Path> = matches
        .get_one::<PathBuf>("folder")
        .map(PathBuf::as_path);
    let folders = cache_folders(
        &environment_variable,
        platform_this_build_runs_on(),
        folder,
    );
    let report: String = render_cache_folders(folders.as_slice());
    return crate::notices::report(report.as_str())
        .the_status_when_the_report_is_the_only_product(0);
}
