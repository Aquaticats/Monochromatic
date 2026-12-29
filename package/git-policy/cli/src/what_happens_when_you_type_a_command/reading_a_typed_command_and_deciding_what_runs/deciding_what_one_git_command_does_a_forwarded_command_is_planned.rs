//! What:
//!  The plan of an invocation that is not a management command,
//!  once the real Git is known:
//!  the overlay every child of the invocation is given,
//!  the announced queries,
//!  the facts the shipped checks are built on,
//!  and the wrapped command's own lifecycle.
//! Why:
//!  The file that decides what one typed command does reads this plan once real Git is resolved,
//!  and this plan reads no part of the loop that runs the command's steps,
//!  so the two stand in separate files and neither names the other back.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // const action = planWithRealGit(args, environment, realGit, globalClean, layout, start);
//! ```

use crate::rules_about_what_a_command_may_do::rules_about_where_a_command_may_run::rule_require_root::{
    RequireRootDecision,
    decide_require_root,
};
use crate::what_happens_when_you_type_a_command::reading_a_typed_command_and_deciding_what_runs::the_decision_one_command_ends_in::{
    Action,
    with_leading_notice,
};
use crate::running_the_real_git_program::the_git_repository_and_worktree_one_command_works_on::announced_query::{
    WRAPPER_VERSION,
    announced_query,
    announcement,
};
use crate::waits_logs_names_and_checksums_used_everywhere::environment_variables_for_git_children::environment_variables_for_git_children::{
    environment_value,
    invocation_overlay,
};
use crate::running_the_real_git_program::the_git_repository_and_worktree_one_command_works_on::effective_target::default_allowed_worktree_dirs;
/// Import the sibling modules the decision combines.
use crate::what_happens_when_you_type_a_command::reading_a_typed_command_and_deciding_what_runs::entry_forward_action_planning::forward_action;
use crate::what_happens_when_you_type_a_command::reading_a_typed_command_and_deciding_what_runs::entry_push_stacking_and_lfs_upload::stack_if_push;
use crate::understanding_the_git_command_you_typed::what_each_git_command_accepts::global_arguments::{
    GlobalLayout,
    GlobalOutcome,
};
use crate::extra_working_folders_for_one_project::filling_one_worktree_from_the_whole_source_and_reading_the_worktrees_already_there::worktree_operands::operands_after_options;
use crate::understanding_the_git_command_you_typed::what_each_git_command_accepts::worktree_add_arguments::{
    copy_add_operands,
    copy_start_directory,
};
/// The command Git will run,
/// and where that command acts.
use crate::rules_about_what_a_command_may_do::rules_about_where_a_command_may_run::guarded_forwarded_command::GuardedForwarded;
/// The linter the executable gives the Markdown policy.
/// The shipped checks and their constructor.
use crate::running_every_check_in_order::the_list_of_checks_every_commit_runs::the_list_of_shipped_checks::{
    ShippedChecks,
    guarded_forwarded,
    shipped_checks,
};
/// A forwarded command starts with no candidate content.
use crate::running_every_check_in_order::running_the_policies_at_one_point_and_deciding_the_outcome::content_offered_to_policies::LifecycleContent;
use crate::names_kept_from_the_earlier_release::the_provider_that_asks_real_git_for_a_repository_fact::repository_facts_git_provider::{
    GitFacts,
    git_facts,
};
/// The variable that names the forbidden-strings rules list.
use crate::reading_what_a_commit_would_save::scanning_those_bytes_for_forbidden_strings::which_rules_files_the_scanner_loads::RULES_VARIABLE;
use crate::reading_what_a_commit_would_save::the_facts_a_policy_asks_and_the_work_a_command_would_throw_away::the_facts_a_repository_reads::RepositoryFacts;
/// The lifecycle of the wrapped command this plan runs.
use crate::what_happens_when_you_type_a_command::reading_a_typed_command_and_deciding_what_runs::deciding_what_a_wrapped_command_does::run_wrapped_command;
/// The dry-run probe of a push and what the forced-push policy needs from it.
use crate::pushing_after_a_commit_and_pushing_by_hand::working_out_what_a_typed_push_would_send::what_a_dry_run_push_would_send::probe_manual_push_and_destination;
use crate::running_every_check_in_order::the_built_in_policies::forced_push_probe_answer::{
    ProbedRefs,
    PushProbeFailure,
};
use crate::running_every_check_in_order::the_built_in_policies::policy_forced_push::PushProbeResult;
use crate::starting_our_own_push_and_clearing_the_locks_before_it::running_one_push_at_a_time::PushGit;
/// The shape every ending of that lifecycle answers with.
use crate::what_happens_when_you_type_a_command::reading_a_typed_command_and_deciding_what_runs::deciding_what_a_wrapped_command_does_the_endings::WrappedOutcome;
use crate::extra_working_folders_for_one_project::reading_the_wrapper_words_out_of_one_invocation::wrapper_invocation::{
    StrippedInvocation,
    strip_wrapper_controls,
};
/// What:
///  `OsString` is owned operating-system text of raw OS bytes,
///  and its sibling `String` is the one that must be UTF-8.
/// Why:
///   Arguments and environment values are never decoded.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // process.argv and process.env, but byte-preserving.
/// ```
use std::ffi::OsString;
/// `Path`/`PathBuf` are borrowed/owned filesystem paths of raw OS bytes.
use std::path::PathBuf;

/// What:
///  Ask the manual-push probe what destination refs the typed push would touch.
///  `&PushGit`,
///  `&[OsString]` and `&[OsString]` borrow the probe's own arguments.
/// Why:
///  The forced-push policy folder never uses the push folder;
///  the lifecycle passes this probe to the checks so the policy asks through a value it holds.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function realPushProbe(git: PushGit, prefix: string[], region: string[]): PushProbeResult {
///   try {
///     const probed = probeManualPushAndDestination(git, prefix, region);
///     return { kind: 'refs', refs: { targets: probed.targets } };
///   } catch (error) {
///     return { kind: 'failure', failure: error.refusal ? { kind: 'git-refused' } : { kind: 'unreadable', message: error.message } };
///   }
/// }
/// ```
fn real_push_probe(
    git: &PushGit,
    global_prefix: &[OsString],
    post_subcommand: &[OsString],
) -> PushProbeResult {
    return match probe_manual_push_and_destination(git, global_prefix, post_subcommand) {
        Ok(probed) => PushProbeResult::Refs(ProbedRefs {
            targets: probed.targets,
        }),
        Err(error) if error.refusal.is_some() => {
            PushProbeResult::Failed(PushProbeFailure::GitRefused)
        }
        Err(error) => PushProbeResult::Failed(PushProbeFailure::Unreadable(error.message)),
    };
}

/// What:
///  Remember the repository and worktree that a direct removal named before the audit read the folder.
/// Why:
///  An audit can finish after another command removed both names.
///  Keep only an observation.
///  Every destructive step must get its own removal plan from a fresh reading.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// if (directRemoval && registered) return [commonDirectory, worktreePath];
/// ```
#[cfg(unix)]
fn removal_seen_before_the_audit(
    invocation: &StrippedInvocation,
    checks: &mut ShippedChecks<GitFacts>,
) -> Option<(PathBuf, PathBuf)> {
    // Read the identity using the same provider as the subsequent checks.
    use crate::reading_what_a_commit_would_save::the_facts_a_policy_asks_and_the_work_a_command_would_throw_away::the_facts_a_repository_reads::RepositoryFacts;
    // Only a worktree in this same repository can witness a concurrent removal.
    use crate::running_the_real_git_program::the_repository_locations_and_worktree_command_plans_of_one_command::repository_location::RepositoryLocation;
    // A remembered plan supplies only the name of the target.
    use crate::running_the_real_git_program::the_repository_locations_and_worktree_command_plans_of_one_command::worktree_command_facts::RemovePlan;
    // The shared repository directory identifies every linked worktree.
    use crate::running_the_real_git_program::the_repository_locations_and_worktree_command_plans_of_one_command::worktree_identity::common_directory;
    // The same reader handles both the observation and the fresh plan.
    use crate::what_happens_when_you_type_a_command::reading_a_typed_command_and_deciding_what_runs::entry_forward_action_planning_the_worktree_plans::plan_worktree_remove;
    // Borrow the common directory while looking up the worktree.
    use std::path::Path;

    let index: usize = invocation.layout.prefix_len;
    let words: &[OsString] = invocation.arguments.as_slice();
    if invocation.controls.skip_worktree_copy
        || invocation.layout.outcome != GlobalOutcome::Command
        || words.get(index)?.as_encoded_bytes() != b"worktree"
        || words.get(index + 1)?.as_encoded_bytes() != b"remove"
    {
        return None;
    }
    let location: RepositoryLocation = checks.facts.location().ok()?;
    let common: &Path = common_directory(&location.identity)?;
    let seen: RemovePlan =
        plan_worktree_remove(words, index, Some(common), checks.start_directory.path())?;
    return Some((common.to_path_buf(), seen.target));
}

/// What:
///  The caller's home directory from the environment,
///  if it names one.
///       `Option<PathBuf>` is "an owned path or nothing".
/// Why:
///   The tool caches exempt from linked-worktree enforcement live under the home directory;
///  it comes from the injected environment,
///  never from a fixed path.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const home = environment.HOME === undefined || environment.HOME === '' ? undefined : environment.HOME;
/// ```
fn home_directory(environment: &[(OsString, OsString)]) -> Option<PathBuf> {
    // `if let Some(home) = ... && cond` runs only when the variable is set and not empty.
    if let Some(home) = environment_value(environment, "HOME")
        && !home.is_empty()
    {
        // `Some(...)` is the "present" case; `PathBuf::from` turns the text into a path.
        return Some(PathBuf::from(home));
    }
    // `None` is the "absent" case.
    return None;
}

/// Join one relative destination operand under the directory the command starts in.
fn destination_under(
    current: &std::path::Path,
    operands: &[&OsString],
) -> Option<PathBuf> {
    let first = operands.first()?;
    return Some(current.join(first.as_os_str()));
}

/// What:
///  Plan an invocation that is not a management command,
///  once the real Git is known.
///  `&GlobalLayout` borrows where the subcommand starts in the cleaned arguments.
/// Why:
///  `plan_invocation` adds the notice of a recorded fallback to whatever action this returns,
///  so every ending of the planning (a forward,
///  a stop,
///  a refusal) carries it without repeating it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function planWithRealGit(args: string[], environment: [string, string][], realGit: string, globalClean: string[], layout: GlobalLayout): Action;
/// ```
pub(super) fn plan_with_real_git(
    arguments: &[OsString],
    environment: &[(OsString, OsString)],
    real_git: PathBuf,
    global_clean: Vec<OsString>,
    layout: &GlobalLayout,
    start: &crate::understanding_the_git_command_you_typed::the_control_words_policy_names_and_process_start_directory::start_directory::StartDirectory,
) -> Action {
    // What: Every Git and git-lfs child of this invocation gets the overlay, which tells it never to ask a person for a
    //  credential, so a missing login fails at once instead of opening a desktop dialog nobody can answer.
    // Why:  The push itself, its LFS upload and the upload plan's questions all start from this one list, so no start added
    //  later on this route can miss the rule. It is the same for every command: the owner's answer of 2026-11-19 is that
    //  no command this wrapper runs or forwards asks for a username, a password or a key passphrase.
    let overlay: Vec<(OsString, OsString)> = invocation_overlay(environment, real_git.as_path());
    // What: Top-level `--version`, `-v`, `--help` and `-h` run Git as a child and add the announcement.
    // Why:  The layout is already known here, so every other invocation pays one enum comparison;
    //       the other queries keep the exact process replacement below.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const query = announcedQuery(args, layout); if (query) return { kind: 'forward-announced', ... };
    // ```
    if let Some(query) = announced_query(global_clean.as_slice(), layout) {
        return Action::ForwardAnnounced {
            announcement: announcement(query, WRAPPER_VERSION, real_git.as_path()),
            real_git,
            arguments: global_clean,
            overlay,
            stderr: String::new(),
        };
    }
    // What: an unfinished ZFS add the command meets is settled before any Git query of this command starts,
    //  so no Git command runs against a slot whose `.git` is the clone's copied administration.
    // Why:  The directory Git starts in and a direct add's destination are read from the words here,
    //  and the records are read without starting Git.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const start = copyStartDirectory(prefix, cwd); const addDest = directAddDestination(args, layout, start);
    // const lines = recoverUnfinishedAdds(realGit, overlay, start, addDest);
    // ```
    let command_start: Option<PathBuf> = match start.path() {
        Some(current) => copy_start_directory(&global_clean[..layout.prefix_len], current),
        None => None,
    };
    let direct_add_destination: Option<PathBuf> = if layout.outcome == GlobalOutcome::Command
        && global_clean[layout.prefix_len].as_encoded_bytes() == b"worktree"
        && matches!(
            global_clean.get(layout.prefix_len + 1),
            Some(word) if word.as_encoded_bytes() == b"add"
        ) {
        match (
            copy_add_operands(&global_clean[layout.prefix_len + 2..]),
            command_start.as_ref(),
        ) {
            (Some(operands), Some(current)) => destination_under(current, operands.as_slice()),
            _missing => None,
        }
    } else {
        None
    };
    let direct_removal_destination: Option<PathBuf> = if layout.outcome == GlobalOutcome::Command
        && global_clean[layout.prefix_len].as_encoded_bytes() == b"worktree"
        && matches!(
            global_clean.get(layout.prefix_len + 1),
            Some(word) if word.as_encoded_bytes() == b"remove"
        ) {
        let operands: Vec<&std::ffi::OsString> =
            operands_after_options(&global_clean[layout.prefix_len + 2..]);
        match (operands.first(), command_start.as_ref()) {
            (Some(first), Some(current)) => Some(current.join(first)),
            _missing => None,
        }
    } else {
        None
    };
    // What: whether the typed subcommand is `worktree`, with whatever action follows it.
    // Why:  Only such a command prints a line about an unfinished add of another worktree; every other command asks the
    //  commit service and says nothing.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const aWorktreeCommand = layout.outcome === 'command' && args[layout.prefixLen] === 'worktree';
    // ```
    let a_worktree_command: bool = layout.outcome == GlobalOutcome::Command
        && global_clean[layout.prefix_len].as_encoded_bytes() == b"worktree";
    // A worktree listing is read-only and is never stopped by a folder refusal.
    let a_worktree_list: bool = a_worktree_command
        && matches!(
            global_clean.get(layout.prefix_len + 1),
            Some(word) if word.as_encoded_bytes() == b"list"
        );
    // Explicit repository and worktree paths can name another slot even when the shell is in main.
    // Git resolves relative selections after applying the complete sequence of -C arguments.
    let mut explicit_targets = Vec::new();
    if let (Some(original), Some(directory)) = (start.path(), command_start.as_ref()) {
        let selected = crate::running_the_real_git_program::the_git_repository_and_worktree_one_command_works_on::repository_selection::from_global_options(
            original,
            &global_clean[..layout.prefix_len],
        );
        for (option, variable) in [("--git-dir", "GIT_DIR"), ("--work-tree", "GIT_WORK_TREE")] {
            let mut value = environment_value(environment, variable);
            for [key, path] in selected.as_chunks::<2>().0 {
                if key == option {
                    value = Some(path.clone());
                    break;
                }
            }
            if let Some(path) = value
                && !path.is_empty()
            {
                explicit_targets.push(directory.join(path));
            }
        }
    }
    let recovery =
        match crate::the_background_commit_helper::running_the_steps_of_one_zfs_add_one_after_another::unfinished_add_recovery::recover_unfinished_adds_before_a_command(
            real_git.as_path(),
            overlay.as_slice(),
            command_start.as_deref(),
            start.path(),
            &explicit_targets,
            direct_add_destination.as_deref(),
            direct_removal_destination.as_deref(),
            a_worktree_command,
            a_worktree_list,
        ) {
            Ok(report) => report,
            Err(reason) => {
                return Action::Exit {
                    code: crate::converting_the_main_checkout::subvolume_command::REFUSED_EXIT_CODE,
                    stdout: String::new(),
                    stderr: format!("monochromatic-git-policy-cli: {reason}\n"),
                };
            }
        };
    if recovery.typed_removal_removed_the_slot {
        return Action::Exit {
            code: 0,
            stdout: String::new(),
            stderr: recovery.lines.concat(),
        };
    }
    let recovery_notice: Option<String> = if recovery.lines.is_empty() {
        None
    } else {
        Some(recovery.lines.concat())
    };
    let stripped: StrippedInvocation = strip_wrapper_controls(arguments);
    // The global options before the subcommand select the repository for every fact query.
    let facts: GitFacts = git_facts(
        real_git.as_path(),
        &stripped.arguments[..stripped.layout.prefix_len],
        overlay.as_slice(),
    );
    // `mut` lets the lifecycle cache facts and state what content policies can read.
    let mut checks: ShippedChecks<GitFacts> = shipped_checks(
        facts,
        // `.clone()` copies the stripped arguments for the rule cores.
        stripped.arguments.clone(),
        LifecycleContent::None,
        default_allowed_worktree_dirs(
            environment,
            // `.as_deref()` lends the optional owned path as an optional borrowed one.
            home_directory(environment).as_deref(),
        ),
        start,
    );
    // The forbidden-strings rules variable is read from this invocation's environment.
    checks.scanner_settings.rules_variable = environment_value(environment, RULES_VARIABLE);
    // The forced-push policy asks this probe for the destination refs instead of reading the push folder itself.
    checks.push_probe = Some(real_push_probe);
    // What: Every repository fact this invocation asks is asked where the command Git will run acts.
    // Why: A bare `!git` whose caller's words carry `-C <another worktree>`, `--git-dir` or `--work-tree` runs that
    //  Git on that other worktree or repository (`git.c:401` to `git.c:402`), and the guard and the slot refusals
    //  judged the worktree of the shell that started them instead: a reset of a dirty main checkout passed from a
    //  clean linked worktree while the direct spelling was refused, and a slot removal read the records of the
    //  wrong repository (the alpha.50 review's M1).
    //  The guard is asked once here, so the policy pass reads the same answer from `checks.forwarded`.
    checks.environment = environment.to_vec();
    let guarded: GuardedForwarded = guarded_forwarded(&mut checks);
    if let Some(globals) = guarded.globals_that_place_the_command.as_deref() {
        checks.facts = git_facts(real_git.as_path(), globals, overlay.as_slice());
    }
    #[cfg(unix)]
    let seen_before_the_audit: Option<(PathBuf, PathBuf)> =
        removal_seen_before_the_audit(&stripped, &mut checks);
    // `match` picks by variant and binds the fields each ending carries.
    match run_wrapped_command(&stripped, environment, &mut checks) {
        // `arguments: forwarded` binds the field under a new name.
        WrappedOutcome::Forward {
            arguments: forwarded,
            stderr,
        } => {
            // The opt-out, Git's other query forms (`--exec-path` and so on), and the commands that need no repository
            // (`version`, `help`, `init`, `clone`, user-level `config`) never settle a copy.
            let copy_bypassed: bool = stripped.controls.skip_worktree_copy
                || stripped.layout.outcome != GlobalOutcome::Command
                || decide_require_root(forwarded.as_slice(), &[])
                    != RequireRootDecision::NeedsRepositoryRoot;
            let action: Action = forward_action(
                real_git,
                forwarded,
                overlay,
                stderr,
                #[cfg(unix)]
                seen_before_the_audit,
                copy_bypassed,
                &mut checks,
            );
            let action_with_notice: Action =
                with_leading_notice(action, recovery_notice.as_deref());
            let repository_location = checks.facts.location().ok();
            return stack_if_push(
                action_with_notice,
                environment,
                checks.push_destination.clone(),
                start,
                repository_location,
            );
        }
        WrappedOutcome::Exit {
            code,
            stderr,
        } => {
            return with_leading_notice(
                Action::Exit {
                    code,
                    // `String::new()` is empty owned text: wrapped commands report on standard error.
                    stdout: String::new(),
                    stderr,
                },
                recovery_notice.as_deref(),
            );
        }
    }
}
