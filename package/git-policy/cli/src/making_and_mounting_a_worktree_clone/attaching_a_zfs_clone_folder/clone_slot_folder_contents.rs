//! What:
//!  The one check of what a clone slot folder holds before anything may be attached over it:
//!  an empty folder or the one regular `.git` pointer that names the slot's own registration.
//! Why:
//!  A restart leaves every worktree unmounted,
//!  and a person can write files,
//!  links or folders into the slot folder without knowing a clone lies under it.
//!  A mount over anything else hides those entries while the clone stands,
//!  so both the root handler's sweep and the wrapper's own mount path must accept the same contents,
//!  read through the held folder descriptor with no link followed,
//!  and a bounded number of entry names read and printed.
//!  The check is here so the two callers cannot drift apart.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! checkTheSlotFolder(folder, slotPath, expectedRegistration, 'one'); // throws SlotFolderRefusal
//! const listed = listedSlotEntriesText(refusal.names, refusal.more); // escaped names for the report
//! ```

use super::clone_slot_git_pointer::{
    GIT_POINTER_NAME,
    GitPointerRefusal,
    read_the_slot_git_pointer,
};
use crate::rules_about_what_a_command_may_do::rules_about_where_a_command_may_run::does_this_worktree_hold_uncommitted_state::SHARED_PATHS_NAMED;
use crate::waits_logs_names_and_checksums_used_everywhere::opening_only_a_plain_file_and_keeping_the_exact_bytes_of_a_path::paths_as_exact_bytes::quoted_path_text;
use crate::waits_logs_names_and_checksums_used_everywhere::saving_files_so_a_crash_leaves_no_half_file::entries_of_one_open_folder::entry_names_up_to;
use std::ffi::{
    OsStr,
    OsString,
};
use std::path::Path;

/// What:
///  Why one slot folder holds something a clone must not be mounted over.
/// Why:
///  The walk,
///  the wrapper and doctor name the same slot contents in their own sentences,
///  so the answer is one value rather than three strings parsed back.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type SlotFolderRefusal = { kind: 'unlistable'; reason: string } | { kind: 'foreign'; names: string[]; more: boolean } | { kind: 'pointer'; refusal: GitPointerRefusal };
/// ```
#[derive(Clone, Debug, Eq, PartialEq)]
pub(crate) enum SlotFolderRefusal {
    /// The slot folder was opened and could not be listed.
    Unlistable {
        /// What the system said.
        reason: String,
    },
    /// The folder holds entries other than one expected `.git` pointer.
    ForeignEntries {
        /// At most the printed bound of entry names,
        /// as the kernel listed them.
        names: Vec<OsString>,
        /// Whether at least one further entry stands beyond those names.
        more: bool,
    },
    /// The folder holds only `.git` and that entry is not the expected pointer.
    Pointer {
        /// Why the pointer is not the expected one.
        refusal: GitPointerRefusal,
    },
}

/// What:
///  Check that `folder` is empty or holds only the expected `.git` pointer.
/// Why:
///  Both callers must accept exactly the same slot contents:
///  nothing,
///  or one regular `.git` file whose text names `expected_registration`
///  when resolved lexically against `slot_folder_path`.
///  The listing reads at most one name past the bound,
///  the pointer is opened relative to the held folder with no link followed,
///  and no other entry is opened.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const { names, more } = entryNamesUpTo(folder, SHARED_PATHS_NAMED);
/// if (names.length === 0 && !more) return;
/// if (names.length !== 1 || more || names[0] !== '.git') throw foreign(names, more);
/// readTheSlotGitPointer(folder, slotFolderPath, expectedRegistration, slot);
/// ```
///
/// # Errors
/// The folder could not be listed,
/// or it holds a foreign entry or a pointer that is not the expected one.
pub(crate) fn check_the_slot_folder(
    folder: &std::fs::File,
    slot_folder_path: &Path,
    expected_registration: &Path,
    slot: &str,
) -> Result<(), SlotFolderRefusal> {
    let (names, more): (Vec<OsString>, bool) =
        match entry_names_up_to(folder, SHARED_PATHS_NAMED) {
            Ok(found) => found,
            Err(error) => {
                return Err(SlotFolderRefusal::Unlistable {
                    reason: error.to_string(),
                });
            }
        };
    if names.is_empty() && !more {
        return Ok(());
    }
    if names.len() == 1 && !more && names[0].as_os_str() == OsStr::new(GIT_POINTER_NAME) {
        return match read_the_slot_git_pointer(
            folder,
            slot_folder_path,
            expected_registration,
            slot,
        ) {
            Ok(_registration) => Ok(()),
            Err(refusal) => Err(SlotFolderRefusal::Pointer {
                refusal,
            }),
        };
    }
    return Err(SlotFolderRefusal::ForeignEntries {
        names,
        more,
    });
}

/// What:
///  The entries of a refused slot folder as one bounded,
///  escaped text for a report.
/// Why:
///  An entry name belongs to a person and may hold a line end or a terminal escape sequence,
///  so every name is encoded with the repository's own path quoting before it reaches a report,
///  and the bound keeps a folder with many entries from filling the line.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const text = listedSlotEntriesText(['notes.txt', 'a\nb'], false); // '`notes.txt`, `"a\\nb"`'
/// ```
pub(crate) fn listed_slot_entries_text(
    names: &[OsString],
    more: bool,
) -> String {
    let mut listed: Vec<String> = Vec::new();
    for name in names {
        listed.push(format!(
            "`{}`",
            quoted_path_text(name.as_os_str().as_encoded_bytes())
        ));
    }
    let mut text: String = listed.join(", ");
    if more {
        text.push_str(", and more entries beyond these");
    }
    return text;
}

/// Controls stay out of the release executable.
#[cfg(test)]
#[path = "clone_slot_folder_contents_tests.rs"]
mod tests;
