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

use crate::worktree_clone_mount_protocol::dataset_guid::DatasetGuid;
use crate::worktree_clone_mount_protocol::request_nonce::RequestNonce;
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
    /// # Errors
    /// A holder namespace cannot be finished with, a read the preflight cannot
    /// make, or the scan's own text cannot be published,
    /// each as the turn's refusal,
    /// which names the design's step word and prints its sentence.
    fn before_the_first_mount_call(
        &self,
        at: &TheSlotTheBindIsAbout<'_>,
    ) -> Result<(), super::unmount_turn_answers::UnmountOutcome>;
}

/// What:
///  The refusal one turn is answered with before its first mount call,
///  or nothing when the removal may go on.
/// Why:
///  The turn asks this once and answers the refusal as its own,
///  so a forced removal with a holder in another mount namespace stops with the
///  clone still at its slot,
///  no plan and no process ended,
///  which is the state the owner's answer of 2026-11-30 asked for.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const refused = thePreflightBeforeTheFirstMountCall(request);
/// if (refused) return refused;
/// ```
pub(super) fn the_preflight_before_the_first_mount_call(
    request: &super::unmount_turn_request::UnmountRequest<'_>,
) -> Option<super::unmount_turn_answers::UnmountOutcome> {
    let Some(preflight) = request.preflight else {
        return None;
    };
    // What: the force word the clone carries, which is the trigger of the whole read: a removal whose property is
    //       absent, or whose nonce is not this request's, asks nothing and behaves as it did before this read existed.
    // Why:  the property and the intent are one request's only when their nonces agree, so a stale property left on a
    //       clone must not put a read, a scan file or a refusal behind an ordinary removal.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // if (request.force?.nonce !== request.nonce) return undefined;
    // ```
    if request.force.map(|force| return force.as_str()) != Some(request.nonce) {
        return None;
    }
    let at: TheSlotTheBindIsAbout<'_> = TheSlotTheBindIsAbout {
        slot_path: request.expected.canonical_slot.as_path(),
        dataset: request.expected.guid,
        dataset_name: request.expected.source.as_str(),
        force: request.force?,
        mount_id: request.expected.mount_id,
    };
    return match preflight.before_the_first_mount_call(&at) {
        Ok(()) => None,
        Err(refused) => Some(refused),
    };
}
