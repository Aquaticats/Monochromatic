//! What:
//!  The optional `forced-push` policy:
//!  a push that asks Git to force `main` on a remote is refused.
//! Why:
//!  The owner decided on 2026-12-16 that only a forced push to `main` is blocked,
//!  with a `--no-enforce-*` opt-out
//!  (`doc/decision/the-git-wrapper-refuses-a-forced-push-to-main.md`).
//!  A push with no force spelling returns before any Git start;
//!  a force spelling asks the manual-push probe what refs Git would update,
//!  so every spelling Git accepts (`-f`,
//!  `+main`,
//!  `--mirror`,
//!  a bare push under any `push.default`,
//!  `remote.<name>.push` and an upstream branch) lands on the same ref names Git itself resolves.
//!  Where the wrapper cannot tell,
//!  rule `BKU` lets the push run and prints one notice.
//! Gotcha:
//!  A push already up to date still counts as forcing when the command asks to force `main`:
//!  the incident this policy answers had `main` up to date,
//!  so the spelling itself is refused.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! checkForcedPush(facts, effectiveWord, region, environment, start, notices);
//! ```

/// Import the question whether the environment names another store for references or objects.
/// What:
///  A function of this package;
///  it reads three variables of Git's.
/// Why:
///  The checked-out branch of a moved ref store is Git's to say.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { environmentNamesAnotherStore } from './whether-the-refs-or-objects-are-kept-elsewhere';
/// ```
use crate::reading_what_git_saved_on_disk::reading_saved_commits_and_files::whether_the_refs_or_objects_are_kept_elsewhere::environment_names_another_store;
/// Import the context every Git start of the wrapper is made with.
/// What:
///  `GitContext` holds the real Git's path,
///  the overlay of settings and the global options.
/// Why:
///  The branch is Git's to say when the environment moves the ref store.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import type { GitContext } from './transaction-git-request-and-reply-types';
/// ```
use crate::waits_logs_names_and_checksums_used_everywhere::the_hooks_off_arguments_and_the_request_and_reply_of_one_git_run::transaction_git_request_and_reply_types::GitContext;
/// Import the one-start Git question.
/// What:
///  `probe` runs Git once with the caller's context and returns whatever it answered.
/// Why:
///  The branch is Git's to say when the environment moves the ref store.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { probe } from './capture-invocation-git-questions';
/// ```
use crate::a_hidden_copy_of_git_data_for_preparing_commits::the_hidden_second_git_folder::capture_invocation_git_questions::probe;
use crate::reading_what_a_commit_would_save::the_facts_a_policy_asks_and_the_work_a_command_would_throw_away::the_facts_a_repository_reads::RepositoryFacts;
use crate::running_every_check_in_order::running_the_policies_at_one_point_and_deciding_the_outcome::running_policies_in_order::PolicyOutcome;
use crate::running_every_check_in_order::the_built_in_policies::forced_push_probe_answer::{
    ProbedRefs,
    PushProbeFailure,
};
use crate::running_every_check_in_order::the_built_in_policies::forced_push_region::{
    PushIntent,
    configured_push_intent,
    push_intent,
    push_repository,
    targets_the_protected_branch,
};
use crate::running_every_check_in_order::the_built_in_policies::policy_forced_push_messages::{
    forced_push_message,
    unchecked_push_message,
    unreadable_configuration_message,
};
use crate::running_every_check_in_order::the_built_in_policies::the_answers_a_policy_gives::{
    clean,
    rejected,
};
use crate::running_the_real_git_program::reading_every_git_setting_once_and_looking_them_up::config_snapshot::read_config_snapshot;
use crate::running_the_real_git_program::the_git_repository_and_worktree_one_command_works_on::repository_selection::{
    from_global_options,
    repository_variables_for,
    without_repository_selection,
};
use crate::running_the_real_git_program::the_repository_locations_and_worktree_command_plans_of_one_command::worktree_identity::{
    WorktreeIdentity,
    common_directory,
    worktree_root,
};
use crate::starting_our_own_push_and_clearing_the_locks_before_it::running_one_push_at_a_time::PushGit;
use crate::waits_logs_names_and_checksums_used_everywhere::environment_variables_for_git_children::environment_variables_for_git_children::environment_with_overlay;
use crate::waits_logs_names_and_checksums_used_everywhere::opening_only_a_plain_file_and_keeping_the_exact_bytes_of_a_path::plain_file::read_plain_text;
use std::ffi::{
    OsString,
};
use std::path::{
    Path,
    PathBuf,
};

/// The finding code of a push refused for forcing `main`.
pub(crate) const FORCED_PUSH_CODE: &str = "forces-main";

/// What:
///  A dry-run probe of the typed push,
///  supplied by the lifecycle that can read the push folder.
///  `&[OsString]` borrows the global prefix and the arguments after the subcommand.
/// Why:
///  The policy folder never uses the push folder;
///  passing the probe in keeps the two folders from using each other in a loop.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type PushProbe = (git: PushGit, prefix: string[], region: string[]) => { kind: 'refs'; refs: ProbedRefs } | { kind: 'failure'; failure: PushProbeFailure };
/// ```
pub(crate) type PushProbe = fn(&PushGit, &[OsString], &[OsString]) -> PushProbeResult;

/// What:
///  What one probe call answered.
/// Why:
///  The refs and the failure are separate so the check matches one value.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type PushProbeResult = { kind: 'refs'; refs: ProbedRefs } | { kind: 'failure'; failure: PushProbeFailure };
/// ```
#[derive(Clone, Debug, Eq, PartialEq)]
pub(crate) enum PushProbeResult {
    /// The dry run reported these destination refs.
    Refs(ProbedRefs),
    /// The dry run gave no refs.
    Failed(PushProbeFailure),
}

/// Where the push runs,
///  from the location Git already answered:
///  the worktree root,
///  the common directory of a bare repository,
///  or the directory the caller started in.
fn push_directory(
    identity: &WorktreeIdentity,
    start_directory: Option<&Path>,
) -> Result<PathBuf, String> {
    if let Some(root) = worktree_root(identity) {
        return Ok(root.to_path_buf());
    }
    if let Some(common) = common_directory(identity) {
        return Ok(common.to_path_buf());
    }
    return match start_directory {
        Some(directory) => Ok(directory.to_path_buf()),
        None => Err(String::from(
            "the working directory could not be read: the caller named none",
        )),
    };
}

/// The checked-out branch of this worktree,
///  read from its `HEAD` file in process so a bare push costs no Git start,
/// unless the environment names another store.
fn current_branch(
    identity: &WorktreeIdentity,
    context: &GitContext,
    cwd: &Path,
) -> Option<String> {
    // Under a variable that moves the ref store the file is not the `HEAD` Git reads, so Git answers. `probe` runs Git
    //  once; `.ok()?` turns a failed start into "no branch", as an unreadable file is.
    if environment_names_another_store() {
        let answer = probe(context, cwd, &["symbolic-ref", "--quiet", "HEAD"]).ok()?;
        let reference: String = String::from_utf8(answer.stdout).ok()?;
        let name: &str = reference.trim().strip_prefix("refs/heads/")?;
        return Some(name.to_owned());
    }
    let git_dir: &Path = match identity {
        WorktreeIdentity::MainWorktree {
            git_dir,
            ..
        }
        | WorktreeIdentity::LinkedWorktree {
            git_dir,
            ..
        }
        | WorktreeIdentity::BareRepository {
            git_dir,
            ..
        } => git_dir.as_path(),
        WorktreeIdentity::OutsideWorktree => return None,
    };
    let head: String = read_plain_text(git_dir.join("HEAD").as_path()).ok()?;
    let name: &str = head.trim().strip_prefix("ref: refs/heads/")?;
    return Some(name.to_owned());
}

/// The forced-push check over `facts`,
///  with the probe handed in so controls cover every answer.
pub(crate) fn check_forced_push_with_probe<F>(
    facts: &mut dyn RepositoryFacts,
    effective_word: &[u8],
    region: &[OsString],
    environment: &[(OsString, OsString)],
    start_directory: Option<&Path>,
    notices: &mut Vec<String>,
    mut probe: F,
) -> PolicyOutcome
where
    F: FnMut(&PushGit, &[OsString], &[OsString]) -> PushProbeResult,
{
    if effective_word != b"push" {
        return clean();
    }
    let mut intent: PushIntent = push_intent(region);
    if intent == PushIntent::NotForce {
        return clean();
    }
    let location = match facts.location() {
        Ok(found) => found,
        Err(reason) => {
            notices.push(unchecked_push_message(reason.as_str()));
            return clean();
        }
    };
    let cwd: PathBuf = match push_directory(&location.identity, start_directory) {
        Ok(found) => found,
        Err(reason) => {
            notices.push(unchecked_push_message(reason.as_str()));
            return clean();
        }
    };
    let mut context = facts.transaction_context();
    let original_prefix: Vec<OsString> = context.global_prefix.clone();
    let starting: &Path = start_directory.unwrap_or(cwd.as_path());
    let mut probe_prefix: Vec<OsString> = without_repository_selection(original_prefix.as_slice());
    probe_prefix.extend(from_global_options(starting, original_prefix.as_slice()));
    let base_environment = environment_with_overlay(environment, context.overlay.as_slice());
    let repository_variables = repository_variables_for(
        &location.identity,
        original_prefix.as_slice(),
        base_environment.as_slice(),
    );
    context.global_prefix = probe_prefix;
    context.overlay =
        environment_with_overlay(context.overlay.as_slice(), repository_variables.as_slice());
    if intent == PushIntent::BareNeedsConfigurationCheck {
        let Some(snapshot) = read_config_snapshot(&context, cwd.as_path()) else {
            notices.push(unreadable_configuration_message());
            return clean();
        };
        intent = configured_push_intent(
            &snapshot,
            push_repository(region).as_deref(),
            current_branch(&location.identity, &context, cwd.as_path()).as_deref(),
        );
        if intent == PushIntent::NotForce {
            return clean();
        }
    }
    let git: PushGit = PushGit {
        real_git: context.real_git,
        cwd,
        environment: environment_with_overlay(environment, context.overlay.as_slice()),
        lfs: false,
    };
    let refs: ProbedRefs = match probe(&git, context.global_prefix.as_slice(), region) {
        PushProbeResult::Refs(found) => found,
        PushProbeResult::Failed(PushProbeFailure::GitRefused) => {
            // Git itself refuses this push in the dry run, so the real command will refuse it too.
            return clean();
        }
        PushProbeResult::Failed(PushProbeFailure::Unreadable(reason)) => {
            notices.push(unchecked_push_message(reason.as_str()));
            return clean();
        }
    };
    let blocked: bool = match intent {
        PushIntent::Force => targets_the_protected_branch(refs.targets.as_slice()),
        PushIntent::NotForce | PushIntent::BareNeedsConfigurationCheck => false,
    };
    if blocked {
        return rejected(FORCED_PUSH_CODE, forced_push_message());
    }
    return clean();
}

/// The shipped forced-push check.
pub(crate) fn check_forced_push(
    facts: &mut dyn RepositoryFacts,
    effective_word: &[u8],
    region: &[OsString],
    environment: &[(OsString, OsString)],
    start_directory: Option<&Path>,
    notices: &mut Vec<String>,
    probe: Option<PushProbe>,
) -> PolicyOutcome {
    let Some(passed_probe) = probe else {
        notices.push(unchecked_push_message(
            "the manual-push probe was not passed to this command",
        ));
        return clean();
    };
    return check_forced_push_with_probe(
        facts,
        effective_word,
        region,
        environment,
        start_directory,
        notices,
        passed_probe,
    );
}

/// The check over scripted facts and probes.
#[cfg(test)]
#[path = "policy_forced_push_tests.rs"]
mod tests;
