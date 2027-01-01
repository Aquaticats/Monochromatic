//! What:
//!  The preparation a wrapped command gets before its policies run:
//!  the configuration it loads,
//!  the dead transactions recovered first,
//!  the real commit that runs through the commit transaction,
//!  the recovery a read-only command makes,
//!  and whether a push's own words say it is a dry run.
//! Why:
//!   These steps run in the installed wrapper's order,
//!  and each of them answers with the ending that stops the command,
//!  so they stand together in one file and the lifecycle that calls them stays short.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // prepareGuardedCommand / runCommitIfReal / recoverBeforeReadOnly / pushIsDryRun / everyPolicy
//! ```

/// Import the question which directory a worktree's Git directory is a part of.
/// What:
///  A function of this package.
/// Why:
///  The configuration of a ref store stands in the common directory.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { commonDirectory } from './worktree-identity';
/// ```
use crate::running_the_real_git_program::the_repository_locations_and_worktree_command_plans_of_one_command::worktree_identity::common_directory;
/// Import the look for a setting that moves the ref store to a path,
/// and its refusal.
/// What:
///  Two functions of this package.
/// Why:
///  A commit is refused under such a setting.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { movedRefStore, movedRefStoreRefusal } from './the-ref-store-a-setting-moves-to-a-path';
/// ```
use crate::reading_what_git_saved_on_disk::reading_saved_commits_and_files::the_ref_store_a_setting_moves_to_a_path::{
    moved_ref_store,
    moved_ref_store_refusal,
};
/// Import `git add`'s request for what it would stage.
use crate::reading_what_a_commit_would_save::reading_the_bytes_a_commit_would_save::candidates_that_need_a_private_index::CandidateRequest;
/// Import the words of a real commit,
///  and the one reading of them.
use crate::understanding_the_git_command_you_typed::what_each_git_command_accepts::command_commit::{
    CommitRegion,
    parse_commit_region,
};
/// Import the refusal a push's words answer when the table does not know them.
use crate::understanding_the_git_command_you_typed::reading_options_the_way_git_does::command_options_types::OptionError;
/// Import the words of a push,
///  and the one reading of them.
use crate::understanding_the_git_command_you_typed::what_each_git_command_accepts::command_push::{
    PushRegion,
    parse_push_region,
};
/// Import the commit the transaction runs,
///  and the run itself.
use crate::the_commit_command::preparing_a_commit_and_running_the_git_it_needs::commit_command_input::CommitCommand;
use crate::the_commit_command::running_the_commit_command_and_saying_what_the_service_answered::commit_command::run_commit_command;
/// Import the loaded configuration these steps answer with.
use crate::your_settings_for_this_wrapper::the_settings_file_cli_git_config_jsonc::typed_settings::{
    CliGitConfig,
    PolicyConfig,
};
/// Import the read of the worktree's configuration and the event an invalid one raises.
use crate::your_settings_for_this_wrapper::the_settings_file_cli_git_config_jsonc::settings_of_the_worktree_a_command_runs_in::{
    config_invalid_event,
    load_identity_config,
};
/// Import the status a configuration or wrapper failure ends with.
use crate::waits_logs_names_and_checksums_used_everywhere::how_long_the_program_waits_for_git_steps::an_engine_failure_exit_code::ENGINE_FAILURE_EXIT_CODE;
/// Import startup recovery as a command step,
///  which a dead transaction either clears or stops.
use crate::what_happens_when_you_type_a_command::reading_a_typed_command_and_deciding_what_runs::first_step_of_a_command::{
    Gate,
    recover_for_command_for_word,
};
/// Import the settlement of the worktree's held commits,
///  which runs before saved merges are made again.
use crate::what_happens_when_you_type_a_command::reading_a_typed_command_and_deciding_what_runs::wrapped_command_notices_snapshots_and_manual_push_the_held_commits::show_held_commits;
/// Import the ending these steps answer with,
///  and the builder of a stage ending.
use crate::what_happens_when_you_type_a_command::reading_a_typed_command_and_deciding_what_runs::deciding_what_a_wrapped_command_does_the_endings::{
    WrappedOutcome,
    stage_ending,
};
/// Import the policy stage the early home gate runs.
use crate::running_every_check_in_order::running_the_policies_at_one_point_and_deciding_the_outcome::running_policies_in_order::{
    StageRequest,
    StageResult,
    run_policy_stage,
};
/// Import the lifecycle point the gate runs at.
use crate::waits_logs_names_and_checksums_used_everywhere::why_the_engine_failed_and_where_a_policy_runs::points_at_which_policies_run::Trigger;
/// Import the decision which commands need no repository.
use crate::rules_about_what_a_command_may_do::rules_about_where_a_command_may_run::rule_require_root::{
    RequireRootDecision,
    decide_require_root,
};
/// Import the invocation without its wrapper controls,
///  and the command word and region it holds.
use crate::extra_working_folders_for_one_project::reading_the_wrapper_words_out_of_one_invocation::wrapper_invocation::{
    StrippedInvocation,
    command_region,
    command_word,
};
/// Import the shipped checks and the facts provider they ask.
use crate::running_every_check_in_order::the_list_of_checks_every_commit_runs::the_list_of_shipped_checks::ShippedChecks;
use crate::reading_what_a_commit_would_save::the_facts_a_policy_asks_and_the_work_a_command_would_throw_away::the_facts_a_repository_reads::RepositoryFacts;
/// Import what the command offers its content policies.
use crate::running_every_check_in_order::running_the_policies_at_one_point_and_deciding_the_outcome::content_offered_to_policies::LifecycleContent;
/// Import the construction of every shipped policy in registry order.
use crate::running_every_check_in_order::the_list_of_checks_every_commit_runs::one_complete_policy_pass::policies_of_kind;
/// Import the names of the shipped policies.
use crate::understanding_the_git_command_you_typed::the_control_words_policy_names_and_process_start_directory::names_of_the_built_in_policies::PolicyId;
/// Import the repository location Git answered with.
use crate::running_the_real_git_program::the_repository_locations_and_worktree_command_plans_of_one_command::repository_location::RepositoryLocation;
/// Import the status a Git that could not answer ends with.
use crate::rules_about_what_a_command_may_do::checking_the_repository_link::repository_link_answer::EXIT_GIT_FATAL;
/// Import the top level of the worktree a command runs in.
use crate::running_the_real_git_program::the_repository_locations_and_worktree_command_plans_of_one_command::worktree_identity::worktree_root;
/// What:
///  `OsString` is owned operating-system text of raw bytes
///  (the sibling `String` must be valid UTF-8).
/// Why:
///   Arguments and environment values are never decoded.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // string, but byte-preserving.
/// ```
use std::ffi::OsString;

/// What:
///  Whether Git's own option table reads the tokens after `push` as a dry run.
///       `&[OsString]` borrows those tokens,
///  already free of wrapper controls.
/// Why:
///   Only a dry run publishes nothing.
///  A region the table refuses is not known to be a dry run,
///  so it is treated as a real push.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function pushIsDryRun(region: string[]): boolean { try { return parsePushRegion(region).isDryRun; } catch { return false; } }
/// ```
pub(super) fn push_is_dry_run(region: &[OsString]) -> bool {
    // `&[]` is an empty list of wrapper flags: they were removed before this point.
    let parsed: Result<PushRegion, OptionError> = parse_push_region(region, &[]);
    // `match` unpacks the `Result`: `Ok` carries the facts, `Err(_)` ignores the refusal.
    match parsed {
        Ok(found) => return found.dry_run,
        Err(_) => return false,
    }
}

/// What:
///  Every shipped policy in registry order:
///  the built-in ones,
///  then the optional ones.
/// Why:
///   The push gate asks all of them at once,
///  as the installed wrapper does.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const everyPolicy = [...builtInPolicies, ...optionalPolicies];
/// ```
pub(super) fn every_policy() -> Vec<PolicyId> {
    // `mut` allows appending the second kind.
    let mut policies: Vec<PolicyId> = policies_of_kind(false);
    policies.extend(policies_of_kind(true));
    return policies;
}

/// What:
///  Prepare a command that loads configuration:
///  recover dead transactions,
///  read the configuration of the worktree Git reports,
///  and say what a content policy may read.
///  Returns the effective policy settings,
///  or the ending that stops the command.
///       `Result<PolicyConfig, WrappedOutcome>` is "settings,
///  or an ending".
/// Why:
///   The order is the installed wrapper's:
///  dead transactions are recovered before configuration,
///  and a commit is refused only after its configuration was accepted,
///       so an invalid file is always reported as such.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// async function prepareGuardedCommand(stripped, environment, checks): Promise<PolicyConfig>; // throws the ending
/// ```
pub(super) fn prepare_guarded_command<F: RepositoryFacts>(
    stripped: &StrippedInvocation,
    environment: &[(OsString, OsString)],
    checks: &mut ShippedChecks<F>,
) -> Result<CliGitConfig, WrappedOutcome> {
    // `match` unpacks the location answer; a failure to ask Git stops the command.
    let location: RepositoryLocation = match checks.facts.location() {
        Ok(found) => found,
        Err(message) => {
            return Err(WrappedOutcome::Exit {
                code: ENGINE_FAILURE_EXIT_CODE,
                // `format!` builds the owned, line-terminated text.
                stderr: format!("monochromatic-git-policy-cli: {message}\n"),
            });
        }
    };
    // Held commits of the worktree are settled before a saved merge is made again, so a merge waits behind an earlier
    // held commit that still lands in this command.
    show_held_commits(stripped, checks);
    // An isolated merge whose process died is settled before configuration loads, so the checks that follow never read
    // its half-finished checkout.
    match recover_for_command_for_word(
        &checks.facts.transaction_context(),
        &location.identity,
        environment,
        command_word(stripped),
        command_region(stripped),
    ) {
        Gate::Clear => {}
        Gate::Stop(stderr) => {
            return Err(WrappedOutcome::Exit {
                code: ENGINE_FAILURE_EXIT_CODE,
                stderr,
            });
        }
        Gate::RepositoryUnreachable(stderr) => {
            return Err(WrappedOutcome::Exit {
                code: EXIT_GIT_FATAL,
                stderr,
            });
        }
    }
    let config: CliGitConfig = match load_identity_config(&location.identity) {
        Ok(loaded) => loaded.config,
        Err(error) => {
            return Err(WrappedOutcome::Exit {
                code: ENGINE_FAILURE_EXIT_CODE,
                stderr: config_invalid_event(&error),
            });
        }
    };
    // `.clone()` copies the scanner and Markdown options the configuration chose.
    checks.scanner_settings.options = config.policies.forbidden_strings.clone();
    checks.markdown.options = config.policies.markdown_autofix.clone();
    checks.worktree_place = config.policies.worktree_place.clone();
    // Only `git add` inside a worktree has content for a policy to read before Git runs:
    // what it would stage, predicted when a content policy first reads it.
    if command_word(stripped) == b"add" && worktree_root(&location.identity).is_some() {
        checks.candidates = LifecycleContent::Requested(CandidateRequest::Add(
            // `.to_vec()` copies the arguments after `add` for the prediction.
            command_region(stripped).to_vec(),
        ));
    }
    // `Ok(x)` is the success case.
    return Ok(config);
}

/// What:
///  Run a real `git commit` through the commit transaction,
/// or nothing when the command is anything else.
///  `Option<WrappedOutcome>` is "the ending,
/// or nothing to say".
/// Why:
///   Every non-dry-run commit goes through the transaction instead of being forwarded,
/// because native `git commit` keeps `index.lock` on disk through hooks and the editor.
/// A region Git's table refuses is not known to be a dry run,
/// so it is treated as a real commit and Git itself rejects it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const transaction = willShortCircuit ? NOT_APPLICABLE : await runCommitTransactionBoundary({ args, gitPath, policyOptions, concurrency });
/// ```
pub(super) fn run_commit_if_real<F: RepositoryFacts>(
    stripped: &StrippedInvocation,
    environment: &[(OsString, OsString)],
    checks: &mut ShippedChecks<F>,
    config: &CliGitConfig,
) -> Option<WrappedOutcome> {
    if command_word(stripped) != b"commit" {
        return None;
    }
    let region: CommitRegion = match parse_commit_region(command_region(stripped), &[]) {
        Ok(found) => found,
        Err(_) => return None,
    };
    if region.dry_run {
        return None;
    }
    let context = checks.facts.transaction_context();
    // A ref store at a path of its own would be written from the hidden copy the commit is prepared in (issue 7270), so
    //  the commit is refused here, before the transaction reads an index or writes anything. `if let` runs the block
    //  only when a repository and a moved store were both found.
    if let Ok(location) = checks.facts.location()
        && let Some(common_dir) = common_directory(&location.identity)
        && let Some(moved) = moved_ref_store(common_dir, environment)
    {
        return Some(WrappedOutcome::Exit {
            code: ENGINE_FAILURE_EXIT_CODE,
            stderr: moved_ref_store_refusal(&moved, "commit", context.real_git.as_path()),
        });
    }
    let ending = run_commit_command(
        &CommitCommand {
            context: &context,
            environment,
            arguments: stripped.arguments.as_slice(),
            subcommand_index: stripped.layout.prefix_len,
            region: &region,
            config,
            controls: &stripped.controls,
            start_directory: checks.start_directory.clone(),
        },
        checks,
    );
    return Some(WrappedOutcome::Exit {
        code: ending.code,
        stderr: String::new(),
    });
}

/// What:
///  Stop a command that would serve this repository from another home than the account's,
///  before anything of the command asks the commit service or writes wrapper state there.
///  `&PolicyConfig` borrows the settings in force for this invocation;
///  `Option<WrappedOutcome>` is the ending,
///  or nothing when the command may go on.
/// Why:
///   The policy pass runs after the commit transaction is prepared,
///  so a commit would start its service in the throwaway home before the policy refused it (issue 7386).
///  This gate asks the real-home policy alone,
///  before the notices and the commit path,
///  and an error finding stops the command here;
///  a warning finding is left for the normal pass to print once.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// stopWhenTheHomeIsNotTheAccounts(stripped, config, checks); // WrappedOutcome | undefined
/// ```
pub(super) fn stop_when_the_home_is_not_the_accounts<F: RepositoryFacts>(
    stripped: &StrippedInvocation,
    config: &PolicyConfig,
    checks: &mut ShippedChecks<F>,
) -> Option<WrappedOutcome> {
    // What: A command that needs no repository never serves one.
    // Why:  `git config --global`, `git init`, `git clone`, `git version` and `git help` start no Git query and no service.
    if decide_require_root(stripped.arguments.as_slice(), &[])
        != RequireRootDecision::NeedsRepositoryRoot
    {
        return None;
    }
    let request: StageRequest = StageRequest {
        trigger: Trigger::PreForward,
        config: config.clone(),
        controls: stripped.controls.clone(),
        selected: vec![PolicyId::RealHome],
    };
    let stage: StageResult = run_policy_stage(&request, &[PolicyId::RealHome], checks);
    let command: String = String::from_utf8_lossy(command_word(stripped)).into_owned();
    return stage_ending(stage.events.as_slice(), stage.end, command.as_str());
}

/// What:
///  Recover before a read-only command that already asked Git for the repository location;
///       a live transaction does not stop it,
///  a legacy directory or a recovery failure does.
///       `Option<WrappedOutcome>` is "the ending,
///  or nothing to say".
/// Why:
///   The incumbent recovers before read-only commands too,
///  reusing the identity it already resolved;
///  a command that never asked for the location starts no extra work.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// if (configFreeIdentity !== undefined) await recoverCommitTransaction({ args, gitPath, identity: configFreeIdentity });
/// ```
pub(super) fn recover_before_read_only<F: RepositoryFacts>(
    checks: &mut ShippedChecks<F>,
    environment: &[(OsString, OsString)],
    word: &[u8],
    region: &[OsString],
) -> Option<WrappedOutcome> {
    let Some(Ok(location)) = checks.facts.asked_location() else {
        return None;
    };
    match recover_for_command_for_word(
        &checks.facts.transaction_context(),
        &location.identity,
        environment,
        word,
        region,
    ) {
        Gate::Clear => return None,
        Gate::Stop(stderr) => {
            return Some(WrappedOutcome::Exit {
                code: ENGINE_FAILURE_EXIT_CODE,
                stderr,
            });
        }
        Gate::RepositoryUnreachable(stderr) => {
            return Some(WrappedOutcome::Exit {
                code: EXIT_GIT_FATAL,
                stderr,
            });
        }
    }
}
