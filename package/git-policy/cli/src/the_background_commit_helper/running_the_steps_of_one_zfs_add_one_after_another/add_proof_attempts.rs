//! What:
//!  One add's snapshot,
//!  clone,
//!  mount and fill,
//!  with a proof refusal settled and retried while attempts remain.
//! Why:
//!  A write to the main checkout between a capture and its snapshot refuses the frozen proof
//!  (`doc/decision/cli-git-zfs-dirty-main-restore-fallback-proof-window-and-slot.md`),
//!  and issue 6974 asks the add to settle only the clone and snapshot it made,
//!  take a new record and snapshot at the same slot,
//!  and prove again before it finishes with Git's own checkout.
//!  Only the proof's own refusal retries;
//!  every other step refusal keeps its records and its answer.
//!  A filled attempt leaves the origin snapshot unmount for the finish to run beside the repair;
//!  an error,
//!  retry or fallback still settles that unmount before its own answer.
//!  The person sees each retry and the fallback as they start through lines on standard error.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! const end = runProofAttempts(steps, record); // filled or fell back
//! ```

use super::add_proof_retry::{
    PROOF_ATTEMPT_BOUND,
    SettleNext,
    fallback_started_line,
    next_after_proof_refusal,
    retry_started_line,
};
use super::add_proof_fallback::{
    FallbackEnd,
    finish_with_gits_own_checkout,
};
use super::add_proof_settle::{
    RetrySettleEnd,
    settle_this_attempt_for_a_retry,
};
use super::add_route_report::end_step_with;
use super::add_route_steps::{
    step_fill,
    step_mount,
};
use crate::extra_working_folders_for_one_project::what_one_zfs_add_asks_the_pool_proves_and_writes_down::add_route_steps_clone::step_clone;
use crate::extra_working_folders_for_one_project::what_one_zfs_add_asks_the_pool_proves_and_writes_down::add_route_origin_snapshot_mount::{
    UnmountAskEnd,
    unmount_the_origin_snapshot,
};
use crate::extra_working_folders_for_one_project::what_one_zfs_add_asks_the_pool_proves_and_writes_down::add_route_origin_snapshot_receipts::origin_snapshot_mount_path;
use crate::extra_working_folders_for_one_project::what_one_zfs_add_asks_the_pool_proves_and_writes_down::add_route_steps_facts_and_refusal::{
    StepRefusal,
    Steps,
};
use super::add_proof_fallback::finish_with_gits_own_checkout_leaving_the_clone;
use crate::extra_working_folders_for_one_project::what_one_zfs_add_asks_the_pool_proves_and_writes_down::add_route_origin_snapshot_capture::{
    fall_back_to_todays_order,
    step_capture_from_the_snapshot,
    step_origin_snapshot_mount,
};
use crate::extra_working_folders_for_one_project::what_one_zfs_add_asks_the_pool_proves_and_writes_down::add_route_steps_snapshot_and_capture::step_snapshot;
use crate::making_and_mounting_a_worktree_clone::making_a_clone_of_a_worktree_with_zfs::add_capture_store::read_capture;
use crate::linux_file_and_disk_calls::the_names_a_trash_shares_and_the_manifest_it_records::the_names_and_the_manifest_of_the_trash::PendingTrash;
use crate::making_and_mounting_a_worktree_clone::the_record_and_the_lock_the_zfs_clone_route_keeps::binding_record::BindingRecord;
use crate::making_and_mounting_a_worktree_clone::the_record_and_the_lock_the_zfs_clone_route_keeps::binding_words::Phase;
use crate::waits_logs_names_and_checksums_used_everywhere::recording_where_worktree_add_spent_its_time::add_timing_steps::begin_step;
use std::io::Write as _;

/// What:
///  How the attempt loop ended.
/// Why:
///  A filled clone goes on to the add's finish and repair;
///  a fallback has already run Git's own checkout and removed its records,
///  and hands the route its lines to print after the claim is released.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type AttemptEnd = { kind: 'filled'; trash?: PendingTrash; unmountPending: boolean } | { kind: 'fell-back'; lines: string[] };
/// ```
pub(crate) enum AttemptEnd {
    /// The clone was proven and filled.
    Filled {
        /// The trash the leave-out set aside,
        /// when one was made.
        trash: Option<Box<PendingTrash>>,
        /// Whether the origin snapshot mount is still to be asked to go beside the finish.
        unmount_pending: bool,
    },
    /// The clone was settled and Git's own checkout made the worktree.
    FellBack(Vec<String>),
}

/// Write one line to standard error as the add enters a long settle,
/// so a person waiting sees the retry or fallback while it runs.
fn say_while_running(line: &str) {
    let mut error: std::io::Stderr = std::io::stderr();
    let _written: std::io::Result<()> = error.write_all(line.as_bytes());
}

/// What:
///  Whether a fill refusal earns another attempt.
/// Why:
///  Only the frozen proof's refusal can get better by taking a new record and snapshot;
///  a refused restore,
///  leave-out or check keeps its answer and its records.
fn another_attempt_earns_the_refusal(refusal: &StepRefusal) -> bool {
    return refusal.proof;
}

/// What:
///  Run snapshot,
///  clone,
///  mount and fill,
///  retrying a proof refusal until the bound is spent.
/// Why:
///  Each retry settles only the objects this add recorded,
///  resets the binding to `registered`,
///  and runs the same four steps for a new capture and snapshot at the same slot;
///  the last refusal falls back to Git's own checkout.
///
/// # Errors
/// Any step refusal that is not the frozen proof's,
/// or a step of the settle or fallback that cannot finish,
/// each with its own advice.
pub(crate) fn run_proof_attempts(
    steps: &Steps<'_>,
    record: &mut BindingRecord,
) -> Result<AttemptEnd, StepRefusal> {
    let mut attempt: u32 = 1;
    loop {
        crate::making_and_mounting_a_worktree_clone::making_a_clone_of_a_worktree_with_zfs::unfinished_add_attempt_record::give_way_if_asked()
            .map_err(StepRefusal::refused)?;
        end_step_with(begin_step("zfsSnapshot"), step_snapshot(steps, record))?;
        end_step_with(begin_step("zfsClone"), step_clone(steps, record))?;
        // What: the new order reads the capture from the snapshot the root half mounted read-only,
        // after the clone exists because the mount request is a property on the clone.
        // Why:  a standing capture means today's order already took it before its snapshot,
        // and a fallback inside the mount step leaves the capture standing too.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // if (!captureStands) { await stepOriginSnapshotMount(steps, record); }
        // if (!captureStands) { await stepCaptureFromTheSnapshot(steps, record); }
        // ```
        let capture_stands: bool = read_capture(steps.home_path, steps.route.slot.as_str())
            .map_err(StepRefusal::refused)?
            .is_some();
        if !capture_stands {
            let step_end = end_step_with(
                begin_step("zfsOriginSnapshotMount"),
                step_origin_snapshot_mount(steps, record),
            )?;
            if let crate::extra_working_folders_for_one_project::what_one_zfs_add_asks_the_pool_proves_and_writes_down::add_route_origin_snapshot_capture::OriginSnapshotStepEnd::LeavingTheClone =
                step_end
            {
                say_while_running(
                    format!(
                        "monochromatic-git-policy-cli: the root half did not answer the origin snapshot mount request for `{}`, so the add takes longer: it leaves the attempted clone and snapshot to the commit service and finishes the worktree with Git's own checkout\n",
                        steps.route.slot.as_str()
                    )
                    .as_str(),
                );
                let lines: Vec<String> =
                    finish_with_gits_own_checkout_leaving_the_clone(steps, record)?;
                return Ok(AttemptEnd::FellBack(lines));
            }
            let capture_now: bool = read_capture(steps.home_path, steps.route.slot.as_str())
                .map_err(StepRefusal::refused)?
                .is_some();
            if !capture_now {
                end_step_with(
                    begin_step("zfsCaptureFromSnapshot"),
                    match step_capture_from_the_snapshot(steps, record) {
                        Ok(()) => Ok(()),
                        Err(refusal) => {
                            // What: a capture refused from the immutable snapshot goes today's way and reads the live checkout.
                            // Why:  rerunning the same snapshot can only refuse again; the live checkout is where a mended file is.
                            fall_back_to_todays_order(
                                steps,
                                record,
                                "the capture could not be read from the origin snapshot",
                                refusal.message.as_str(),
                                true,
                            )
                        }
                    },
                )?;
            }
        }
        end_step_with(begin_step("zfsMount"), step_mount(steps, record))?;
        // What: the control's hold between the first mount and the proof that may refuse it.
        // Why:  the holder arm starts a process in a mount namespace of its own while the clone is mounted,
        //  so its copy of the mount stands before the settle asks the handler to unmount the clone.
        //  The pause holds the add's own thread, which runs no task, so no worker of the runtime waits here.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // stops.hold('proof');
        // ```
        steps.stops.hold("proof").map_err(StepRefusal::refused)?;
        let filled = match record.phase {
            Phase::Mounted => Some(end_step_with(
                begin_step("zfsFill"),
                step_fill(steps, record),
            )),
            _filled => None,
        };
        // What: a filled attempt leaves the origin snapshot unmount for the finish to run beside the repair,
        //  while every other end settles the unmount here before its own retry, fallback or refusal.
        // Why:  the person waits for the unmount receipt and the package repair at once, and both settle before the answer;
        //  a failed or unanswered unmount is named in one line and never refuses the add.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // if (filled.ok) return ok({ trash, unmountPending: true });
        // if (mountPath(nonce).isDirectory()) await unmountTheOriginSnapshot(steps, record);
        // ```
        let refusal: StepRefusal = match filled {
            Some(Ok(trash)) => {
                return Ok(AttemptEnd::Filled {
                    trash: trash.map(Box::new),
                    unmount_pending: true,
                });
            }
            Some(Err(refusal)) => refusal,
            None => {
                return Ok(AttemptEnd::Filled {
                    trash: None,
                    unmount_pending: true,
                });
            }
        };
        if origin_snapshot_mount_path(record.nonce.as_str()).is_dir() {
            match end_step_with(
                begin_step("zfsOriginSnapshotUnmount"),
                unmount_the_origin_snapshot(steps, record),
            )? {
                UnmountAskEnd::Gone => {}
                UnmountAskEnd::Left(line) => {
                    let mut ended: String = line;
                    if !ended.ends_with('\n') {
                        ended.push('\n');
                    }
                    steps.out.borrow_mut().push(ended);
                }
            }
        }
        if !another_attempt_earns_the_refusal(&refusal) {
            return Err(refusal);
        }
        match next_after_proof_refusal(attempt, PROOF_ATTEMPT_BOUND) {
            SettleNext::Retry => {
                say_while_running(
                    retry_started_line(
                        steps.route.slot.as_str(),
                        attempt,
                        attempt + 1,
                        PROOF_ATTEMPT_BOUND,
                        refusal.message.as_str(),
                    )
                    .as_str(),
                );
                match settle_this_attempt_for_a_retry(
                    steps,
                    record,
                    refusal.message.as_str(),
                    attempt,
                )? {
                    RetrySettleEnd::Retry => attempt += 1,
                    RetrySettleEnd::FellBack(lines) => return Ok(AttemptEnd::FellBack(lines)),
                    RetrySettleEnd::Filled(trash) => {
                        return Ok(AttemptEnd::Filled {
                            trash: (*trash).map(Box::new),
                            unmount_pending: false,
                        });
                    }
                }
            }
            SettleNext::Fallback => {
                say_while_running(
                    fallback_started_line(
                        steps.route.slot.as_str(),
                        PROOF_ATTEMPT_BOUND,
                        refusal.message.as_str(),
                    )
                    .as_str(),
                );
                match finish_with_gits_own_checkout(steps, record, refusal.message.as_str())? {
                    FallbackEnd::FellBack(lines) => return Ok(AttemptEnd::FellBack(lines)),
                    FallbackEnd::Filled(trash) => {
                        return Ok(AttemptEnd::Filled {
                            trash: trash.map(Box::new),
                            unmount_pending: false,
                        });
                    }
                }
            }
            SettleNext::Fill => {
                return Err(StepRefusal::refused(String::from(
                    "the proof attempt loop cannot choose the kept-clone fill; only a settle marker names it for a later command",
                )));
            }
        }
    }
}

/// Controls stay out of the release executable.
#[cfg(test)]
#[path = "add_proof_attempts_tests.rs"]
mod tests;
