//! What:
//!  The folder of unanswered requests in a repository's Git common directory:
//!  where it lives,
//!  the bounded read of one entry,
//!  the publish of a wait's entry,
//!  the record a helper replaces an attempt with,
//!  and the removal of a clone's attempts.
//! Why:
//!  The folder is the account's record of the clones still waiting,
//!  so a command can learn cheaply that its repository holds none,
//!  and a command killed between two commands leaves its trigger behind
//!  (`doc/planning/cli-git-zfs-lost-last-event-triggers-design.md`,
//!  "The record:
//! one file per clone").
//!  One file per attempt is published whole under a staging name made with `O_EXCL`,
//!  synced for a new wait and linked without a sync for a retry,
//!  so a reader never sees half an entry and two writers cannot share one,
//!  and the entry is read without following a link,
//!  one page at a time,
//!  by the account that owns it.
//!  Nothing here decides whether a nudge is due:
//!  that needs the gaps step 22 sizes.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! const folder = UnansweredRequests.inTheCommonDir(commonDir);
//! folder.recordTheRequest(entry); folder.removeAnswered(entry);
//! ```

use crate::making_and_mounting_a_worktree_clone::the_receipts_and_requests_of_a_clone_mount::unanswered_request_entry::{
    RequestEntry,
    RequestOutcome,
};
use crate::making_and_mounting_a_worktree_clone::the_receipts_and_requests_of_a_clone_mount::unanswered_request_names::{
    EntryName,
    fresh_staging_name,
    one_past_the_highest,
};
use crate::making_and_mounting_a_worktree_clone::the_receipts_and_requests_of_a_clone_mount::unanswered_requests_refusals::RequestsRefusal;
use super::unanswered_requests_one_entry_read::{
    open_requests,
    read_at,
    read_or_empty,
};
use crate::waits_logs_names_and_checksums_used_everywhere::saving_files_so_a_crash_leaves_no_half_file::entries_of_one_open_folder::entry_names;
use crate::waits_logs_names_and_checksums_used_everywhere::saving_files_so_a_crash_leaves_no_half_file::publishing_entries_in_one_open_folder::{
    create_new_entry,
    fill_entry_and_sync,
    link_entry,
    remove_entry,
};
use std::ffi::OsStr;
use std::fs::File;
use std::io::Write;
use std::os::unix::fs::DirBuilderExt;
use std::path::{
    Path,
    PathBuf,
};

/// The folder's name in the Git common directory.
/// The wrapper makes it on the first entry and removes it with its last,
/// so a repository whose request was answered pays one `stat` again.
pub(crate) const REQUESTS_FOLDER_NAME: &str = "zfs-unanswered-requests";

/// The mode the folder is made with:
/// the account alone may read and write it.
const FOLDER_MODE: u32 = 0o700;

/// Only the account that asked for the mount may read or change its record.
pub(super) const ENTRY_MODE: u32 = 0o600;

/// A folder refusal naming its path and reason.
fn folder_refusal(
    path: PathBuf,
    reason: String,
) -> RequestsRefusal {
    return RequestsRefusal::Folder {
        path,
        reason,
    };
}

/// Compare attempt names highest GUID and attempt first.
fn compare_names_highest_first(
    left: &EntryName,
    right: &EntryName,
) -> std::cmp::Ordering {
    return right
        .guid
        .value()
        .cmp(&left.guid.value())
        .then(right.attempt.cmp(&left.attempt));
}

/// Write or claim one entry in the open folder and link it under its name.
fn write_and_link(
    file: &mut File,
    folder: &File,
    entry: &RequestEntry,
    text: &str,
    staged: &OsStr,
    name: &EntryName,
) -> std::io::Result<()> {
    if entry.outcome == RequestOutcome::Claimed {
        file.write_all(text.as_bytes())?;
    } else {
        fill_entry_and_sync(file, text.as_bytes(), ENTRY_MODE)?;
    }
    return link_entry(folder, staged, OsStr::new(&name.file_name()));
}

/// What:
///  The folder of unanswered requests of one repository,
///  and the account that owns it.
/// Why:
///   A control hands in a fixture directory it owns,
///  so the same reads and writes are exercised without a repository's `.git`.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// class UnansweredRequests { constructor(readonly directory: string, readonly account: number) {} }
/// ```
#[derive(Clone, Debug, Eq, PartialEq)]
pub(crate) struct UnansweredRequests {
    /// The folder's path.
    directory: PathBuf,
    /// The account every file in it must belong to.
    account: u32,
}

impl UnansweredRequests {
    /// The folder of a repository whose Git common directory is at `common_dir`.
    pub(crate) fn in_the_common_dir(common_dir: &Path) -> Self {
        return UnansweredRequests {
            directory: common_dir.join(REQUESTS_FOLDER_NAME),
            account: this_account(),
        };
    }

    /// A folder at a fixture directory,
    /// owned by the account a control expects.
    #[cfg(test)]
    pub(crate) fn at(
        directory: PathBuf,
        account: u32,
    ) -> Self {
        return UnansweredRequests {
            directory,
            account,
        };
    }

    /// The folder's path.
    #[cfg(any(test, feature = "zfs-lost-event-nudge"))]
    pub(crate) fn path(&self) -> &Path {
        return self.directory.as_path();
    }

    /// The account every file in the folder must belong to.
    #[cfg(any(test, feature = "zfs-lost-event-nudge"))]
    pub(crate) fn account(&self) -> u32 {
        return self.account;
    }

    /// What:
    ///  Whether the folder stands at all,
    ///  which is the one `stat` a command pays when nothing waits.
    /// Why:
    ///   The cheap negative the record needs is a folder that is not there:
    ///  no `read_dir`,
    ///  no receipt read and no device.
    pub(crate) fn stands(&self) -> bool {
        return match std::fs::symlink_metadata(self.directory.as_path()) {
            Ok(facts) => facts.is_dir(),
            Err(_error) => false,
        };
    }

    /// What:
    ///  Write a wait's own entry,
    ///  before the durable intent,
    ///  and answer the attempt's name.
    /// Why:
    ///   A wait killed before its deadline leaves this entry behind,
    ///  which is the trigger a later command reads,
    ///  and the write is synced once so a crash after it cannot lose it.
    ///
    /// # Errors
    /// The folder cannot be made or written,
    /// or the random source for the staging name failed.
    pub(crate) fn record_the_request(
        &self,
        entry: &RequestEntry,
    ) -> Result<EntryName, RequestsRefusal> {
        self.make()?;
        let folder = open_requests(&self.directory, self.account)?;
        let attempts = match Self::attempts_in(&folder, entry.guid) {
            Ok(attempts) => attempts,
            Err(error) => {
                return Err(folder_refusal(self.directory.clone(), error.to_string()));
            }
        };
        let name: EntryName = EntryName {
            guid: entry.guid,
            attempt: one_past_the_highest(attempts.as_slice()),
        };
        if !self.write_whole(&folder, name, entry)? {
            return Err(RequestsRefusal::Folder {
                path: self.directory.join(name.file_name()),
                reason: String::from("another writer took this attempt's name first"),
            });
        }
        // Only this new, durable wait supersedes an older nonce.
        // A failed publication leaves the old trigger intact.
        for attempt in attempts {
            if attempt >= name.attempt {
                continue;
            }
            let old = EntryName {
                guid: entry.guid,
                attempt,
            };
            let _gone = remove_entry(&folder, OsStr::new(&old.file_name()));
        }
        return Ok(name);
    }

    /// What:
    ///  Take one attempt's name for a writer,
    ///  and answer whether this caller is the one that took it.
    /// Why:
    ///   The link decides which writer of a burst owns the next attempt,
    ///  so the loser writes nothing more and spawns nothing,
    ///  and the answer is the one fact the race has.
    ///
    /// # Errors
    /// The folder or the staging file cannot be written.
    #[cfg(all(test, feature = "zfs-lost-event-nudge"))]
    pub(crate) fn publish_a_new_attempt(
        &self,
        name: EntryName,
        entry: &RequestEntry,
    ) -> Result<bool, RequestsRefusal> {
        let folder = open_requests(&self.directory, self.account)?;
        return self.write_whole(&folder, name, entry);
    }

    /// Remove attempts for the request this command saw answered.
    /// A new wait for the same clone can arrive before the unlink,
    /// so the dataset number alone cannot select the files to remove.
    pub(crate) fn remove_answered(
        &self,
        answered: &RequestEntry,
    ) {
        let Ok(folder) = open_requests(&self.directory, self.account) else {
            return;
        };
        let Ok(attempts) = Self::attempts_in(&folder, answered.guid) else {
            return;
        };
        let Some((_, current, _)) = self.latest_for_change(&folder, answered.guid, &attempts)
        else {
            return;
        };
        if current.nonce != answered.nonce
            || current.operation != answered.operation
            || current.dataset != answered.dataset
        {
            return;
        }
        // This snapshot of names also covers an empty claim from a crash.
        // A later wait takes a higher number and cannot belong to the list.
        for attempt in attempts {
            let name = EntryName {
                guid: answered.guid,
                attempt,
            };
            let _gone = remove_entry(&folder, OsStr::new(&name.file_name()));
        }
        // What: the folder goes with its last entry, and a folder a racing creator left costs one `read_dir`.
        // Why:  a repository whose request was answered returns to the one-`stat` case, and a failure here is
        //       not worth a line: the next entry makes the folder again.
        let _removed = std::fs::remove_dir(self.directory.as_path());
    }

    /// What:
    ///  The one entry a reader takes for each clone:
    ///  its highest readable attempt,
    ///  where an empty or unreadable attempt above it is skipped.
    /// Why:
    ///   A crash can leave the newest attempt empty,
    ///  and the attempt under it is the clone's trigger,
    ///  so the reader never answers that the clone waits for nothing.
    pub(crate) fn the_entries(&self) -> Vec<(EntryName, RequestEntry)> {
        let Ok(folder) = open_requests(&self.directory, self.account) else {
            return Vec::new();
        };
        let Ok(mut numbered) = Self::names(&folder) else {
            return Vec::new();
        };
        // What: highest attempt first, so the first readable one of a clone ends its turn.
        // Why:  the design's reader takes the highest attempt and uses the highest readable lower one.
        numbered.sort_by(compare_names_highest_first);
        let mut taken: Vec<(EntryName, RequestEntry)> = Vec::<(EntryName, RequestEntry)>::new();
        for name in numbered {
            if let Some((found, _entry)) = taken.last() {
                if found.guid == name.guid {
                    continue;
                }
            }
            if let Ok(entry) = read_at(&folder, &self.directory, self.account, name) {
                taken.push((name, entry));
            }
        }
        return taken;
    }

    /// An unreadable newer attempt could be a new wait.
    /// Only a file shown to be empty can be skipped before changing anything.
    pub(super) fn latest_for_change(
        &self,
        folder: &File,
        guid: crate::making_and_mounting_a_worktree_clone::the_receipts_and_requests_of_a_clone_mount::dataset_guid::DatasetGuid,
        attempts: &[u32],
    ) -> Option<(EntryName, RequestEntry, std::fs::Metadata)> {
        for attempt in attempts.iter().rev() {
            let name = EntryName {
                guid,
                attempt: *attempt,
            };
            if let Some((entry, facts)) =
                read_or_empty(folder, &self.directory, self.account, name).ok()?
            {
                return Some((name, entry, facts));
            }
        }
        return None;
    }

    /// Tests can inspect even the names left empty by a crash.
    #[cfg(test)]
    pub(crate) fn attempts_of(
        &self,
        guid: crate::making_and_mounting_a_worktree_clone::the_receipts_and_requests_of_a_clone_mount::dataset_guid::DatasetGuid,
    ) -> Vec<u32> {
        let folder =
            open_requests(&self.directory, self.account).expect("the private folder opens");
        return Self::attempts_in(&folder, guid).expect("the private folder lists");
    }

    /// List attempt numbers once on the directory used for the claim or cleanup.
    /// Only a successful listing can establish that the clone has no attempts.
    pub(super) fn attempts_in(
        folder: &File,
        guid: crate::making_and_mounting_a_worktree_clone::the_receipts_and_requests_of_a_clone_mount::dataset_guid::DatasetGuid,
    ) -> std::io::Result<Vec<u32>> {
        let mut attempts: Vec<u32> = Vec::new();
        for name in Self::names(folder)? {
            if name.guid == guid {
                attempts.push(name.attempt);
            }
        }
        attempts.sort_unstable();
        return Ok(attempts);
    }

    /// Only canonical attempt names can affect the choice of an entry or its cleanup.
    fn names(folder: &File) -> std::io::Result<Vec<EntryName>> {
        let mut names: Vec<EntryName> = Vec::new();
        for leaf in entry_names(folder)? {
            let Some(text) = leaf.to_str() else {
                continue;
            };
            let Ok(name) = EntryName::parse(text) else {
                continue;
            };
            names.push(name);
        }
        return Ok(names);
    }

    /// Make the folder when it is absent,
    /// readable by the account alone.
    fn make(&self) -> Result<(), RequestsRefusal> {
        return match std::fs::DirBuilder::new()
            .mode(FOLDER_MODE)
            .create(self.directory.as_path())
        {
            Ok(()) => Ok(()),
            Err(error) if error.kind() == std::io::ErrorKind::AlreadyExists => Ok(()),
            Err(error) => Err(folder_refusal(self.directory.clone(), error.to_string())),
        };
    }

    /// Publish the whole file through the same open directory.
    /// Only a writer that created its private staging file may remove that name.
    /// The durable wait survives a crash while a retry claim may be lost.
    pub(super) fn write_whole(
        &self,
        folder: &File,
        name: EntryName,
        entry: &RequestEntry,
    ) -> Result<bool, RequestsRefusal> {
        let staging: String = match fresh_staging_name() {
            Ok(staging) => staging,
            Err(refusal) => {
                return Err(folder_refusal(self.directory.clone(), refusal.message()));
            }
        };
        let staged = OsStr::new(&staging);
        let mut file = match create_new_entry(folder, staged, ENTRY_MODE) {
            Ok(file) => file,
            Err(error) => {
                return Err(folder_refusal(
                    self.directory.join(staged),
                    error.to_string(),
                ));
            }
        };
        let text = entry.text();
        let landed = write_and_link(&mut file, folder, entry, text.as_str(), staged, &name);
        let _cleaned = remove_entry(folder, staged);
        return match landed {
            Ok(()) => Ok(true),
            // What: a name another writer took is the one answer that is not a failure.
            // Why:  the claim's whole decision is which writer linked first, and the loser returns without a line.
            Err(error) if error.kind() == std::io::ErrorKind::AlreadyExists => Ok(false),
            Err(error) => Err(folder_refusal(
                self.directory.join(name.file_name()),
                error.to_string(),
            )),
        };
    }
}

/// What:
///  The account this process runs as,
///  which every file of the folder must belong to.
/// Why:
///   The entry is the account's own record and never root's,
///  so a file another account wrote is refused rather than read.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// process.geteuid()
/// ```
pub(crate) fn this_account() -> u32 {
    // SAFETY: `geteuid` reads the process credentials and cannot fail.
    return unsafe { libc::geteuid() };
}

/// Controls stay out of the release executable.
#[cfg(test)]
#[path = "unanswered_requests_folder_tests.rs"]
mod tests;
