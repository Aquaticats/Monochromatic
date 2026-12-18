//! What:
//!  The seam one unmount turn asks before its first mount call:
//!  the question every removal puts to root's holder read,
//!  and the trait the handler answers it through.
//! Why:
//!  The design puts a read-only preflight over every holder namespace before the first structural act,
//!  the first signal and the first unmount,
//!  and this turn made the unmount,
//!  which is the first change a two-force removal made
//!  (`doc/planning/cli-git-zfs-forced-removal-holders-ended-and-caller-spared-design.md`,
//!  "The preflight");
//!  so the read stands here,
//!  before the staging record is written and before the bind.
//!  The owner answered on 2026-12-07 that root reads every holder namespace at every removal
//!  (`doc/decision/cli-git-zfs-holder-scan-names-every-holder-it-can-read.md`,
//!  "The owner's answer of 2026-12-07:
//!  root scans at every removal"),
//!  so an ordinary removal asks this seam too and files the same scan:
//!  the force word keeps only its other part,
//!  which is the ending of holders and the taking of copies out of namespaces,
//!  and an ordinary removal ends no holder and alters no holder namespace.
//!  The answer is the turn's own refusal,
//!  so the step word and the sentence a person reads are the design's,
//!  and a read that passed returns nothing to the turn:
//!  a scan's own unfinished reads are reported beside the receipt and refuse nothing
//!  (`doc/decision/owner-answers-of-2026-11-29-the-zram-rule-mvm-backends-the-old-nvme-and-memory-tests.md`,
//!  "One answer of 2026-12-01:
//!  no unfinished read of the holder scan stops a two-force removal").
//!  The trait is declared here and answered by the handler's own arm because the
//!  two folders sit in a loop the crate's `rust/folder-uses-links` rule lets lose a use and never gain one,
//!  so this folder names no folder of the arm and the arm answers a question this folder owns.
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
///  the request's nonce,
///  whether the clone's own force property names that nonce,
///  and the mount the clone has at the slot.
/// Why:
///  The scan is bound to the dataset and the nonce,
///  the sentences name the slot,
///  and the row is the copy the reads are about,
///  so one value carries the whole question and no caller can pair a sentence with another clone's scan.
///  The nonce is the request's own at both counts,
///  which is what makes the scan file of an ordinary removal one the wrapper reads back under the nonce it asked with.
///  Whether the count is forced decides which question the read asks of the holders it saw:
///  a forced removal must know it can finish with every one of them,
///  and an ordinary removal ends none and stops at the first one.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type TheSlotTheBindIsAbout = { slotPath: Path; dataset: DatasetGuid; datasetName: string; nonce: RequestNonce; forced: boolean; mountId: number };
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
    /// The request's nonce,
    /// which the scan answers under and the wrapper reads its file back by.
    pub(crate) nonce: &'a RequestNonce,
    /// Whether the clone's own force property names this request,
    /// which is what makes the removal a forced one.
    pub(crate) forced: bool,
    /// The mount the clone has at the slot in the handler's own namespace.
    pub(crate) mount_id: u64,
}

/// What:
///  The read every removal makes over every holder namespace before the turn changes anything.
/// Why:
///  The turn asks it once,
///  before the staging record and the bind,
///  and the answer is either the turn's refusal or nothing,
///  so a build whose arm carries no read asks nothing and the turn is what it was.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// interface ThePreflightBeforeTheBind { beforeTheFirstMountCall(at: TheSlotTheBindIsAbout): void /* throws UnmountOutcome */ }
/// ```
pub(crate) trait ThePreflightBeforeTheBind {
    /// What:
    ///  Scan the clone's dataset,
    ///  publish the scan's own text beside the receipt,
    ///  and answer what the count this removal carried makes of the holders the scan named.
    ///
    /// A forced removal preflights every holder namespace the scan named.
    /// An ordinary removal refuses a holder the scan named,
    /// because it ends no holder.
    ///
    /// Answers the turn's refusal where a holder namespace cannot be finished with,
    /// a holder is named to a removal that ends none,
    /// a read the preflight cannot make,
    /// or the scan's own text cannot be published,
    /// and nothing where the removal may go on:
    /// a refusal names the design's step word and prints its sentence.
    fn before_the_first_mount_call(
        &self,
        at: &TheSlotTheBindIsAbout<'_>,
    ) -> Option<super::unmount_turn_answers::UnmountOutcome>;

    /// What:
    ///  Scan the clone's dataset again and publish a scan naming every holder
    ///  after the unmount answered `EBUSY`.
    /// Why:
    ///  The preflight looks only at other mount namespaces,
    ///  so a holder of the handler's own namespace is named by no holder line there;
    ///  the rollback answer has no receipt field for holders,
    ///  and the scan file is the one carrier the wrapper reads beside it.
    ///  A control that states no namespace leaves this as the empty default.
    fn after_a_busy_unmount(
        &self,
        _at: &TheSlotTheBindIsAbout<'_>,
    ) {
    }
}
