//! What:
//!  The abort and skip carve-out of the linked-worktree-only policy:
//!  a form that ends the operation waiting for its conflicts is decided by the work it would discard,
//!  in the main worktree as in a linked one.
//! Why:
//!  The block stood inside the check until that file reached the linter's line limit,
//!  and it is one decision with one set of effects,
//!  so it reads better in the file that names it.
//!  The check still owns the order:
//!  an exempt repository is answered first,
//!  and this carve-out answers before any status of the worktree is read.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // const outcome = decideTheAbortCarveOut(facts, command, identity, seen);
//! ```

/// The linked-worktree rule core.
use crate::rules_about_what_a_command_may_do::rules_about_where_a_command_may_run::the_guarded_commands::GuardedCommand;
use crate::rules_about_what_a_command_may_do::rules_about_where_a_command_may_run::rule_linked_worktree_only::LINKED_WORKTREE_REQUIRED_CODE;
/// The verdict of the operation a form ends,
///  and the question that reads it.
use crate::saving_copies_of_what_a_command_would_throw_away::keeping_the_copies_and_audit_of_discarded_work::abort_discard_guard::{
    AbortVerdict,
    judge_abort_discard,
};
/// The second measurement an allowed abort owes just before Git starts.
use crate::saving_copies_of_what_a_command_would_throw_away::keeping_the_copies_and_audit_of_discarded_work::abort_recheck::{
    AbortRecheckPlan,
    SecondLook,
    plan_the_second_look,
};
/// The record of every decision.
use crate::saving_copies_of_what_a_command_would_throw_away::keeping_the_copies_and_audit_of_discarded_work::discard_audit_record::AuditOutcome;
use crate::saving_copies_of_what_a_command_would_throw_away::keeping_the_copies_and_audit_of_discarded_work::discard_audit::record_audit;
/// The engine's findings and outcomes.
use crate::running_every_check_in_order::running_the_policies_at_one_point_and_deciding_the_outcome::running_policies_in_order::PolicyOutcome;
/// Two of the three endings every check shares.
use crate::running_every_check_in_order::the_built_in_policies::the_answers_a_policy_gives::{
    clean,
    rejected,
};
/// The facts interface every check asks.
use crate::reading_what_a_commit_would_save::the_facts_a_policy_asks_and_the_work_a_command_would_throw_away::the_facts_a_repository_reads::RepositoryFacts;
/// The identity the audit record is written under.
use crate::running_the_real_git_program::the_repository_locations_and_worktree_command_plans_of_one_command::worktree_identity::WorktreeIdentity;
/// `OsString` is owned operating-system text of raw bytes (sibling `String` must be UTF-8).
use std::ffi::OsString;

/// What:
///  What the check does with a form that ends an operation,
///  or nothing when the form ends none and the usual rules decide it.
///  `&mut dyn RepositoryFacts` lends any facts provider for writing.
/// Why:
///  Every answer of the carve-out needs its own effect:
///  Git's own refusal,
///  the command exactly as Git runs it,
///  a second look just before Git starts,
///  or a refusal that names what it would discard,
///  and the check then returns this answer instead of reading a status.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function decideTheAbortCarveOut(facts, command, identity, seen): PolicyOutcome | undefined;
/// ```
pub(crate) fn decide_the_abort_carve_out(
    facts: &mut dyn RepositoryFacts,
    command: GuardedCommand,
    identity: &WorktreeIdentity,
    seen: &[OsString],
) -> Option<PolicyOutcome> {
    // `match` picks the one answer the operation's own state gives; `return None` is "the usual rules decide".
    match judge_abort_discard(facts, command) {
        // The word ends no operation this policy knows, so nothing here speaks and the check reads the form itself.
        AbortVerdict::NotApplicable => return None,
        AbortVerdict::LeftToGit => {
            // The command discards nothing this policy knows of, so it runs, and the line says the guard left it alone.
            record_audit(identity, command, AuditOutcome::Allowed, seen, None);
            return Some(clean());
        }
        AbortVerdict::Allowed => {
            // The operation's own state is all there is, so the command runs as Git runs it; one more measurement is
            //  owed just before Git starts, because an edit that lands in between would go with the abort unseen.
            plan_the_second_look(AbortRecheckPlan {
                context: facts.transaction_context(),
                command,
                identity: identity.clone(),
                seen: seen.to_vec(),
                look: SecondLook::Abort,
            });
            record_audit(identity, command, AuditOutcome::Allowed, seen, None);
            return Some(clean());
        }
        AbortVerdict::Refused(message) => {
            record_audit(identity, command, AuditOutcome::Rejected, seen, None);
            return Some(rejected(LINKED_WORKTREE_REQUIRED_CODE, message));
        }
    }
}
