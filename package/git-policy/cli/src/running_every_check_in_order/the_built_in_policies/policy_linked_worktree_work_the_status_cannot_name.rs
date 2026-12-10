//! What:
//!  The refusal of a form that would write over work this worktree holds and no `git status` names:
//!  a tracked entry whose bytes differ behind an index mark,
//!  and a submodule's own tracked changes that a recursive form would replace.
//! Why:
//!  The policy measures one status,
//!  and that status says nothing about either:
//!  it does not compare the worktree copy of an entry the index marks assume-unchanged or skip-worktree,
//!  and a repository that sets `submodule.<name>.ignore` hides what stands inside a submodule from it.
//!  Both losses are real and both were met by a run,
//!  so the refusal names the work and the opt-out that runs the form as real Git runs it,
//!  exactly as every other refusal of this policy does.
//!  The questions live in a file of their own so `policy_linked_worktree.rs` stays within its line bound
//!  (`doc/decision/cli-git-layout-rules-on-with-a-shrinking-allow-list.md`).
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // refuseWorkTheStatusCannotName({ facts, command, region, location, seen })
//! //   => a rejection naming ['f.txt'], or undefined
//! ```

/// The guarded rule core,
///  which names the form in the sentence.
use crate::rules_about_what_a_command_may_do::rules_about_where_a_command_may_run::the_guarded_commands::GuardedCommand;
/// The two sentences of this refusal.
use crate::reading_what_a_commit_would_save::the_facts_a_policy_asks_and_the_work_a_command_would_throw_away::rule_linked_worktree_marks_messages::{
    changes_behind_a_mark_message,
    submodule_work_message,
};
/// Whether a form moves each submodule's worktree,
///  and where that answer came from.
use crate::rules_about_what_a_command_may_do::rules_about_where_a_command_may_run::rule_submodules_a_form_recurses_into::{
    RecursionIntoSubmodules,
    recursion_into_submodules,
};
/// Which index marks a form writes over.
use crate::rules_about_what_a_command_may_do::rules_about_where_a_command_may_run::rule_worktree_the_marks_the_index_hides::{
    MarksTheFormWritesOver,
    marks_the_form_writes_over,
};
/// The engine's findings and outcomes,
///  and the refusal every one of this policy's rejections shares.
use crate::running_every_check_in_order::running_every_check_in_order::running_the_policies_at_one_point_and_deciding_the_outcome::running_policies_in_order::PolicyOutcome;
/// The one refusal of this policy,
///  which records the line and answers with the code every other refusal uses.
use crate::running_every_check_in_order::the_built_in_policies::policy_linked_worktree_entries_in_the_way_refusal::reject;
use crate::running_every_check_in_order::the_built_in_policies::the_answers_a_policy_gives;
/// The facts interface every check asks,
///  and the shapes the two questions answer with.
use crate::reading_what_a_commit_would_save::the_facts_a_policy_asks_and_the_work_a_command_would_throw_away::the_facts_a_repository_reads::RepositoryFacts;
use crate::running_the_real_git_program::the_repository_locations_and_worktree_command_plans_of_one_command::repository_location::RepositoryLocation;
/// The shape of one submodule's own changes.
use crate::reading_what_a_commit_would_save::the_facts_a_policy_asks_and_the_work_a_command_would_throw_away::the_facts_a_repository_reads::{
    SubmoduleWork,
    WorkNoStatusNames,
};
use std::ffi::OsString;

/// What:
///  Everything the two questions are asked with.
///  A `struct` is a record with named fields.
/// Why:
///   The five travel together,
///  and one record keeps the caller from passing them in a different order.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type WorkTheStatusCannotName<'a> = { facts; command; region; location; seen };
/// ```
pub(crate) struct WorkTheStatusCannotName<'a> {
    /// The facts every question is asked.
    pub(crate) facts: &'a mut dyn RepositoryFacts,
    /// The guarded form being judged.
    pub(crate) command: GuardedCommand,
    /// The tokens after the word the guard decided about,
    ///  which are the form's own grammar.
    pub(crate) region: &'a [OsString],
    /// Where the command runs,
    ///  whose Git directory holds the audit line of a refusal.
    pub(crate) location: &'a RepositoryLocation,
    /// The command as Git will run it.
    pub(crate) seen: &'a [OsString],
}

/// What:
///  The rejection of a form that would write over work no status names,
///  or nothing when the worktree holds none of it at a path the form writes.
/// Why:
///   A reading that failed is a failure and never "nothing is hidden",
///  and a submodule this program cannot ask is never read as clean.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function refuseWorkTheStatusCannotName(request): PolicyOutcome | undefined;
/// ```
pub(crate) fn refuse_work_the_status_cannot_name(
    request: WorkTheStatusCannotName<'_>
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
///   Both questions are answered by Git,
///  and a failure there must not be read as an empty answer.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function refuse(request): Result<PolicyOutcome | undefined, string>;
/// ```
fn refuse(request: WorkTheStatusCannotName<'_>) -> Result<Option<PolicyOutcome>, String> {
    let marks: MarksTheFormWritesOver = marks_the_form_writes_over(request.command, request.region);
    let writes_a_mark: bool = marks.assume_unchanged || marks.skip_worktree;
    let asked: RecursionIntoSubmodules = recursion_into_submodules(request.command, request.region);
    let may_recurse: bool = !matches!(
        asked,
        RecursionIntoSubmodules::NotThisForm | RecursionIntoSubmodules::Offered
    );
    // A form that writes no marked entry and reaches no submodule asks Git nothing at all.
    if !writes_a_mark && !may_recurse {
        return Ok(None);
    }
    let work: WorkNoStatusNames = request.facts.index_work_no_status_names(marks)?;
    let named: Vec<String> = work
        .hidden
        .assume_unchanged
        .iter()
        .chain(work.hidden.skip_worktree.iter())
        .cloned()
        .collect();
    if !named.is_empty() {
        let message: String =
            changes_behind_a_mark_message(request.command, marks, named.as_slice());
        return Ok(Some(reject(
            request.location,
            request.command,
            request.seen,
            "hiddenByAMark",
            named.as_slice(),
            message,
        )));
    }
    if !may_recurse || work.submodules.is_empty() {
        return Ok(None);
    }
    // A region that named no option leaves the recursion to the configuration, which Git honours.
    if matches!(asked, RecursionIntoSubmodules::Silent)
        && !request.facts.submodule_recursion_is_on()?
    {
        return Ok(None);
    }
    let holding: Vec<SubmoduleWork> = request
        .facts
        .submodules_holding_changes(work.submodules.as_slice())?;
    if holding.is_empty() {
        return Ok(None);
    }
    let message: String = submodule_work_message(request.command, holding.as_slice());
    let recorded: Vec<String> = audit_entries(holding.as_slice());
    return Ok(Some(reject(
        request.location,
        request.command,
        request.seen,
        "submoduleWork",
        recorded.as_slice(),
        message,
    )));
}

/// What:
///  Each submodule as the refusal's audit line names it:
///  its path and the paths its own status listed,
///  one record per submodule so the line stays one JSON value.
/// Why:
///   A reader of the audit line has to see which submodule the form would have written,
///  and the work inside it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function auditEntries(holding: SubmoduleWork[]): string[];
/// ```
fn audit_entries(holding: &[SubmoduleWork]) -> Vec<String> {
    let mut entries: Vec<String> = Vec::<String>::with_capacity(holding.len());
    for held in holding {
        entries.push(format!("{}: {}", held.path, held.changes.join(" ")));
    }
    return entries;
}

/// The two questions whose answers one form's refusal names,
///  and the controls that drive them with a scripted provider.
#[cfg(test)]
#[path = "policy_linked_worktree_work_the_status_cannot_name_tests.rs"]
mod tests;
