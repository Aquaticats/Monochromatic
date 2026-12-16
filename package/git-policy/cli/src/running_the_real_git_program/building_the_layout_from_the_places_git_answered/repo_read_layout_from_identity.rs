//! What:
//!  The layout of a repository whose places Git already answered,
//!  built from those places without a Git start:
//!  the two directory names,
//!  the worktree top,
//!  the object format,
//!  and the prefix below the top.
//! Why:
//!  `repo_read_layout.rs` finds a repository by walking up from a directory,
//!  and that walk answers nothing for a command line that names its repository:
//!  `--git-dir`,
//!  `--work-tree`,
//!  `-c`,
//!  `GIT_DIR` and `GIT_WORK_TREE` all leave it without a start directory,
//!  or with an environment it declines.
//!  The invocation's location query already asked Git where that command line points,
//!  so a caller that holds the answer reads the rest of the layout here,
//!  and this file sits beside the reader it completes,
//!  so neither grows past the code-line limit.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! const layout = layoutFromIdentity(identity, globalPrefix, overlay); // undefined: ask Git
//! ```

use crate::waits_logs_names_and_checksums_used_everywhere::saving_files_so_a_crash_leaves_no_half_file::a_record_read_with_the_reason_it_was_refused::read_regular_file;
use crate::the_programs_a_machine_start_runs_and_the_dataset_it_reads::turning_the_text_of_a_git_settings_file_into_entries::repo_read_config_text::{
    CONFIG_TEXT_LIMIT,
    ConfigEntry,
    parse_config_text,
};
use crate::reading_what_git_saved_on_disk::finding_the_git_folders::repository_location_without_git::{
    RepoLayout,
    prefix_below,
};
use crate::reading_what_git_saved_on_disk::finding_the_git_folders::disk_and_directory_facts::start_directory_after_every_option;
use crate::reading_what_git_saved_on_disk::finding_the_git_folders::repo_read_layout_repository_format::format_of;
use crate::reading_what_git_saved_on_disk::finding_the_git_folders::repo_read_object_format::ObjectFormat;
use crate::reading_what_git_saved_on_disk::finding_the_git_folders::the_switch_that_turns_the_answers_off::enabled;
/// The repository shape Git answered for this invocation.
use crate::running_the_real_git_program::the_repository_locations_and_worktree_command_plans_of_one_command::worktree_identity::WorktreeIdentity;
use std::ffi::OsString;
use std::path::PathBuf;

/// What:
///  The layout of the repository an invocation already located,
///  built from the two directory names and the worktree top Git answered,
///  for a command line the walk-up reader declines.
/// Why:
///   A command line that names its repository with `--git-dir`,
///  `--work-tree`,
///  `-c` or a `GIT_` variable leaves `start_directory` no directory to walk from,
///  and a `-c` can move the worktree in a way no walk over the command line follows.
///  The location Git answered already holds both directories and the worktree top,
///  resolved once for this very command line,
///  so the object format is the only fact left,
///  and it is read from the common directory's own configuration file,
///  which is the file Git reads it from (`read_repository_format` in `setup.c`).
///  Nothing here checks the structure the walk-up reader checks:
///  a repository Git located needs no second opinion on its owner or its `HEAD`,
///  and an object format this reader cannot read leaves the caller to Git's own answer.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const layout = layoutFromIdentity(identity, prefix, overlay); // undefined: not a worktree, or an unreadable format
/// ```
pub(crate) fn layout_from_identity(
    identity: &WorktreeIdentity,
    global_prefix: &[OsString],
    overlay: &[(OsString, OsString)],
) -> Option<RepoLayout> {
    if !enabled(overlay) {
        return None;
    }
    let (git_dir, common_dir, worktree_root): (&PathBuf, &PathBuf, &PathBuf) = match identity {
        WorktreeIdentity::MainWorktree {
            git_dir,
            common_dir,
            worktree_root,
        }
        | WorktreeIdentity::LinkedWorktree {
            git_dir,
            common_dir,
            worktree_root,
        } => (git_dir, common_dir, worktree_root),
        // A bare repository and a directory inside a Git directory have no worktree for a caller to write.
        _ => return None,
    };
    let config_bytes: Vec<u8> = read_regular_file(
        common_dir.join("config").as_path(),
        CONFIG_TEXT_LIMIT as u64,
    )
    .ok()?;
    let entries: Vec<ConfigEntry> = parse_config_text(config_bytes.as_slice())?;
    let (object_format, _worktree_config): (ObjectFormat, bool) = format_of(entries.as_slice())?;
    let start: PathBuf = start_directory_after_every_option(global_prefix)?;
    // A command that runs outside the worktree it names has no prefix,
    // and Git printed an empty `--show-prefix` for one run from a folder beside the worktree,
    // with the worktree named by `--work-tree` and by `GIT_WORK_TREE` alike
    // (`doc/the-word-pass-in-a-layout-the-command-line-names-2026-11-30.md`).
    let prefix: Vec<u8> =
        prefix_below(start.as_path(), worktree_root.as_path()).unwrap_or_default();
    return Some(RepoLayout {
        git_dir: git_dir.clone(),
        common_dir: common_dir.clone(),
        worktree_root: worktree_root.clone(),
        prefix,
        object_format,
    });
}
