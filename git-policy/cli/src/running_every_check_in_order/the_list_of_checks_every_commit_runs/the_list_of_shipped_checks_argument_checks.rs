//! What:
//!  The shipped policies whose one check reads the command line and the repository facts:
//!  the require-root check and the add-explicit check.
//! Why:
//!  Both combine one pure rule core with the facts interface,
//!  and they stand in their own file so the registry of shipped checks stays within the code-line limit.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // const outcome = checkRequireRoot(facts, args, trigger); const added = checkAddExplicit(facts, args, notices);
//! ```

/// The add-explicit rule core,
///  its question and the measurement it reads.
use crate::rules_about_what_a_command_may_do::rules_that_add_flags_to_a_command::rule_add_names_explicitly::{
    BULK_ADD_CODE,
    StagedSelection,
    add_explicit_question,
    decide_add_explicit,
    pathspec_spellings,
};
/// The require-root rule core.
use crate::rules_about_what_a_command_may_do::rules_about_where_a_command_may_run::rule_require_root::{
    NOT_AT_ROOT_CODE,
    RequireRootDecision,
    RequireRootFacts,
    RequireRootVerdict,
    decide_require_root,
    resolve_require_root,
};
/// The engine's check interface,
///  findings and outcomes.
use crate::running_every_check_in_order::running_the_policies_at_one_point_and_deciding_the_outcome::running_policies_in_order::PolicyOutcome;
/// The lifecycle points.
use crate::waits_logs_names_and_checksums_used_everywhere::why_the_engine_failed_and_where_a_policy_runs::points_at_which_policies_run::Trigger;
/// The three answers the checks of this folder give,
/// which the checks below share.
use crate::running_every_check_in_order::the_built_in_policies::the_answers_a_policy_gives::{
    clean,
    fact_unavailable,
    rejected,
};
/// The facts interface every check asks.
use crate::reading_what_a_commit_would_save::the_facts_a_policy_asks_and_the_work_a_command_would_throw_away::the_facts_a_repository_reads::RepositoryFacts;
/// Where a command runs,
///  and the directory Git works in.
use crate::running_the_real_git_program::the_repository_locations_and_worktree_command_plans_of_one_command::repository_location::{
    RepositoryLocation,
    effective_directory,
};
/// The worktree's top level.
use crate::running_the_real_git_program::the_repository_locations_and_worktree_command_plans_of_one_command::worktree_identity::worktree_root;
/// `OsString` is owned operating-system text of raw bytes.
use std::ffi::OsString;

/// What:
///  The require-root check.
///  `&mut dyn RepositoryFacts` lends "any facts provider" for
///       writing (`dyn` means the concrete type is chosen at run time,
///  like a TS interface value);
///  `&[OsString]` borrows the arguments.
/// Why:
///   A forwarded command is first judged by its arguments,
///  because many commands are exempt.
///  A direct check has no Git command whose exemption could apply.
///  The root
///       and the directory both come from Git's own answer.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// async function checkRequireRoot(facts: RepositoryFacts, args: string[], trigger: PolicyTrigger): Promise<PolicyOutcome>;
/// ```
pub(super) fn check_require_root(
    facts: &mut dyn RepositoryFacts,
    arguments: &[OsString],
    trigger: Trigger,
) -> PolicyOutcome {
    // `&[]` is an empty flag list: wrapper controls were removed before this point.
    if trigger == Trigger::PreForward
        && decide_require_root(arguments, &[]) != RequireRootDecision::NeedsRepositoryRoot
    {
        return clean();
    }
    // `match` unpacks the answer; `Ok`/`Err` are the success/failure variants.
    let location: RepositoryLocation = match facts.location() {
        Ok(found) => found,
        Err(message) => return fact_unavailable(message),
    };
    // `let Some(x) = ... else { ... };` unwraps the top level or returns: no worktree, no root.
    let Some(root) = worktree_root(&location.identity) else {
        return clean();
    };
    let measured: RequireRootFacts = RequireRootFacts {
        effective_directory: effective_directory(root, location.prefix.as_slice()),
        // `Some(x)` is the "present" case; `.to_path_buf()` copies the borrowed path.
        repository_root: Some(root.to_path_buf()),
    };
    // `&measured` lends the measurements read-only.
    match resolve_require_root(&measured) {
        RequireRootVerdict::Pass => return clean(),
        RequireRootVerdict::NotAtRoot(violation) => {
            return rejected(NOT_AT_ROOT_CODE, violation.message);
        }
    }
}

/// What:
///  The add-explicit check.
/// Why:
///   A flag stages every changed path whatever the repository holds,
///  while a pathspec is judged by what Git says it selects,
///  so the question is asked first and the measurement only when one is needed.
///  A measurement that cannot be made lets the command through with one line,
///  because the guard may never stop a command it could not judge.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function checkAddExplicit(facts, args, notices): PolicyOutcome;
/// ```
pub(super) fn check_add_explicit(
    facts: &mut dyn RepositoryFacts,
    arguments: &[OsString],
    notices: &mut Vec<String>,
) -> PolicyOutcome {
    // `let Some(x) = ... else { ... };` unwraps the question or returns when nothing stages in bulk.
    let Some(question) = add_explicit_question(arguments) else {
        return clean();
    };
    let spellings: Vec<OsString> = pathspec_spellings(&question);
    // `Option<StagedSelection>` is "the measurement, or nothing when it could not be made".
    let mut measured: Option<StagedSelection> = None;
    if !spellings.is_empty() {
        // `match` unpacks the answer; `Ok`/`Err` are the success/failure variants.
        match facts.staged_selection(spellings) {
            Ok(selection) => measured = Some(selection),
            Err(reason) => {
                notices.push(format!(
                    "monochromatic-git-policy-cli: could not check whether this git add stages the whole \
                     repository, so the command runs unchanged: {reason}\n"
                ));
            }
        }
    }
    // `.as_ref()` lends the measurement as an optional borrowed one.
    match decide_add_explicit(&question, measured.as_ref()) {
        Some(message) => return rejected(BULK_ADD_CODE, message),
        None => return clean(),
    }
}
