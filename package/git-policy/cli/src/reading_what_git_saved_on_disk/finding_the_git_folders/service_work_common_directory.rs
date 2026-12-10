//! What:
//!  The common Git directory a service drain looks at,
//! and whether it belongs to a repository with no main worktree:
//!  the directory a linked worktree's Git directory names in its `commondir` file,
//! and the answer `core.bare` gives for it.
//! Why:
//!   The drains of directories and the rounds that call them both need these answers
//! (`service_work.rs`,
//! `service_work_drains_awaiting.rs`),
//! and they belong to no single one of those callers:
//! one decides which directory holds a repository's records,
//! the other decides which instance of the repository may run them.
//!  They sat in `service_work_handlers_replanning_and_acceptance.rs`
//! until two branches' additions met there and put that file over `rust/max-lines`,
//! so they moved here whole,
//! their docs with them.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! commonDirectoryOf(gitDir) ?? undefined; isBareCommonDirectory(commonDir)
//! ```

/// The one reader of a Git directory's `commondir` file.
use crate::waits_logs_names_and_checksums_used_everywhere::what_a_commondir_file_says_and_a_ref_name_as_git_printed_it::common_directory_of_a_git_directory::common_directory_named_by;
/// The reader that cannot wait on a named pipe,
/// and the bound it reads a configuration file to.
use crate::waits_logs_names_and_checksums_used_everywhere::opening_only_a_plain_file_and_keeping_the_exact_bytes_of_a_path::plain_file::{
    SMALL_FILE_LIMIT,
    read_plain_file,
};
use crate::the_programs_a_machine_start_runs_and_the_dataset_it_reads::turning_the_text_of_a_git_settings_file_into_entries::repo_read_config_text::{
    last_entry,
    parse_bool,
    parse_config_text,
};
use std::path::{
    Path,
    PathBuf,
};

/// What:
///  Whether a common Git directory belongs to a repository with no main worktree,
/// which `core.bare` in its own `config`,
/// or in its
///  `config.worktree` when `extensions.worktreeConfig` turns that file on,
/// says.
/// Why:
///   A bare repository has no instance whose Git directory is the common one,
/// so the instances of its linked worktrees are the
///  only ones that can run the records left there;
/// a repository with a main worktree has that instance,
/// which owns them.
///   Git moves `core.bare` into `config.worktree` when the extension is enabled (`git help config`,
/// "extensions.worktreeConfig"),
///  and reads that file after `config` only while the extension is on and the repository has a format version
///  (`repo_read_layout.rs`),
/// so the last `core.bare` of the two decides.
/// An unreadable or unparsable file,
/// or a spelling this
///  reader leaves to Git,
/// reads as not bare,
/// and the records then stay for the main worktree's instance,
/// which is the safe side
///  of a wrong answer.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// isBareCommonDirectory(commonDir)
/// ```
pub(crate) fn is_bare_common_directory(common: &Path) -> bool {
    // A configuration file is read as a plain one, so a named pipe at `config` answers as a repository that is not bare
    //  rather than holding every drain that asks.
    let Ok(text) = read_plain_file(common.join("config").as_path(), SMALL_FILE_LIMIT) else {
        return false;
    };
    let Some(mut entries) = parse_config_text(text.as_slice()) else {
        return false;
    };
    let worktree_config: bool = matches!(last_entry(entries.as_slice(), "extensions.worktreeconfig"), Some(entry) if parse_bool(entry.value.as_deref()) == Some(true))
        && last_entry(entries.as_slice(), "core.repositoryformatversion").is_some();
    if worktree_config {
        // A missing file is an empty file; one that is there and cannot be read or parsed leaves the answer to Git.
        match read_plain_file(common.join("config.worktree").as_path(), SMALL_FILE_LIMIT) {
            Ok(bytes) => match parse_config_text(bytes.as_slice()) {
                Some(more) => entries.extend(more),
                None => return false,
            },
            Err(error) if error.kind() == std::io::ErrorKind::NotFound => {}
            Err(_) => return false,
        }
    }
    return matches!(last_entry(entries.as_slice(), "core.bare"), Some(entry) if parse_bool(entry.value.as_deref()) == Some(true));
}

/// What:
///  The common directory a linked worktree's Git directory names in its `commondir` file,
/// or nothing for any other directory.
/// Why:
///   The drains of directories and the rounds that call them both need this answer
/// (`service_work.rs`,
/// `service_work_drains_awaiting.rs`),
/// so it sits in the file that uses neither.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// commonDirectoryOf(gitDir) ?? undefined
/// ```
pub(crate) fn common_directory_of(git_dir: &Path) -> Option<PathBuf> {
    // The one reader of `commondir` (`waits_logs_names_and_checksums_used_everywhere/what_a_commondir_file_says_and_a_ref_name_as_git_printed_it/common_directory_of_a_git_directory.rs`) names the directory through the
    //  file's own text, and opens it as a plain file so a named pipe there answers as no linked worktree at once.
    return common_directory_named_by(git_dir);
}

/// Controls for the two files this directory answer is read from stay out of the release executable.
#[cfg(test)]
#[path = "service_work_common_directory_tests.rs"]
mod tests;
