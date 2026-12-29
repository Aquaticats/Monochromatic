//! What:
//!  What the add answers about a Cargo look record:
//!  a service that still holds it,
//!  a claim this add takes back,
//!  or a record another party took.
//! Why:
//!   The line the person reads,
//!  the claim of a service that ended and the record taken back after the add's own look are one group of decisions,
//!  and keeping them apart keeps the hand-over file under the line limit.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! const answer = checkClaimed([workDir, id, address, destination, millis]);
//! ```

/// Import the debug log line used when no service took the record.
use crate::waits_logs_names_and_checksums_used_everywhere::lines_printed_for_the_person::debug_and_warning_lines_on_standard_error::debug;
/// Import the claim and record helpers of the queue.
use crate::the_background_commit_helper::repairs_the_service_runs_for_a_new_worktree::package_repair_relink_claim::{
    HeldRelinkClaim,
    QueuedBack,
    claim_of_a_service_that_ended_of_kind,
    pending_record,
};
/// Import the record the add settles after its own look.
use crate::the_background_commit_helper::repairs_the_service_runs_for_a_new_worktree::package_repair_relink::WrittenRecord;
/// Import the kind the look record travels as.
use crate::what_the_wrapper_and_the_commit_helper_say_to_each_other::the_names_states_lease_and_verdicts_of_a_queued_work_item::work_item_kinds_and_their_names::WorkKind;
/// Import the wake address a claim belongs to.
use crate::what_the_wrapper_and_the_commit_helper_say_to_each_other::finding_starting_and_ending_the_commit_service_and_removing_the_scratch_tree_after_its_landing::service_server_socket_address::Bind;
/// Import what a repair reports and the answer the trait carries.
use monochromatic_fix_packages_after_copying_a_folder::repairing_installed_packages::package_repair_report::{
    Finding,
    Outcome,
    Tool,
};
use monochromatic_fix_packages_after_copying_a_folder::repairing_installed_packages::package_repair_the_programs_own_part::{
    TakingBackTheRecord,
    WhatTheCargoLookCameTo,
};
/// Import the borrowed and owned filesystem paths.
use std::path::{
    Path,
    PathBuf,
};

/// Tag used for diagnostics from this module.
const TAG: &str = "packageRepairCargoLook";

/// What:
///  The words the person reads when the service took the look record:
///  the record's id and the queue states where its progress shows,
///  with no count of unlooked workspaces.
/// Why:
///   The add has not started `cargo metadata` in those manifests and cannot count their workspaces;
///  the line says only what the add knows it handed over.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const heldFinding = (millis, destination, workDir, id) => ({ tool: 'cargo', outcome: { kind: 'queued', detail: `Cargo handed the look at the manifest directories whose build directories lie outside ${destination} to the commit service, whose progress shows in \`${workDir}/{pending,claimed,done,failed}\` and the service's journal; it looks at them and fills their build directories after this command returns; its record ${id}`, millis } });
/// ```
pub(super) fn held_finding(
    millis: u128,
    destination: &Path,
    work_dir: &Path,
    id: &str,
) -> Finding {
    let progress: String = format!(
        "the queue's states, `{}/{{pending,claimed,done,failed}}`, and the service's journal",
        work_dir.display()
    );
    return Finding {
        tool: Tool::Cargo,
        outcome: Outcome::Queued {
            detail: format!(
                "Cargo handed the look at the manifest directories whose build directories lie outside {} to the commit service, because the commit service looks at them and fills their build directories after this command returns; its record {id} shows its progress in {progress}",
                destination.display()
            ),
            millis,
        },
        note: None,
    };
}

/// What:
///  The record or claim this add takes back after its own look.
/// Why:
///   The library takes one value back after its own work;
///  a pending record is removed and a claim is settled done.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const takingBack = (queued) => queued.kind === 'pending' ? new WrittenRecord(queued) : queued.claim;
/// ```
fn taking_back(queued: QueuedBack) -> Box<dyn TakingBackTheRecord> {
    return match queued {
        QueuedBack::Pending(work_dir, id) => Box::new(WrittenRecord {
            work_dir,
            id,
        }),
        QueuedBack::Claim(claim) => Box::new(claim),
    };
}

/// What:
///  What the add does after the service did not claim the record:
///  take the record itself,
///  or answer the record another party holds.
/// Why:
///   The record stays queued until the add's own look has finished,
///  and whoever owns the record is the one who looks,
///  so the service and the add never look the same workspaces twice.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const ownAfterDeclined = (workDir, id, destination, reason, millis) => { debug(...); const claim = HeldRelinkClaim.takeOfKind(workDir, id, Prewarm); if (claim) return notHeld(reason, claim); if (pending(workDir, id).exists()) return notHeld(reason, pending); return held(...); };
/// ```
pub(super) fn own_after_declined(
    work_dir: PathBuf,
    id: String,
    destination: PathBuf,
    reason: String,
    millis: u128,
) -> WhatTheCargoLookCameTo {
    debug(
        TAG,
        format!(
            "{}: no service took the Cargo look ({reason})",
            destination.display()
        )
        .as_str(),
    );
    if let Some(claim) = HeldRelinkClaim::take_of_kind(
        work_dir.as_path(),
        id.as_str(),
        WorkKind::Prewarm,
    ) {
        return WhatTheCargoLookCameTo::NotHeld {
            reason,
            queued: Some(taking_back(QueuedBack::Claim(claim.kept_fresh()))),
        };
    }
    if pending_record(work_dir.as_path(), id.as_str()).exists() {
        return WhatTheCargoLookCameTo::NotHeld {
            reason,
            queued: Some(taking_back(QueuedBack::Pending(work_dir, id))),
        };
    }
    return WhatTheCargoLookCameTo::Held(held_finding(
        millis,
        destination.as_path(),
        work_dir.as_path(),
        id.as_str(),
    ));
}

/// What:
///  The state one claimed-record check receives.
/// Why:
///   The check opens the queue and the service's address,
///  so it runs as a job of the blocking pool.
pub(super) type ClaimedCheck = (
    PathBuf,
    String,
    Bind,
    PathBuf,
    u128,
);

/// What:
///  What the check of a claimed look record answered.
/// Why:
///   A service that claimed and ended is this add's work;
///  a claim still held by a live service is the service's work.
pub(super) enum ClaimedOutcome {
    /// The service holds the record.
    Held(WhatTheCargoLookCameTo),
    /// The claim was taken back for this add's own look.
    NotHeld(WhatTheCargoLookCameTo),
}

/// What:
///  Check a claimed look record after the service's claim came.
/// Why:
///   A service that claimed and ended before looking did not keep the work;
///  a live service that still holds the claim does.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const checkClaimed = ([workDir, id, address, destination, millis]) => { const claim = claimOfAServiceThatEnded(workDir, id, address, Prewarm); if (claim) return { kind: 'not-held', reason: `the commit service claimed the record ${id} and ended before looking at its Cargo workspaces`, queued: claim }; if (!pending(workDir, id).exists()) return { kind: 'held', finding: heldFinding(...) }; return { kind: 'not-held', ...ownAfterDeclined(...) }; };
/// ```
pub(super) fn check_claimed(
    (work_dir, id, address, destination, millis): ClaimedCheck,
) -> ClaimedOutcome {
    let reason: String = format!(
        "the commit service claimed the record {id} and ended before looking at its Cargo workspaces"
    );
    if let Some(claim) = claim_of_a_service_that_ended_of_kind(
        work_dir.as_path(),
        id.as_str(),
        &address,
        WorkKind::Prewarm,
    ) {
        return ClaimedOutcome::NotHeld(WhatTheCargoLookCameTo::NotHeld {
            reason,
            queued: Some(taking_back(QueuedBack::Claim(claim.kept_fresh()))),
        });
    }
    if !pending_record(work_dir.as_path(), id.as_str()).exists() {
        return ClaimedOutcome::Held(WhatTheCargoLookCameTo::Held(held_finding(
            millis,
            destination.as_path(),
            work_dir.as_path(),
            id.as_str(),
        )));
    }
    return ClaimedOutcome::NotHeld(own_after_declined(
        work_dir,
        id,
        destination,
        reason,
        millis,
    ));
}
