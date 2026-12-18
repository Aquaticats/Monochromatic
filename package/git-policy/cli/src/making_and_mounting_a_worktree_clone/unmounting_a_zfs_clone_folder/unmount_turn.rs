//! What:
//!  One removal's unmount turn:
//!  the read-only preflight every removal makes over every holder namespace,
//!  the checks,
//!  the read of the slot's topmost mount,
//!  the unmount at the slot through the descriptor on the folder it hangs in,
//!  and the read after it.
//! Why:
//!  The clone is unmounted where it stands,
//!  at its slot,
//!  so the mount's parent may be shared and the unmount reaches the copies other mount namespaces hold
//!  (`doc/planning/cli-git-zfs-removal-unmounts-at-the-slot-design.md`,
//!  and the real-pool trial it rests on).
//!  An unmount that resolves a path inside the account's tree is refused by the design,
//!  so the slot is named by its validated component under a descriptor on `.claude/worktrees`,
//!  the same call the shutdown pass makes
//!  (`shutdown_unmount_sources.rs`,
//!  `LiveSlotUnmounts`).
//!  A refusal before the unmount makes no mount call;
//!  a busy unmount leaves the clone at its slot and is answered as the checked reattach,
//!  so the self-cancelling removal path reads the same outcome it read when the clone was moved back.
//!  The mount table is read before and after the call,
//!  so a slot that did not show the clone before or still does after refuses rather than being reported unmounted.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! const outcome = unmountTheClone(request);
//! ```

use super::unmount_checks::{
    CheckedSlot,
    SlotRefusal,
    verify_the_slot,
};
use super::unmount_turn_answers::{
    ReattachCause,
    UnmountOutcome,
    call_refused,
};
use super::unmount_turn_preflight::{
    ThePreflightBeforeTheBind,
    TheSlotTheBindIsAbout,
};
use super::unmount_turn_request::UnmountRequest;
use crate::linux_file_and_disk_calls::which_disk_a_folder_is_on::mounted_disks_and_their_options::MountFacts;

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
///  because the owner answered on 2026-12-07 that root reads every holder namespace at every removal;
///  the count a removal carried decides only what the read does with the holders it saw,
///  which the arm answers.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const refused = thePreflightBeforeTheFirstMountCall(request);
/// if (refused) return refused;
/// ```
fn the_slot_the_bind_is_about<'a>(request: &UnmountRequest<'a>) -> TheSlotTheBindIsAbout<'a> {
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
    return TheSlotTheBindIsAbout {
        slot_path: request.expected.canonical_slot.as_path(),
        dataset: request.expected.guid,
        dataset_name: request.expected.source.as_str(),
        nonce: request.nonce,
        forced,
        mount_id: request.expected.mount_id,
    };
}

fn the_preflight_before_the_first_mount_call(
    request: &UnmountRequest<'_>
) -> Option<UnmountOutcome> {
    let preflight: &dyn ThePreflightBeforeTheBind = request.preflight?;
    let at: TheSlotTheBindIsAbout<'_> = the_slot_the_bind_is_about(request);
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

/// The topmost row the table prints for the slot,
/// which the kernel counts as the last row at that path.
fn topmost_at_slot(
    table: &[MountFacts],
    slot: &std::path::Path,
) -> Option<MountFacts> {
    let mut topmost: Option<MountFacts> = None;
    for row in table {
        if row.mount_point == slot {
            topmost = Some(row.clone());
        }
    }
    return topmost;
}

/// What:
///  Run one removal's unmount.
/// Why:
///  Every check precedes the unmount,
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
    //       and its refusals therefore stand before the unmount, and an ordinary removal makes the same read because
    //       root sees holders the wrapper cannot and an ordinary removal ends none of them.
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
    // The slot's own descriptor is on the clone's mount, so it would hold the clone busy and the call would refuse
    // `EBUSY` for the handler's own handle. The parent descriptor names the slot without pinning the clone.
    drop(checked.target);
    let parent: std::fs::File = match request.walk.open_the_parent(request.checkout) {
        Ok(parent) => parent,
        Err(refusal) => return call_refused("open-parent", refusal, None),
    };
    let before: Vec<MountFacts> = match request.calls.mount_table() {
        Ok(table) => table,
        Err(refusal) => {
            return UnmountOutcome::Retained {
                step: String::from("mount-table"),
                errno: refusal.errno,
                said: refusal
                    .message("the slot's topmost mount could not be read before the unmount"),
                mount: Some(checked.facts.clone()),
            };
        }
    };
    let topmost: Option<MountFacts> =
        topmost_at_slot(before.as_slice(), request.expected.canonical_slot.as_path());
    match topmost {
        Some(row)
            if row.mount_id == request.expected.mount_id
                && row.source == request.expected.source => {}
        Some(row) => {
            return UnmountOutcome::Retained {
                step: String::from("pre-call-check"),
                errno: 0,
                said: format!(
                    "the topmost mount at the slot is {} with source `{}`, and the clone is mount {} with source `{}`. The handler called no unmount.",
                    row.mount_id, row.source, request.expected.mount_id, request.expected.source
                ),
                mount: Some(row),
            };
        }
        None => {
            return UnmountOutcome::Retained {
                step: String::from("pre-call-check"),
                errno: 0,
                said: format!(
                    "the mount table lists no mount at `{}`, and the clone is mount {} with source `{}`. The handler called no unmount.",
                    request.expected.canonical_slot.display(),
                    request.expected.mount_id,
                    request.expected.source
                ),
                mount: None,
            };
        }
    }
    match request.calls.unmount_at_slot(&parent, request.slot) {
        Ok(()) => {}
        Err(refusal) if refusal.errno == libc::EBUSY => {
            if let Some(preflight) = request.preflight {
                let at: TheSlotTheBindIsAbout<'_> = the_slot_the_bind_is_about(request);
                preflight.after_a_busy_unmount(&at);
            }
            return UnmountOutcome::Reattached {
                mount_id: request.expected.mount_id,
                slot: request.expected.canonical_slot.clone(),
                bind_gone: true,
                device: request.expected.device,
                inode: request.expected.inode,
                cause: ReattachCause::Busy,
            };
        }
        Err(refusal) => {
            return UnmountOutcome::Retained {
                step: String::from("unmount"),
                errno: refusal.errno,
                said: refusal.message("the clone's unmount at its slot refused"),
                mount: None,
            };
        }
    }
    let after: Vec<MountFacts> = match request.calls.mount_table() {
        Ok(table) => table,
        Err(refusal) => {
            return UnmountOutcome::Retained {
                step: String::from("mount-table"),
                errno: refusal.errno,
                said: refusal.message("the mount table could not be read after the unmount"),
                mount: None,
            };
        }
    };
    let mut standing: Option<&MountFacts> = None;
    for row in after.iter() {
        if row.mount_id == request.expected.mount_id {
            standing = Some(row);
            break;
        }
    }
    if let Some(row) = standing {
        return UnmountOutcome::Retained {
            step: String::from("post-unmount"),
            errno: 0,
            said: format!(
                "the clone's unmount returned, and mount {} with source `{}` is still in the table. The handler reports the row.",
                row.mount_id, row.source
            ),
            mount: Some(row.clone()),
        };
    }
    if let Some(row) = topmost_at_slot(after.as_slice(), request.expected.canonical_slot.as_path())
    {
        return UnmountOutcome::Retained {
            step: String::from("post-unmount"),
            errno: 0,
            said: format!(
                "the clone's unmount returned, and the topmost mount at the slot is {} with source `{}`. The handler reports the row.",
                row.mount_id, row.source
            ),
            mount: Some(row),
        };
    }
    return UnmountOutcome::Unmounted {
        mount_id: request.expected.mount_id,
        slot: request.expected.canonical_slot.clone(),
        bind_gone: true,
    };
}

/// Controls stay out of the release executable.
#[cfg(test)]
#[path = "unmount_turn_tests.rs"]
mod tests;
