//! What:
//!  One plan through the finish pass:
//!  the head's word,
//!  the slot's claim,
//!  the gate and the pool's own proof of absence,
//!  the registration,
//!  the binding,
//!  and the plan last.
//! Why:
//!  The order is the design's,
//!  and every step decides on a live read and never on a record's word
//!  (`doc/planning/cli-git-zfs-removal-destruction-plan-record-design.md`,
//!  "The finish pass that settles a registration").
//!  A plan whose head is not `gone` is left without a word,
//!  because a kept plan stands for a clone's whole life
//!  and every forwarded command would otherwise repeat the same line.
//!  A live claim owner is left the same way:
//!  that command is finishing the removal.
//!  The plan is never written to,
//!  and the claim is released after the plan has gone,
//!  which is the list's step 14.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! finishOnePlan(pass, plan, planPath, lines);
//! ```

use crate::waits_logs_names_and_checksums_used_everywhere::lines_printed_for_the_person::debug_and_warning_lines_on_standard_error::debug;
use crate::the_parts_that_run_as_root_and_the_scans_they_make::the_zfs_kernel_gate::Verdict;
use crate::making_and_mounting_a_worktree_clone::the_record_and_the_lock_the_zfs_clone_route_keeps::registration_home::slot_of;
use crate::making_and_mounting_a_worktree_clone::the_receipts_and_requests_of_a_clone_mount::dataset_guid::DatasetGuid;
use crate::removing_a_worktree_clone_and_settling_what_it_leaves::finishing_a_zfs_clone_removal::pass_done_lines::{
    the_plan_was_removed_after_a_reuse,
    the_plan_was_removed_beside_a_new_binding,
    the_removal_was_finished,
    the_settlement_of,
};
use crate::removing_a_worktree_clone_and_settling_what_it_leaves::finishing_a_zfs_clone_removal::pass_refusal_lines::{
    the_binding_could_not_be_read,
    the_binding_disagrees,
    the_claim_could_not_be_taken,
    the_clone_stands,
    the_gate_refused,
    the_name_was_reused_with_a_registration,
    the_plan_could_not_be_removed,
    the_pool_could_not_prove,
    the_registration_could_not_be_read,
    the_registration_could_not_be_settled,
    the_slot_is_not_a_name,
};
use crate::removing_a_worktree_clone_and_settling_what_it_leaves::finishing_a_zfs_clone_removal::the_pass_seams::FinishPass;
use crate::removing_a_worktree_clone_and_settling_what_it_leaves::finishing_a_zfs_clone_removal::the_plans_binding::{
    TheBindingEnd,
    finish_the_plans_binding,
};
use crate::removing_a_worktree_clone_and_settling_what_it_leaves::finishing_a_zfs_clone_removal::the_plans_file::remove_the_plan;
use crate::removing_a_worktree_clone_and_settling_what_it_leaves::finishing_a_zfs_clone_removal::the_plans_registration::{
    RegistrationStanding,
    settle_the_plans_registration,
    the_registration_standing_for,
};
use crate::removing_a_worktree_clone_and_settling_what_it_leaves::finishing_a_zfs_clone_removal::the_slots_claim::{
    TheClaim,
    give_the_claim_back,
    take_the_slots_claim,
};
use crate::removing_a_worktree_clone_and_settling_what_it_leaves::proving_a_zfs_clone_may_be_removed::plan_record::DestructionPlan;
use crate::removing_a_worktree_clone_and_settling_what_it_leaves::proving_a_zfs_clone_may_be_removed::plan_words::HeadWord;
use crate::removing_a_worktree_clone_and_settling_what_it_leaves::finishing_a_zfs_clone_removal::the_owed_clone_destroyer::{
    OwedDestruction,
};
use crate::removing_a_worktree_clone_and_settling_what_it_leaves::proving_a_zfs_clone_may_be_removed::removal_stop::RemovalStop;
use crate::removing_a_worktree_clone_and_settling_what_it_leaves::proving_a_zfs_clone_may_be_removed::the_clones_absence::{
    CloneAbsence,
    the_clone_absence,
};
use std::path::Path;

/// Tag used for diagnostics from this module.
const TAG: &str = "removalFinishPass";

/// What:
///  One plan taken as far as its state allows,
///  with what it printed and what it left.
/// Why:
///  The claim is the slot's,
///  so it is taken here and released after the plan's own step,
///  and a live owner ends this plan's part with nothing touched.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// finishOnePlan(pass, plan, planPath, lines);
/// ```
pub fn finish_one_plan(
    pass: &FinishPass<'_>,
    plan: &DestructionPlan,
    plan_path: &Path,
    lines: &mut Vec<String>,
) {
    if plan.head != HeadWord::Gone && plan.head != HeadWord::Owed {
        debug(
            TAG,
            format!(
                "the plan {} keeps its head as `{}`, so a removal or the settling command takes it",
                plan_path.display(),
                plan.head.word()
            )
            .as_str(),
        );
        return;
    }
    let slot: String = match slot_of(plan.facts.target.as_path()) {
        Ok(found) => found,
        Err(said) => {
            lines.push(the_slot_is_not_a_name(
                plan_path,
                plan.facts.target.display().to_string().as_str(),
                said.as_str(),
            ));
            return;
        }
    };
    let mut claim = match take_the_slots_claim(pass.common_dir, slot.as_str()) {
        TheClaim::Held(held) => held,
        TheClaim::Busy(owner) => {
            debug(TAG, format!("the plan {} names the slot `{slot}`, whose claim {} holds with the process {}, so that removal finishes it", plan_path.display(), owner.path.display(), owner.pid).as_str());
            return;
        }
        TheClaim::Refused {
            said,
        } => {
            lines.push(the_claim_could_not_be_taken(plan_path, said.as_str()));
            return;
        }
    };
    if plan.head == HeadWord::Owed {
        finish_owed_plan_under_the_claim(pass, plan, plan_path, slot.as_str(), lines);
    } else {
        finish_under_the_claim(pass, plan, plan_path, slot.as_str(), lines);
    }
    // The claim is the list's step 14 and is given back after the plan's own step; a release that
    // failed leaves a claim naming this process, which stops counting as alive when it ends.
    if let Err(said) = give_the_claim_back(&mut claim) {
        debug(
            TAG,
            format!("the claim for the slot `{slot}` could not be released ({said})").as_str(),
        );
    }
}

/// The gate,
/// the pool's proof of absence,
/// the registration,
/// the binding
/// and the plan,
/// under a claim this pass holds.
/// Why:
///  Each step reads the live state it decides on,
///  and a refusal leaves every record standing with one line for the person.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// finishUnderTheClaim(pass, plan, planPath, slot, lines);
/// ```
fn finish_under_the_claim(
    pass: &FinishPass<'_>,
    plan: &DestructionPlan,
    plan_path: &Path,
    slot: &str,
    lines: &mut Vec<String>,
) {
    if let Verdict::Refused(refusal) = pass.gate.verdict() {
        lines.push(the_gate_refused(plan_path, format!("{refusal}").as_str()));
        return;
    }
    let reused: Option<DatasetGuid> = match the_clone_absence(
        pass.probe,
        plan.facts.clone_dataset.as_str(),
        plan.facts.clone_guid,
    ) {
        Ok(CloneAbsence::Gone) => None,
        Ok(CloneAbsence::There {
            name,
            guid,
        }) => {
            lines.push(the_clone_stands(
                plan_path,
                name.as_str(),
                guid.file_name().as_str(),
            ));
            return;
        }
        Ok(CloneAbsence::Reused {
            guid,
        }) => Some(guid),
        Err(stop) => {
            lines.push(the_pool_could_not_prove(plan_path, stop.message().as_str()));
            return;
        }
    };
    let standing: RegistrationStanding = the_registration_standing_for(pass.common_dir, plan);
    if let RegistrationStanding::Unreadable {
        path,
        said,
    } = &standing
    {
        lines.push(the_registration_could_not_be_read(
            plan_path,
            path,
            said.as_str(),
        ));
        return;
    }
    if let (Some(live), RegistrationStanding::ThisPlans) = (&reused, &standing) {
        lines.push(the_name_was_reused_with_a_registration(
            plan_path,
            plan.facts.clone_dataset.as_str(),
            plan.facts.clone_guid.file_name().as_str(),
            live.file_name().as_str(),
        ));
        return;
    }
    let settlement: String = match &standing {
        RegistrationStanding::ThisPlans => {
            match settle_the_plans_registration(pass.common_dir, slot, plan, pass.settle) {
                Ok(answer) => {
                    // A settle that wrote the managed lock again says so in its own line, and a person
                    // reading this command's output needs that line as much as the pass's summary.
                    for said in &answer.lines {
                        lines.push(said.clone());
                    }
                    the_settlement_of(&answer)
                }
                Err(stop) => {
                    let (step, said) = the_settles_words(&stop);
                    lines.push(the_registration_could_not_be_settled(
                        plan_path,
                        step.as_str(),
                        said.as_str(),
                    ));
                    return;
                }
            }
        }
        RegistrationStanding::Anothers => String::from(
            "a registration of another identity stands at the plan's registration name, so nothing of this plan's was settled",
        ),
        _ => String::from("no registration of this plan stood"),
    };
    let end: TheBindingEnd = finish_the_plans_binding(pass.common_dir, slot, plan);
    match &end {
        TheBindingEnd::Unreadable {
            path,
            said,
        } => {
            lines.push(the_binding_could_not_be_read(
                plan_path,
                path,
                said.as_str(),
            ));
            return;
        }
        TheBindingEnd::Differs {
            path,
            field,
            binding,
            plan: plan_value,
        } => {
            lines.push(the_binding_disagrees(
                plan_path,
                path,
                field,
                binding.as_str(),
                plan_value.as_str(),
            ));
            return;
        }
        _ => {}
    }
    if let Err(said) = remove_the_plan(pass.common_dir, plan) {
        lines.push(the_plan_could_not_be_removed(plan_path, said.as_str()));
        return;
    }
    match (&end, &reused) {
        (TheBindingEnd::AnotherClones, Some(live)) => {
            lines.push(the_plan_was_removed_after_a_reuse(
                plan_path,
                slot,
                plan.facts.clone_dataset.as_str(),
                plan.facts.clone_guid.file_name().as_str(),
                live.file_name().as_str(),
            ))
        }
        (TheBindingEnd::AnotherClones, None) => {
            lines.push(the_plan_was_removed_beside_a_new_binding(plan_path, slot))
        }
        (
            TheBindingEnd::Removed {
                files,
            },
            _,
        )
        | (
            TheBindingEnd::Missing {
                files,
            },
            _,
        ) => lines.push(the_removal_was_finished(
            plan_path,
            slot,
            files.as_slice(),
            settlement.as_str(),
        )),
        (
            TheBindingEnd::Unreadable {
                ..
            },
            _,
        )
        | (
            TheBindingEnd::Differs {
                ..
            },
            _,
        ) => {}
    }
}

/// What:
///  One owed plan taken as far as its holder state allows:
///  a fresh scan leaves it while any namespace still holds a copy,
///  the destroyer destroys the clone when none does,
///  and the gone path then clears the plan and any old binding.
/// Why:
///  The commit service or a later command destroys the clone when the last
///  copy of its mount is gone; a pool still saying busy leaves the plan as it
///  is, and a new binding at the same slot is left untouched.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// finishOwedPlanUnderTheClaim(pass, plan, planPath, slot, lines);
/// ```
fn finish_owed_plan_under_the_claim(
    pass: &FinishPass<'_>,
    plan: &DestructionPlan,
    plan_path: &Path,
    slot: &str,
    lines: &mut Vec<String>,
) {
    if let Verdict::Refused(refusal) = pass.gate.verdict() {
        lines.push(the_gate_refused(plan_path, format!("{refusal}").as_str()));
        return;
    }
    let scan = match pass
        .holders
        .holders_of(plan.facts.clone_dataset.as_str(), plan.facts.clone_guid)
    {
        Ok(scan) => scan,
        Err(stop) => {
            lines.push(the_pool_could_not_prove(plan_path, stop.message().as_str()));
            return;
        }
    };
    let holder_tasks: Vec<std::path::PathBuf> = scan
        .holders
        .iter()
        .map(|holder| return holder.task.clone())
        .collect();
    let holders_ended: bool = !scan.holders.is_empty()
        && crate::removing_a_worktree_clone_and_settling_what_it_leaves::proving_a_zfs_clone_may_be_removed::holder_pidfd::every_scanned_holder_ended(
            holder_tasks.as_slice(),
        );
    if !scan.holders.is_empty() && !holders_ended {
        pass.owed
            .watch_the_owed_holders(pass.common_dir, plan, holder_tasks.as_slice());
        debug(
            TAG,
            format!(
                "the owed plan {} still waits for a copy of its mount",
                plan_path.display()
            )
            .as_str(),
        );
        return;
    }
    if !scan.own_mounts.is_empty() {
        debug(
            TAG,
            format!(
                "the owed plan {} still waits for a copy of its mount",
                plan_path.display()
            )
            .as_str(),
        );
        return;
    }
    match pass
        .owed
        .destroy_the_owed_clone(pass.common_dir, plan, pass.probe)
    {
        OwedDestruction::StillBusy => {
            debug(
                TAG,
                format!(
                    "the owed clone of {} answered dataset is busy, so its plan stays",
                    plan.facts.clone_dataset
                )
                .as_str(),
            );
            return;
        }
        OwedDestruction::Refused {
            said,
        } => {
            lines.push(the_pool_could_not_prove_plan(plan_path, said.as_str()));
            return;
        }
        OwedDestruction::Destroyed {
            origin,
        } => {
            if let crate::removing_a_worktree_clone_and_settling_what_it_leaves::proving_a_zfs_clone_may_be_removed::removal_report::OriginCleanupDone::Blocked {
                line: Some(line),
                ..
            } = &origin
            {
                lines.push(line.clone());
            }
            let mut done: DestructionPlan = plan.clone();
            done.head = HeadWord::Gone;
            finish_under_the_claim(pass, &done, plan_path, slot, lines);
        }
    }
}

/// The line for an owed clone the destroyer refused.
fn the_pool_could_not_prove_plan(
    plan: &Path,
    said: &str,
) -> String {
    return format!(
        "The owed destruction of the plan {} did not run: {said}, so the plan stands and a later command or the commit service tries again.",
        plan.display()
    );
}

/// What:
///  The step and the words of a stop the settle answered.
/// Why:
///  A settle's refusal says which step refused and what it read,
///  and the pass's line prints both;
///  a refusal of another shape is named by its own sentence.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const [step, said] = theSettlesWords(stop);
/// ```
fn the_settles_words(stop: &RemovalStop) -> (String, String) {
    return match stop {
        RemovalStop::TheSettleRefused {
            step,
            said,
        } => (step.clone(), said.clone()),
        other => (String::from("the settle"), other.message()),
    };
}

/// Controls stay out of the release executable.
#[cfg(test)]
#[path = "pass_on_one_plan_tests.rs"]
mod tests;
