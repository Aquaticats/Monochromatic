//! What:
//!  The finishing work after Git's own checkout filled the kept slot:
//!  copying the ignored files of the main checkout and running the package-manager repair,
//!  the sentence about what the worktree has and what still comes,
//!  and removing the records the add left.
//! Why:
//!  The clone route answered the command and returned before the ordinary ignored-state copy and repair,
//!  so the way back calls the existing stage route and repair itself;
//!  what can wait is handed to the commit service by that same repair,
//!  and the add's records go last so a kill in between is finished by the next add.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! const repair = finishTheIgnoredStateAndRepair(steps);
//! removeTheAddsRecords(steps);
//! const sentence = whatTheWorktreeHasAndWhatComes(repair, false, hasNodeModules);
//! ```

use super::add_proof_objects::remove_a_record;
use super::add_proof_retry::remove_settle_marker;
use super::add_route_run_end::TheAddsRepair;
use crate::extra_working_folders_for_one_project::what_one_zfs_add_asks_the_pool_proves_and_writes_down::add_route_steps_facts_and_refusal::{
    StepRefusal,
    Steps,
};
use crate::extra_working_folders_for_one_project::copying_ignored_files_around_one_git_command::worktree_copy_synchronize::synchronize_created_worktree_noting;
use crate::extra_working_folders_for_one_project::copying_ignored_files_into_a_stage::worktree_copy_ceiling::CopyCeiling;
use crate::extra_working_folders_for_one_project::copying_ignored_files_into_a_stage::worktree_copy_registry::{
    WorktreeCopyObservation,
    read_registered_roots,
};
use crate::extra_working_folders_for_one_project::copying_ignored_files_into_a_stage::worktree_copy_selection::CopySelection;
use crate::extra_working_folders_for_one_project::planning_a_worktree_add_and_what_git_made::worktree_add_binding::bind_registration;
use crate::making_and_mounting_a_worktree_clone::making_a_clone_of_a_worktree_with_zfs::add_capture_store::{
    capture_name,
    clone_written_name,
    marker_name,
};
use crate::making_and_mounting_a_worktree_clone::the_record_and_the_lock_the_zfs_clone_route_keeps::registration_home::{
    binding_name,
    clone_inventory_name,
    origin_inventory_name,
};
use std::io::Write as _;
use std::path::PathBuf;

/// What:
///  Copy the ignored files of the main checkout into a worktree Git's own checkout made
///  and run the same package-manager repair an add that cloned the main checkout runs.
/// Why:
///  The clone route answered the command and returned before the ordinary ignored-state copy and repair,
///  so the way back calls the existing stage route and repair itself;
///  what can wait is handed to the commit service by that same repair.
///
/// # Errors
///  The ignored files cannot be copied or the registration binding cannot be proved.
pub(super) fn finish_the_ignored_state_and_repair(
    steps: &Steps<'_>
) -> Result<TheAddsRepair, StepRefusal> {
    let observation: WorktreeCopyObservation = WorktreeCopyObservation {
        common_dir: steps.route.common_dir.clone(),
        effective_cwd: steps.route.source_root.clone(),
        source_root: Some(steps.route.source_root.clone()),
        selection: CopySelection::MainCheckout,
    };
    let registered_roots: Vec<PathBuf> = read_registered_roots(steps.context, &observation)
        .map_err(|error| {
            return StepRefusal::refused(format!(
                "the ignored files of the main checkout cannot be copied into {} because its registered worktrees could not be listed ({})",
                steps.route.destination.display(),
                error.0
            ));
        })?;
    let bound = bind_registration(
        steps.route.common_dir.as_path(),
        steps.route.destination.as_path(),
    )
    .map_err(StepRefusal::refused)?;
    let mut notice: Vec<u8> = Vec::new();
    let _copied: usize = synchronize_created_worktree_noting(
        steps.context,
        steps.route.common_dir.as_path(),
        steps.route.source_root.as_path(),
        steps.route.destination.as_path(),
        registered_roots.as_slice(),
        &CopySelection::MainCheckout,
        None,
        Some(&bound.binding),
        &CopyCeiling::unbounded(),
        &mut notice,
        true,
    )
    .map_err(|error| return StepRefusal::refused(error.0))?;
    if !notice.is_empty() {
        let mut error: std::io::Stderr = std::io::stderr();
        let _written = error.write_all(notice.as_slice());
    }
    #[cfg(target_os = "linux")]
    {
        return Ok(super::add_route_run_end::repair_the_worktree(steps));
    }
    #[cfg(not(target_os = "linux"))]
    {
        return Ok(TheAddsRepair {
            queued: false,
            needs_a_step: false,
            without_a_package_repair: true,
        });
    }
}

/// What:
///  What the worktree has after the way back and what still comes,
///  in plain words.
/// Why:
///  The last line of the add tells a person that the ignored files are there
///  and whether package-manager work or the attempted clone's cleanup still follows.
pub(super) fn what_the_worktree_has_and_what_comes(
    repair: &TheAddsRepair,
    clone_left_for_service: bool,
    has_node_modules: bool,
) -> String {
    let mut sentence: String = match has_node_modules {
        true => String::from(
            "The worktree has the ignored files of the main checkout, including `node_modules` at the root and in every package",
        ),
        false => String::from("The worktree has the ignored files of the main checkout"),
    };
    if repair.queued {
        sentence.push_str(
            "; the commit service finishes the queued package-manager work after this add returns",
        );
    } else if repair.needs_a_step {
        sentence.push_str("; one package-manager step still needs running, named above");
    } else if !repair.without_a_package_repair {
        sentence.push_str("; its package-manager state is already repaired");
    }
    if clone_left_for_service {
        sentence.push_str(
            "; the attempted clone and its origin snapshot stay for the commit service to remove",
        );
    } else if !repair.queued && !repair.needs_a_step {
        sentence.push_str("; nothing more is needed for this worktree");
    }
    sentence.push('.');
    return sentence;
}

/// Remove every record the add left,
/// the marker and capture before the settle marker and the binding last.
pub(super) fn remove_the_adds_records(steps: &Steps<'_>) -> Result<(), StepRefusal> {
    remove_a_record(
        steps.home_path,
        marker_name(steps.route.slot.as_str()).as_str(),
    )?;
    remove_a_record(
        steps.home_path,
        capture_name(steps.route.slot.as_str()).as_str(),
    )?;
    remove_a_record(
        steps.home_path,
        clone_written_name(steps.route.slot.as_str()).as_str(),
    )?;
    remove_settle_marker(steps.home_path, steps.route.slot.as_str())
        .map_err(StepRefusal::refused)?;
    remove_a_record(
        steps.home_path,
        origin_inventory_name(steps.route.slot.as_str()).as_str(),
    )?;
    remove_a_record(
        steps.home_path,
        clone_inventory_name(steps.route.slot.as_str()).as_str(),
    )?;
    remove_a_record(
        steps.home_path,
        binding_name(steps.route.slot.as_str()).as_str(),
    )?;
    crate::making_and_mounting_a_worktree_clone::the_record_and_the_lock_the_zfs_clone_route_keeps::leave_out_list_names::remove_lists_for_slot(steps.home_path, steps.route.slot.as_str());
    return Ok(());
}
