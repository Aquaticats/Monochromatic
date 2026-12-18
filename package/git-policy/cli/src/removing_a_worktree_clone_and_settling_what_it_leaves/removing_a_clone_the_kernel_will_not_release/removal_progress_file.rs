//! What:
//!  One progress file:
//!  where it lives,
//!  whose request it answers,
//!  how often its counter moves,
//!  the folder every reader and writer of it proves first,
//!  and the hold a control plants over its next publish.
//! Why:
//!  The act and the wrapper each need to know the other is alive,
//!  and both reach the file through this one shape:
//!  the handler builds the live one beside the receipt,
//!  a control builds one at a folder it owns,
//!  and every write and read proves the folder is the designed root-owned `0755` one before it touches anything
//!  (`doc/planning/cli-git-zfs-forced-removal-holders-ended-and-caller-spared-design.md`,
//!  "The act's liveness",
//!  L21).
//!  The five lines both sides speak are `the_progress_file_lines.rs`,
//!  what the handler writes is `the_progress_file_writes.rs`,
//!  and what the wrapper reads is `the_progress_file_reads.rs`.
//!  The hold sits on this value and not on the writing value,
//!  because the heartbeat's thread owns a copy of this value,
//!  and a hold planted after that thread started must still reach it.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! const file = ProgressFile.live(guid, nonce, heartbeat);
//! const writing = file.begin();     // the first stage, and the counter starts moving
//! ```

use crate::removing_a_worktree_clone_and_settling_what_it_leaves::removing_a_clone_the_kernel_will_not_release::descriptor_calls::open_directory;
use crate::removing_a_worktree_clone_and_settling_what_it_leaves::removing_a_clone_the_kernel_will_not_release::forced_removal_words::{
    PROGRESS_FILE_SUFFIX,
    Stage,
};
use crate::making_and_mounting_a_worktree_clone::the_receipts_and_requests_of_a_clone_mount::clone_mount_receipts_folder_refusals::{
    DIRECTORY_MODE,
    RESULTS_DIRECTORY,
};
use crate::making_and_mounting_a_worktree_clone::the_receipts_and_requests_of_a_clone_mount::dataset_guid::DatasetGuid;
use crate::making_and_mounting_a_worktree_clone::the_receipts_and_requests_of_a_clone_mount::request_nonce::RequestNonce;
use std::os::unix::fs::MetadataExt;
use std::path::{
    Path,
    PathBuf,
};
use std::sync::Arc;
use std::sync::atomic::AtomicU64;
use std::time::Duration;

// What:     the two names of the file's five lines that the progress file's
//           controls reach through this module, whose grammar now lives in a
//           sibling; a test build only, because no code here reads them.
// Why:      the control file is named for this module and reaches them with
//           `super::`, so the module must still answer to those names in the
//           run that checks them.
//
// In TS you'd write (pseudocode):
// ```ts
// import { parseProgress, progressText } from './removalProgressFile.js';   // re-exported for the tests
// ```
#[cfg(test)]
use super::the_progress_file_lines::{
    parse_progress,
    progress_text,
};

/// The stage a fresh file carries,
/// which the act writes before it reads anything.
pub(super) const FIRST_STAGE: Stage = Stage::Preflight;

/// What:
///  Why the progress file could not be written or read.
/// Why:
///  A folder that is not the designed one,
///  a staging write,
///  a mode a person changed and a file that answers another request are five different things,
///  and the act's refusal names which one stopped it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type ProgressRefusal = { calling: 'folder' | 'staging' | 'read' | 'another-request'; errno?: number; said: string };
/// ```
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct ProgressRefusal {
    /// Which call refused,
    /// or which fact of the file did.
    pub calling: &'static str,
    /// The errno the call answered,
    /// where it answered one.
    pub errno: Option<i32>,
    /// What it said,
    /// in plain words.
    pub said: String,
}

impl std::fmt::Display for ProgressRefusal {
    /// One sentence naming the call,
    /// the errno and what it said.
    fn fmt(
        &self,
        formatter: &mut std::fmt::Formatter<'_>,
    ) -> std::fmt::Result {
        return match self.errno {
            Some(errno) => write!(
                formatter,
                "{} answered errno {errno}: {}",
                self.calling, self.said
            ),
            None => write!(formatter, "{}: {}", self.calling, self.said),
        };
    }
}

/// What:
///  One progress file:
///  where it lives,
///  whose request it answers and how often its counter moves.
/// Why:
///  A control hands in a fixture folder it owns and the live handler the design's own,
///  and the heartbeat is a value the act passes from its window rather than a constant this module reads,
///  so a control can show a moving counter in milliseconds while the release ships no period at all.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// class ProgressFile { constructor(folder, owner, guid, nonce, heartbeat) {} }
/// ```
#[derive(Clone, Debug)]
pub struct ProgressFile {
    pub(crate) folder: PathBuf,
    pub(crate) owner: u32,
    pub(crate) dataset: DatasetGuid,
    pub(crate) nonce: RequestNonce,
    pub(crate) heartbeat: Duration,
    pub(crate) stage_word: Arc<AtomicU64>,
    /// What:
    ///  The hold a control plants over this file's next publish,
    ///  or nothing in every other build and every other run.
    /// Why:
    ///  A publish the heartbeat has already begun must be held,
    ///  between its staging write and its rename,
    ///  so a control can make the crossing of issue 6850 happen on purpose,
    ///  rather than hope to meet it.
    ///  The value is shared with the heartbeat's copy of this file,
    ///  because a hold planted after the thread started must still reach it.
    /// Gotcha:
    ///  `Arc` is a counted shared pointer,
    ///  the sibling of `Rc` and of a plain `Box`,
    ///  `Mutex` is the lock that makes the hold safe to take from another thread,
    ///  and `Option` is how this file spells that there may be nothing here.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// readonly hold: { value: PublishHeld | undefined }   // shared by every copy of the file
    /// ```
    #[cfg(test)]
    pub(crate) hold: Arc<std::sync::Mutex<Option<APublishAControlHolds>>>,

    /// What:
    ///  The hold a control plants over the heartbeat's next number,
    ///  or nothing in every other build and every other run.
    /// Why:
    ///  Issue 6864's crossing is a number the heartbeat takes,
    ///  which the act's end has already taken its own number before,
    ///  so a control needs a seam above that number,
    ///  where issue 6850's hold stands below it,
    ///  between a staging write and its rename.
    ///  The value is shared with the heartbeat's copy of this file,
    ///  for the same reason.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// readonly holdBeforeTheHeartbeatsNumber: { value: PublishHeld | undefined };
    /// ```
    #[cfg(test)]
    pub(crate) hold_before_the_heartbeats_number:
        Arc<std::sync::Mutex<Option<APublishAControlHolds>>>,

    /// What:
    ///  The hold a control plants over the act's end,
    ///  before that end joins the heartbeat,
    ///  or nothing in every other build and every other run.
    /// Why:
    ///  A control reads the file while the end waits there,
    ///  and the last word's number can then be compared with that reading,
    ///  which is what tells whether it was taken above a heartbeat publish.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// readonly holdBeforeTheEndsJoin: { value: PublishHeld | undefined };
    /// ```
    #[cfg(test)]
    pub(crate) hold_before_the_ends_join: Arc<std::sync::Mutex<Option<APublishAControlHolds>>>,
}

/// What:
///  The three facts one hold carries:
///  the end a held publish writes a byte into when it is under way,
///  the end it then waits on for a byte before its rename,
///  and the longest it waits.
/// Why:
///  A control must be able to tell that a publish has reached the hold,
///  before it runs the act's end,
///  or the crossing it wants to make is a race again,
///  and the publish must never wait without an end of its own.
/// Gotcha:
///  The numbers are descriptors another value owns,
///  which are the two ends of the control's own pipes,
///  so this value closes neither,
///  and it is only valid while the control lives.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type PublishHeld = { said: number; release: number; span: Duration };   // two pipe ends and a bound
/// ```
#[cfg(test)]
#[derive(Debug)]
pub(crate) struct APublishAControlHolds {
    /// The end a held publish writes one byte into when it is under way.
    pub(super) said: std::os::fd::RawFd,
    /// The end a held publish waits on for one byte before its rename.
    pub(super) release: std::os::fd::RawFd,
    /// The longest a held publish waits for that byte.
    pub(super) span: Duration,
}

impl ProgressFile {
    /// The file the root handler publishes beside the receipt.
    pub fn live(
        dataset: DatasetGuid,
        nonce: RequestNonce,
        heartbeat: Duration,
    ) -> ProgressFile {
        return ProgressFile {
            folder: PathBuf::from(RESULTS_DIRECTORY),
            owner: 0,
            dataset,
            nonce,
            heartbeat,
            stage_word: Arc::new(AtomicU64::new(FIRST_STAGE.order() as u64)),
            // What: no hold is planted on the file a command builds, which is every file of a release build and every
            //       file a control did not plant one on.
            // Why:  a held publish is a control's, and a file that has none publishes without meeting anything.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // hold: { value: undefined },
            // ```
            #[cfg(test)]
            hold: Arc::new(std::sync::Mutex::new(None)),
            // What: no hold over the heartbeat's next number either, for the reason the publish's own hold names.
            // Why:  a control plants one after it has the file to plant it on.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // holdBeforeTheHeartbeatsNumber: { value: undefined },
            // ```
            #[cfg(test)]
            hold_before_the_heartbeats_number: Arc::new(std::sync::Mutex::new(None)),
            // What: no hold over the act's end before its join, for the same reason.
            // Why:  a control plants one after it has the file to plant it on.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // holdBeforeTheEndsJoin: { value: undefined },
            // ```
            #[cfg(test)]
            hold_before_the_ends_join: Arc::new(std::sync::Mutex::new(None)),
        };
    }

    /// A file at a fixture folder,
    /// owned by the account a control expects.
    pub fn at(
        folder: PathBuf,
        owner: u32,
        dataset: DatasetGuid,
        nonce: RequestNonce,
        heartbeat: Duration,
    ) -> ProgressFile {
        return ProgressFile {
            folder,
            owner,
            dataset,
            nonce,
            heartbeat,
            stage_word: Arc::new(AtomicU64::new(FIRST_STAGE.order() as u64)),
            // What: no hold, for the reason the file the handler builds names on its own `None`.
            // Why:  a control plants one after it has the file to plant it on.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // hold: { value: undefined },
            // ```
            #[cfg(test)]
            hold: Arc::new(std::sync::Mutex::new(None)),
            // What: no hold over the heartbeat's next number, for the reason this file's holds share.
            // Why:  a control plants one after it has the file to plant it on.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // holdBeforeTheHeartbeatsNumber: { value: undefined },
            // ```
            #[cfg(test)]
            hold_before_the_heartbeats_number: Arc::new(std::sync::Mutex::new(None)),
            // What: no hold over the act's end before its join, for the same reason.
            // Why:  a control plants one after it has the file to plant it on.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // holdBeforeTheEndsJoin: { value: undefined },
            // ```
            #[cfg(test)]
            hold_before_the_ends_join: Arc::new(std::sync::Mutex::new(None)),
        };
    }

    /// The file one dataset's progress is filed under.
    pub fn entry_name(&self) -> String {
        return format!("{}{PROGRESS_FILE_SUFFIX}", self.dataset.file_name());
    }

    pub(crate) fn answering(
        &self,
        nonce: RequestNonce,
    ) -> ProgressFile {
        return ProgressFile {
            folder: self.folder.clone(),
            owner: self.owner,
            dataset: self.dataset,
            nonce,
            heartbeat: self.heartbeat,
            stage_word: Arc::new(AtomicU64::new(FIRST_STAGE.order() as u64)),
            // What: no hold, so the file a child answers a request with meets nothing planted on another file.
            // Why:  a hold belongs to the file value it was planted on.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // hold: { value: undefined },
            // ```
            #[cfg(test)]
            hold: Arc::new(std::sync::Mutex::new(None)),
            // What: no hold over the heartbeat's next number, for the reason the publish's own hold names.
            // Why:  a hold belongs to the file value it was planted on.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // holdBeforeTheHeartbeatsNumber: { value: undefined },
            // ```
            #[cfg(test)]
            hold_before_the_heartbeats_number: Arc::new(std::sync::Mutex::new(None)),
            // What: no hold over the act's end before its join, for the same reason.
            // Why:  a hold belongs to the file value it was planted on.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // holdBeforeTheEndsJoin: { value: undefined },
            // ```
            #[cfg(test)]
            hold_before_the_ends_join: Arc::new(std::sync::Mutex::new(None)),
        };
    }

    /// Open the folder and prove it is the designed one.
    pub(super) fn open_the_folder(&self) -> Result<std::fs::File, ProgressRefusal> {
        let path: &Path = self.folder.as_path();
        let folder: std::fs::File = match open_directory(path) {
            Ok(folder) => folder,
            Err(error) => {
                return Err(ProgressRefusal {
                    calling: "folder",
                    errno: error.raw_os_error(),
                    said: format!("the results folder {}", path.display()),
                });
            }
        };
        let facts: std::fs::Metadata = match folder.metadata() {
            Ok(facts) => facts,
            Err(error) => {
                return Err(ProgressRefusal {
                    calling: "folder",
                    errno: error.raw_os_error(),
                    said: format!("the facts of the results folder {}", path.display()),
                });
            }
        };
        if facts.uid() != self.owner {
            return Err(ProgressRefusal {
                calling: "folder",
                errno: None,
                said: format!(
                    "{} is owned by account {} and the route requires {}",
                    path.display(),
                    facts.uid(),
                    self.owner
                ),
            });
        }
        if facts.mode() & 0o7777 != DIRECTORY_MODE {
            return Err(ProgressRefusal {
                calling: "folder",
                errno: None,
                said: format!(
                    "{}'s mode is {:o} and the route requires {DIRECTORY_MODE:o}",
                    path.display(),
                    facts.mode() & 0o7777
                ),
            });
        }
        return Ok(folder);
    }
}

/// Controls stay out of the release executable.
#[cfg(test)]
#[path = "removal_progress_file_tests.rs"]
mod tests;
