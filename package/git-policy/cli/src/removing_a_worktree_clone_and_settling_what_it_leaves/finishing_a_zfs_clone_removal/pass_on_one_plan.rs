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
use crate::making_and_mounting_a_worktree_clone::the_record_and_the_lock_the_zfs_clone_route_keeps::registration_home::slot_of;
use crate::removing_a_worktree_clone_and_settling_what_it_leaves::finishing_a_zfs_clone_removal::pass_refusal_lines::{
    the_claim_could_not_be_taken,
    the_slot_is_not_a_name,
};
use crate::removing_a_worktree_clone_and_settling_what_it_leaves::finishing_a_zfs_clone_removal::the_pass_seams::FinishPass;
use crate::removing_a_worktree_clone_and_settling_what_it_leaves::finishing_a_zfs_clone_removal::the_slots_claim::{
    TheClaim,
    give_the_claim_back,
    take_the_slots_claim,
};
use crate::removing_a_worktree_clone_and_settling_what_it_leaves::proving_a_zfs_clone_may_be_removed::plan_record::DestructionPlan;
use crate::removing_a_worktree_clone_and_settling_what_it_leaves::proving_a_zfs_clone_may_be_removed::plan_words::HeadWord;
use crate::removing_a_worktree_clone_and_settling_what_it_leaves::finishing_a_zfs_clone_removal::finishing_a_plan_under_its_claim::{
    finish_owed_plan_under_the_claim,
    finish_under_the_claim,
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

#[cfg(test)]
#[path = "pass_on_one_plan_tests.rs"]
mod tests;
