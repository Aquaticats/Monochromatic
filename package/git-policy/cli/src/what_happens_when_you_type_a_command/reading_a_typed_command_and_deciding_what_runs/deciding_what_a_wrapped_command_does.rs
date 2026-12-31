//! What:
//!  Decide what one wrapped Git command does once real Git is known:
//!  forward it,
//!       possibly rewritten,
//!  or stop with policy events or a refusal.
//! Why:
//!  This is the whole lifecycle of a forwarded command in one place and in the installed wrapper's order:
//!  unported work is refused,
//!  configuration is loaded only
//!      for commands that need it,
//!  the policy pass runs,
//!  and a real push is stopped until its own lifecycle exists.
//!  A read-only command never reads configuration and asks Git at most where it runs.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // const outcome = await runWrappedCommand(stripped, environment, checks);
//! ```

/// Import the read of a worktree's configuration,
///  and the words of a push,
///  whose region the push gate asks about.
/// The effective settings a wrapped command runs with.
use crate::your_settings_for_this_wrapper::the_settings_file_cli_git_config_jsonc::deciding_how_to_load_settings::{
    ConfigLoading,
    classify_config_loading,
};
use crate::your_settings_for_this_wrapper::the_settings_file_cli_git_config_jsonc::typed_settings::{
    CliGitConfig,
    PolicyConfig,
};
/// Import the ending a stage that refuses answers with,
///  and the shape every ending of this lifecycle has.
use crate::what_happens_when_you_type_a_command::reading_a_typed_command_and_deciding_what_runs::deciding_what_a_wrapped_command_does_the_endings::{
    WrappedOutcome,
    stage_ending,
};
/// Import the status a failure or a refusal ends with.
use crate::waits_logs_names_and_checksums_used_everywhere::how_long_the_program_waits_for_git_steps::an_engine_failure_exit_code::ENGINE_FAILURE_EXIT_CODE;
use crate::understanding_the_git_command_you_typed::what_each_git_command_accepts::global_arguments::GlobalOutcome;
/// The preparation of a command that loads configuration,
///  the real commit that runs through the transaction,
///  the recovery a read-only command makes,
///  and the two readings of a push's and a policy list's words.
use crate::what_happens_when_you_type_a_command::reading_a_typed_command_and_deciding_what_runs::deciding_what_a_wrapped_command_does_the_preparation::{
    every_policy,
    prepare_guarded_command,
    push_is_dry_run,
    recover_before_read_only,
    run_commit_if_real,
    stop_when_the_home_is_not_the_accounts,
};
/// What:
///  `use` brings names from sibling files into this file;
///  `super::` means "the parent module",
///  where every sibling file of this crate is declared.
/// Why:
///   The lifecycle joins control stripping,
///  the frontier,
///  configuration and the pass.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { runPolicyPass } from './policy_pass.ts';
/// ```
use crate::what_happens_when_you_type_a_command::reading_a_typed_command_and_deciding_what_runs::wrapped_command_notices_snapshots_and_manual_push::{
    record_escape_use,
    show_push_failures,
};
/// The held commits of the worktree,
///  which the lifecycle settles before the commit path.
use crate::what_happens_when_you_type_a_command::reading_a_typed_command_and_deciding_what_runs::wrapped_command_notices_snapshots_and_manual_push_the_held_commits::show_held_commits;
/// The snapshot a removal owes before Git runs,
///  the sweep of a gone worktree's pools,
///  and the discovery a manual push's scope comes from.
use crate::what_happens_when_you_type_a_command::reading_a_typed_command_and_deciding_what_runs::wrapped_command_notices_snapshots_and_manual_push_the_snapshot_and_the_manual_push::{
    prepare_manual_push,
    snapshot_before_worktree_removal,
    sweep_shadow_pools_of_gone_worktrees,
};
use crate::extra_working_folders_for_one_project::reading_the_wrapper_words_out_of_one_invocation::wrapper_invocation::{
    StrippedInvocation,
    command_region,
    command_word,
};
use crate::waits_logs_names_and_checksums_used_everywhere::why_the_engine_failed_and_where_a_policy_runs::messages_as_json_lines::EngineFailureCode;
use crate::running_every_check_in_order::the_repository_facts_the_transforms_and_the_events_of_a_check::hints_after_a_finding::manual_push_failure_hint;
/// Import the shipped checks and the facts provider they ask.
use crate::running_every_check_in_order::the_list_of_checks_every_commit_runs::the_list_of_shipped_checks::ShippedChecks;
use crate::running_every_check_in_order::running_the_policies_at_one_point_and_deciding_the_outcome::running_policies_in_order::{
    StageRequest,
    StageResult,
    any_policy_applies,
    run_policy_stage,
};
use crate::running_every_check_in_order::the_repository_facts_the_transforms_and_the_events_of_a_check::policy_events_kinds::{EngineFailureHint, PolicyEvent};
use crate::running_every_check_in_order::the_repository_facts_the_transforms_and_the_events_of_a_check::events_of_a_policy_pass::render_policy_events;
use crate::running_every_check_in_order::the_list_of_checks_every_commit_runs::one_complete_policy_pass::{
    PassResult,
    run_policy_pass,
};
use crate::understanding_the_git_command_you_typed::the_control_words_policy_names_and_process_start_directory::names_of_the_built_in_policies::PolicyId;
use crate::waits_logs_names_and_checksums_used_everywhere::why_the_engine_failed_and_where_a_policy_runs::points_at_which_policies_run::Trigger;
use crate::reading_what_a_commit_would_save::the_facts_a_policy_asks_and_the_work_a_command_would_throw_away::the_facts_a_repository_reads::RepositoryFacts;
/// What:
///  `OsString` is owned operating-system text of raw bytes.
///  Sibling the reader might expect:
///  `String`,
///  which must be valid UTF-8.
/// Why:
///   Arguments and environment values are never decoded.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // string, but byte-preserving.
/// ```
use std::ffi::OsString;

/// What:
///  Run the lifecycle of one wrapped command.
///  `&StrippedInvocation` borrows the invocation without its wrapper controls;
///  `&mut ShippedChecks<F>` lends the shipped policies and their facts provider `F` for writing.
/// Why:
///   A command Git does not run as a subcommand is forwarded as it is.
///  A read-only command skips configuration and every refusal check,
///  and uses the default settings.
///  Every other command is prepared first.
///  Then one pre-forward pass runs,
///       and a real push must also clear the manual-push gate.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// async function runWrappedCommand(stripped, environment, checks): Promise<WrappedOutcome>;
/// ```
pub fn run_wrapped_command<F: RepositoryFacts>(
    stripped: &StrippedInvocation,
    environment: &[(OsString, OsString)],
    checks: &mut ShippedChecks<F>,
) -> WrappedOutcome {
    // The guard reads the environment to know whether Git reaches an installed `git-<word>` before an alias of that
    //  word, so every check of a wrapped command carries the environment this invocation was started with.
    checks.environment = environment.to_vec();
    if stripped.layout.outcome != GlobalOutcome::Command {
        return WrappedOutcome::Forward {
            // `.clone()` copies the arguments for the caller.
            arguments: stripped.arguments.clone(),
            stderr: String::new(),
        };
    }
    // `String::from_utf8_lossy` renders the command word for messages, replacing bytes that
    // are not UTF-8; `.into_owned()` makes it owned text.
    let command: String = String::from_utf8_lossy(command_word(stripped)).into_owned();
    // `.as_slice()` lends an owned list as a borrowed view.
    let skips_config: bool =
        classify_config_loading(stripped.arguments.as_slice()) == ConfigLoading::Skip;
    let loaded: Option<CliGitConfig> = if skips_config {
        None
    } else {
        match prepare_guarded_command(stripped, environment, checks) {
            Ok(found) => Some(found),
            Err(ending) => return ending,
        }
    };
    // What: The real-home gate runs before any notice, recovery hand-over or commit that could start the commit service.
    // Why:  A command that would serve this repository from a throwaway home must be refused before a service starts there.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const gateConfig = loaded ? loaded.config.policies : PolicyConfig.defaults();
    // const refused = stopWhenTheHomeIsNotTheAccounts(stripped, gateConfig, checks);
    // if (refused) return refused;
    // ```
    let config_for_the_gate: PolicyConfig = match loaded.as_ref() {
        Some(config) => config.policies.clone(),
        None => PolicyConfig::defaults(),
    };
    if let Some(ending) =
        stop_when_the_home_is_not_the_accounts(stripped, &config_for_the_gate, checks)
    {
        return ending;
    }
    // After the configuration step, so a command that had Git answer the repository location shows from that answer, and
    //  before the commit, so a failure shows ahead of the commit's own output.
    show_push_failures(stripped, checks);
    if loaded.is_none() {
        show_held_commits(stripped, checks);
    }
    // A worktree a person removed by a route this program does not see keeps its pool of finished shadows, and the pool is
    //  named after that worktree's own Git directory: the command is what collects it, once and for good.
    sweep_shadow_pools_of_gone_worktrees(checks);
    // What: The repository's folder of unanswered requests is read once, here, before the child Git starts.
    // Why:  The design puts this check on the forwarded path at the point the shadow sweep runs, after configuration and
    //       before the commit path, so the trigger for a lost event is the command a person already runs
    //       (`doc/planning/cli-git-zfs-lost-last-event-triggers-design.md`, "Which commands, and where"). A repository
    //       whose request was answered holds no folder, and the one `stat` that finds none is all this costs. Everything
    //       the check does with a folder that stands is silent and changes no status, and the nudge inside it stays behind
    //       its compiled switch, so a release without that switch only reads and removes an answered entry.
    let common_directory = checks.facts.known_common_dir();
    #[cfg(all(target_os = "linux", feature = "zfs-lost-event-nudge"))]
    let git_directory = checks.facts.known_git_dir();
    crate::making_and_mounting_a_worktree_clone::the_receipts_and_requests_of_a_clone_mount::unanswered_requests_before_a_command::check_before_a_command(
        common_directory.as_deref(),
        #[cfg(all(target_os = "linux", feature = "zfs-lost-event-nudge"))]
        boxed_nudge_offer(move |attempt, claim| {
            // Only the link winner needs the worktree's own Git directory or the account's socket.
            if let Some(git_dir) = git_directory.as_deref() {
                crate::names_kept_from_the_earlier_release::talking_to_the_running_commit_service_and_retiring_the_units_an_earlier_release_left::service_zfs_retry_request::offer(git_dir, attempt, claim);
            }
        }),
    );
    // A held commit that no reference of the repository can hold stops the command before Git removes the only
    //  references that name it (`worktree_removal_held_commits.rs`).
    if let Some(stderr) = snapshot_before_worktree_removal(stripped, checks) {
        return WrappedOutcome::Exit {
            code: ENGINE_FAILURE_EXIT_CODE,
            stderr,
        };
    }
    if let Some(config) = &loaded
        && let Some(ending) = run_commit_if_real(stripped, environment, checks, config)
    {
        return ending;
    }
    let policies: PolicyConfig = match loaded {
        Some(config) => config.policies,
        None => PolicyConfig::defaults(),
    };
    record_escape_use(stripped, checks);
    let request: StageRequest = StageRequest {
        trigger: Trigger::PreForward,
        config: policies,
        controls: stripped.controls.clone(),
        // `Vec::<PolicyId>::new()` is an empty owned list: a wrapped command selects every policy.
        selected: Vec::<PolicyId>::new(),
    };
    let pass: PassResult = run_policy_pass(&request, checks);
    if let Some(ending) = stage_ending(pass.events.as_slice(), pass.end, command.as_str()) {
        return ending;
    }
    if skips_config
        && let Some(ending) = recover_before_read_only(
            checks,
            environment,
            command_word(stripped),
            command_region(stripped),
        )
    {
        return ending;
    }
    // `mut` allows the push gate to append its events.
    let mut events: Vec<PolicyEvent> = pass.events;
    if command_word(stripped) == b"push"
        && !push_is_dry_run(command_region(stripped))
        && !crate::understanding_the_git_command_you_typed::what_each_git_command_accepts::asks_for_help::asks_for_help(b"push", command_region(stripped))
    {
        let gate_request: StageRequest = StageRequest {
            trigger: Trigger::ManualPush,
            config: request.config,
            controls: request.controls,
            selected: request.selected,
        };
        let gated: Vec<PolicyId> = every_policy();
        if any_policy_applies(&gate_request, gated.as_slice()) {
            // The push's scope is discovered before any policy reads content; a discovery failure refuses the push.
            if let Err(failure) = prepare_manual_push(checks, environment, command_region(stripped))
            {
                // Git refused the push itself: nothing could be published, and Git's own words and status are the answer.
                if let Some(refusal) = failure.refusal {
                    // What: The sentence naming the next step follows Git's own words, which the probe's refusal carried.
                    // Why:  A typed push's probe is the process that meets a refused key, and the person reads OpenSSH's line here;
                    //       the wrapper's own words belong after it (`manual_push_lifecycle`, `sentence_after_a_refused_probe_of_a_push`).
                    //
                    // In TS you'd write (pseudocode):
                    // ```ts
                    // stderr: refusal.stderr + (failure.sentence ?? '')
                    // ```
                    let mut stderr: String = refusal.stderr;
                    if let Some(sentence) = failure.sentence.as_ref() {
                        stderr.push_str(sentence.as_str());
                    }
                    return WrappedOutcome::Exit {
                        code: refusal.code,
                        stderr,
                    };
                }
                events.push(PolicyEvent::EngineFailure {
                    code: EngineFailureCode::ContentUnavailable,
                    hint: EngineFailureHint::Chosen(manual_push_failure_hint(failure.cause)),
                    message: failure.message,
                    trigger: Some(Trigger::ManualPush),
                    policy: None,
                    path: None,
                });
                return WrappedOutcome::Exit {
                    code: ENGINE_FAILURE_EXIT_CODE,
                    stderr: render_policy_events(0, events.as_slice()),
                };
            }
            let gate: StageResult = run_policy_stage(&gate_request, gated.as_slice(), checks);
            // `.extend(list)` moves every item of `list` onto the end.
            events.extend(gate.events);
            if let Some(ending) = stage_ending(events.as_slice(), gate.end, command.as_str()) {
                return ending;
            }
        }
    }
    // The notices come first: they say what was saved before Git changes anything.
    // `git lfs install` writes hooks the wrapper never runs: inside a repository it runs with `--skip-repo`, and the
    //  notice says where this command asks for the filters and that no hook is needed. An answer of `OutsideWorktree`
    //  is no repository at all (or a directory inside `.git`), and git-lfs writes no hook there.
    let in_a_repository: bool = match checks.facts.asked_location() {
        Some(answer) => match answer {
            Ok(location) => {
                location.identity
                    != crate::running_the_real_git_program::the_repository_locations_and_worktree_command_plans_of_one_command::worktree_identity::WorktreeIdentity::OutsideWorktree
            }
            Err(_) => false,
        },
        None => false,
    };
    let (arguments, hook_notice): (Vec<OsString>, String) =
        crate::what_happens_when_you_type_a_command::reading_a_typed_command_and_deciding_what_runs::lfs_install_arguments::with_skip_repo(pass.arguments, in_a_repository);
    return WrappedOutcome::Forward {
        arguments,
        stderr: format!(
            "{}{}{}",
            checks.notices.concat(),
            hook_notice,
            render_policy_events(0, events.as_slice())
        ),
    };
}

/// What:
///  Give a `'static` nudge offer the boxed shape the receipt check asks for.
/// Why:
///  The closure ends here,
///  where its callee requires `'static`,
///  rather than at a borrowed `impl FnMut` argument.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function boxedNudgeOffer(offer: (attempt: string, claim: string) => void): (attempt: string, claim: string) => void { return offer; }
/// ```
#[cfg(all(target_os = "linux", feature = "zfs-lost-event-nudge"))]
fn boxed_nudge_offer<Offer>(offer: Offer) -> Box<dyn FnMut(String, String)>
where
    Offer: FnMut(String, String) + 'static,
{
    return Box::new(offer);
}

#[cfg(test)]
#[path = "deciding_what_a_wrapped_command_does_tests.rs"]
mod tests;
