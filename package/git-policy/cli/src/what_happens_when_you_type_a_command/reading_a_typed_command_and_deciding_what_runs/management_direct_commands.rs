//! What:
//!  The direct commands of the `monochromatic-git-policy-cli` namespace that run in this process (`git monochromatic-git-policy-cli <command> ...`):
//!  their refusals,
//! the configuration failure text,
//! and the plan that runs one.
//! Why:
//!  `management.rs` plans every management command;
//! the direct ones are a large part of it and depend on nothing in it,
//!  so they sit in a file it uses.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // planDirect(...): Action; runDirectCommand(...): number; refusal(...): Action
//! ```

/// A direct command asks for the worktree files its scope selects.
use crate::reading_what_a_commit_would_save::reading_the_bytes_a_commit_would_save::candidates_that_need_a_private_index::CandidateRequest;
/// The variable that names the forbidden-strings rules file.
use crate::reading_what_a_commit_would_save::scanning_those_bytes_for_forbidden_strings::which_rules_files_the_scanner_loads::RULES_VARIABLE;
use crate::your_settings_for_this_wrapper::the_settings_file_cli_git_config_jsonc::rejected_settings::ConfigError;
use crate::your_settings_for_this_wrapper::the_settings_file_cli_git_config_jsonc::finding_and_reading_the_settings_file::LoadedConfig;
use crate::your_settings_for_this_wrapper::the_settings_file_cli_git_config_jsonc::settings_of_the_worktree_a_command_runs_in::{
    config_invalid_event,
    legacy_warning_events,
    load_identity_config,
};
use crate::waits_logs_names_and_checksums_used_everywhere::how_long_the_program_waits_for_git_steps::an_engine_failure_exit_code::ENGINE_FAILURE_EXIT_CODE;
/// Import the sibling modules the decision combines.
use crate::what_happens_when_you_type_a_command::reading_a_typed_command_and_deciding_what_runs::the_decision_one_command_ends_in::{
    Action,
    failure,
};
use crate::waits_logs_names_and_checksums_used_everywhere::environment_variables_for_git_children::environment_variables_for_git_children::{
    child_environment_overlay,
    environment_value,
};
/// The tool-cache exemption entry the direct-check checks are built with.
use crate::running_the_real_git_program::the_git_repository_and_worktree_one_command_works_on::effective_target::ToolCacheDirectory;
use crate::extra_working_folders_for_one_project::reading_the_wrapper_words_out_of_one_invocation::management_arguments::{
    MANAGEMENT_USAGE,
    ManagementRefusal,
};
/// The refusal of a `--policy` selection that is off.
use crate::what_happens_when_you_type_a_command::reading_a_typed_command_and_deciding_what_runs::management_selection::selection_error;
/// Startup recovery as a command step.
use crate::what_happens_when_you_type_a_command::reading_a_typed_command_and_deciding_what_runs::first_step_of_a_command::{
    Gate,
    recover_for_command,
};
use crate::understanding_the_git_command_you_typed::the_control_words_policy_names_and_process_start_directory::control_words_for_the_wrapper::Controls;
/// A scope that cannot be projected is a `transaction-failed` engine failure.
use crate::running_every_check_in_order::waits_logs_names_and_checksums_used_everywhere::why_the_engine_failed_and_where_a_policy_runs::messages_as_json_lines::EngineFailureCode;
/// The direct fix:
///  converge corrections in memory,
///  then install them.
use crate::running_every_check_in_order::the_list_of_checks_every_commit_runs::fixing_files_in_place_command::run_direct_fix;
/// The linter the executable gives the Markdown policy.
/// The shipped checks and their constructor.
use crate::running_every_check_in_order::the_list_of_checks_every_commit_runs::the_list_of_shipped_checks::{
    ShippedChecks,
    shipped_checks,
};
/// What the direct command offers its content policies.
use crate::running_every_check_in_order::running_every_check_in_order::running_the_policies_at_one_point_and_deciding_the_outcome::content_offered_to_policies::LifecycleContent;
use crate::running_every_check_in_order::running_every_check_in_order::running_the_policies_at_one_point_and_deciding_the_outcome::running_policies_in_order::{
    StageEnd,
    StageRequest,
    pass_exit_code,
};
/// The events of a direct command and their rendering.
use crate::running_every_check_in_order::running_every_check_in_order::the_repository_facts_the_transforms_and_the_events_of_a_check::policy_events_kinds::PolicyEvent;
use crate::running_every_check_in_order::running_every_check_in_order::the_repository_facts_the_transforms_and_the_events_of_a_check::events_of_a_policy_pass::render_policy_events;
use crate::running_every_check_in_order::the_list_of_checks_every_commit_runs::one_complete_policy_pass::{
    PassResult,
    run_policy_pass,
};
use crate::understanding_the_git_command_you_typed::understanding_the_git_command_you_typed::the_control_words_policy_names_and_process_start_directory::names_of_the_built_in_policies::PolicyId;
use crate::running_every_check_in_order::waits_logs_names_and_checksums_used_everywhere::why_the_engine_failed_and_where_a_policy_runs::points_at_which_policies_run::Trigger;
use crate::running_every_check_in_order::running_every_check_in_order::running_the_policies_at_one_point_and_deciding_the_outcome::work_not_ported_yet::{
    unported_from_unavailable,
    unported_notice,
};
use crate::names_kept_from_the_earlier_release::the_provider_that_asks_real_git_for_a_repository_fact::repository_facts_git_provider::{GitFacts, git_facts};
use crate::reading_what_a_commit_would_save::the_facts_a_policy_asks_and_the_work_a_command_would_throw_away::the_facts_a_repository_reads::RepositoryFacts;
use crate::running_the_real_git_program::the_repository_locations_and_worktree_command_plans_of_one_command::repository_location::RepositoryLocation;
use crate::rules_about_what_a_command_may_do::checking_the_repository_link::repository_link_answer::EXIT_GIT_FATAL;
/// The worktree's top level,
///  where a fix installs corrected files.
use crate::running_the_real_git_program::the_repository_locations_and_worktree_command_plans_of_one_command::worktree_identity::worktree_root;
/// What:
///  `OsString` is owned operating-system text of raw OS bytes (sibling `String`
///       must be UTF-8).
/// Why:
///   Arguments and environment values are never decoded.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // string[] argv, but byte-preserving.
/// ```
use std::ffi::OsString;
/// `PathBuf` is an owned filesystem path of raw OS bytes.
use std::path::{
    Path,
    PathBuf,
};
/// What:
///  The command word of a direct command.
///       `&'static str` borrows text compiled into the executable for its whole run.
/// Why:
///   Messages name the command the caller typed.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function directName(fix: boolean): string { return fix ? 'fix' : 'check'; }
/// ```
fn direct_name(fix: bool) -> &'static str {
    if fix {
        return "fix";
    }
    return "check";
}

/// What:
///  The words of a direct command as the caller typed them after `git`.
///       `String` is owned UTF-8 text.
/// Why:
///   A refusal names the command that was not run.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function directCommand(fix: boolean): string { return `monochromatic-git-policy-cli ${directName(fix)}`; }
/// ```
fn direct_command(fix: bool) -> String {
    // `format!` builds owned text; `{}` interpolates the command word.
    return format!("monochromatic-git-policy-cli {}", direct_name(fix));
}

/// What:
///  Turn a refusal into its usage action:
///  text on standard error,
///  exit status 2.
/// Why:
///   A malformed management invocation must never fall through to Git.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function refusal(reason: ManagementRefusal): Action;
/// ```
pub(crate) fn refusal(reason: ManagementRefusal) -> Action {
    // `match` picks the message for the refusal and binds its `fix` flag where present.
    let stderr: String = match reason {
        ManagementRefusal::Usage => String::from(MANAGEMENT_USAGE),
        ManagementRefusal::PathspecsBeforeSeparator {
            fix,
        } => format!(
            "git monochromatic-git-policy-cli {} pathspecs must follow --.\n",
            direct_name(fix)
        ),
        ManagementRefusal::ScopeRequired {
            fix,
        } => format!(
            "git monochromatic-git-policy-cli {} requires exactly one scope: --all or non-empty pathspecs after --.\n",
            direct_name(fix)
        ),
    };
    return Action::Exit {
        code: ENGINE_FAILURE_EXIT_CODE,
        // `String::new()` is empty owned text.
        stdout: String::new(),
        stderr,
    };
}

/// What:
///  Stop a direct command with a `config-invalid` event on standard output.
/// Why:
///   Direct commands report policy events on standard output,
///  and an invalid
///       configuration or an unknown selected policy exits 2 before any policy runs.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function directConfigFailure(error: ConfigError): Action;
/// ```
pub(crate) fn direct_config_failure(error: &ConfigError) -> Action {
    return Action::Exit {
        code: ENGINE_FAILURE_EXIT_CODE,
        stdout: config_invalid_event(error),
        stderr: String::new(),
    };
}

/// What:
///  Run the policy pass of one direct command and build its action.
///       `&LoadedConfig` borrows the accepted configuration;
///  `&mut ShippedChecks<GitFacts>`
///       lends the shipped policies over real Git for writing.
/// Why:
///   Direct commands report every event on standard output.
///  `check` first reports a
///       legacy file left beside the JSONC file,
///  and policy events continue its numbering.
///       A policy that cannot be evaluated here stops the command with exit status 2 and
///       a notice on standard error,
///  after the events gathered so far.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// async function runDirectCommand({ fix, selected, controls, loaded, checks }): Promise<Action>;
/// ```
fn run_direct_command(
    fix: bool,
    selected: Vec<PolicyId>,
    controls: &Controls,
    loaded: &LoadedConfig,
    checks: &mut ShippedChecks<GitFacts>,
    root: Option<&Path>,
) -> Action {
    // Only `check` reports a legacy file left beside the JSONC file; `fix` stays silent.
    let mut stdout: String = if fix {
        String::new()
    } else {
        legacy_warning_events(loaded)
    };
    // Each event is one line, so the lines written so far are the next event number.
    // `.matches('\n').count()` counts them; `as u64` widens the count to the number type.
    let first_sequence: u64 = stdout.matches('\n').count() as u64;
    // `.clone()` copies the scanner and Markdown options the configuration chose.
    checks.scanner_settings.options = loaded.config.policies.forbidden_strings.clone();
    checks.markdown.options = loaded.config.policies.markdown_autofix.clone();
    checks.discarded_limits = loaded.config.discarded;
    let trigger: Trigger = if fix {
        Trigger::DirectFix
    } else {
        Trigger::DirectCheck
    };
    // The selected files are staged on a private index before any policy runs, as the
    // installed wrapper does, so a scope Git refuses is reported whatever is selected.
    if let Err(error) = checks
        .content
        .prepare(&checks.candidates, &mut checks.facts)
    {
        stdout.push_str(
            render_policy_events(
                first_sequence,
                &[PolicyEvent::EngineFailure {
                    code: EngineFailureCode::TransactionFailed,
                    hint: crate::running_every_check_in_order::running_every_check_in_order::the_repository_facts_the_transforms_and_the_events_of_a_check::policy_events_kinds::EngineFailureHint::OfCode,
                    message: error.message,
                    // `Some(x)` is the "present" case of `Option`.
                    trigger: Some(trigger),
                    // `None` is the "absent" case: no policy has run.
                    policy: None,
                    path: None,
                }],
            )
            .as_str(),
        );
        return Action::Exit {
            code: ENGINE_FAILURE_EXIT_CODE,
            stdout,
            stderr: String::new(),
        };
    }
    let request: StageRequest = StageRequest {
        trigger,
        // `.clone()` copies the settings and controls into the request.
        config: loaded.config.policies.clone(),
        controls: controls.clone(),
        selected,
    };
    // A fix converges corrections and installs them; a check runs one pass.
    let pass: PassResult = if fix {
        run_direct_fix(&request, checks, root)
    } else {
        run_policy_pass(&request, checks)
    };
    // `.as_slice()` lends the owned events as a borrowed view.
    stdout.push_str(render_policy_events(first_sequence, pass.events.as_slice()).as_str());
    // `if let StageEnd::Unavailable(x) = ...` runs only for that ending and binds what it carries.
    let stderr: String = if let StageEnd::Unavailable(unavailable) = pass.end {
        unported_notice(
            &unported_from_unavailable(unavailable),
            direct_command(fix).as_str(),
        )
    } else {
        String::new()
    };
    return Action::Exit {
        code: pass_exit_code(pass.events.as_slice(), pass.end),
        stdout,
        stderr,
    };
}

/// What:
///  Plan a direct command (`git monochromatic-git-policy-cli check` and its kin) once the real Git is known.
/// Why:
///   `plan_management_with_section` adds the notice of a recorded fallback to whatever action this returns,
///  so the many early stops of the planning carry it without repeating it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function planDirect(fix, selected, scope, controls, environment, gitGlobalArguments, realGit): Action;
/// ```
pub(crate) fn plan_direct(
    fix: bool,
    selected: Vec<PolicyId>,
    scope: Vec<OsString>,
    controls: &Controls,
    environment: &[(OsString, OsString)],
    git_global_arguments: &[OsString],
    real_git: PathBuf,
    start: &crate::understanding_the_git_command_you_typed::the_control_words_policy_names_and_process_start_directory::start_directory::StartDirectory,
) -> Action {
    let overlay: Vec<(OsString, OsString)> =
        child_environment_overlay(environment, real_git.as_path());
    // `mut` lets the pass cache facts it asks Git for.
    let mut checks: ShippedChecks<GitFacts> = shipped_checks(
        git_facts(real_git.as_path(), git_global_arguments, overlay.as_slice()),
        // `.to_vec()` copies the borrowed global options for the rule cores.
        git_global_arguments.to_vec(),
        LifecycleContent::Requested(CandidateRequest::Direct(scope)),
        // `Vec::new()` is an empty owned list: no direct-command policy reads the tool caches.
        Vec::<ToolCacheDirectory>::new(),
        start,
    );
    // The forbidden-strings rules variable is read from this invocation's environment.
    checks.scanner_settings.rules_variable = environment_value(environment, RULES_VARIABLE);
    let location: RepositoryLocation = match checks.facts.location() {
        Ok(found) => found,
        Err(message) => return failure(message.as_str()),
    };
    // A direct command forwards nothing, so only an isolated merge whose process died matters here: it is settled first.
    match recover_for_command(
        &checks.facts.transaction_context(),
        &location.identity,
        environment,
    ) {
        Gate::Clear => {}
        Gate::Stop(stderr) => {
            return Action::Exit {
                code: ENGINE_FAILURE_EXIT_CODE,
                stdout: String::new(),
                stderr,
            };
        }
        Gate::RepositoryUnreachable(stderr) => {
            return Action::Exit {
                code: EXIT_GIT_FATAL,
                stdout: String::new(),
                stderr,
            };
        }
    }
    let action: Action = match load_identity_config(&location.identity) {
        Ok(loaded) => match selection_error(
            selected.as_slice(),
            &loaded.config.policies,
            if fix {
                Trigger::DirectFix
            } else {
                Trigger::DirectCheck
            },
        ) {
            // A selected policy that is off, or does not run for this command, would check nothing and look clean:
            // stop before any work.
            Some(error) => direct_config_failure(&error),
            None => run_direct_command(
                fix,
                selected,
                controls,
                &loaded,
                &mut checks,
                worktree_root(&location.identity),
            ),
        },
        Err(error) => direct_config_failure(&error),
    };
    return action;
}
