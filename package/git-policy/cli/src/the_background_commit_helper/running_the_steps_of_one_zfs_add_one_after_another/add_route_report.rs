//! What:
//! The progress of a managed ZFS add and the answer that owns its timing line.
//! Why:
//! This route can finish before the ordinary checkout sees the command.
//! A decline must give the ordinary checkout a fresh recorder.
//! The words an add prints at a slot left settling stand here too.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! const answer = reportZfsAttempt(common, quiet, run);
//! ```

use crate::extra_working_folders_for_one_project::what_one_zfs_add_asks_the_pool_proves_and_writes_down::add_route_run_record::verify_the_slot_identity;
use crate::extra_working_folders_for_one_project::what_one_zfs_add_asks_the_pool_proves_and_writes_down::add_route_steps_slot_and_registration::step_git;
use crate::making_and_mounting_a_worktree_clone::the_record_and_the_lock_the_zfs_clone_route_keeps::binding_words::Phase;
use crate::waits_logs_names_and_checksums_used_everywhere::recording_where_worktree_add_spent_its_time::add_timing_steps::begin_step;

use crate::making_and_mounting_a_worktree_clone::making_a_clone_of_a_worktree_with_zfs::add_route_decline::Answered;
use crate::running_the_real_git_program::what_a_finished_command_hands_back_and_what_a_forward_carries::a_finished_command::ForwardedRun;
use crate::extra_working_folders_for_one_project::what_one_zfs_add_asks_the_pool_proves_and_writes_down::add_route_steps_facts_and_refusal::{
    StepRefusal,
    Steps,
};
use crate::waits_logs_names_and_checksums_used_everywhere::recording_where_worktree_add_spent_its_time::add_timing_steps::{
    EnteredStep,
    begin_on_route,
    end_step,
    note,
    note_value,
    remove_note,
    set_no_clone_reason,
};
use crate::waits_logs_names_and_checksums_used_everywhere::recording_where_worktree_add_spent_its_time::where_worktree_add_spent_its_time::finish_attempt;
use std::io::Write as _;
// A borrowed file path (`PathBuf` is the owned form).
//
// In TS you'd write (pseudocode):
// ```ts
// type Path = string;
// ```
use std::path::Path;
// The one printed form of the settling command's line, with its placeholders.
//
// In TS you'd write (pseudocode):
// ```ts
// import { NextCommand } from './add-state-commands';
// ```
use crate::making_and_mounting_a_worktree_clone::the_record_and_the_lock_the_zfs_clone_route_keeps::add_state_commands::NextCommand;
// The record as the file holds it.
//
// In TS you'd write (pseudocode):
// ```ts
// import type { BindingRecord } from './binding-record';
// ```
use crate::making_and_mounting_a_worktree_clone::the_record_and_the_lock_the_zfs_clone_route_keeps::binding_record::BindingRecord;

/// What:
/// Finish measuring a route step before its caller propagates an error.
/// Why:
/// Rust evaluates arguments left to right.
/// The first argument starts the clock,
/// the next runs the step and this function ends the clock for both outcomes.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const answer = endStepWith(beginStep(name), runStep());
/// ```
pub(super) fn end_step_with<T>(
    entered: EnteredStep,
    result: T,
) -> T {
    end_step(entered);
    return result;
}

/// Write one line to standard error as the add enters a long settle,
/// so a person waiting sees the retry or fallback while it runs.
pub(super) fn say_while_running(line: &str) {
    let mut error: std::io::Stderr = std::io::stderr();
    let _written: std::io::Result<()> = error.write_all(line.as_bytes());
}

/// What:
/// Run the candidate once and preserve its three possible answers.
/// Why:
/// A ZFS add can decline after checking the source.
/// Only a route that answers the command owns its timing line.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const result = reportZfsAttempt(common, quiet, () => runTheRoute());
/// ```
pub(super) trait TheZfsAttempt {
    /// Run the route's attempt and answer what it came to.
    fn attempt(self) -> Result<Answered<Vec<String>>, StepRefusal>;
}

impl<Attempt> TheZfsAttempt for Attempt
where
    Attempt: FnOnce() -> Result<Answered<Vec<String>>, StepRefusal>,
{
    fn attempt(self) -> Result<Answered<Vec<String>>, StepRefusal> {
        return self();
    }
}

pub(super) fn report_zfs_attempt<Attempt>(
    common: &std::path::Path,
    quiet: bool,
    typed_from: &str,
    attempt: Attempt,
) -> Option<ForwardedRun>
where
    Attempt: TheZfsAttempt,
{
    begin_on_route(common.to_path_buf(), quiet, None, typed_from);
    note("route", "zfs");
    note("cloneMade", "no");
    note(
        "whyNoClone",
        "the ZFS clone route stopped before its clone was made",
    );
    return match attempt.attempt() {
        Ok(Answered::Served(lines)) => {
            note("cloneMade", "yes");
            remove_note("whyNoClone");
            finish_attempt(Some(0));
            for line in lines {
                let _written: std::io::Result<()> = std::io::stderr().write_all(line.as_bytes());
            }
            Some(ForwardedRun::Ran(0))
        }
        Ok(Answered::Declined(decline)) => {
            set_no_clone_reason(decline.reason());
            finish_attempt(None);
            let line: String = decline.line();
            let _written: std::io::Result<()> = std::io::stderr().write_all(line.as_bytes());
            None
        }
        Err(failure) => {
            let clone_made: bool = note_value("cloneMade").as_deref() == Some("yes");
            if !failure.message.is_empty() && !clone_made {
                note(
                    "whyNoClone",
                    format!(
                        "the ZFS clone route failed before making a clone: {}",
                        failure.message
                    )
                    .as_str(),
                );
            }
            finish_attempt(Some(failure.code));
            if failure.message.is_empty() {
                return Some(ForwardedRun::Ran(failure.code));
            }
            Some(ForwardedRun::Failed {
                stderr: format!("monochromatic-git-policy-cli: {}\n", failure.message),
                code: failure.code,
            })
        }
    };
}

/// What:
///  Add lines a served add printed,
///  release its claim after the worktree is whole,
///  and answer them.
/// Why:
///  Both a finished fallback and a resumed settle answer a person the same way after the claim is released.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// claim.release(); return { served: [...printed] };
/// ```
pub(super) fn served_lines_after_the_claim(
    claim: &mut crate::converting_the_main_checkout::single_owner_claim::OwnerClaim,
    steps: &Steps<'_>,
    lines: Vec<String>,
    slot: &str,
) -> Result<Answered<Vec<String>>, StepRefusal> {
    {
        let mut out = steps.out.borrow_mut();
        for line in lines {
            out.push(line);
        }
    }
    if let Err(error) = claim.release() {
        return Err(StepRefusal::refused(format!(
            "the claim on {slot} cannot be released ({error:?}); the worktree is whole and the claim's own liveness rule lets the next add go on"
        )));
    }
    let said: Vec<String> = steps.out.borrow().clone();
    return Ok(Answered::Served(said));
}

/// The timing and the answer of the route in one process.
#[cfg(test)]
#[path = "add_route_report_tests.rs"]
mod tests;

/// What:
///     The words an add prints at a slot whose record says an unfinished add is settling.
///     `Option<&Path>` is "a borrowed path,
///     or nothing" (TS:
///     `string | undefined`).
/// Why:
///     `git worktree remove` takes only a worktree Git lists,
///     so where the registration the record names is gone the sentence names the steps that work instead.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function theRefusalOfASlotLeftSettling(destination, slot, record): string
/// ```
pub(super) fn the_refusal_of_a_slot_left_settling(
    destination: &Path,
    slot: &str,
    record: &BindingRecord,
) -> String {
    // The registration's path, once the record's phase holds one.
    let registration: Option<std::path::PathBuf> = record.registration_path();
    // `match` picks a branch by the value's shape: no path at all, or what the path answers.
    let unlisted: bool = match registration {
        None => true,
        Some(path) => match std::fs::symlink_metadata(path) {
            Ok(_found) => false,
            Err(error) => error.kind() == std::io::ErrorKind::NotFound,
        },
    };
    if unlisted {
        return format!(
            "the worktree {} says an unfinished add is settling, which this release does not finish; its clone stands and Git lists no worktree there. Ways forward: look at what the clone holds; after confirming it may be lost, run `zfs destroy -r -- {}`, after that {}.",
            destination.display(),
            monochromatic_quoting_a_word_for_every_shell::shell_quotes::shell_quote(
                record.clone_dataset.as_bytes()
            ),
            NextCommand::TheSettlingCommand.printed_line(slot)
        );
    }
    return format!(
        "the worktree {} says an unfinished add is settling, which this release does not finish; its clone stands. Ways forward: run `git worktree remove {}` after inspecting it",
        destination.display(),
        monochromatic_quoting_a_word_for_every_shell::shell_quotes::operand_after_the_end_of_options(slot.as_bytes())
    );
}

/// Continue or refuse the phase a resumed add meets after its proof settle.
/// Why:
///  The phase checks and the filled and settling refusals are the record's own reading,
///  and moving them here keeps the runner under the file-size limit.
pub(crate) fn continue_the_phase(
    steps: &Steps<'_>,
    record: &mut BindingRecord,
) -> Result<(), StepRefusal> {
    let route = steps.route;
    if record.phase == Phase::Filled {
        let slot = crate::extra_working_folders_for_one_project::reading_the_state_and_link_of_a_worktree_clone::the_slot_at(
            route.common_dir.as_path(),
            route.slot.as_str(),
            route.destination.as_path(),
        );
        let mut message: String = format!(
            "the worktree {} is already a whole ZFS clone, and Git refuses a second worktree at a slot that holds one. Nothing was added; the slot's state follows.",
            route.destination.display()
        );
        for line in slot.lines() {
            message.push('\n');
            message.push_str(line.as_str());
        }
        return Err(StepRefusal::refused(message));
    }
    if record.phase == Phase::Settling {
        return Err(StepRefusal::refused(the_refusal_of_a_slot_left_settling(
            route.destination.as_path(),
            route.slot.as_str(),
            record,
        )));
    }
    let phase_before: Phase = record.phase;
    match phase_before {
        Phase::Claimed | Phase::Slot => {}
        Phase::Cloned => {
            let mounted: Option<
                crate::making_and_mounting_a_worktree_clone::attaching_a_zfs_clone_folder::attached_mount_identity::MountIdentity,
            > = crate::making_and_mounting_a_worktree_clone::making_a_clone_of_a_worktree_with_zfs::add_mount::the_mount_at(
                route.destination.as_path(),
                record.clone_dataset.as_str(),
            )
            .map_err(StepRefusal::refused)?;
            if mounted.is_none() {
                verify_the_slot_identity(steps, record)?;
            }
        }
        Phase::Registered | Phase::Snapshotted => verify_the_slot_identity(steps, record)?,
        _mounted => {}
    }
    if phase_before == Phase::Claimed || phase_before == Phase::Slot {
        end_step_with(begin_step("zfsRegistration"), step_git(steps, record))?;
    }
    return Ok(());
}
