//! What:
//!  The checks before the ZFS add route runs,
//!  and what the timing record says when the add stays on the ordinary path.
//! Why:
//!  Each early leave says why no clone was made,
//!  and keeping those words here leaves the route's runner to its steps.

use crate::converting_the_main_checkout::subvolume_command::REFUSED_EXIT_CODE;
use crate::making_and_mounting_a_worktree_clone::making_a_clone_of_a_worktree_with_zfs::add_route_gate::{
    RouteFacts,
    the_routes_add,
};
use crate::making_and_mounting_a_worktree_clone::reading_the_datasets_zfs_mounts::mounted_dataset_instance::LiveMountedDatasets;
use crate::running_the_real_git_program::the_repository_locations_and_worktree_command_plans_of_one_command::worktree_command_facts::CopyFacts;
use crate::running_the_real_git_program::the_repository_locations_and_worktree_command_plans_of_one_command::worktree_identity::WorktreeIdentity;
use crate::running_the_real_git_program::what_a_finished_command_hands_back_and_what_a_forward_carries::a_finished_command::ForwardedRun;
use crate::waits_logs_names_and_checksums_used_everywhere::recording_where_worktree_add_spent_its_time::add_timing_steps::set_no_clone_reason;
use std::path::PathBuf;

/// What:
///  The route's facts and the plan an add takes when the ZFS route serves it.
/// Why:
///  The runner needs both after the starts checks pass.
pub(super) struct TheZfsStart {
    pub(super) common_dir: PathBuf,
    pub(super) plan: crate::running_the_real_git_program::the_repository_locations_and_worktree_command_plans_of_one_command::worktree_command_facts::AddPlan,
    pub(super) route: RouteFacts,
}

/// What:
///  What the start checks answer.
/// Why:
///  A refusal keeps its own exit answer;
///  a leave sets why no clone was made and returns to the ordinary route.
pub(super) enum TheZfsStartAnswer {
    Start(Box<TheZfsStart>),
    Leave,
    Refused(ForwardedRun),
}

/// What:
///  Name the place the add was typed from,
///  naming no path.
/// Why:
///  The timing record says whether the add was typed in the main checkout or a linked worktree.
pub(super) fn typed_from_of(identity: &WorktreeIdentity) -> &'static str {
    return match identity {
        WorktreeIdentity::MainWorktree {
            ..
        } => "main checkout",
        WorktreeIdentity::LinkedWorktree {
            ..
        } => "linked worktree",
        _ => "outside a worktree",
    };
}

/// What:
///  Leave the add to the ordinary path and note why no clone was made.
/// Why:
///  The ordinary timing record carries the reason from here.
pub(super) fn leave_without_a_clone(reason: &'static str) -> TheZfsStartAnswer {
    set_no_clone_reason(String::from(reason));
    return TheZfsStartAnswer::Leave;
}

/// What:
///  Check the source,
///  destination,
///  form,
///  gate,
///  runtime folder and managed attach before the ZFS route runs.
/// Why:
///  A failure to read the gate stays a refusal,
///  while every earlier leave says why no clone was made.
pub(super) fn start_the_zfs_add(facts: &CopyFacts) -> TheZfsStartAnswer {
    let WorktreeIdentity::MainWorktree {
        common_dir,
        ..
    } = &facts.identity
    else {
        return leave_without_a_clone(
            "the add is typed in a linked worktree; the ZFS clone route serves only the main checkout",
        );
    };
    let Some(destination) = facts.destination.as_deref() else {
        return leave_without_a_clone("the add names no destination");
    };
    let Some(plan) = facts.add_plan.clone() else {
        return leave_without_a_clone("the form of the add is not one this route reads");
    };
    let route: RouteFacts = match the_routes_add(&facts.identity, destination, &LiveMountedDatasets)
    {
        Ok(None) => {
            return leave_without_a_clone(
                "the ZFS clone route does not serve this add on this computer",
            );
        }
        Ok(Some(found)) => found,
        Err(reason) => {
            return TheZfsStartAnswer::Refused(ForwardedRun::Failed {
                stderr: format!("monochromatic-git-policy-cli: {reason}\n"),
                code: REFUSED_EXIT_CODE,
            });
        }
    };
    // The account companion runs in this add's own process, after the gate above and before the claim,
    // so a refusal leaves no managed object (`doc/decision/cli-git-zfs-start-probe.md`, Q-a and Q6).
    // Its runtime folder is read here, once, and handed to the check as an input: a variable that names no folder,
    // or a folder that is not a directory, refuses the managed attach in the same words a person already reads.
    let Some(runtime) = crate::making_and_mounting_a_worktree_clone::the_account_companion_of_the_zfs_add::the_accounts_runtime_folder() else {
        return leave_without_a_clone("the account companion's runtime folder is not readable");
    };
    if !crate::making_and_mounting_a_worktree_clone::the_account_companion_of_the_zfs_add::the_managed_attach_may_go_ahead(&runtime, facts.quiet) {
        return leave_without_a_clone("the managed attach may not run");
    }
    return TheZfsStartAnswer::Start(Box::new(TheZfsStart {
        common_dir: common_dir.clone(),
        plan,
        route,
    }));
}
