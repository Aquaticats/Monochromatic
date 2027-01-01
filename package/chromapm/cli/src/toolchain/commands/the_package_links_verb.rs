//! What:
//! `chromapm package-links --folder <destination> --from <source> [--leave-out <relative>]...`:
//! copies the package links of one folder into another,
//! or one `chromapm package-links: <reason>` line on standard error and status 1.
//! Why:
//! The Git program's merge build folder calls this command instead of knowing `node_modules`,
//! so its destination must match what the Git program used to copy itself.

/// Imports the `clap` type for reading a parsed command line.
use clap::ArgMatches;
/// Imports the borrowed path type for the two folder arguments.
use std::path::Path;

/// Imports the copy builder from `super::super::package_links`.
use super::super::package_links::copy_package_links;

/// What:
/// Runs `package-links` with the arguments `matches` and returns the exit code:
/// 0 when the copy finished,
/// 1 when a folder was refused or a copy failed.
/// Why:
/// The copy writes only below the destination,
/// so a failure is one named line and the status stays the command's own.
pub(super) fn package_links_verb(matches: &ArgMatches) -> i32 {
    let folder: &str = matches
        .get_one::<String>("folder")
        .map(String::as_str)
        .unwrap_or("");
    let from: &str = matches
        .get_one::<String>("from")
        .map(String::as_str)
        .unwrap_or("");
    let leave_outs: Vec<String> = matches
        .get_many::<String>("leave-out")
        .map(|values| return values.cloned().collect())
        .unwrap_or_default();
    return match copy_package_links(Path::new(folder), Path::new(from), leave_outs.as_slice()) {
        Ok(()) => 0,
        Err(reason) => {
            crate::notices::say(&format!("chromapm package-links: {reason}"));
            1
        }
    };
}
