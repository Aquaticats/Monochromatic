//! What:
//!  The guarded `cancel-worktree-removal <slot>` command:
//!  the records' proof,
//!  the removal claim,
//!  the deciding proof under it,
//!  the already-cancelled state,
//!  one reversing request,
//!  and the report a person reads.
//! Why:
//!  The project's answer keeps the command as the manual way back for a removal whose wrapper was
//!  killed after it recorded the unmount or that ran past its deadline,
//!  and requires it to report every snapshot already destroyed
//!  (`doc/decision/cli-git-zfs-step-17-forced-and-cancelled-removal-designs-accepted.md`).
//!  The design's proof runs before the act,
//!  every deciding read is repeated under the claim,
//!  and the act is one `mount` request and one answer
//!  (`doc/planning/cli-git-zfs-cancelled-or-interrupted-removal-and-cancel-command-design.md`,
//!  its "The proof" and "The act" sections).
//!  The command never forces an unmount,
//!  never detaches a mount,
//!  never ends a holder,
//!  never mounts by path,
//!  never removes a registration and never destroys a snapshot;
//!  it asks for one attach,
//!  settles the removal's own records,
//!  and reports what cannot be restored.
//!  This release's management grammar admits the command,
//!  and the lines this function returns are printed on standard error,
//!  because the repository's stream rule keeps an empty standard output.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! const outcome = cancelTheRemoval(input);
//! for (const line of outcome.report().lines()) console.error(line);
//! process.exit(0);
//! ```

use crate::the_parts_that_run_as_root_and_the_scans_they_make::the_root_modes_that_attach_and_unmount_zfs_clones::sweep_dataset_reader::DatasetReader;
use crate::making_and_mounting_a_worktree_clone::the_receipts_and_requests_of_a_clone_mount::clone_mount_intent::MountOperation;
use crate::making_and_mounting_a_worktree_clone::the_receipts_and_requests_of_a_clone_mount::dataset_guid::DatasetGuid;
use crate::removing_a_worktree_clone_and_settling_what_it_leaves::cancelling_a_zfs_clone_removal::cancel_arguments::CancelRequest;
use crate::removing_a_worktree_clone_and_settling_what_it_leaves::cancelling_a_zfs_clone_removal::cancel_refusal::CancelRefusal;
use crate::removing_a_worktree_clone_and_settling_what_it_leaves::cancelling_a_zfs_clone_removal::the_cancelling_sequence::{
    TheReversalDone,
    TheReversalRequest,
    reverse_the_removal,
};
use crate::removing_a_worktree_clone_and_settling_what_it_leaves::cancelling_a_zfs_clone_removal::the_plan_it_leaves::{
    ThePlansFate,
    the_plan_a_cancellation_leaves,
};
use crate::removing_a_worktree_clone_and_settling_what_it_leaves::cancelling_a_zfs_clone_removal::the_proof::the_proof_inputs::{
    TheRecordsProof,
    WhatTheRecordsProve,
};
use crate::removing_a_worktree_clone_and_settling_what_it_leaves::cancelling_a_zfs_clone_removal::the_proof::{
    prove_the_slot_is_a_removals,
    prove_the_slots_records,
};
use crate::removing_a_worktree_clone_and_settling_what_it_leaves::cancelling_a_zfs_clone_removal::the_removal_claim::{
    HeldClaim,
    TheRemovalClaim,
};
use crate::removing_a_worktree_clone_and_settling_what_it_leaves::cancelling_a_zfs_clone_removal::the_reversing_request::TheMountRequest;
use crate::removing_a_worktree_clone_and_settling_what_it_leaves::cancelling_a_zfs_clone_removal::the_slot_mount::{
    TheSlotMount,
    counts_as_at_its_slot,
    word as slot_word,
};
use crate::removing_a_worktree_clone_and_settling_what_it_leaves::cancelling_a_zfs_clone_removal::the_staged_state::{
    StagedSettlement,
    TheStagedFolder,
};
use crate::removing_a_worktree_clone_and_settling_what_it_leaves::proving_a_zfs_clone_may_be_removed::removal_identities::RecordedBinding;
use crate::removing_a_worktree_clone_and_settling_what_it_leaves::proving_a_zfs_clone_may_be_removed::removal_reads::RemovalPoolReads;
use crate::making_and_mounting_a_worktree_clone::the_record_and_the_lock_the_zfs_clone_route_keeps::slot_state_mounts::CloneMount;
use std::path::Path;

/// The exit code of a reversal,
/// and of a removal that had already been cancelled.
pub const REVERSED: i32 = 0;

/// What:
///  Everything one run of the command drives.
/// Why:
///  The production answers and the controls are the same seams the rest of the route uses,
///  so a control proves the command's decisions without a pool,
///  a mount table or a claim file,
///  and the release wires the device,
///  this process's table
///  and the repository's claim.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type Command = { checkout; commonDir; home; request; reads; absence; mounts; claim; mountRequest; staged };
/// ```
pub struct TheCancelCommand<'a> {
    /// The repository's pinned parent.
    pub checkout: &'a Path,
    /// The repository's common Git directory.
    pub common_dir: &'a Path,
    /// The account's home.
    pub home: &'a Path,
    /// The slot the grammar read.
    pub request: &'a CancelRequest,
    /// The pool reads the proof makes.
    pub reads: &'a dyn RemovalPoolReads,
    /// The reader the clone's absence is proved through.
    pub absence: &'a dyn DatasetReader,
    /// Where the clone stands.
    pub mounts: &'a dyn TheSlotMount,
    /// The per-clone removal claim.
    pub claim: &'a dyn TheRemovalClaim,
    /// The route's own request writer and wait.
    pub mount_request: &'a dyn TheMountRequest,
    /// The staging folder's settlement.
    pub staged: &'a dyn TheStagedFolder,
}

/// What:
///  What one run leaves,
///  as the report names it.
/// Why:
///  A run that reversed a removal and a run that found it already cancelled print different
///  first lines and the same facts,
///  so one report carries both.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type Report = { alreadyCancelled: boolean; slot; dataset; guid; destroyed; mountState; staged; plans; nonce?; mountId? };
/// ```
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct TheCancelReport {
    /// Whether the removal had already been cancelled,
    /// so no request was written.
    pub already_cancelled: bool,
    /// The slot the command proved.
    pub slot: String,
    /// The clone's dataset name.
    pub dataset: String,
    /// The clone's recorded GUID.
    pub guid: String,
    /// Every snapshot the removal destroyed.
    pub destroyed: Vec<String>,
    /// Whether the reversing request did not finish and the mount was read as back anyway.
    pub reversal_unanswered: bool,
    /// Where the clone stands after the run,
    /// in words.
    pub mount_state: String,
    /// What became of the staged state,
    /// and nothing when no checked answer let it be settled.
    pub staged: Option<StagedSettlement>,
    /// What became of the plan,
    /// and nothing when no checked answer let it be acted on.
    pub plans: Option<ThePlansFate>,
    /// The nonce the reversing request was filed under,
    /// where one was written.
    pub nonce: Option<String>,
    /// The mount the answer observed,
    /// where one was asked for.
    pub mount_id: Option<u64>,
    /// What is still open after the mount is back or after a refusal,
    /// one sentence per item.
    pub open: Vec<String>,
}

impl TheCancelReport {
    /// What:
    ///  The report a person reads on standard error.
    /// Why:
    ///  Each line is a fact the design asks the report to name:
    ///  the slot,
    ///  the dataset and GUID,
    ///  the destroyed set and that it cannot be restored,
    ///  the mount state,
    ///  any retained staged state,
    ///  and the next step.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// console.error(report.lines().join('\n'));
    /// ```
    pub fn lines(&self) -> Vec<String> {
        let mut lines: Vec<String> = Vec::with_capacity(8);
        if self.already_cancelled {
            lines.push(format!(
                "the removal of `{slot}` was already cancelled: `{dataset}` (GUID `{guid}`) stands where its removal left it and its own request asks for the mount.",
                slot = self.slot,
                dataset = self.dataset,
                guid = self.guid
            ));
        } else if self.reversal_unanswered {
            lines.push(format!(
                "the clone of `{slot}` (`{dataset}`, GUID `{guid}`) is back at its slot, while the reversing request did not finish.",
                slot = self.slot,
                dataset = self.dataset,
                guid = self.guid
            ));
        } else {
            lines.push(format!(
                "cancelled the removal of `{slot}` (`{dataset}`, GUID `{guid}`).",
                slot = self.slot,
                dataset = self.dataset,
                guid = self.guid
            ));
        }
        if self.destroyed.is_empty() {
            lines.push(String::from("No snapshot was destroyed."));
        } else {
            let mut names: Vec<String> = Vec::with_capacity(self.destroyed.len());
            for name in &self.destroyed {
                names.push(format!("- `{name}`"));
            }
            lines.push(format!(
                "The removal destroyed {} snapshot(s), which do not come back:\n{}",
                self.destroyed.len(),
                names.join("\n")
            ));
        }
        match &self.plans {
            Some(ThePlansFate::NoPlan) => lines.push(String::from("No destruction plan stood for this clone.")),
            Some(ThePlansFate::Removed { path }) => lines.push(format!(
                "The destruction plan at {} witnessed nothing and left, so the removal's records are gone.",
                path.display()
            )),
            Some(ThePlansFate::Kept { path, .. }) => lines.push(format!(
                "The destruction plan at {} keeps the removal's own outcomes, and lives until this clone's next removal reads it, carries the loss forward and ends it.",
                path.display()
            )),
            Some(ThePlansFate::KeptWithFailure { path, said }) => lines.push(format!(
                "Still open: the destruction plan at {} witnessed nothing and could not be removed ({said}).",
                path.display()
            )),
            None => lines.push(String::from(
                "The destruction plan was not acted on because the reversing request did not produce a checked answer."
            )),
        }
        lines.push(format!("The clone is {}.", self.mount_state));
        match &self.staged {
            Some(StagedSettlement::NoStagedFolder) => lines.push(String::from("No staging folder, record or claim stood for this clone.")),
            Some(StagedSettlement::Removed { record, claim }) => lines.push(format!(
                "The removal's staging folder is gone, and its record {} and its claim {}.",
                if *record { "left with it" } else { "was not there" },
                if *claim { "was released" } else { "was not there" }
            )),
            Some(StagedSettlement::ReleasedNoFolder) => lines.push(String::from("The staging claim named a folder that was never made, and both left.")),
            Some(StagedSettlement::Retained { step, said }) => lines.push(format!(
                "Still open: the staging folder, its record and its claim are kept ({step}: {said})."
            )),
            None => lines.push(String::from(
                "The staging folder was not settled because the reversing request did not produce a checked answer; any folder, record or claim still stands."
            )),
        }
        if !self.reversal_unanswered {
            match &self.nonce {
                Some(nonce) => lines.push(format!(
                    "The clone's request asks for the mount under nonce `{nonce}`, and the handler observed mount {}.",
                    self.mount_id.map_or_else(|| return String::from("none"), |mount| return mount.to_string())
                )),
                None => lines.push(String::from("No new request was written, because the clone's own request already asks for the mount.")),
            }
        }
        for open in &self.open {
            lines.push(format!("Still open: {open}"));
        }
        lines.push(String::from(
            "Run `git monochromatic-git-policy-cli doctor` to check the mount and read `zfs: removal-plan:` and `zfs: blocked-removal:` for any remaining removal records.",
        ));
        return lines;
    }

    /// The status the command exits with.
    pub fn exit_code(&self) -> i32 {
        return REVERSED;
    }
}

/// What:
///  What one run of the command answers.
/// Why:
///  The arms differ in whether a request was written and answered,
///  whether the removal was already cancelled,
///  or whether the mount is back while the reversing request did not finish,
///  and all three are a successful run when the mount is back,
///  so one value carries the report and the status.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type Outcome = { kind: 'reversed' | 'already-cancelled' | 'mount-back-open'; report };
/// ```
#[derive(Clone, Debug, Eq, PartialEq)]
pub enum TheCancellation {
    /// A request was written and answered.
    Reversed {
        /// The report.
        report: TheCancelReport,
    },
    /// The removal had already been cancelled,
    /// so no request was written.
    AlreadyCancelled {
        /// The report.
        report: TheCancelReport,
    },
    /// The mount is back at its slot,
    /// while the reversing request did not finish
    /// and its records are still open.
    MountBackWithOpenWork {
        /// The report.
        report: TheCancelReport,
    },
}

impl TheCancellation {
    /// The report every arm prints.
    pub fn report(&self) -> &TheCancelReport {
        return match self {
            TheCancellation::Reversed {
                report,
            }
            | TheCancellation::AlreadyCancelled {
                report,
            }
            | TheCancellation::MountBackWithOpenWork {
                report,
            } => report,
        };
    }
}

/// What:
///  Reverse one removal,
///  or report that it was reversed already.
/// Why:
///  The proof runs,
///  the claim is taken,
///  every deciding read is repeated under it,
///  the already-cancelled state is reported without a second request,
///  and the act is one request whose answer is verified.
///  The claim is released on every path out,
///  including the paths that refuse.
///
/// # Errors
/// Every state the proof refuses,
/// a live removal,
/// a handler answer that refuses,
/// a mount that is not the answered one,
/// a retained staged state,
/// or a plan that could not be removed.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const outcome = cancelTheRemoval(input);
/// ```
pub fn cancel_the_removal(input: &TheCancelCommand<'_>) -> Result<TheCancellation, CancelRefusal> {
    let proof = TheRecordsProof {
        checkout: input.checkout,
        common_dir: input.common_dir,
        home: input.home,
        slot: input.request.slot.as_str(),
        reads: input.reads,
        absence: input.absence,
    };
    // The records are proved before the claim is taken, so a caller's mistake leaves it untouched.
    let claimed: DatasetGuid = prove_the_slot_is_a_removals(&proof)?;
    // The held claim gives the slot back on every path out, the refusals included, when it is dropped.
    let _held: HeldClaim = input.claim.take(input.request.slot.as_str())?;
    return act_under_the_claim(input, &proof, claimed);
}

/// Everything after the claim is held,
/// which is where every deciding read happens again.
fn act_under_the_claim(
    input: &TheCancelCommand<'_>,
    proof: &TheRecordsProof<'_>,
    claimed: DatasetGuid,
) -> Result<TheCancellation, CancelRefusal> {
    let proved: WhatTheRecordsProve = prove_the_slots_records(proof)?;
    // The claim was taken by the GUID the first proof read, so a record rewritten between the two reads is a
    // disagreement rather than a second removal's act under the first one's claim.
    if proved.recorded.clone_guid != claimed {
        return Err(CancelRefusal::TheRecordsDisagree {
            what: String::from(
                "the binding was rewritten between the records' proof and the one under the claim",
            ),
            first: claimed.file_name(),
            second: proved.recorded.clone_guid.file_name(),
        });
    }
    let recorded: &RecordedBinding = &proved.recorded;
    let where_it_stands = input.mounts.where_the_clone_stands(
        proved.recorded.clone_dataset.as_str(),
        proved.slot_path.as_path(),
    );
    let already: bool =
        proved.intent.operation == MountOperation::Mount && counts_as_at_its_slot(&where_it_stands);
    if already {
        let staged: StagedSettlement = input.staged.settle(proved.recorded.clone_guid);
        let mut open: Vec<String> = Vec::new();
        let plans: Option<ThePlansFate> = match the_plan_a_cancellation_leaves(
            input.common_dir,
            recorded,
            proved.plan.as_ref(),
            proved.destroyed.as_slice(),
        ) {
            Ok(fate) => Some(fate),
            Err(refusal) => {
                open.push(refusal.message());
                None
            }
        };
        return Ok(TheCancellation::AlreadyCancelled {
            report: TheCancelReport {
                already_cancelled: true,
                reversal_unanswered: false,
                slot: input.request.slot.clone(),
                dataset: proved.recorded.clone_dataset.clone(),
                guid: proved.recorded.clone_guid.file_name(),
                destroyed: proved.destroyed.clone(),
                mount_state: slot_word(&where_it_stands),
                staged: Some(staged),
                plans,
                nonce: None,
                mount_id: None,
                open,
            },
        });
    }
    let reversal: TheReversalDone = match reverse_the_removal(&TheReversalRequest {
        common_dir: input.common_dir,
        recorded,
        slot_path: proved.slot_path.as_path(),
        plan: proved.plan.as_ref(),
        destroyed: proved.destroyed.as_slice(),
        mount_request: input.mount_request,
        staged: input.staged,
    }) {
        Ok(done) => done,
        Err(refusal) => {
            let now: CloneMount = input.mounts.where_the_clone_stands(
                proved.recorded.clone_dataset.as_str(),
                proved.slot_path.as_path(),
            );
            if counts_as_at_its_slot(&now) {
                return Ok(TheCancellation::MountBackWithOpenWork {
                    report: TheCancelReport {
                        already_cancelled: false,
                        reversal_unanswered: true,
                        slot: input.request.slot.clone(),
                        dataset: proved.recorded.clone_dataset.clone(),
                        guid: proved.recorded.clone_guid.file_name(),
                        destroyed: proved.destroyed.clone(),
                        mount_state: slot_word(&now),
                        staged: None,
                        plans: None,
                        nonce: None,
                        mount_id: None,
                        open: vec![refusal.message()],
                    },
                });
            }
            return Err(refusal);
        }
    };
    let after: CloneMount = input.mounts.where_the_clone_stands(
        proved.recorded.clone_dataset.as_str(),
        proved.slot_path.as_path(),
    );
    if !counts_as_at_its_slot(&after) {
        return Err(CancelRefusal::TheMountStateIsNotTheAnswers {
            said: format!(
                "the handler answered `done` and this process's mount table says the clone is {}.",
                slot_word(&after)
            ),
        });
    }
    return Ok(TheCancellation::Reversed {
        report: TheCancelReport {
            already_cancelled: false,
            reversal_unanswered: false,
            slot: input.request.slot.clone(),
            dataset: proved.recorded.clone_dataset.clone(),
            guid: proved.recorded.clone_guid.file_name(),
            destroyed: reversal.destroyed.clone(),
            mount_state: slot_word(&after),
            staged: Some(reversal.staged),
            plans: Some(reversal.plans),
            nonce: Some(reversal.nonce),
            mount_id: Some(reversal.mount_id),
            open: Vec::new(),
        },
    });
}

/// Controls stay out of the release executable.
#[cfg(test)]
#[path = "the_cancel_command_tests.rs"]
mod tests;
