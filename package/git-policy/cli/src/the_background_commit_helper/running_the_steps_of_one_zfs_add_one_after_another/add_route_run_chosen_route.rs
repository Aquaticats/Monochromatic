//! What:
//!  The route one add runs with the facts it was gathered from,
//!  and the managed-lock check the route makes before asking the device.
//! Why:
//!  `report_zfs_attempt` takes a named `TheZfsAttempt` rather than a capturing closure,
//!  and only an add that will create or resume a clone needs the managed lock.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! class RunTheChosenRoute implements TheZfsAttempt { attempt() { return this.run(this.route, this.plan, this.context, this.realGit, this.arguments, this.overlay); } }
//! if (personLockWord(args)) throw new Error("the clone needs its own lock");
//! ```

use std::ffi::OsString;
use std::path::Path;

use crate::extra_working_folders_for_one_project::what_one_zfs_add_asks_the_pool_proves_and_writes_down::add_route_steps_facts_and_refusal::StepRefusal;
use crate::making_and_mounting_a_worktree_clone::making_a_clone_of_a_worktree_with_zfs::add_route_decline::Answered;
use crate::making_and_mounting_a_worktree_clone::making_a_clone_of_a_worktree_with_zfs::add_route_gate::RouteFacts;
use crate::running_the_real_git_program::the_repository_locations_and_worktree_command_plans_of_one_command::worktree_command_facts::AddPlan;
use crate::waits_logs_names_and_checksums_used_everywhere::the_hooks_off_arguments_and_the_request_and_reply_of_one_git_run::transaction_git_request_and_reply_types::GitContext;

use super::add_route_report::TheZfsAttempt;

/// One route run,
/// with its gathered inputs and the function that runs it.
pub(super) struct RunTheChosenRoute<'lifetime> {
    pub(super) route: &'lifetime RouteFacts,
    pub(super) plan: &'lifetime AddPlan,
    pub(super) context: &'lifetime GitContext,
    pub(super) real_git: &'lifetime Path,
    pub(super) arguments: &'lifetime [OsString],
    pub(super) overlay: &'lifetime [(OsString, OsString)],
    pub(super) run: for<'run> fn(
        &'run RouteFacts,
        &'run AddPlan,
        &'run GitContext,
        &'run Path,
        &'run [OsString],
        &'run [(OsString, OsString)],
    ) -> Result<Answered<Vec<String>>, StepRefusal>,
}

impl TheZfsAttempt for RunTheChosenRoute<'_> {
    fn attempt(self) -> Result<Answered<Vec<String>>, StepRefusal> {
        return (self.run)(
            self.route,
            self.plan,
            self.context,
            self.real_git,
            self.arguments,
            self.overlay,
        );
    }
}

/// What:
///  Keep the managed registration's lock exclusive to the clone route.
/// Why:
///  Only an add that will create or resume a clone needs this lock.
///  Checking before a decline prevented ordinary Git from taking the user's own lock.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// if (personLockWord(args)) throw new Error("the clone needs its own lock");
/// ```
pub(super) fn require_the_managed_lock(arguments: &[OsString]) -> Result<(), StepRefusal> {
    use crate::making_and_mounting_a_worktree_clone::making_a_clone_of_a_worktree_with_zfs::add_git_words::person_lock_word;

    if let Some(word) = person_lock_word(arguments) {
        return Err(StepRefusal::refused(format!(
            "the add names `{}`, and the ZFS clone route takes the managed lock itself. Ways forward: run the add again without `--lock`, `--reason` or `--checkout`",
            word.to_string_lossy()
        )));
    }
    return Ok(());
}
