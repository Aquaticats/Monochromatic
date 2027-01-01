//! What:
//!  Whether one durable `unmount` request may be answered by this sweep,
//!  from the staging claim that names the command that wrote it
//!  and the destruction plan that names the same request.
//! Why:
//!  A removal that gave up,
//!  or was killed,
//!  before writing its plan leaves an `unmount` intent on the clone
//!  and no command waiting for it.
//!  A later ZFS event must not carry that unmount out hours later,
//!  because `git worktree remove` then refuses the emptied slot and a person's files vanish from their worktree
//!  (issue 7031).
//!  The staging claim carries the request's nonce,
//!  the command's process token and whether its attempt ended,
//!  so it proves in both directions whether the command still waits:
//!  a claim whose owner lives and whose attempt has not ended may be answered,
//!  while an ended or dead claim proves the command gave up.
//!  A plan that cannot be read proves nothing either way,
//!  so the staging claim decides then:
//!  a removal given a force goes past such a plan and still needs its unmount (issue 7218).
//!  A removal cut off by a kill after it recorded its plan is still answered,
//!  because the plan carries the same request nonce and proves the command reached its destruction plan.
//!  A kill before the plan is finishable by `cancel-worktree-removal`,
//!  which writes a fresh `mount` request over the unmount intent.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! refuseUnlessTheCommandStillWaitsOrARequestPlanStands(context, verified, request);
//! ```

use crate::making_and_mounting_a_worktree_clone::the_record_and_the_lock_the_zfs_clone_route_keeps::plan_folder_read::the_plan_naming_the_clone;
use crate::making_and_mounting_a_worktree_clone::the_receipts_and_requests_of_a_clone_mount::MountIntent;
use crate::making_and_mounting_a_worktree_clone::unmounting_a_zfs_clone_folder::staging_claim::staging_claim_path;
use crate::making_and_mounting_a_worktree_clone::unmounting_a_zfs_clone_folder::staging_claim_file::{
    owner_has_ended,
    read_claim,
};
use crate::making_and_mounting_a_worktree_clone::unmounting_a_zfs_clone_folder::staging_claim_preparation::open_claims;
use crate::the_parts_that_run_as_root_and_the_scans_they_make::the_root_modes_that_attach_and_unmount_zfs_clones::sweep_clone_check::VerifiedClone;
use crate::the_parts_that_run_as_root_and_the_scans_they_make::the_root_modes_that_attach_and_unmount_zfs_clones::sweep_turn_context_and_outcome::{
    CloneOutcome,
    SweepContext,
};
use crate::the_parts_that_run_as_root_and_the_scans_they_make::the_root_modes_that_attach_and_unmount_zfs_clones::sweep_unmount_answers::refuse_an_unmount;
/// A tagged warning on standard error.
use crate::waits_logs_names_and_checksums_used_everywhere::lines_printed_for_the_person::debug_and_warning_lines_on_standard_error::warn;
use std::io::ErrorKind;

/// The step word a refusal of this read answers with.
const THE_READ_STEP: &str = "removal-request";

/// The tag of this file's own log lines.
const TAG: &str = "sweepUnmountRequestMayBeAnswered";

/// Whether the command that wrote this unmount request still waits for its answer,
/// or a destruction plan for the same request stands.
/// Answers a refusal when neither proves the request may be answered.
pub(super) fn refuse_unless_the_request_may_be_answered(
    context: &SweepContext<'_>,
    verified: &VerifiedClone,
    request: &MountIntent,
) -> Option<CloneOutcome> {
    let common_dir: std::path::PathBuf = context.checkout.join(".git");
    let plan: bool = match the_plan_naming_the_clone(
        common_dir.as_path(),
        Some(verified.dataset),
        verified.dataset_name.as_str(),
    ) {
        Ok(Some(found)) => found.unmount_nonce == request.nonce.as_str(),
        Ok(None) => false,
        // What: a plan that cannot be read answers `false`,
        //  as a missing one does.
        // Why:  the staging claim read next proves by itself whether the command still waits,
        //  and refusing here kept a forced removal from ever going past such a plan (issue 7218).
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // catch { return false; }
        // ```
        Err(refusal) => {
            warn(
                TAG,
                format!(
                    "the destruction plan of {} could not be read, so the staging claim alone decides whether its unmount request is answered: {}",
                    verified.dataset_name, refusal.sentence
                )
                .as_str(),
            );
            false
        }
    };
    if plan {
        return None;
    }
    let claims = match open_claims(common_dir.as_path(), false) {
        Ok(found) => found,
        Err(error) if error.kind() == ErrorKind::NotFound => {
            return Some(refuse_without_plan(
                context,
                verified,
                request,
                "no staging claim and no destruction plan stands for this request",
            ));
        }
        Err(error) => {
            return Some(refuse_an_unmount(
                context,
                verified,
                request,
                THE_READ_STEP,
                format!(
                    "the staging claim folder could not be opened ({error}), so this sweep cannot prove whether the command that wrote the unmount request still waits"
                ),
            ));
        }
    };
    let claim = match read_claim(&claims, verified.dataset) {
        Ok(Some(found)) => found,
        Ok(None) => {
            return Some(refuse_without_plan(
                context,
                verified,
                request,
                "the staging claim is gone and no destruction plan stands for this request",
            ));
        }
        Err(refusal) => {
            return Some(refuse_an_unmount(
                context,
                verified,
                request,
                THE_READ_STEP,
                format!(
                    "the staging claim could not be read ({}) and no destruction plan stands for this request",
                    refusal.message()
                ),
            ));
        }
    };
    if claim.nonce != request.nonce.as_str() {
        return Some(refuse_without_plan(
            context,
            verified,
            request,
            "the staging claim names another request and no destruction plan stands for this request",
        ));
    }
    let claim_path = staging_claim_path(common_dir.as_path(), verified.dataset);
    return match owner_has_ended(&claim, claim_path.as_path()) {
        Ok(false) => None,
        Ok(true) => Some(refuse_without_plan(
            context,
            verified,
            request,
            "the command that wrote the unmount request has ended and no destruction plan stands for this request",
        )),
        Err(said) => Some(refuse_an_unmount(
            context,
            verified,
            request,
            THE_READ_STEP,
            format!(
                "whether the command that wrote the unmount request still runs could not be decided ({said}), and no destruction plan stands for this request"
            ),
        )),
    };
}

/// The refusal of an unmount request whose command has ended without a destruction plan.
fn refuse_without_plan(
    context: &SweepContext<'_>,
    verified: &VerifiedClone,
    request: &MountIntent,
    why: &str,
) -> CloneOutcome {
    return refuse_an_unmount(
        context,
        verified,
        request,
        THE_READ_STEP,
        format!(
            "{why}. The clone stays unmounted or mounted as the command left it and this handler did not carry the unmount out. Ways forward: run `git monochromatic-git-policy-cli cancel-worktree-removal <slot>` to put the clone back at its slot, or run the removal again with the slot's name, since the request's nonce is {}.",
            request.nonce.as_str()
        ),
    );
}
