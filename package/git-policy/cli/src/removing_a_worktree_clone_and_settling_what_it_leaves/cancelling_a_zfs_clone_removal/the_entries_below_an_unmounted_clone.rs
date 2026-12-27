//! What:
//!  Moves every entry in the bare slot folder of an unmounted clone except its `.git` pointer
//!  into one new kept folder under `.claude/cli-git-trash`,
//!  checks that no process works in the slot folder before moving anything,
//!  and asks the handler for the clone's mount and waits for that answer.
//! Why:
//!  A mount over a folder that holds files hides them until the clone is unmounted again,
//!  and the root handler refuses to mount over a folder with entries other than the pointer,
//!  so the account moves them aside first,
//!  then asks for the mount itself and waits with a bound.
//!  The move is one rename per entry on one filesystem;
//!  when the trash cannot stand on the same
//!  filesystem nothing is moved and the message says so.
//!  The kept folder keeps the person's names and files until the person removes it.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! const outcome = setAsideEntriesBelowUnmountedClone({ checkout, commonDir, slot, slotPath });
//! if (outcome.kind === 'moved') mountACloneAtItsSlot({ commonDir, cloneDataset, cloneGuid, slotPath });
//! ```

use crate::extra_working_folders_for_one_project::filling_one_worktree_from_the_whole_source_and_reading_the_worktrees_already_there::worktree_process_inside::process_working_inside;
use crate::extra_working_folders_for_one_project::the_trash_a_worktree_removal_sets_aside::worktree_trash_exclude_line::ensure_trash_is_excluded;
use crate::extra_working_folders_for_one_project::the_trash_a_worktree_removal_sets_aside::worktree_trash_own_manifest;
use crate::linux_file_and_disk_calls::file_operations_that_never_follow_a_link::fs_beneath_identity::identity_of;
use crate::linux_file_and_disk_calls::the_names_a_trash_shares_and_the_manifest_it_records::worktree_trash_manifest::{
    TrashManifest,
    is_trash_name,
};
use crate::linux_file_and_disk_calls::the_names_a_trash_shares_and_the_manifest_it_records::the_names_and_the_manifest_of_the_trash::TRASH_PARENT;
use crate::making_and_mounting_a_worktree_clone::the_receipts_and_requests_of_a_clone_mount::dataset_guid::DatasetGuid;
use crate::removing_a_worktree_clone_and_settling_what_it_leaves::cancelling_a_zfs_clone_removal::the_reversing_request::{
    ExpectedMount,
    LiveTheMountRequest,
    TheMountRequest,
    the_reversing_intent,
    verify_the_mount_answer,
};
use crate::waits_logs_names_and_checksums_used_everywhere::saving_files_so_a_crash_leaves_no_half_file::random_names::random_uuid;
use std::ffi::OsString;
use std::os::unix::fs::MetadataExt;
use std::path::{
    Path,
    PathBuf,
};

/// What:
///  Why the entries of an unmounted clone's slot folder were not moved.
/// Why:
///  A process working in the folder is a different way forward from a filesystem that refuses a rename,
///  so the two are told apart for the message a person reads.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type SetAsideRefusal = { kind: 'in-use'; why: string } | { kind: 'refused'; said: string };
/// ```
#[derive(Clone, Debug, Eq, PartialEq)]
pub(crate) enum SetAsideRefusal {
    /// A process still works in or holds a file in the bare slot folder.
    InUse {
        /// The processes the walk found,
        /// in its own words.
        why: String,
    },
    /// The listing,
    /// the filesystem check or a rename refused.
    Refused {
        /// What refused,
        /// in its own words.
        said: String,
    },
}

/// What:
///  What happened to the entries that lay in the bare slot folder.
/// Why:
///  A folder with nothing to move needs no trash folder and keeps its old path,
///  while a folder whose entries moved names the kept folder in every message.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type SetAsideOutcome = { kind: 'nothing-to-move' } | { kind: 'moved'; folder: string };
/// ```
#[derive(Clone, Debug, Eq, PartialEq)]
pub(crate) enum SetAsideOutcome {
    /// The folder held only its `.git` pointer,
    /// or nothing.
    NothingToMove,
    /// The entries moved into this new folder.
    Moved {
        /// The folder that now holds the entries.
        folder: PathBuf,
    },
}

/// What:
///  A fresh forty lowercase hexadecimal digit name for one kept folder.
/// Why:
///  The trash's own names are forty lowercase hexadecimal digits,
///  so a kept folder is told from a plain directory and joins the same place as every trash.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const name = freshKeptName(); // forty lowercase hex digits
/// ```
fn fresh_kept_name() -> Result<String, String> {
    let mut digits: String = String::new();
    while digits.len() < 40 {
        let uuid: String = match random_uuid() {
            Ok(made) => made,
            Err(error) => {
                return Err(format!(
                    "a name for the kept folder could not be made: {error:?}"
                ));
            }
        };
        for character in uuid.chars() {
            if character.is_ascii_hexdigit() && digits.len() < 40 {
                digits.push(character.to_ascii_lowercase());
            }
        }
    }
    return Ok(digits);
}

/// What:
///  One new kept folder under `<checkout>/.claude/cli-git-trash`.
/// Why:
///  Creating the folder without replacing an existing name keeps another kept folder whole,
///  and its identity is checked against the slot's filesystem before any entry moves.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const kept = makeKeptFolder(checkout);
/// ```
fn make_kept_folder(checkout: &Path) -> Result<PathBuf, String> {
    let parent: PathBuf = checkout.join(TRASH_PARENT);
    std::fs::create_dir_all(parent.as_path()).map_err(|error| {
        return format!(
            "the trash folder {} could not be made ({error})",
            parent.display()
        );
    })?;
    for _attempt in 0..8 {
        let name: String = fresh_kept_name()?;
        let folder: PathBuf = parent.join(name.as_str());
        match std::fs::create_dir(folder.as_path()) {
            Ok(()) => return Ok(folder),
            Err(error) if error.kind() == std::io::ErrorKind::AlreadyExists => continue,
            Err(error) => {
                return Err(format!(
                    "the kept folder {} could not be made ({error})",
                    folder.display()
                ));
            }
        }
    }
    return Err(format!(
        "no fresh kept folder name could be made under {}",
        parent.display()
    ));
}

/// What:
///  The entries of the slot folder that are not its `.git` pointer.
/// Why:
///  Only the pointer must stay for Git to keep the registration,
///  and every other entry belongs to a person and is moved aside.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const names = listing.filter((name) => name !== '.git');
/// ```
fn entries_except_the_pointer(slot_path: &Path) -> Result<Vec<OsString>, String> {
    let listing = std::fs::read_dir(slot_path).map_err(|error| {
        return format!(
            "the bare slot folder {} could not be read ({error})",
            slot_path.display()
        );
    })?;
    let mut names: Vec<OsString> = Vec::new();
    for listed in listing {
        let entry = match listed {
            Ok(entry) => entry,
            Err(error) => {
                return Err(format!(
                    "the bare slot folder {} stopped being readable while it was listed ({error})",
                    slot_path.display()
                ));
            }
        };
        let name: OsString = entry.file_name();
        if name.as_os_str() != std::ffi::OsStr::new(".git") {
            names.push(name);
        }
    }
    names.sort();
    return Ok(names);
}

/// What:
///  Move every entry in the bare slot folder except `.git` into one new kept folder.
/// Why:
///  The root handler mounts nothing over a folder that holds entries,
///  and the person's files must stay whole under a name the message can give.
///  Nothing moves while a process works in the folder,
///  or when the trash is on another filesystem,
///  and a failed rename puts back every entry already moved so nothing is left half set aside.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const outcome = setAsideEntriesBelowUnmountedClone({ checkout, commonDir, slot, slotPath });
/// ```
pub(crate) fn set_aside_entries_below_unmounted_clone(
    checkout: &Path,
    common_dir: &Path,
    slot: &str,
    slot_path: &Path,
) -> Result<SetAsideOutcome, SetAsideRefusal> {
    let names: Vec<OsString> = match entries_except_the_pointer(slot_path) {
        Ok(names) => names,
        Err(said) => {
            return Err(SetAsideRefusal::Refused {
                said,
            });
        }
    };
    if names.is_empty() {
        return Ok(SetAsideOutcome::NothingToMove);
    }
    let registration: PathBuf = common_dir.join("worktrees").join(slot);
    match process_working_inside(slot_path, registration.as_path(), Path::new("/proc")) {
        Ok(None) => {}
        Ok(Some(found)) => {
            return Err(SetAsideRefusal::InUse {
                why: found.why(),
            });
        }
        Err(said) => {
            return Err(SetAsideRefusal::Refused {
                said: format!("nothing proves no process works there: {said}"),
            });
        }
    }
    let slot_device = match std::fs::symlink_metadata(slot_path) {
        Ok(metadata) => metadata.dev(),
        Err(error) => {
            return Err(SetAsideRefusal::Refused {
                said: format!(
                    "the bare slot folder {} could not be examined ({error})",
                    slot_path.display()
                ),
            });
        }
    };
    let trash_parent: PathBuf = checkout.join(TRASH_PARENT);
    std::fs::create_dir_all(trash_parent.as_path()).map_err(|error| {
        return SetAsideRefusal::Refused {
            said: format!(
                "the trash folder {} could not be made ({error})",
                trash_parent.display()
            ),
        };
    })?;
    let trash_device = match std::fs::symlink_metadata(trash_parent.as_path()) {
        Ok(metadata) => metadata.dev(),
        Err(error) => {
            return Err(SetAsideRefusal::Refused {
                said: format!(
                    "the trash folder {} could not be examined ({error})",
                    trash_parent.display()
                ),
            });
        }
    };
    if slot_device != trash_device {
        return Err(SetAsideRefusal::Refused {
            said: format!(
                "the trash folder {} is on another filesystem than the slot folder {}, so moving entries cannot be one rename and nothing was moved",
                trash_parent.display(),
                slot_path.display()
            ),
        });
    }
    let _excluded = ensure_trash_is_excluded(common_dir);
    let kept: PathBuf = match make_kept_folder(checkout) {
        Ok(folder) => folder,
        Err(said) => {
            return Err(SetAsideRefusal::Refused {
                said,
            });
        }
    };
    let kept_handle = match std::fs::File::open(kept.as_path()) {
        Ok(handle) => handle,
        Err(error) => {
            let _removed = std::fs::remove_dir(kept.as_path());
            return Err(SetAsideRefusal::Refused {
                said: format!(
                    "the kept folder {} could not be opened ({error})",
                    kept.display()
                ),
            });
        }
    };
    let kept_identity = match identity_of(&kept_handle) {
        Ok(identity) => identity,
        Err(error) => {
            let _removed = std::fs::remove_dir(kept.as_path());
            return Err(SetAsideRefusal::Refused {
                said: format!(
                    "the kept folder {} could not be identified ({error})",
                    kept.display()
                ),
            });
        }
    };
    let kept_name: String = kept
        .file_name()
        .map(|name| return name.to_string_lossy().into_owned())
        .unwrap_or_default();
    let manifest = TrashManifest {
        name: kept_name,
        trash: kept_identity,
        entries: Vec::new(),
        kept: true,
        copied_git: None,
        inherited: 0,
    };
    if let Err(said) = worktree_trash_own_manifest::write(checkout, &manifest) {
        let _removed = std::fs::remove_dir(kept.as_path());
        return Err(SetAsideRefusal::Refused {
            said,
        });
    }
    let mut moved: Vec<OsString> = Vec::new();
    for name in names {
        let from: PathBuf = slot_path.join(name.as_os_str());
        let to: PathBuf = kept.join(name.as_os_str());
        match std::fs::rename(from.as_path(), to.as_path()) {
            Ok(()) => moved.push(name),
            Err(error) => {
                let mut rollback_failed: Vec<String> = Vec::new();
                for earlier in moved.iter().rev() {
                    let source: PathBuf = kept.join(earlier.as_os_str());
                    let target: PathBuf = slot_path.join(earlier.as_os_str());
                    if let Err(rollback) = std::fs::rename(source.as_path(), target.as_path()) {
                        rollback_failed.push(format!("{} ({rollback})", earlier.to_string_lossy()));
                    }
                }
                if rollback_failed.is_empty() {
                    let _removed = std::fs::remove_dir(kept.as_path());
                    return Err(SetAsideRefusal::Refused {
                        said: format!(
                            "moving `{}` to {} was refused ({error}), so the entries already moved were put back and nothing was moved",
                            name.to_string_lossy(),
                            kept.display()
                        ),
                    });
                }
                return Err(SetAsideRefusal::Refused {
                    said: format!(
                        "moving `{}` to {} was refused ({error}), and putting back these entries failed: {}",
                        name.to_string_lossy(),
                        kept.display(),
                        rollback_failed.join(", ")
                    ),
                });
            }
        }
    }
    return Ok(SetAsideOutcome::Moved {
        folder: kept,
    });
}

/// What:
///  Ask for the clone's mount under a fresh nonce and wait with the route's bound.
/// Why:
///  The command writes its own request and waits for that request's answer,
///  instead of depending on a later event of the pool to sweep the clone.
///  The verified answer proves the clone stands at its slot or the refusal says why it does not.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// mountACloneAtItsSlot({ commonDir, cloneDataset, cloneGuid, slotPath });
/// ```
pub(crate) fn mount_a_clone_at_its_slot(
    common_dir: &Path,
    clone_dataset: &str,
    clone_guid: DatasetGuid,
    slot_path: &Path,
) -> Result<(), String> {
    let request: LiveTheMountRequest =
        match LiveTheMountRequest::open(common_dir, clone_dataset, clone_guid) {
            Ok(request) => request,
            Err(refusal) => return Err(refusal.message()),
        };
    let intent = match the_reversing_intent() {
        Ok(intent) => intent,
        Err(refusal) => return Err(refusal.message()),
    };
    let answer = match request.request_the_mount(&intent) {
        Ok(answer) => answer,
        Err(refusal) => return Err(refusal.message()),
    };
    let expected: ExpectedMount = ExpectedMount {
        clone_guid,
        clone_dataset: String::from(clone_dataset),
        slot_path: slot_path.to_path_buf(),
        nonce: intent.nonce.clone(),
    };
    return match verify_the_mount_answer(&answer, &expected) {
        Ok(_proof) => Ok(()),
        Err(refusal) => Err(refusal.message()),
    };
}

/// What:
///  The `doctor` lines for kept folders this route made below `.claude/cli-git-trash`.
/// Why:
///  The scan on every Git command stays silent because the kept manifest says the folder is kept,
///  and `doctor` is where a person is reminded that those files are still there to remove.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const lines = keptSlotEntriesDoctorReport(commonDir);
/// ```
pub(crate) fn kept_slot_entries_doctor_report(common_dir: &Path) -> String {
    let checkout: &Path = common_dir.parent().unwrap_or(common_dir);
    let parent: PathBuf = checkout.join(TRASH_PARENT);
    let Ok(listing) = std::fs::read_dir(parent.as_path()) else {
        return String::new();
    };
    let mut lines: String = String::new();
    for entry in listing.flatten() {
        let name: String = entry.file_name().to_string_lossy().into_owned();
        if !is_trash_name(name.as_str()) {
            continue;
        }
        let Some(manifest) = worktree_trash_own_manifest::read(checkout, name.as_str()) else {
            continue;
        };
        if !manifest.kept
            || !manifest.entries.is_empty()
            || manifest.inherited != 0
            || manifest.copied_git.is_some()
        {
            continue;
        }
        lines.push_str(
            format!(
                "monochromatic-git-policy-cli: kept files moved from below an unmounted clone are at {}; every one of them is kept there until you remove that folder yourself.\n",
                entry.path().display()
            )
            .as_str(),
        );
    }
    return lines;
}

/// Controls stay out of the release executable.
#[cfg(test)]
#[path = "the_entries_below_an_unmounted_clone_tests.rs"]
mod tests;
