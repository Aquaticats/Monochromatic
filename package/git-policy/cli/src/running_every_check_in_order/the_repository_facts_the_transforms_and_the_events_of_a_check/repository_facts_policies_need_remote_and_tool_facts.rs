//! What:
//!  The real-Git provider's answers for the branch,
//!  the index state,
//!  the dirty worktree,
//!  the stash,
//!  the clean's deleted paths,
//!  and the branch-name questions.
//! Why:
//!  These are the queries whose reading lives in a rule core,
//!  and they stand in their own file so the provider's interface file stays within the code-line limit.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // class GitFacts { headReference(); indexVsHead(); worktreeDirty(scope); repositoryHoldsAStash(); cleanDeletedPaths(args); remoteGuessCreatesBranch(target); noBranchOrTagReachesCommit(revision); }
//! ```

/// The index-versus-head question.
use crate::rules_about_what_a_command_may_do::rules_about_what_a_commit_may_contain::is_the_index_the_same_as_head::{
    IndexVsHead,
    index_query_arguments,
    index_state_from_exit,
};
/// The branch-name questions.
use crate::rules_about_what_a_command_may_do::rules_about_where_a_command_may_run::rule_branch_worktree_only::{
    a_stranded_commit_was_found,
    remote_guess_creates_branch,
    remote_guess_query_arguments,
    stranded_commit_query_arguments,
};
/// The stash question.
use crate::rules_about_what_a_command_may_do::rules_about_where_a_command_may_run::rule_repository_stash::{
    stash_from_output,
    stash_query_arguments,
};
/// The dirty-worktree question.
use crate::rules_about_what_a_command_may_do::rules_about_where_a_command_may_run::does_this_worktree_hold_uncommitted_state::{
    DirtyScope,
    dirty_from_output,
    dirty_query_arguments,
};
/// The clean's deleted-path answer.
use crate::running_the_real_git_program::what_clean_deletes_and_which_config_file_is_read_or_written::command_clean::clean_deleted_paths_from_answer;
/// The real-Git provider these methods belong to.
use crate::names_kept_from_the_earlier_release::the_provider_that_asks_real_git_for_a_repository_fact::repository_facts_git_provider::GitFacts;
/// The captured-query runner and its byte helpers.
use crate::running_the_real_git_program::the_decisions_records_and_answer_of_one_git_step::the_output_a_captured_query_gives::MetadataOutput;
/// `OsStr`/`OsString` are borrowed/owned operating-system text of raw bytes.
use std::ffi::{
    OsStr,
    OsString,
};

/// What:
///  The branch the checkout is on,
///  or nothing for a detached head.
/// Why:
///   The branch worktree policy names the branch its branch creation guards.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// await git(['symbolic-ref', '--quiet', 'HEAD']);
/// ```
pub(crate) fn head_reference(facts: &mut GitFacts) -> Result<Option<String>, String> {
    let mut arguments: Vec<OsString> = facts.global_prefix.clone();
    arguments.push(OsString::from("symbolic-ref"));
    arguments.push(OsString::from("--quiet"));
    arguments.push(OsString::from("HEAD"));
    let output: MetadataOutput = facts.query(arguments, "the checked-out branch")?;
    if !output.success {
        return Ok(None);
    }
    let text: String = String::from_utf8_lossy(output.stdout.as_slice())
        .trim()
        .to_owned();
    if text.is_empty() {
        return Ok(None);
    }
    return Ok(Some(text));
}

/// What:
///  Whether the index equals `HEAD`.
/// Why:
///   The stash and merge decisions judge the staged state from this one answer.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const state = indexStateFromExit((await query(['diff-index', '--cached', '--quiet', 'HEAD'])).code);
/// ```
pub(crate) fn index_vs_head(facts: &mut GitFacts) -> Result<IndexVsHead, String> {
    let arguments: Vec<OsString> = index_query_arguments(facts.global_prefix.as_slice());
    // A trailing `?` returns the failure to our caller, or unwraps the output.
    let output: MetadataOutput = facts.query(arguments, "the index state")?;
    return Ok(index_state_from_exit(output.code));
}

/// What:
///  Whether the worktree holds uncommitted changes in the given scope.
/// Why:
///   A merge or checkout policy asks whether a changed path holds the person's own work.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const dirty = dirtyFromOutput(await query(dirtyQueryArguments(prefix, scope)));
/// ```
pub(crate) fn worktree_dirty(
    facts: &mut GitFacts,
    scope: DirtyScope,
) -> Result<bool, String> {
    let arguments: Vec<OsString> = dirty_query_arguments(facts.global_prefix.as_slice(), scope);
    let output: MetadataOutput = facts.query(arguments, "the worktree status")?;
    if !dirty_from_output(&output)? || scope == DirtyScope::Tracked {
        return dirty_from_output(&output);
    }
    let cleaned: Vec<u8> =
        crate::rules_about_what_a_command_may_do::rules_about_where_a_command_may_run::does_this_worktree_hold_uncommitted_state::without_stale_untracked_folders(
            output.stdout.as_slice(),
            false,
            |query: &[OsString]| {
                let mut words: Vec<OsString> = facts.global_prefix.clone();
                words.extend(query.iter().cloned());
                let answer: Result<MetadataOutput, String> = facts.query(words, "the untracked folders");
                let Ok(found) = answer else {
                    return None;
                };
                if !found.success {
                    return None;
                }
                return Some(
                    crate::rules_about_what_a_command_may_do::rules_about_where_a_command_may_run::does_this_worktree_hold_uncommitted_state::nul_separated_paths(found.stdout.as_slice()),
                );
            },
        );
    return Ok(!cleaned.is_empty());
}

/// What:
///  Whether the repository holds a stash.
/// Why:
///   A policy that creates a stash asks this before its own stash adds one.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const holds = stashFromOutput(await query(stashQueryArguments(prefix)));
/// ```
pub(crate) fn repository_holds_a_stash(facts: &mut GitFacts) -> Result<bool, String> {
    let arguments: Vec<OsString> = stash_query_arguments(facts.global_prefix.as_slice());
    let output: MetadataOutput = facts.query(arguments, "the repository stash")?;
    return stash_from_output(&output);
}

/// What:
///  The paths a dry-run clean would delete.
/// Why:
///   The clean's answer names each path the policy must judge before Git deletes it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const paths = cleanDeletedPathsFromAnswer(await query(arguments));
/// ```
pub(crate) fn clean_deleted_paths(
    facts: &mut GitFacts,
    arguments: Vec<OsString>,
) -> Result<Vec<Vec<u8>>, String> {
    let output: MetadataOutput = facts.query(arguments, "what the clean would delete")?;
    return clean_deleted_paths_from_answer(&output);
}

/// What:
///  Whether a remote branch guess would create a branch at the target.
/// Why:
///   A checkout or switch of a new branch is refused when the guess would create one.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const creates = remoteGuessCreatesBranch(await query(remoteGuessQueryArguments(prefix, target)), target);
/// ```
pub(crate) fn remote_guess_creates_branch_at(
    facts: &mut GitFacts,
    target: &OsStr,
) -> Result<bool, String> {
    let arguments: Vec<OsString> =
        remote_guess_query_arguments(facts.global_prefix.as_slice(), target);
    let output: MetadataOutput = facts.query(arguments, "branch names")?;
    if !output.success {
        return Ok(false);
    }
    // `.as_encoded_bytes()` lends the raw bytes of the branch name.
    return Ok(remote_guess_creates_branch(
        output.stdout.as_slice(),
        target.as_encoded_bytes(),
    ));
}

/// What:
///  Whether no branch or tag reaches the given commit.
/// Why:
///   A forced branch creation asks whether its old commit would become unreachable.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const stranded = aStrandedCommitWasFound(await query(strandedCommitQueryArguments(prefix, revision)));
/// ```
pub(crate) fn no_branch_or_tag_reaches_commit_at(
    facts: &mut GitFacts,
    revision: &OsStr,
) -> Result<bool, String> {
    let arguments: Vec<OsString> =
        stranded_commit_query_arguments(facts.global_prefix.as_slice(), revision);
    let output: MetadataOutput = facts.query(arguments, "a commit no branch or tag reaches")?;
    if !output.success {
        // A revision Git cannot resolve reaches no commit, so the branch creation stays refused.
        return Ok(false);
    }
    return Ok(a_stranded_commit_was_found(output.stdout.as_slice()));
}
