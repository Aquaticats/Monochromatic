//! What:
//! One run of the build-folder step over folders a control listed,
//! and the verdict it gave one of them.
//! Why:
//! Several controls of the step need the same run:
//! a day-old age for every fixture,
//! room to spare,
//! and this machine's process and lock tables.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! export function collect(base: string, trees: Tree[], run: Run): FolderCollection
//! ```

/// What:
///     `Path` is a borrowed path and `PathBuf` an owned one.
/// Why:
///     The step takes its base and names its outcomes as paths.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type Path = string
/// ```
use std::path::Path;
/// What:
///     `collect_build_folders` is the whole step,
///     `FolderCollectionRequest` its inputs,
///     `FolderCollection` its result and `FolderVerdict` what it decided for one folder.
/// Why:
///     The controls run the step and read its verdicts.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { collectBuildFolders, FolderCollection, FolderVerdict } from './lean_build_folders.ts'
/// ```
use super::{
    FolderCollection,
    FolderCollectionRequest,
    FolderVerdict,
    collect_build_folders,
};
/// What:
///     `Tree` is one build folder the listing answered.
/// Why:
///     The step is given the folders to judge.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { Tree } from './lean_build_trees.ts'
/// ```
use crate::lean_build_trees::Tree;
/// What:
///     `Deadline` is the run's time limit.
/// Why:
///     Every walk asks it whether to go on.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { Deadline } from '../lean_identity.ts'
/// ```
use crate::lean_identity::Deadline;
/// What:
///     `modified_seconds` is when a file or folder was last written,
///     in seconds.
/// Why:
///     A fixture is judged as if two days after its base was made,
///     so no file has to be aged,
///     on the clock the file system wrote with.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { modifiedSeconds } from './lean_identity.ts'
/// ```
use crate::lean_identity::modified_seconds;
/// What:
///     `DAY_SECONDS` is the length of a day and `FREE_SPACE_BOUND_BYTES` the free room the step keeps.
/// Why:
///     The day is the age bar,
///     and a drive four times the bound has that bound as its own.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { DAY_SECONDS, FREE_SPACE_BOUND_BYTES } from './lean_policy.ts'
/// ```
use crate::lean_policy::{
    DAY_SECONDS,
    FREE_SPACE_BOUND_BYTES,
};
/// What:
///     `real_environment` names this machine's process and lock tables.
/// Why:
///     The controls hold real locks and run real programs.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { realEnvironment } from './lean_test_support.ts'
/// ```
use crate::lean_test_support::real_environment;

/// What:
///     `collect` runs the step over `trees` two days after the base was last written,
///     with free room that never runs short,
///     as a dry run when `dry_run` says so.
///     `&[Tree]` borrows a list (its sibling `Vec<Tree>` would take it over).
/// Why:
///     Every fixture made just now is then past the age bar.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function collect(base: string, trees: Tree[], dryRun: boolean, deadline: Deadline): FolderCollection
/// ```
pub(super) fn collect(
    base: &Path,
    trees: &[Tree],
    dry_run: bool,
    deadline: &Deadline,
) -> FolderCollection {
    // What: `collect_build_folders(FolderCollectionRequest { .. }, &mut Vec::new())` fills the request by field name. `Box::new`
    // puts the closure `|| ...` (an arrow function) behind a pointer of a fixed size, `Some(..)` is "a value is there",
    // `None` "no value", and `&mut Vec::new()` lends an empty list the step may write its log lines into.
    // Why: no replacement deleter, so claims are deleted for real.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return collectBuildFolders({ base, trees, ..., freeRoom: () => Infinity, deleter: undefined }, [])
    // ```
    // `modified_seconds(base)` answers the base's own write time, and `.expect(..)` ends the test if it cannot be read.
    let made: i64 = modified_seconds(base).expect("the base's time");
    return collect_build_folders(
        FolderCollectionRequest {
            owners: &Default::default(),
            base,
            trees,
            age_bar_seconds: DAY_SECONDS,
            environment: &real_environment(),
            now: made + 2 * DAY_SECONDS,
            drive_total_bytes: 4 * FREE_SPACE_BOUND_BYTES,
            free_room: Box::new(|| return Some(u64::MAX)),
            dry_run,
            deadline,
            deleter: None,
        },
        &mut Vec::new(),
    );
}

/// What:
///     `verdict_of` is the verdict the run gave one folder.
///     `clone` copies it out of the borrowed result,
///     and `panic!` fails the test when the folder has none.
/// Why:
///     The controls ask about one folder at a time.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const verdictOf = (collection: FolderCollection, folder: string): FolderVerdict
/// ```
pub(super) fn verdict_of(
    collection: &FolderCollection,
    folder: &Path,
) -> FolderVerdict {
    for outcome in &collection.outcomes {
        if outcome.folder == folder {
            return outcome.verdict.clone();
        }
    }
    panic!("no outcome for {}: {collection:?}", folder.display());
}
