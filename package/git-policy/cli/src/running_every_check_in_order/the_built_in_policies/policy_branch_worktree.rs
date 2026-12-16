//! What:
//!  The branch-worktree-only check:
//!  a new branch starts in its own linked worktree,
//!  not in the current one.
//! Why:
//!  Explicit creation is rejected from the arguments;
//!  a bare name is rejected only when Git would create a branch for it from the one remote that has it,
//!  which is the one fact this check asks.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // checkBranchWorktree(facts, ['switch', 'topic'])
//! ```

/// The rule core and its text.
use crate::rules_about_what_a_command_may_do::rules_about_where_a_command_may_run::rule_branch_worktree_only::{
    BRANCH_CREATION_CODE,
    BranchWorktreeDecision,
    branch_creation_message,
    decide_branch_worktree,
};
use crate::understanding_the_git_command_you_typed::what_each_git_command_accepts::command_branch_create::BranchCreationCommand;
/// The engine's outcome,
///  and the facts interface every check asks.
use crate::running_every_check_in_order::running_the_policies_at_one_point_and_deciding_the_outcome::running_policies_in_order::PolicyOutcome;
/// The three endings every check shares.
use crate::running_every_check_in_order::the_built_in_policies::the_answers_a_policy_gives::{
    clean,
    fact_unavailable,
    rejected,
};
use crate::reading_what_a_commit_would_save::the_facts_a_policy_asks_and_the_work_a_command_would_throw_away::the_facts_a_repository_reads::RepositoryFacts;
/// `OsString` is owned operating-system text of raw bytes.
use std::ffi::OsString;

/// What:
///  The branch-worktree-only check.
/// Why:
///   Explicit creation is rejected from the arguments;
///  a bare name is rejected only
///       when Git would create a branch for it from the one remote that has it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// async function checkBranchWorktree(facts, args): Promise<PolicyOutcome>;
/// ```
pub(crate) fn check_branch_worktree(
    facts: &mut dyn RepositoryFacts,
    arguments: &[OsString],
) -> PolicyOutcome {
    match decide_branch_worktree(arguments) {
        BranchWorktreeDecision::Pass => return clean(),
        BranchWorktreeDecision::Creates(command) => {
            return rejected(BRANCH_CREATION_CODE, branch_creation_message(command, None));
        }
        BranchWorktreeDecision::NeedsStrandedCommitCheck {
            start_point,
        } => {
            // `.as_os_str()` lends the owned start point as a borrowed one.
            match facts.no_branch_or_tag_reaches_commit(start_point.as_os_str()) {
                Err(message) => return fact_unavailable(message),
                Ok(true) => return clean(),
                Ok(false) => {
                    return rejected(
                        BRANCH_CREATION_CODE,
                        branch_creation_message(BranchCreationCommand::Branch, None),
                    );
                }
            }
        }
        BranchWorktreeDecision::NeedsRemoteGuess {
            command,
            target,
        } => {
            // `.as_os_str()` lends the owned name as a borrowed one.
            match facts.remote_guess_creates_branch(target.as_os_str()) {
                Err(message) => return fact_unavailable(message),
                Ok(false) => return clean(),
                Ok(true) => {
                    return rejected(
                        BRANCH_CREATION_CODE,
                        branch_creation_message(command, Some(target.as_os_str())),
                    );
                }
            }
        }
    }
}
