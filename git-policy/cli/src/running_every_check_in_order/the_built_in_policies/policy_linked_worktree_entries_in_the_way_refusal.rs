//! What:
//!  The refusal of a forced discarding form whose paths hold entries no repository holds:
//!  an ignored file the tree it writes tracks,
//!  an untracked file at one of that tree's paths,
//!  and the path a forced `git mv` or `git checkout-index` writes.
//! Why:
//!   The status the guard reads asks for tracked changes only,
//!  so none of these is named by it,
//!  and a forced form replaces every one of them with no copy left anywhere;
//!  the owner's answer for a command that could destroy a person's data is a refusal that names what it would destroy,
//!  with the opt-out that runs it as real Git runs it.
//!  A tree Git cannot read is a failure and never a clean answer,
//!  so the form is left unread rather than allowed.
//!  The questions live here so `policy_linked_worktree.rs` stays within its line bound
//!  (`doc/decision/cli-git-layout-rules-on-with-a-shrinking-allow-list.md`).
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // refuseEntriesAFormWouldWriteOver({ facts, command, tree: { revision: 'topic' }, region })
//! //   => a rejection naming ['b.txt'], or undefined
//! ```

/// The guarded rule core,
/// its two texts,
/// and the tree a form writes.
use crate::rules_about_what_a_command_may_do::rules_about_where_a_command_may_run::the_guarded_commands::GuardedCommand;
use crate::rules_about_what_a_command_may_do::rules_about_where_a_command_may_run::rule_linked_worktree_only::LINKED_WORKTREE_REQUIRED_CODE;
use crate::rules_about_what_a_command_may_do::rules_about_where_a_command_may_run::rule_linked_worktree_entry_messages::{entry_in_the_way_message, untracked_file_message};
use crate::rules_about_what_a_command_may_do::rules_about_where_a_command_may_run::rule_linked_worktree_target_tree::TargetTree;
use crate::rules_about_what_a_command_may_do::rules_about_where_a_command_may_run::rejection_texts_of_the_linked_worktree_rule::ignored_file_message;
/// The prefix,
/// update and quiet reading of a `git read-tree` region.
use crate::understanding_the_git_command_you_typed::what_each_git_command_accepts::command_discard::{
    read_tree_is_quiet,
    read_tree_prefix,
    read_tree_updates_worktree,
};
/// The prefix and quiet reading of a `git checkout-index` region.
use crate::understanding_the_git_command_you_typed::what_each_git_command_accepts::command_discard_written_paths::{
    checkout_index_has_prefix,
    checkout_index_is_quiet,
};
/// The line saying a failed look could not tell what stood outside.
use crate::rules_about_what_a_command_may_do::rules_about_where_a_command_may_run::rule_linked_worktree_outside_overwritten::outside_look_failed_notice;
/// One entry that stood outside the worktree at a written place.
use crate::running_the_real_git_program::what_a_finished_command_hands_back_and_what_a_forward_carries::a_finished_command::StandingOutsideEntry;
/// The record of every decision,
/// and the facts a record may carry.
use crate::saving_copies_of_what_a_command_would_throw_away::keeping_the_copies_and_audit_of_discarded_work::discard_audit_record::AuditOutcome;
use crate::saving_copies_of_what_a_command_would_throw_away::keeping_the_copies_and_audit_of_discarded_work::discard_audit::record_audit_with_facts;
/// The named facts a record of an exemption carries.
use crate::saving_copies_of_what_a_command_would_throw_away::keeping_the_copies_and_audit_of_discarded_work::discard_audit_facts::AuditFact;
/// The engine's findings and outcomes and the rejection every refusal shares.
use crate::running_every_check_in_order::running_the_policies_at_one_point_and_deciding_the_outcome::running_policies_in_order::PolicyOutcome;
use crate::running_every_check_in_order::the_built_in_policies::the_answers_a_policy_gives;
/// The facts interface every check asks.
use crate::reading_what_a_commit_would_save::the_facts_a_policy_asks_and_the_work_a_command_would_throw_away::the_facts_a_repository_reads::RepositoryFacts;
use crate::running_the_real_git_program::the_repository_locations_and_worktree_command_plans_of_one_command::repository_location::RepositoryLocation;
use std::ffi::OsString;

/// What:
///  Everything one question is asked with:
///  the facts,
///  the form,
///  the tree it writes,
///  the tokens after the word the decision was made about,
///  and the place the record of a refusal is written.
///  A `struct` is a record with named fields.
/// Why:
///   The six travel together,
///  and one record keeps the caller from passing them in a different order.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type EntriesInTheWay<'a> = { facts; command; tree: TargetTree | undefined; region; location; seen; notices; outsideWatch };
/// ```
pub(crate) struct EntriesInTheWay<'a> {
    /// The facts every question is asked.
    pub(crate) facts: &'a mut dyn RepositoryFacts,
    /// The guarded form being judged.
    pub(crate) command: GuardedCommand,
    /// The tree the form writes,
    ///  or nothing for a form that writes no tree and names its paths itself.
    pub(crate) tree: Option<&'a TargetTree>,
    /// The tokens after the word the guard decided about.
    pub(crate) region: &'a [OsString],
    /// Where the command runs,
    ///  whose Git directory holds the audit line of a refusal.
    pub(crate) location: &'a RepositoryLocation,
    /// The command as Git will run it.
    pub(crate) seen: &'a [OsString],
    /// The notices the person reads before Git runs.
    pub(crate) notices: &'a mut Vec<String>,
    /// Set to what stood outside the worktree at the places this command writes,
    ///  for the notice after Git runs.
    pub(crate) outside_watch: &'a mut Option<Vec<StandingOutsideEntry>>,
}

/// What:
///  The rejection of a form whose paths hold entries no repository holds,
///  or nothing when every path it writes is free.
/// Why:
///   A refusal is the only answer that leaves the worktree exactly as it was when it prints,
///  and it names the entries and the opt-out that runs the form as real Git runs it.
///  A reading that failed is a failure and never "nothing is in the way".
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function refuseEntriesAFormWouldWriteOver(request): PolicyOutcome | undefined;
/// ```
pub(crate) fn refuse_entries_a_form_would_write_over(
    request: EntriesInTheWay<'_>
) -> Option<PolicyOutcome> {
    return match refuse(request) {
        Ok(outcome) => outcome,
        Err(message) => Some(the_answers_a_policy_gives::fact_unavailable(message)),
    };
}

/// What:
///  The same decision,
///  with a reading that failed told apart from a refusal.
///  `Result<A, B>` is "either success `A` or failure `B`".
/// Why:
///   The two questions a form asks are answered by Git,
///  and a failure there must not be read as an empty answer.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function refuse(request): Result<PolicyOutcome | undefined, string>;
/// ```
fn refuse(request: EntriesInTheWay<'_>) -> Result<Option<PolicyOutcome>, String> {
    // A read-tree under a prefix writes below that directory when `-u` updates the worktree,
    //  and the tree question asks only about the tree's own top-level paths.
    let command: GuardedCommand = request.command;
    let prefixed_read: bool = command == GuardedCommand::ReadTree
        && read_tree_updates_worktree(request.region)
        && read_tree_prefix(request.region).is_some();
    if let Some(written) = request.tree
        && !prefixed_read
    {
        let shared: Vec<String> = request.facts.ignored_files_the_tree_tracks(
            written.revision.as_deref(),
            written.form,
            None,
        )?;
        if !shared.is_empty() {
            let message: String = ignored_file_message(
                request.command,
                written.revision.as_deref(),
                shared.as_slice(),
            );
            return Ok(Some(reject(
                request.location,
                request.command,
                request.seen,
                "ignoredAndTracked",
                &shared,
                message,
            )));
        }
        let untracked: Vec<String> = request
            .facts
            .untracked_files_the_tree_writes(written.revision.as_deref(), written.form)?;
        if !untracked.is_empty() {
            let message: String = untracked_file_message(
                request.command,
                written.revision.as_deref(),
                untracked.as_slice(),
            );
            return Ok(Some(reject(
                request.location,
                request.command,
                request.seen,
                "untrackedInTheWay",
                &untracked,
                message,
            )));
        }
    }
    if matches!(
        request.command,
        GuardedCommand::Move | GuardedCommand::CheckoutIndex
    ) || prefixed_read
    {
        let entries: Vec<String> = request
            .facts
            .entries_those_forms_write_over(request.command, request.region)?;
        if !entries.is_empty() {
            let message: String = entry_in_the_way_message(request.command, entries.as_slice());
            return Ok(Some(reject(
                request.location,
                request.command,
                request.seen,
                "entriesInTheWay",
                &entries,
                message,
            )));
        }
    }
    // An outside place never stops a prefixed checkout-index or read-tree:
    //  the command runs, and the notice after Git names what it overwrote.
    //  What stands there is recorded now, before Git can change it.
    let watches_outside: bool = prefixed_read
        || (command == GuardedCommand::CheckoutIndex && checkout_index_has_prefix(request.region));
    let quiet: bool = match request.command {
        GuardedCommand::CheckoutIndex => checkout_index_is_quiet(request.region),
        GuardedCommand::ReadTree => read_tree_is_quiet(request.region),
        _ => false,
    };
    if watches_outside && !quiet {
        match request
            .facts
            .outside_entries_a_form_would_write_over(request.command, request.region)
        {
            Ok(standing) if !standing.is_empty() => {
                *request.outside_watch = Some(standing);
            }
            Ok(_) => {}
            Err(reason) => {
                request
                    .notices
                    .push(outside_look_failed_notice(reason.as_str()));
            }
        }
    }
    return Ok(None);
}

/// What:
///  One refusal of a form,
///  recorded with the entries that caused it and answered with its text.
/// Why:
///   Every refusal leaves one audit line naming what the form would have taken,
///  and the line is written before Git runs,
///  so the refusal of the work an index mark or a submodule hides leaves the same line.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function reject(location, command, seen, fact, entries, message): PolicyOutcome;
/// ```
pub(crate) fn reject(
    location: &RepositoryLocation,
    command: GuardedCommand,
    seen: &[OsString],
    fact: &'static str,
    entries: &[String],
    message: String,
) -> PolicyOutcome {
    let why: Vec<AuditFact> = vec![AuditFact::Text(fact, entries.join(" "))];
    record_audit_with_facts(
        &location.identity,
        command,
        AuditOutcome::Rejected,
        seen,
        Some(false),
        why.as_slice(),
    );
    return the_answers_a_policy_gives::rejected(LINKED_WORKTREE_REQUIRED_CODE, message);
}

/// The two questions a forced form asks,
/// its refusal,
/// and the entries that cause one.
#[cfg(test)]
#[path = "policy_linked_worktree_entries_in_the_way_refusal_tests.rs"]
mod tests;
