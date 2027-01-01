//! What:
//!  The fixed argument transforms of a forwarded command,
//!  in their fixed order:
//!       atomic push,
//!  commit-only,
//!  status hints off,
//!  ignored files kept,
//!  then the one force an interactive clean runs with when its menu would offer a nested repository.
//! Why:
//!  These are not policies:
//!  they have no severity and cannot be configured.
//!  They add `--atomic` to `git push`,
//!  `-o` to `git commit`,
//!  `-c advice.statusHints=false`
//!      before `git status`,
//!  `--no-overwrite-ignore` to a `git checkout` or `git switch`
//!      that changes files,
//!  and `--no-force -f` to an interactive `git clean` whose menu would offer a nested Git repository,
//!  and the commit-only transform can reject a commit.
//!  The decisions belong to the pure rule cores;
//!  this module runs them in order and fetches the two repository facts commit-only may ask for.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // const { args, events, complete } = await applyFixedTransforms({ args, rawArgs, sequence });
//! ```

/// What:
///  `use` brings names from sibling files into this file;
///  `super::` means "the parent module",
///  where every sibling file of this crate is declared.
/// Why:
///   Each transform is one rule core;
///  the facts interface answers what a core asks.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { atomicPush } from '../rule/atomic-push.ts';
/// ```
use crate::understanding_the_git_command_you_typed::reading_options_the_way_git_does::command_options_types::OptionError;
use crate::rules_about_what_a_command_may_do::rules_that_add_flags_to_a_command::adding_words_to_a_command_line::ArgumentRewrite;
use crate::rules_about_what_a_command_may_do::rules_that_add_flags_to_a_command::rule_push_all_or_nothing::atomic_push;
use crate::reading_what_a_commit_would_save::the_facts_a_policy_asks_and_the_work_a_command_would_throw_away::rule_clean_interactive_nested_repositories::{
    CapDecision,
    keep_nested_repositories_out_of_an_interactive_menu,
};
use crate::rules_about_what_a_command_may_do::rules_about_where_a_command_may_run::rule_keep_ignored_files::keep_ignored_files;
use crate::rules_about_what_a_command_may_do::rules_that_add_flags_to_a_command::rule_status_hints::status_hints_off;
use crate::waits_logs_names_and_checksums_used_everywhere::lines_printed_for_the_person::how_many_paths_a_message_names::SHARED_PATHS_NAMED;
use crate::rules_about_what_a_command_may_do::rules_about_what_a_commit_may_contain::rule_commit_only_what_was_named::{
    CommitOnlyDecision,
    decide_commit_only,
    resolve_index_state,
    resolve_sequencer_state,
    violation_code_text,
};
use crate::waits_logs_names_and_checksums_used_everywhere::why_the_engine_failed_and_where_a_policy_runs::messages_as_json_lines::EngineFailureCode;
use crate::running_every_check_in_order::the_repository_facts_the_transforms_and_the_events_of_a_check::policy_events_kinds::PolicyEvent;
use crate::reading_what_a_commit_would_save::the_facts_a_policy_asks_and_the_work_a_command_would_throw_away::the_facts_a_repository_reads::RepositoryFacts;
/// The target a command runs in and the tool caches that exempt it.
use crate::running_the_real_git_program::the_git_repository_and_worktree_one_command_works_on::effective_target::{
    AllowedWorktreeDirs,
    EffectiveTarget,
    ToolCacheDirectory,
    classify_effective_target,
};
/// The worktree root for the folder chromapm is asked about.
use crate::running_the_real_git_program::the_repository_locations_and_worktree_command_plans_of_one_command::worktree_identity::worktree_root;
/// What:
///  `OsString` is owned operating-system text of raw bytes.
///  Sibling the reader might expect:
///  `String`,
///  which must be valid UTF-8.
/// Why:
///   Arguments are forwarded with their exact bytes.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // string, but byte-preserving.
/// ```
use std::ffi::OsString;

/// What:
///  The identifier of the commit-only transform in its events.
///  `&str` is borrowed text baked into the program.
/// Why:
///   A fixed-transform rejection names its transform where a finding names its policy.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const COMMIT_ONLY_CORE = 'commit-only';
/// ```
pub const COMMIT_ONLY_CORE: &str = "commit-only";

/// What:
///  What the transform stage produced.
///  A `struct` is a record with named fields;
///       `Vec<T>` is an owned list;
///  `bool` is true or false.
///  `#[derive(...)]` asks the compiler to generate cloning,
///  debug printing and `==`.
/// Why:
///   The caller forwards `arguments` only when no event blocks and `complete` is true.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type TransformResult = { args: string[]; events: PolicyEvent[]; complete: boolean; notices: string[] };
/// ```
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct TransformResult {
    /// The arguments to forward;
    ///  the stage's input when a transform rejected or failed.
    pub arguments: Vec<OsString>,
    /// Nothing,
    ///  one rejection,
    ///  or one engine failure.
    pub events: Vec<PolicyEvent>,
    /// False when a transform could not decide.
    pub complete: bool,
    /// What the person reads before Git runs,
    ///  one sentence per thing a transform kept or changed.
    pub notices: Vec<String>,
}

/// What:
///  The result of a transform that could not read a fact.
///  `&[OsString]` borrows the stage's input;
///  `String` is the owned explanation.
/// Why:
///   A transform that cannot decide stops the command with an engine failure.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// return { args, events: [createEngineFailureEvent({ code: 'core-incomplete', message })], complete: false };
/// ```
fn incomplete(
    arguments: &[OsString],
    message: String,
) -> TransformResult {
    return TransformResult {
        // `.to_vec()` copies the borrowed list into an owned one.
        arguments: arguments.to_vec(),
        // `vec![...]` is a macro building an owned list from literal items.
        events: vec![PolicyEvent::EngineFailure {
            code: EngineFailureCode::CoreIncomplete,
            hint: crate::running_every_check_in_order::the_repository_facts_the_transforms_and_the_events_of_a_check::policy_events_kinds::EngineFailureHint::OfCode,
            message,
            // `None` is the "absent" case of `Option`.
            trigger: None,
            policy: None,
            path: None,
        }],
        complete: false,
        notices: Vec::<String>::new(),
    };
}

/// What:
///  Ask for the repository fact a commit-only decision still needs,
///  and finish the decision.
///  `&mut dyn RepositoryFacts` lends "any facts provider" for writing;
///       `Result<A, B>` is "either success `A` or failure `B`".
/// Why:
///   Most commits are decided from their arguments;
///  only a pathless commit asks
///       whether an operation awaits its conclusion or whether the index is dirty.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// async function settleCommitOnly(decision, args, facts): Promise<CommitOnlyDecision>; // throws
/// ```
fn settle_commit_only(
    decision: CommitOnlyDecision,
    arguments: &[OsString],
    facts: &mut dyn RepositoryFacts,
) -> Result<CommitOnlyDecision, String> {
    // `match` picks one arm per variant; `other` binds every decision that needs no fact.
    match decision {
        CommitOnlyDecision::NeedsSequencerState => {
            // A trailing `?` returns the failure to our caller, or unwraps the state.
            return Ok(resolve_sequencer_state(facts.sequencer_state()?));
        }
        CommitOnlyDecision::NeedsIndexState(pending) => {
            // `&pending` lends the pending insertion read-only.
            return Ok(resolve_index_state(
                arguments,
                &pending,
                facts.index_vs_head()?,
            ));
        }
        other => return Ok(other),
    }
}

/// What:
///  Run the commit-only transform.
///  `bool` says whether `--no-enforce-only` was given.
/// Why:
///   The hatch skips the transform entirely;
///  its token is already gone from the arguments.
///  A region Git itself refuses is left to Git.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// async function commitOnlyStage(args, escaped, facts): Promise<TransformResult>;
/// ```
fn commit_only_stage(
    arguments: &[OsString],
    escaped: bool,
    facts: &mut dyn RepositoryFacts,
) -> TransformResult {
    let unchanged: TransformResult = TransformResult {
        arguments: arguments.to_vec(),
        // `Vec::<PolicyEvent>::new()` is an empty owned list.
        events: Vec::<PolicyEvent>::new(),
        complete: true,
        notices: Vec::<String>::new(),
    };
    if escaped {
        return unchanged;
    }
    // `&[]` is an empty flag list: wrapper controls were removed before this point.
    let decided: Result<CommitOnlyDecision, OptionError> = decide_commit_only(arguments, &[]);
    // `let Ok(x) = ... else { ... };` unwraps the decision or returns for a refused region.
    let Ok(first) = decided else {
        return unchanged;
    };
    let settled: CommitOnlyDecision = match settle_commit_only(first, arguments, facts) {
        Ok(decision) => decision,
        Err(message) => return incomplete(arguments, message),
    };
    match settled {
        CommitOnlyDecision::Unchanged => return unchanged,
        CommitOnlyDecision::Rewritten(rewritten) => {
            return TransformResult {
                arguments: rewritten,
                events: Vec::<PolicyEvent>::new(),
                complete: true,
                notices: Vec::<String>::new(),
            };
        }
        CommitOnlyDecision::Rejected(violation) => {
            return TransformResult {
                arguments: arguments.to_vec(),
                events: vec![PolicyEvent::CoreFinding {
                    core_id: COMMIT_ONLY_CORE,
                    code: violation_code_text(violation.code),
                    message: violation.message,
                }],
                complete: true,
                notices: Vec::<String>::new(),
            };
        }
        // A finished decision never asks again; one that did is refused, not guessed.
        CommitOnlyDecision::NeedsSequencerState | CommitOnlyDecision::NeedsIndexState(_) => {
            return incomplete(
                arguments,
                String::from(
                    "monochromatic-git-policy-cli: the commit-only transform asked for a second repository fact \
                     and cannot decide.",
                ),
            );
        }
    }
}

/// What:
///  Apply the four transforms in order.
///  `&[OsString]` borrows the arguments,
///  already free of wrapper controls.
/// Why:
///   The order is the incumbent's:
///  atomic push,
///  commit-only,
///  status hints,
///  then ignored files kept,
///  which reads a region Git's own reading already knows and adds one token the caller's own options still override.
///  A rejection or failure of commit-only ends the stage with the stage's input unchanged.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// async function applyFixedTransforms({ args, rawArgs, sequence }): Promise<FixedTransformResult>;
/// ```
pub(crate) fn apply_fixed_transforms(
    arguments: &[OsString],
    commit_only_escaped: bool,
    worktree_escaped: bool,
    linked_worktree_policy_on: bool,
    allowed_worktree_dirs: &mut AllowedWorktreeDirs,
    facts: &mut dyn RepositoryFacts,
) -> TransformResult {
    // `match` unpacks the rewrite; a region Git refuses (`Err`) is left as it is.
    let after_push: Vec<OsString> = match atomic_push(arguments, &[]) {
        Ok(ArgumentRewrite::Rewritten(rewritten)) => rewritten,
        Ok(ArgumentRewrite::Unchanged) | Err(_) => arguments.to_vec(),
    };
    // `.as_slice()` lends the owned list as a borrowed view.
    let commit: TransformResult =
        commit_only_stage(after_push.as_slice(), commit_only_escaped, facts);
    if !commit.complete || !commit.events.is_empty() {
        return TransformResult {
            arguments: arguments.to_vec(),
            events: commit.events,
            complete: commit.complete,
            notices: Vec::<String>::new(),
        };
    }
    let after_status: Vec<OsString> = match status_hints_off(commit.arguments.as_slice()) {
        ArgumentRewrite::Rewritten(rewritten) => rewritten,
        ArgumentRewrite::Unchanged => commit.arguments,
    };
    let after_ignored: Vec<OsString> = match keep_ignored_files(after_status.as_slice()) {
        ArgumentRewrite::Rewritten(rewritten) => rewritten,
        ArgumentRewrite::Unchanged => after_status,
    };
    // An interactive clean cannot be asked what it will delete, so a nested repository it would offer is kept out of the
    //  menu by one force, unless the person asked for the worktree enforcement to be skipped.
    let mut notices: Vec<String> = Vec::<String>::new();
    if worktree_escaped {
        return TransformResult {
            arguments: after_ignored,
            events: Vec::<PolicyEvent>::new(),
            complete: true,
            notices,
        };
    }
    return match keep_nested_repositories_out_of_an_interactive_menu(
        after_ignored.as_slice(),
        facts,
    ) {
        CapDecision::Unchanged => TransformResult {
            arguments: after_ignored,
            events: Vec::<PolicyEvent>::new(),
            complete: true,
            notices,
        },
        CapDecision::Capped {
            arguments: capped,
            repositories,
        } => {
            let names_and_logs: bool = linked_worktree_policy_on
                && !repository_is_exempt_from_worktree_policy(facts, allowed_worktree_dirs);
            notices.push(kept_out_of_an_interactive_menu_notice(
                repositories.as_slice(),
                names_and_logs,
            ));
            TransformResult {
                arguments: capped,
                events: Vec::<PolicyEvent>::new(),
                complete: true,
                notices,
            }
        }
        CapDecision::Stopped {
            message,
        } => incomplete(after_ignored.as_slice(), message),
    };
}

/// What:
///  Whether the worktree policy exempts this repository from its guarded forms.
/// Why:
///  An exempt repository is one no worktree policy reads,
///  so a forced clean in it neither names a nested repository nor logs its branch tips.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function repositoryIsExemptFromWorktreePolicy(facts, allowedDirs): boolean;
/// ```
fn repository_is_exempt_from_worktree_policy(
    facts: &mut dyn RepositoryFacts,
    allowed_worktree_dirs: &mut AllowedWorktreeDirs,
) -> bool {
    let Ok(location) = facts.location() else {
        return false;
    };
    let allowed: &[ToolCacheDirectory] = match worktree_root(&location.identity) {
        Some(folder) => match allowed_worktree_dirs.for_folder(folder) {
            Some(found) => found,
            None => return false,
        },
        None => &[],
    };
    return classify_effective_target(&location.identity, allowed) == EffectiveTarget::Allowlisted;
}

/// What:
///  The sentence for an interactive clean that runs with one force so its menu offers no nested repository.
/// Why:
///  The menu is answered after Git starts,
///  so the wrapper cannot ask the person before Git deletes;
///  the repository stays where it is,
///  the menu offers exactly what the clean deletes;
///  the person is told which repository that is,
///  and what the same clean without `-i` does.
///  Where the worktree policy runs and does not exempt the repository,
///  that clean deletes it,
///  names it on standard error,
///  and logs its path and branch tips;
///  where the policy is off or exempts the repository,
///  the clean deletes it with no name and no nested-repository log.
///  Quitting the menu deletes nothing,
///  because the repository never left the worktree.
///  Nothing is written to the audit for this,
///  because the line already names the command the person typed.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function keptOutOfAnInteractiveMenuNotice(repositories: Buffer[], namesAndLogs: boolean): string;
/// ```
pub fn kept_out_of_an_interactive_menu_notice(
    repositories: &[Vec<u8>],
    names_and_logs: bool,
) -> String {
    let mut named: Vec<String> = Vec::<String>::new();
    for path in repositories.iter().take(SHARED_PATHS_NAMED) {
        named.push(String::from_utf8_lossy(path).into_owned());
    }
    let mut listed: String = named.join(", ");
    if repositories.len() > SHARED_PATHS_NAMED {
        listed.push_str(format!(", and {} more", repositories.len() - SHARED_PATHS_NAMED).as_str());
    }
    let one: bool = repositories.len() == 1;
    // One repository reads in the singular and several in the plural, in every clause a pronoun reaches.
    let what: &str = if one {
        "the Git repository"
    } else {
        "the Git repositories"
    };
    let subject: &str = if one { "it" } else { "they" };
    let object: &str = if one { "it" } else { "them" };
    let owned: &str = if one { "its" } else { "their" };
    let stays: &str = if one { "stays" } else { "stay" };
    let is: &str = if one { "is" } else { "are" };
    let after_delete: String = if names_and_logs {
        format!(
            "the wrapper names {object} on standard error before Git runs and logs {owned} path and branch tips"
        )
    } else {
        String::from(
            "the worktree policy does not guard this repository, so the wrapper names nothing on standard error and logs nothing",
        )
    };
    return format!(
        "monochromatic-git-policy-cli: this interactive clean would offer {what} {listed} and everything inside it, and a menu \
         is answered after Git starts. So the clean runs with one force instead: {what} {stays} where {subject} {is}, and the \
         menu offers nothing of {object}. The rest of the clean runs as typed. Run the same clean without `-i` and Git deletes \
         {object}; {after_delete}. To keep {object}, stop here and move {object} out first.\n"
    );
}

/// Order,
///  rejection and failure controls stay out of the release executable.
#[cfg(test)]
#[path = "fixed_changes_to_a_command_tests.rs"]
mod tests;
