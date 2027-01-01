//! What:
//!  The repository layout read beside an environment that sets a pathspec mode,
//!  which a question about the repository's structure can read and a listing cannot.
//! Why:
//!  `repo_read_layout.rs` holds the readers whose environment must move no answer,
//! and this one tolerates the four variables that set a pathspec mode because none of them can move what it answers for.
//!  It sits in a file of its own so the reader it is built from stays under the line limit.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! const layout = readLayoutIgnoringPathspecModes(directory, overlay); // undefined: ask Git
//! ```

/// The variables Git would see,
///  the rule that removes each pathspec mode from them,
///  the reader whose environment must move no answer,
///  and the configuration scope that reader is given.
use crate::reading_what_git_saved_on_disk::finding_the_git_folders::repository_location_without_git::{
    RepoLayout,
    read_layout_with,
    scope_of,
};
use crate::reading_what_git_saved_on_disk::finding_the_git_folders::environment_rules_of_repository_discovery::{
    effective_environment,
    without_pathspec_modes,
};
/// The switch a control or a person turns the in-process answers off with.
use crate::reading_what_git_saved_on_disk::finding_the_git_folders::the_switch_that_turns_the_answers_off::enabled;
/// `OsString` is owned operating-system text of raw OS bytes.
use std::ffi::OsString;
/// `Path` is a borrowed filesystem path.
use std::path::Path;

/// What:
///  The layout read beside an environment that sets a pathspec mode.
/// Why:
///  A mode moves what a listing or a staging matches and none of the structure this read answers for:
/// the worktree's root,
///  the directory prefix inside it,
///  the object format,
///  the Git directory or `HEAD`.
///  A reader that uses the answer to compare an index entry's path with a name the command line spelled
/// therefore reads the same under a mode,
/// and declining there starts Git for a question the reader has already answered
/// (the ignored-path question of an explicit-path commit,
/// `commit_named_ignored_files.rs`).
///  Every other variable still declines here:
/// a `GIT_DIR`,
/// a `GIT_INDEX_FILE` or an environment configuration entry can move an answer.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const layout = readLayoutIgnoringPathspecModes(directory, overlay); // undefined: ask Git
/// ```
pub(crate) fn read_layout_ignoring_pathspec_modes(
    directory: &Path,
    overlay: &[(OsString, OsString)],
) -> Option<RepoLayout> {
    if !enabled(overlay) {
        return None;
    }
    let variables: Vec<(OsString, OsString)> =
        without_pathspec_modes(effective_environment(overlay).as_slice());
    return read_layout_with(
        directory,
        variables.as_slice(),
        &scope_of(variables.as_slice()),
    );
}
