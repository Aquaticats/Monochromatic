//! What:
//!  The one record that says the wrapper made a linked worktree,
//!  and the reading of it.
//! Why:
//!  The wrapper removes a worktree by itself only when it can prove it made that worktree.
//!  `git worktree remove` deletes every file Git ignores,
//!  and a person's own worktree can hold ignored work of theirs
//!  (a `.env`,
//!  a database dump,
//!  a folder of notes),
//!  so guessing "the wrapper made it" from a subvolume root or from the path would discard their data.
//!  Nothing else on disk proves it today:
//!  a registration writes its copy owner only when Git refused an existing destination
//!  (`worktree_add_binding.rs`),
//!  and the ignored-state copy removes its journal when the copy finishes.
//!  The ordinary add writes this record,
//!  one small file beside the registration,
//!  and every automatic removal asks for it first.
//!  A successful ZFS clone returns before this step and keeps separate dataset and binding records.
//!  Which registration that is,
//! and that it is this repository's worktree at this path,
//!  is proved by `worktree_registration_proof.rs`.
//!  The registration's directory is deleted with the worktree,
//!  so the record needs no removal of its own.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! recordAddedByTheWrapper(commonDir, worktree);          // after a `git worktree add` that git accepted
//! addedByTheWrapper(admin, worktree)                     // false when no record, or one naming another path
//! ```

use crate::waits_logs_names_and_checksums_used_everywhere::saving_files_so_a_crash_leaves_no_half_file::saving_private_files::write_private_file_unsynced;
use crate::waits_logs_names_and_checksums_used_everywhere::reading_the_pathnames_git_prints_and_the_hook_paths_it_configures::hooks_path_values::without_the_terminator;
use crate::extra_working_folders_for_one_project::planning_a_worktree_add_and_what_git_made::worktree_registration_proof::{
    RegistrationRefusal,
    read_record_here,
    registration_of,
};
use std::os::unix::ffi::OsStrExt as _;
use std::path::{
    Path,
    PathBuf,
};

/// Tag used for diagnostics from this module.
const TAG: &str = "worktreeAddedByTheWrapper";

/// The name of the record inside a worktree's administrative directory.
/// Why the name carries the program:
///  the directory belongs to Git,
///  and a person reading it should know which program put the file there.
pub const ADDED_RECORD_NAME: &str = "monochromatic-git-policy-cli-worktree-added";

/// What:
///  The reason a merge and its service give when the registration cannot prove this wrapper created that path.
/// Why:
///  A missing record,
///  one that cannot be read and one naming a different path all give the same answer.
///  A ZFS clone can also have its own identity record without this proof.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const unverifiedCreation = "the wrapper could not verify its creation record for this path …"
/// ```
pub(crate) const UNVERIFIED_CREATION: &str = "the wrapper could not verify its creation record for this path in Git's worktree registration. Files ignored by Git may be yours";

/// What:
///  Write the record that this repository's wrapper made the worktree at `worktree`.
/// Why:
///   The add that made the worktree calls this once real Git accepted it;
///  a record of the path is what a later automatic removal compares against,
///  so a registration that a later command replaced at another path is not taken for this one.
///  The write is not flushed:
///  a record a power loss takes back only keeps a worktree that nobody then removes.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// recordAddedByTheWrapper(commonDir, worktree); // throws the reason
/// ```
pub fn record(
    common_dir: &Path,
    worktree: &Path,
) -> Result<(), String> {
    let admin: PathBuf =
        registration_of(common_dir, worktree).map_err(RegistrationRefusal::into_words)?;
    let record_path: PathBuf = admin.join(ADDED_RECORD_NAME);
    let mut bytes: Vec<u8> = worktree.as_os_str().as_bytes().to_vec();
    bytes.push(b'\n');
    return match write_private_file_unsynced(record_path.as_path(), bytes.as_slice()) {
        Ok(()) => Ok(()),
        Err(error) => Err(format!(
            "the record {} cannot be written ({error})",
            record_path.display()
        )),
    };
}

/// What:
///  The same record written for `worktree`,
/// with a failure only logged,
/// for a caller whose command has already succeeded.
/// Why:
///   A worktree that Git accepted is the person's worktree whatever the record says;
///  a record that cannot be written costs the automatic cleanup of that one worktree and nothing else,
///  and must not make a successful `git worktree add` fail.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// recordOrLog(commonDir, worktree) // never throws
/// ```
pub fn record_or_log(
    common_dir: &Path,
    worktree: &Path,
) {
    let Err(reason) = record(common_dir, worktree) else {
        return;
    };
    crate::waits_logs_names_and_checksums_used_everywhere::lines_printed_for_the_person::debug_and_warning_lines_on_standard_error::warn(TAG, format!("this worktree is not recorded as one the wrapper made, so no later command removes it by itself: {reason}").as_str());
}

/// What:
///  Whether the record beside the registration `admin` says this wrapper made the worktree at `worktree`.
/// Why:
///   The only proof an automatic removal accepts.
///  A record that cannot be read,
///  is empty,
///  or names another path is not this worktree's,
///  and is a "no" like an absent one.
///  The record ends with the one line feed `record` writes,
///  and the path before it is compared as bytes,
///  so a worktree whose path ends in a space is the worktree the record names.
///  The record is read without waiting for a writer,
///  so a named pipe planted at its name cannot hold a removal
///  (`SPEC.md`,
///  "Every wait has a bound").
///
/// In TS you'd write (pseudocode):
/// ```ts
/// addedByTheWrapper(admin, worktree) // boolean
/// ```
pub fn added_by_the_wrapper(
    admin: &Path,
    worktree: &Path,
) -> bool {
    let record: PathBuf = admin.join(ADDED_RECORD_NAME);
    let Ok(bytes) = read_record_here(
        record.as_path(),
        "the record that says the wrapper made this worktree",
    ) else {
        return false;
    };
    return without_the_terminator(bytes.as_slice()) == worktree.as_os_str().as_bytes();
}

/// The records of the worktrees a wrapper made stay out of the release executable's tests.
#[cfg(test)]
#[path = "worktree_added_by_the_wrapper_tests.rs"]
mod tests;
