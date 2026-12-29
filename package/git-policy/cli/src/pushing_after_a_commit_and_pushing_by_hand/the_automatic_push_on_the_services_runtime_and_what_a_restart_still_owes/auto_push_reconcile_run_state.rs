//! What:
//!  The state one reconcile run carries from its first attempt to the merge push it waits for.
//! Why:
//!  The run's step reads the state in one file and the refusal of a foreign branch reads it in another,
//!  and a single state record in its own file keeps both from using each other.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! type Reconciling = { git: PushGit; plan: Reconcile; rejected: PushAttempt; previous: string; attempt: number; refusedAgainst?: [string, PushAttempt]; waiting?: WaitingForTheMergePush };
//! ```

/// Import what one run integrates.
use crate::pushing_after_a_commit_and_pushing_by_hand::pushing_what_the_commit_service_saved::auto_push_reconcile_plan::Reconcile;
/// Import the merge a handed-up push publishes.
use super::auto_push_waiting_for_the_merge_push::WaitingForTheMergePush;
/// Import the coordinator's Git.
use crate::starting_our_own_push_and_clearing_the_locks_before_it::running_one_push_at_a_time::PushGit;
/// Import the attempt a push ended in.
use crate::running_the_real_git_program::running_a_push_and_stopping_it_when_it_stalls::one_push_attempt_and_its_failure::PushAttempt;

/// What:
///  One reconcile run,
///  from its first attempt to the merge push it waits for.
/// Why:
///   A step carries its state by value,
///   so the run keeps every fact its next step reads:
///   the Git context,
///   the plan,
///   the attempt that was rejected,
///   the attempt now in flight,
///   the text of the last push,
///   the remote tip a refusal was kept against,
///   and the merge a handed-up push is publishing.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// class Reconciling {
///   constructor(git, plan, rejected) {}
///   async step(): Promise<ReconcileStep> {}
///   async answer(pushed: PushAttempt): Promise<ReconcileStep> {}
/// }
/// ```
pub(crate) struct Reconciling {
    /// The coordinator's Git,
    /// which every query and every merge below starts.
    pub(crate) git: PushGit,
    /// What the run integrates and how it words itself.
    pub(crate) plan: Reconcile,
    /// The awaited settle a fast-forward of the branch hands to the merge folder,
    /// which the caller that runs this push supplies.
    pub(crate) settle_failed_merge_on_a_task:
        crate::combining_two_versions_of_the_same_file::the_record_and_the_words_of_a_merge_in_isolation::merge_isolation_recovery_record::SettleAFailedMergeOnATask,
    /// The push that was rejected,
    /// which stands as it was when the run does not reconcile.
    pub(crate) rejected: PushAttempt,
    /// The attempt now in flight,
    /// counting from one.
    pub(crate) attempt: u32,
    /// The text of the last push,
    /// which the words of a stop repeat.
    pub(crate) previous: String,
    /// The remote tip a merge was refused against,
    /// with the refusal it got:
    /// a remote that still shows that tip did not move,
    /// so the refusal was a rule and not a race.
    pub(crate) refused_against: Option<(String, PushAttempt)>,
    /// The merge a handed-up push publishes,
    /// once the run reached it.
    pub(crate) waiting: Option<WaitingForTheMergePush>,
}
