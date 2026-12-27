//! What:
//!  The directory the root handler files clone-mount results in:
//!  its path and modes,
//!  the file each dataset GUID names,
//!  its atomic publish,
//!  and its read through the directory's own descriptor.
//! Why:
//!  The design publishes receipts in `/run/git-worktree-clone-mount-results`,
//!  named only by the canonical numeric dataset GUID,
//!  with a root-owned `0755` directory and root-owned `0644` receipts,
//!  opened relative to that directory
//!  (`doc/planning/cli-git-zfs-worktree-design-proposal.md`,
//!  "Requests,
//! results and ordering",
//!  "Decided defaults").
//!  A reader therefore trusts the directory before any file in it:
//!  the directory and the receipt must both be owned by root and carry their modes,
//!  the receipt is opened with no link followed,
//!  and every byte is bounded.
//!  A staging sibling is filled and renamed over the receipt,
//!  so a caller reads the whole earlier answer or the whole new one.
//!  This file holds the directory,
//!  its name and its atomic publish,
//!  and the read of one receipt sits in the file named for it,
//!  so a reader can hold the write and the read one at a time.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! const folder = ReceiptsFolder.live(); folder.publish(guid, receipt); folder.read(guid);
//! ```

/// The directory opened and proved,
/// and the read of one dataset's receipt.
#[path = "clone_mount_receipts_folder_read.rs"]
mod clone_mount_receipts_folder_read;

use crate::making_and_mounting_a_worktree_clone::the_receipts_and_requests_of_a_clone_mount::clone_mount_receipt::CloneMountReceipt;
use crate::making_and_mounting_a_worktree_clone::the_receipts_and_requests_of_a_clone_mount::clone_mount_receipt_parse::parse_receipt;
use crate::making_and_mounting_a_worktree_clone::the_receipts_and_requests_of_a_clone_mount::clone_mount_receipts_folder_calls::{
    create_at,
    rename_at,
    sync_directory,
    unlink_at,
};
use crate::making_and_mounting_a_worktree_clone::the_receipts_and_requests_of_a_clone_mount::clone_mount_receipts_folder_refusals::{
    DIRECTORY_MODE,
    RECEIPT_MODE,
    RESULTS_DIRECTORY,
    ReceiptsRefusal,
};
use crate::making_and_mounting_a_worktree_clone::the_receipts_and_requests_of_a_clone_mount::dataset_guid::DatasetGuid;
use crate::making_and_mounting_a_worktree_clone::the_receipts_and_requests_of_a_clone_mount::root_owned_directory::{
    RootDirectoryRefusal,
    make_and_prove,
};
use crate::waits_logs_names_and_checksums_used_everywhere::saving_files_so_a_crash_leaves_no_half_file::entries_of_one_open_folder::entry_names;
use crate::waits_logs_names_and_checksums_used_everywhere::text_time_and_records_written_like_javascript::utc_time_stamps_like_javascript::instant_of_iso;
use std::io::Write;
use std::os::unix::fs::PermissionsExt;
use std::path::{
    Path,
    PathBuf,
};
use std::sync::atomic::{
    AtomicU64,
    Ordering,
};

/// The read of one dataset's receipt,
/// behind the directory already proved.
use self::clone_mount_receipts_folder_read::{
    open_the_directory,
    read_a_receipt,
};

/// The suffix of the sibling a receipt is staged under before its rename.
/// It is never a receipt and never read as one.
pub const STAGING_SUFFIX: &str = ".staging";

/// Distinguishes the staging names of two publishes one process makes,
/// so no publish ever shares another's sibling.
static STAGING_COUNTER: AtomicU64 = AtomicU64::new(0);

/// What:
///  Where receipts live and which account must own them.
/// Why:
///   The live folder requires root,
///  and a control hands in a fixture directory it owns,
///  so the same reads and writes are exercised without `/run`.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// class ReceiptsFolder { constructor(readonly directory: string, readonly owner: number) {} }
/// ```
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct ReceiptsFolder {
    /// The directory the receipts live in.
    directory: PathBuf,
    /// The account every directory and receipt must belong to.
    owner: u32,
}

/// The refusal of one staging step.
fn staging_refusal(
    name: &str,
    error: std::io::Error,
) -> ReceiptsRefusal {
    return ReceiptsRefusal::Staging {
        name: name.to_string(),
        reason: error.to_string(),
    };
}

/// Fill and sync the staging sibling and rename it over the receipt's name.
fn stage_the_receipt(
    directory: &std::fs::File,
    staging: &str,
    name: &str,
    text: &str,
) -> Result<(), ReceiptsRefusal> {
    let mut file: std::fs::File = match create_at(directory, staging, RECEIPT_MODE) {
        Ok(file) => file,
        Err(error) => return Err(staging_refusal(staging, error)),
    };
    if let Err(error) = file.set_permissions(std::fs::Permissions::from_mode(RECEIPT_MODE)) {
        return Err(staging_refusal(staging, error));
    }
    if let Err(error) = file.write_all(text.as_bytes()) {
        return Err(staging_refusal(staging, error));
    }
    if let Err(error) = file.sync_all() {
        return Err(staging_refusal(staging, error));
    }
    if let Err(error) = rename_at(directory, staging, name) {
        return Err(staging_refusal(staging, error));
    }
    return match sync_directory(directory) {
        Ok(()) => Ok(()),
        Err(error) => Err(staging_refusal(name, error)),
    };
}

impl ReceiptsFolder {
    /// The folder the root handler files in.
    pub fn live() -> Self {
        return ReceiptsFolder {
            directory: PathBuf::from(RESULTS_DIRECTORY),
            owner: 0,
        };
    }

    /// A folder at a fixture directory,
    /// owned by the account the control expects.
    pub fn at(
        directory: PathBuf,
        owner: u32,
    ) -> Self {
        return ReceiptsFolder {
            directory,
            owner,
        };
    }

    /// The directory.
    pub fn directory(&self) -> &Path {
        return self.directory.as_path();
    }

    /// The file one dataset's receipt is filed under:
    /// its canonical numeric GUID,
    /// and nothing else.
    pub fn entry_name(
        &self,
        dataset: DatasetGuid,
    ) -> String {
        return dataset.file_name();
    }

    /// The name an origin snapshot answer is filed under in this folder,
    /// beside the clone mount receipts:
    /// the dataset's canonical numeric GUID and the suffix `.origin-snapshot`,
    /// so an origin snapshot refusal written here when root could not make its own results folder
    /// never answers a clone mount request for the same dataset.
    pub fn origin_snapshot_entry_name(
        dataset: DatasetGuid,
    ) -> String {
        return format!("{}.origin-snapshot", dataset.file_name());
    }

    /// What:
    ///  The sibling one publish of a receipt is staged under before its rename.
    /// Why:
    ///   The name carries this process's id and a counter of this process's own attempts,
    ///  so two publishes in one process never share a staging name (a shared name
    ///  lets the second publish remove the first one's live sibling and rename a
    ///  half-written file into the receipt's name),
    ///  and a writer killed before its rename leaves a name no later attempt reuses and no receipt is ever read from.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// const staging = `${guid}.staging.${process.pid}.${nextAttempt()}`;
    /// ```
    pub fn staging_name(
        &self,
        dataset: DatasetGuid,
    ) -> String {
        return self.staging_name_of(dataset.file_name().as_str());
    }

    /// The staging sibling of one named receipt.
    fn staging_name_of(
        &self,
        name: &str,
    ) -> String {
        let attempt: u64 = STAGING_COUNTER.fetch_add(1, Ordering::Relaxed);
        return format!("{name}{STAGING_SUFFIX}.{}.{attempt}", std::process::id());
    }

    /// What:
    /// Make the directory when it is absent,
    /// give it its designed mode,
    /// and prove it is the designed root-owned folder.
    ///
    /// # Errors
    /// The directory could not be made or given its mode,
    /// or it is owned by another account.
    pub fn prepare(&self) -> Result<(), ReceiptsRefusal> {
        let directory: std::fs::File = self.prepare_directory()?;
        drop(directory);
        return Ok(());
    }

    ///  File one receipt,
    ///  replacing the dataset's own earlier one whole.
    /// Why:
    ///   The directory is made when a fresh boot has none,
    ///  the text is proved readable by the route's own reader before a byte is written,
    ///  and the staging sibling is written and synced first,
    ///  so the GUID's name always holds one whole receipt,
    ///  and a live clone's next result overwrites its own entry as the design says.
    ///  Every way out after the staging sibling was made removes it,
    ///  so this process's next publish is never blocked by its own failure,
    ///  and a sibling an earlier run of this process left is replaced rather
    ///  than waited on.
    ///
    /// # Errors
    /// The directory is not the designed root-owned `0755` folder,
    /// the text is not one this route's reader accepts,
    /// or the staging write,
    /// its sync or the rename answered an error.
    pub fn publish(
        &self,
        receipt: &CloneMountReceipt,
    ) -> Result<(), ReceiptsRefusal> {
        let name: String = self.entry_name(receipt.dataset);
        return self.publish_under(name.as_str(), receipt);
    }

    /// File an origin snapshot answer under its own name in this folder,
    /// used when root could not make the origin snapshot results folder.
    pub fn publish_origin_snapshot_answer(
        &self,
        receipt: &CloneMountReceipt,
    ) -> Result<(), ReceiptsRefusal> {
        let name: String = Self::origin_snapshot_entry_name(receipt.dataset);
        return self.publish_under(name.as_str(), receipt);
    }

    /// File one receipt under one name with atomic staging.
    fn publish_under(
        &self,
        name: &str,
        receipt: &CloneMountReceipt,
    ) -> Result<(), ReceiptsRefusal> {
        let directory: std::fs::File = self.prepare_directory()?;
        let text: String = receipt.text();
        match parse_receipt(text.as_str()) {
            Ok(parsed) if parsed == *receipt => {}
            Ok(_) => {
                return Err(ReceiptsRefusal::NotWhatWasWritten {
                    name: String::from(name),
                });
            }
            Err(refusal) => {
                return Err(ReceiptsRefusal::NotAReceipt {
                    name: String::from(name),
                    refusal,
                });
            }
        }
        let staging: String = self.staging_name_of(name);
        let staged: Result<(), ReceiptsRefusal> =
            stage_the_receipt(&directory, staging.as_str(), name, text.as_str());
        if staged.is_err() {
            // A rename may have completed before a failed directory sync, and then there is no sibling to remove; a
            // removal's own failure changes nothing about the refusal being reported.
            let _removed: std::io::Result<()> = unlink_at(&directory, staging.as_str());
        }
        return staged;
    }

    /// Make the directory and prove it,
    /// handing back the descriptor every later call is relative to.
    fn prepare_directory(&self) -> Result<std::fs::File, ReceiptsRefusal> {
        let path: &Path = self.directory.as_path();
        return match make_and_prove(path, self.owner, DIRECTORY_MODE) {
            Ok(proved) => Ok(proved),
            Err(refusal) => Err(match refusal {
                RootDirectoryRefusal::Open {
                    reason,
                } => ReceiptsRefusal::Directory {
                    path: path.to_path_buf(),
                    reason,
                },
                RootDirectoryRefusal::Owner {
                    found,
                    wanted,
                } => ReceiptsRefusal::DirectoryOwner {
                    path: path.to_path_buf(),
                    found,
                    wanted,
                },
                RootDirectoryRefusal::Mode {
                    found,
                    wanted: _wanted,
                } => ReceiptsRefusal::DirectoryMode {
                    path: path.to_path_buf(),
                    found,
                },
            }),
        };
    }

    /// What:
    ///  Read one dataset's receipt,
    ///  or nothing when it has none.
    /// Why:
    ///   The directory and the file are checked before their bytes are read,
    ///  and the answer is the parsed receipt or a refusal,
    ///  never a half-read file.
    ///
    /// # Errors
    /// The directory is not the designed root-owned `0755` folder,
    /// or the file is not a root-owned `0644` regular receipt.
    pub fn read(
        &self,
        dataset: DatasetGuid,
    ) -> Result<Option<CloneMountReceipt>, ReceiptsRefusal> {
        let name: String = self.entry_name(dataset);
        return read_a_receipt(self.directory.as_path(), self.owner, dataset, name.as_str());
    }

    /// Read an origin snapshot answer filed in this folder under its own name.
    pub fn read_origin_snapshot_answer(
        &self,
        dataset: DatasetGuid,
    ) -> Result<Option<CloneMountReceipt>, ReceiptsRefusal> {
        let name: String = Self::origin_snapshot_entry_name(dataset);
        return read_a_receipt(self.directory.as_path(), self.owner, dataset, name.as_str());
    }

    /// What:
    ///  The latest answer time of any receipt in this folder,
    ///  in milliseconds since the Unix epoch.
    /// Why:
    ///  A wrapper can read the root-owned receipts without root,
    ///  and a newer answer than the one an unanswered-proof record saw shows the handler works again.
    ///  An absent or unreadable folder or receipt is no trace of an answer.
    pub(crate) fn latest_receipt_millis(&self) -> Option<u64> {
        let opened: std::fs::File =
            open_the_directory(self.directory.as_path(), self.owner).ok()?;
        let names: Vec<std::ffi::OsString> = entry_names(&opened).ok()?;
        let mut latest: Option<u64> = None;
        for name in names {
            let Some(text) = name.to_str() else {
                continue;
            };
            let Ok(dataset) = DatasetGuid::parse(text) else {
                continue;
            };
            let Ok(Some(receipt)) = self.read(dataset) else {
                continue;
            };
            let Some(instant) = instant_of_iso(receipt.time.as_str()) else {
                continue;
            };
            let Ok(age) = instant.duration_since(std::time::UNIX_EPOCH) else {
                continue;
            };
            let Ok(millis) = u64::try_from(age.as_millis()) else {
                continue;
            };
            latest = Some(match latest {
                Some(seen) => seen.max(millis),
                None => millis,
            });
        }
        return latest;
    }
}

/// Controls stay out of the release executable.
#[cfg(test)]
#[path = "clone_mount_receipts_folder_tests.rs"]
mod tests;
