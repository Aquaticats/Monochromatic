//! What:
//!  Decide how Git runs a command that started outside a checkout.
//! Why:
//!  The common directory can still name a worktree to remove.
//!  Keep its protection and its deletion record together even without a checkout.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! const action = outside({ realGit, args, overlay, stderr, slotCommand, commonDir, start, origins });
//! ```

use super::the_decision_one_command_ends_in::Action;
use super::entry_forward_action_planning_the_worktree_plans::plan_removal_target_and_force;
use super::worktree_copy_forward::record_the_removal_git_will_perform;
use crate::running_the_real_git_program::the_word_a_typed_line_names_and_running_git_for_it::forwarded_command::ResolvedCommand;
#[cfg(not(target_os = "linux"))]
use crate::running_the_real_git_program::the_repository_locations_and_worktree_command_plans_of_one_command::worktree_command_facts::CopyFacts;
use std::ffi::OsString;
use std::path::PathBuf;

/// A forwarded command and the facts already established at its starting directory.
pub(super) struct OutsideCommand {
    /// Executable to run in place of the wrapper.
    pub(super) real_git: PathBuf,
    /// Arguments after resolving the requested command.
    pub(super) forwarded_arguments: Vec<OsString>,
    /// Environment settings that travel with Git.
    pub(super) overlay: Vec<(OsString, OsString)>,
    /// Notices already owed to the caller.
    pub(super) stderr: String,
    /// Command whose worktree operand can be checked.
    pub(super) slot_command: Option<ResolvedCommand>,
    /// Settings for reading the target's ignored files.
    pub(super) removal_settings: Vec<OsString>,
    /// The repository may be known even with no checkout.
    pub(super) common_dir: Option<PathBuf>,
    /// Directory relative operands are read from.
    pub(super) slot_start: Option<PathBuf>,
    /// Repository whose pending origins need a retry.
    pub(super) origins: Option<PathBuf>,
}

/// Apply the slot checks before choosing plain or supervised forwarding.
pub(super) fn outside(command: OutsideCommand) -> Action {
    let OutsideCommand {
        real_git,
        forwarded_arguments,
        overlay,
        mut stderr,
        slot_command,
        removal_settings,
        common_dir,
        slot_start,
        origins,
    } = command;
    // A command started inside a Git directory stands in no worktree, and Git still names the repository it belongs
    //  to: the slot refusals run over that directory, whose records are the ones the command would endanger
    //  (`SPEC.md`, "Removal of a ZFS worktree clone").
    #[cfg(target_os = "linux")]
    if let Some(read) = slot_command.as_ref()
        && let Some(common) = common_dir.as_deref()
        && let Some(ending) = crate::what_happens_when_you_type_a_command::reading_a_typed_command_and_deciding_what_runs::entry_zfs_slot_commands::the_slot_endings(
            read,
            common,
            &mut stderr,
            slot_start.as_deref(),
        )
    {
        return ending;
    }
    // A command started in the Git directory can still remove a clone.
    // Keep the slot checks and the pending origins together for the single call to Git.
    #[cfg(target_os = "linux")]
    let copy = super::entry_forward_action_planning_the_worktree_plans::removal_outside_a_worktree(
        slot_command.as_ref(),
        common_dir.clone(),
        &removal_settings,
        slot_start.as_deref(),
    );
    #[cfg(not(target_os = "linux"))]
    let copy: Option<CopyFacts> = None;
    let mut uncarried_removal: Option<(PathBuf, PathBuf)> = None;
    if copy.is_none()
        && let Some(common) = common_dir.as_deref()
    {
        let (target, _force) = plan_removal_target_and_force(
            slot_command.as_ref(),
            Some(common),
            slot_start.as_deref(),
        );
        if let Some(removal_target) = target {
            record_the_removal_git_will_perform(
                real_git.as_path(),
                &removal_settings,
                overlay.as_slice(),
                common,
                removal_target.as_path(),
            );
            uncarried_removal = Some((common.to_path_buf(), removal_target));
        }
    }
    if let Some((common, target)) = uncarried_removal {
        return Action::ForwardRemoval {
            real_git,
            arguments: forwarded_arguments,
            overlay,
            common_dir: common,
            target,
            stderr,
        };
    }
    if copy.is_some() || origins.is_some() {
        return Action::ForwardSettled {
            real_git,
            arguments: forwarded_arguments,
            overlay,
            copy: copy.map(Box::new),
            origins,
            outside_watch: None,
            stderr,
        };
    }
    return Action::Forward {
        real_git,
        arguments: forwarded_arguments,
        overlay,
        stderr,
    };
}
