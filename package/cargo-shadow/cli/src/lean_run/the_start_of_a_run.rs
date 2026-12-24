//! What:
//! The first step of `cargo-shadow lean run`:
//! correct the mount record,
//! read the mounts,
//! list the checkouts by them.
//! Why:
//! The list of checkouts is the first thing a run judges,
//! so it takes the mounts read after the correction,
//! and no line the run forgets holds anything in this run (issue 7267).
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! export function startTheRun(start: string, state: string | undefined, dryRun: boolean): [string[], MountTable, string[]] | undefined
//! ```

/// Import the listing of checkouts and the question whether a folder is in a repository.
/// What:
///     Two functions of this package.
/// Why:
///     A run outside a repository ends before it writes anything.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { commonGitDirectory, listCheckouts } from '../lean_checkouts.ts'
/// ```
use crate::lean_checkouts::{
    common_git_directory,
    list_checkouts,
};
/// Import the three readings every path is judged by.
/// What:
///     The type the correction step answers a loan of.
/// Why:
///     The run reads its notes from it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { MountTable } from '../lean_mounts.ts'
/// ```
use crate::lean_mounts::MountTable;
/// Import the step that corrects the record and reads the mounts.
/// What:
///     A function of this package.
/// Why:
///     It runs before any path is judged.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { correctTheRecordAndReadTheMounts } from '../lean_mounts.ts'
/// ```
use crate::lean_mounts::correct_the_record_and_read_the_mounts;
/// Import the borrowed path type.
/// What:
///     `Path` is a borrowed path.
/// Why:
///     The start folder and the state directory are only looked at.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in: a path is a `string`.
/// ```
use std::path::Path;
/// Import the owned path type.
/// What:
///     `PathBuf` is a path the holder owns.
/// Why:
///     The list of checkouts is handed to the caller.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in: a path is a `string`.
/// ```
use std::path::PathBuf;

/// What:
///     `pub(super) fn start_the_run` answers the checkouts,
///     the mounts to judge by and the lines about the mount record,
///     or `None` after saying that no checkout was found.
///     `Option<T>` is a `T` or nothing,
///     and `&'static MountTable` is a loan that lasts as long as the process.
/// Why:
///     The run needs all three,
///     in this order.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function startTheRun(start: string, state: string | undefined, dryRun: boolean): [string[], MountTable, string[]] | undefined
/// ```
pub(super) fn start_the_run(
    start: &Path,
    state: Option<&Path>,
    dry_run: bool,
) -> Option<(Vec<PathBuf>, &'static MountTable, Vec<String>)> {
    // What: `is_none()` asks whether there is no shared Git directory.
    // Why: a run started outside a repository ends before it writes its mount record.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // if (commonGitDirectory(start) === undefined) return sayNoCheckout(start)
    // ```
    if common_git_directory(start).is_none() {
        return say_no_checkout(start);
    }
    // What: `(mounts, record_lines)` takes apart the pair the step answers.
    // Why: the record is corrected before the first path is judged, and every judgement of the run is by what was read after that.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const [mounts, recordLines] = correctTheRecordAndReadTheMounts(state, dryRun)
    // ```
    let (mounts, record_lines) = correct_the_record_and_read_the_mounts(state, dry_run);
    let checkouts: Vec<PathBuf> = list_checkouts(start, mounts);
    if checkouts.is_empty() {
        return say_no_checkout(start);
    }
    // What: `Some(..)` is the present case of `Option`, holding the three.
    // Why: there is something to run over.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return [checkouts, mounts, recordLines]
    // ```
    return Some((checkouts, mounts, record_lines));
}

/// What:
///     `fn say_no_checkout<T>` writes the sentence to standard error and answers `None`;
///     `<T>` lets it stand for an empty answer of any type.
/// Why:
///     The step ends this way in two places.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function sayNoCheckout(start: string): undefined
/// ```
fn say_no_checkout<T>(start: &Path) -> Option<T> {
    // `eprintln!` writes a line to standard error.
    eprintln!(
        "cargo-shadow: lean run: {} is not inside a Git checkout, so no checkout was found; start it from the repository",
        start.display()
    );
    // `None` is the absent case of `Option`.
    return None;
}
