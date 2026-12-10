//! What:
//!  The seam one unmount turn asks before its first mount call:
//!  the question a forced removal puts to root's preflight,
//!  and the trait the forced arm answers it through.
//! Why:
//!  The design puts a read-only preflight over every holder namespace before the
//!  first structural act,
//!  the first signal and the first unmount,
//!  and this turn made the unmount,
//!  which is the first change a two-force removal made
//!  (`doc/planning/cli-git-zfs-forced-removal-holders-ended-and-caller-spared-design.md`,
//!  "The preflight");
//!  so the read stands here,
//!  before the staging record is written and before the bind.
//!  The answer is the turn's own refusal,
//!  so the step word and the sentence a person reads are the design's,
//!  and a read that passed returns nothing to the turn:
//!  a scan's own unfinished reads are reported beside the receipt and refuse
//!  nothing
//!  (`doc/decision/owner-answers-of-2026-11-29-the-zram-rule-mvm-backends-the-old-nvme-and-memory-tests.md`,
//!  "One answer of 2026-12-01:
//!  no unfinished read of the holder scan stops a two-force removal").
//!  The trait is declared here and answered by the forced arm because the two
//!  folders sit in a loop the crate's `rust/folder-uses-links` rule lets lose a
//!  use and never gain one,
//!  so this folder names no folder of the arm and the arm answers a question this
//!  folder owns.
//!  A removal the clone carries no force word for asks nothing at all:
//!  the turn behaves exactly as it did before this read existed.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! const refusal: UnmountOutcome | undefined = thePreflightBeforeTheFirstMountCall(request);
//! ```

use crate::making_and_mounting_a_worktree_clone::the_receipts_and_requests_of_a_clone_mount::dataset_guid::DatasetGuid;
use crate::making_and_mounting_a_worktree_clone::the_receipts_and_requests_of_a_clone_mount::request_nonce::RequestNonce;
use std::path::Path;

/// What:
///  Everything the preflight asks about:
///  the slot its sentences name,
///  the clone's dataset and the name a mount table's source must equal,
///  the force word the request carries,
///  and the mount the clone has at the slot.
/// Why:
///  The scan is bound to the dataset and the nonce,
///  the sentences name the slot,
///  and the row is the copy the reads are about,
///  so one value carries the whole question and no caller can pair a sentence
///  with another clone's scan.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type TheSlotTheBindIsAbout = { slotPath: Path; dataset: DatasetGuid; datasetName: string; force: RequestNonce; mountId: number };
/// ```
pub(crate) struct TheSlotTheBindIsAbout<'a> {
    /// The slot's own path,
    /// which every sentence names.
    pub(crate) slot_path: &'a Path,
    /// The clone's canonical numeric GUID,
    /// which the scan and its file are bound to.
    pub(crate) dataset: DatasetGuid,
    /// The clone's dataset name,
    /// which a mount table's source must equal exactly.
    pub(crate) dataset_name: &'a str,
    /// The force word the request carries,
    /// which is also the nonce the receipt answers under.
    pub(crate) force: &'a RequestNonce,
    /// The mount the clone has at the slot in the handler's own namespace.
    pub(crate) mount_id: u64,
}

/// What:
///  The read a forced removal makes over every holder namespace before the turn
///  changes anything.
/// Why:
///  The turn asks it once,
///  before the staging record and the bind,
///  and the answer is either the turn's refusal or nothing,
///  so a build whose arm carries no scan asks nothing and the turn is what it
///  was.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// interface ThePreflightBeforeTheBind { beforeTheFirstMountCall(at: TheSlotTheBindIsAbout): void /* throws UnmountOutcome */ }
/// ```
pub(crate) trait ThePreflightBeforeTheBind {
    /// What:
    ///  Scan the clone's dataset,
    ///  publish the scan's own text beside the receipt,
    ///  and preflight every holder namespace the scan named.
    ///
    /// Answers the turn's refusal where a holder namespace cannot be finished
    /// with,
    /// a read the preflight cannot make,
    /// or the scan's own text cannot be published,
    /// and nothing where the removal may go on:
    /// a refusal names the design's step word and prints its sentence.
    fn before_the_first_mount_call(
        &self,
        at: &TheSlotTheBindIsAbout<'_>,
    ) -> Option<super::unmount_turn_answers::UnmountOutcome>;
}
