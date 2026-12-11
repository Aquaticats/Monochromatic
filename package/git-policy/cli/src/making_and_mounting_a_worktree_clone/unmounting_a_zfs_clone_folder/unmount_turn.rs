//! What:
//!  One removal's unmount turn:
//!  the read-only preflight every removal makes over every holder namespace,
//!  the checks,
//!  the staging folder and its record,
//!  the bind and its propagation change,
//!  the move,
//!  the placement proof,
//!  the busy answer with its checked reattach,
//!  and the hand-over of the pair's two unmounts to `unmount_pair.rs`.
//! Why:
//!  The order is the design's and every step fails closed
//!  (`doc/planning/cli-git-zfs-staging-under-cache-design.md`,
//!  "What a writer can settle without asking":
//!  write the record,
//!  bind,
//!  make private,
//!  move,
//!  verify,
//!  unmount the clone,
//!  unbind,
//!  then the wrapper's `rmdir`).
//!  A refusal before the bind makes no mount call;
//!  a refusal after it keeps the mount and names the step,
//!  and the only move back is the checked reattach of the busy answer.
//!  The read comes first of all,
//!  because the design puts a read-only preflight over every holder namespace
//!  before the first structural act,
//!  the first signal and the first unmount,
//!  and this turn's unmount was the first change a two-force removal made
//!  (`doc/planning/cli-git-zfs-forced-removal-holders-ended-and-caller-spared-design.md`,
//!  "The preflight").
//!  The owner answered on 2026-12-07 that root reads every holder namespace at
//!  every removal
//!  (`doc/decision/cli-git-zfs-holder-scan-names-every-holder-it-can-read.md`,
//!  "The owner's answer of 2026-12-07:
//!  root scans at every removal"),
//!  so an ordinary removal makes the same read and files the same scan,
//!  and a holder root can see stops it before the first mount call
//!  because an ordinary removal ends no holder.
//!  The turn keeps the order of a removal in one place;
//!  the answers it builds,
//!  the facts it is given and the pair's calls sit in
//!  the three files beside it,
//!  and the read itself is `unmount_turn_preflight.rs`'s.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! const outcome = unmountTheClone(request);
//! ```

use super::reattach::ReattachResult;
use super::staging_folder_name::staging_folder_name;
use super::unmount_checks::{
    CheckedSlot,
    SlotRefusal,
    verify_the_slot,
};
use super::unmount_pair::{
    log_rolled_back,
    reattach,
    topmost_at,
    unbind_if_empty,
    unmount_the_pair,
};
use super::unmount_turn_answers::{
    call_refused,
    refused,
};
use super::unmount_turn_preflight::{
    ThePreflightBeforeTheBind,
    TheSlotTheBindIsAbout,
};
use super::user_cache_pin::check_live_pin;
use crate::linux_file_and_disk_calls::which_disk_a_folder_is_on::mounted_disks_and_their_options::MountFacts;
use crate::making_and_mounting_a_worktree_clone::the_receipts_and_requests_of_a_clone_mount::DatasetGuid;
use crate::making_and_mounting_a_worktree_clone::unmounting_a_zfs_clone_folder::unmount_turn_answers::ReattachCause;
use crate::making_and_mounting_a_worktree_clone::unmounting_a_zfs_clone_folder::unmount_turn_answers::UnmountOutcome;
use crate::making_and_mounting_a_worktree_clone::unmounting_a_zfs_clone_folder::unmount_turn_request::UnmountRequest;
use std::ffi::OsStr;

/// What:
///  The refusal one turn is answered with before its first mount call,
///  or nothing when the removal may go on.
///  Why this stands here rather than beside the seam:
///  the function reads one turn's request and the seam is one of its fields,
///  so a file holding both would use its own user in a loop
///  (`rust/file-order-in-folder`).
/// Why:
///  The turn asks this once and answers the refusal as its own,
///  so a removal with a holder in another mount namespace stops with the clone still at its slot,
///  no plan and no process ended,
///  which is the state the owner's answer of 2026-11-30 asked for.
///  Every removal asks it,
///  because the owner answered on 2026-12-07 that root reads every holder
///  namespace at every removal;
///  the count a removal carried decides only what the read does with the
///  holders it saw,
///  which the arm answers.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const refused = thePreflightBeforeTheFirstMountCall(request);
/// if (refused) return refused;
/// ```
fn the_preflight_before_the_first_mount_call(
    request: &UnmountRequest<'_>
) -> Option<UnmountOutcome> {
    let preflight: &dyn ThePreflightBeforeTheBind = request.preflight?;
    // What: whether the clone's own force property names this request, which is the one fact the read decides an
    //       ending by: a property another request wrote, or none at all, leaves the removal ordinary.
    // Why:  the property and the intent are one request's only when their nonces agree, so a stale property left on a
    //       clone cannot make an ordinary removal end a holder or alter a holder namespace.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const forced = request.force === request.nonce;
    // ```
    let forced: bool = request.force == Some(request.nonce);
    let at: TheSlotTheBindIsAbout<'_> = TheSlotTheBindIsAbout {
        slot_path: request.expected.canonical_slot.as_path(),
        dataset: request.expected.guid,
        dataset_name: request.expected.source.as_str(),
        nonce: request.nonce,
        forced,
        mount_id: request.expected.mount_id,
    };
    return preflight.before_the_first_mount_call(&at);
}

/// One slot refusal as a refused outcome.
fn slot_refused(refusal: SlotRefusal) -> UnmountOutcome {
    return UnmountOutcome::Refused {
        step: refusal.step,
        errno: 0,
        said: refusal.said,
        mount: refusal.observed,
    };
}

/// The staging folder's component as a name.
fn component_name(guid: DatasetGuid) -> String {
    return staging_folder_name(guid);
}

/// What:
///  Run one removal's unmount.
/// Why:
///  Every check precedes the bind,
///  and every later failure names its step and keeps the mount.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const outcome = unmountTheClone(request);
/// ```
pub fn unmount_the_clone(request: &UnmountRequest<'_>) -> UnmountOutcome {
    // What: the read-only preflight over every holder namespace, asked before this turn changes anything, and the
    //       turn's own refusal where the count this removal carried cannot go past what the read saw.
    // Why:  the first change a two-force removal made was this turn's unmount, so a holder in another mount namespace
    //       was learned of after the clone had left its slot and a plan stood that no cancellation restores; the read
    //       and its refusals therefore stand before the staging record and the bind, and an ordinary removal makes the
    //       same read because root sees holders the wrapper cannot and an ordinary removal ends none of them.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const refused = thePreflightBeforeTheFirstMountCall(request); if (refused) return refused;
    // ```
    if let Some(refusal) = the_preflight_before_the_first_mount_call(request) {
        return refusal;
    }
    let checked: CheckedSlot = match verify_the_slot(
        request.slot,
        request.expected,
        request.checkout,
        request.calls,
        request.walk,
        request.guids,
    ) {
        Ok(checked) => checked,
        Err(refusal) => return slot_refused(refusal),
    };
    let name: String = component_name(request.expected.guid);
    let staging: std::fs::File = match crate::linux_file_and_disk_calls::file_operations_that_never_follow_a_link::fs_beneath_open::open_directory_at(
        request.cache,
        OsStr::new(name.as_str()),
    ) {
        Ok(staging) => staging,
        Err(error) => {
            return refused(
                "staging-folder",
                format!(
                    "the staging folder {name} could not be opened without crossing a mount: {error}. Nothing was bound or moved, and the wrapper creates that folder before a removal asks the handler to bind it"
                ),
            );
        }
    };
    if let Err(outcome) =
        super::unmount_record::check_the_folders_shape(request, &staging, name.as_str())
    {
        return outcome;
    }
    if let Err(pin) = check_live_pin(request.cache, request.pin) {
        return refused("user-cache-pin", pin.message());
    }
    if let Err(outcome) = super::unmount_record::record_the_bind(request, &staging, name.as_str()) {
        return outcome;
    }
    let bind: std::fs::File =
        match request
            .calls
            .bind_the_folder(&staging, request.cache, OsStr::new(name.as_str()))
        {
            Ok(bind) => bind,
            Err(refusal) => return call_refused("bind", refusal, None),
        };
    if let Err(refusal) = request.calls.make_private(&bind) {
        return UnmountOutcome::Retained {
            step: String::from("make-private"),
            errno: refusal.errno,
            said: refusal.message("the bind was made and could not be made private"),
            mount: None,
        };
    }
    if let Err(refusal) = request.calls.move_clone(&checked.target, &bind) {
        return UnmountOutcome::Retained {
            step: String::from("move-mount"),
            errno: refusal.errno,
            said: refusal.message("the bind stands and the clone is still at its slot"),
            mount: Some(checked.facts),
        };
    }
    // The slot's descriptor is on the clone's mount, so it would hold the clone busy. Every read the route still needs is
    // by name under the cache descriptor, which crosses to the bind's dentry rather than pinning the clone.
    drop(checked.target);
    let bind_id: u64 = match request.calls.mount_id(&bind) {
        Ok(bind_id) => bind_id,
        Err(refusal) => {
            return UnmountOutcome::Retained {
                step: String::from("mount-id"),
                errno: refusal.errno,
                said: refusal.message("the bind's own mount could not be read"),
                mount: None,
            };
        }
    };
    // The bind's descriptor would hold the bind busy, so it is released before the unmount; the staging folder's
    // descriptor, taken before the bind, is the one the two calls act through.
    drop(bind);
    let topmost: (std::fs::File, u64, MountFacts) =
        match topmost_at(request.calls, request.cache, name.as_str()) {
            Ok(topmost) => topmost,
            Err(refusal) => {
                return UnmountOutcome::Retained {
                    step: String::from(refusal.call.word()),
                    errno: refusal.errno,
                    said: refusal.message("the move's placement could not be read"),
                    mount: None,
                };
            }
        };
    if topmost.1 != request.expected.mount_id || topmost.2.source != request.expected.source {
        return UnmountOutcome::Retained {
            step: String::from("post-move-check"),
            errno: 0,
            said: format!(
                "the topmost mount at the staging folder is {} with source `{}`, and the clone is mount {} with source `{}`. The handler unbinds nothing and removes nothing.",
                topmost.1, topmost.2.source, request.expected.mount_id, request.expected.source
            ),
            mount: Some(topmost.2),
        };
    }
    if topmost.2.parent_id != bind_id {
        let staged: &std::fs::File = &topmost.0;
        let moved_back: ReattachResult = reattach(request, staged);
        return match moved_back {
            ReattachResult::Reattached {
                mount_id,
                slot,
            } => {
                let bind_gone: bool = unbind_if_empty(
                    request.calls,
                    request.cache,
                    name.as_str(),
                    &staging,
                    bind_id,
                );
                log_rolled_back(request, mount_id);
                UnmountOutcome::Reattached {
                    mount_id,
                    slot,
                    bind_gone,
                    device: request.expected.device,
                    inode: request.expected.inode,
                    cause: ReattachCause::MisplacedRolledBack,
                }
            }
            ReattachResult::Refused {
                step,
                said,
            } => UnmountOutcome::Retained {
                step,
                errno: 0,
                said,
                mount: Some(topmost.2),
            },
        };
    }
    return unmount_the_pair(request, &staging, bind_id, name.as_str(), topmost.0);
}

/// Controls stay out of the release executable.
#[cfg(test)]
#[path = "unmount_turn_tests.rs"]
mod tests;
