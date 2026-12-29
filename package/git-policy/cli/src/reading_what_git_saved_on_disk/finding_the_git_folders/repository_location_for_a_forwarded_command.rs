//! What:
//!  The repository location read for a command the wrapper forwards to real Git.
//! Why:
//!  A forwarded command is replaced by the real Git,
//!  which reads the same folders right after the wrapper;
//!  a ceiling on this read gains the person nothing there,
//!  and a thread started before the replacement is a cost the forwarded command never uses.
//!  Commands that stay ours read the location through the ceiling of the other entry points.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! const layout = readLayoutForAForwardedCommand(globalPrefix, overlay);
//! ```

use crate::reading_what_git_saved_on_disk::finding_the_git_folders::disk_and_directory_facts::start_directory;
use crate::reading_what_git_saved_on_disk::finding_the_git_folders::environment_rules_of_repository_discovery::{
    effective_environment,
    environment_is_plain,
};
use crate::reading_what_git_saved_on_disk::finding_the_git_folders::repository_location_without_git::{
    RepoLayout,
    scope_of,
    walk_up,
};
use crate::reading_what_git_saved_on_disk::finding_the_git_folders::the_switch_that_turns_the_answers_off::enabled;
use crate::reading_what_git_saved_on_disk::reading_git_settings_from_files::typed_configuration_values::environment_is_accepted;
use std::ffi::OsString;
use std::path::PathBuf;

/// What:
///  The layout of the repository a forwarded command starts in,
///  or `None` when Git must be asked.
/// Why:
///  The forwarded command is replaced by real Git,
///  which reads these folders itself,
///  so this read starts no ceiling thread.
pub(crate) fn read_layout_for_a_forwarded_command(
    global_prefix: &[OsString],
    overlay: &[(OsString, OsString)],
) -> Option<RepoLayout> {
    if !enabled(overlay) {
        return None;
    }
    let variables: Vec<(OsString, OsString)> = effective_environment(overlay);
    if !environment_is_plain(variables.as_slice()) || !environment_is_accepted(variables.as_slice())
    {
        return None;
    }
    let start: PathBuf = start_directory(global_prefix)?;
    return walk_up(start.as_path(), &scope_of(variables.as_slice()), true);
}
