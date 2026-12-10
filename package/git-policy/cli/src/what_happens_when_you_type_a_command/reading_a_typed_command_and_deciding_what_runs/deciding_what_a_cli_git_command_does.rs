//! What:
//!  Decide what one `git monochromatic-git-policy-cli ...` invocation does.
//! Why:
//!  Help,
//!  refusals and retired commands need no repository;
//!  `check` and `fix`
//!      validate their policy selection and configuration,
//!  then run one policy pass over
//!      the selected repository and report its events on standard output.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // const action = planManagement(managementArgs, gitGlobalArgs, controls, environment, inputs);
//! ```

use crate::waits_logs_names_and_checksums_used_everywhere::how_long_the_program_waits_for_git_steps::an_engine_failure_exit_code::ENGINE_FAILURE_EXIT_CODE;
/// Where the landing a run serves writes the step it is inside.
use crate::waits_logs_names_and_checksums_used_everywhere::recording_the_write_the_program_is_stuck_in::current_step_record::CurrentStepRecord;
/// The process's one runtime,
/// which the doctor's report is built on.
use monochromatic_parallel_work_within_a_budget::running_independent_jobs_side_by_side::lazy_runtime::run_on_runtime;
/// The traditional-hook listing of `git monochromatic-git-policy-cli doctor`,
/// and the words of a report that could not be started.
use crate::extra_working_folders_for_one_project::running_the_doctor_command_and_deciding_its_exit_status::doctor::{
    CheckoutViewpoint,
    doctor_failure,
};
/// The two host sections the report ends with,
/// which this file hands to it.
use crate::extra_working_folders_for_one_project::running_the_doctor_command_and_deciding_its_exit_status::doctor::{
    TheDoctorsSections,
    doctor_action_with_sections,
    no_filesystem_section,
    no_route_section,
};
use crate::what_happens_when_you_type_a_command::reading_a_typed_command_and_deciding_what_runs::the_decision_one_command_ends_in::{
    Action,
    action_of_a_finished_command,
    failure,
    with_leading_notice,
};
use crate::waits_logs_names_and_checksums_used_everywhere::environment_variables_for_git_children::environment_variables_for_git_children::{
    child_environment_overlay,
    environment_home,
    environment_value,
};
use crate::what_happens_when_you_type_a_command::reading_a_typed_command_and_deciding_what_runs::management_action_notes::with_earlier_batches_note;
use crate::what_happens_when_you_type_a_command::reading_a_typed_command_and_deciding_what_runs::management_action_notes::with_units_note;
use crate::extra_working_folders_for_one_project::reading_the_wrapper_words_out_of_one_invocation::management_arguments::{
    MANAGEMENT_HELP,
    ManagementAction,
    RetiredCommand,
};
/// The grammar that reads the command word and every operand after it.
use crate::extra_working_folders_for_one_project::reading_the_wrapper_words_out_of_one_invocation::management_arguments_choosing_the_commands_grammar::parse_management_arguments;
/// Import the sibling modules the decision combines.
use crate::what_happens_when_you_type_a_command::reading_a_typed_command_and_deciding_what_runs::management_direct_commands::{
    direct_config_failure,
    plan_direct,
    refusal,
};
/// The refusal of a `--policy` selection that is off.
use crate::what_happens_when_you_type_a_command::reading_a_typed_command_and_deciding_what_runs::management_selection::selected_policies;
use crate::what_happens_when_you_type_a_command::reading_a_typed_command_and_deciding_what_runs::management_service_repository_selection::{
    Selection,
    status_git_dir,
};
use crate::what_happens_when_you_type_a_command::reading_a_typed_command_and_deciding_what_runs::management_service_settle_earlier_batches::plan_settle_earlier_batches;
use crate::what_happens_when_you_type_a_command::reading_a_typed_command_and_deciding_what_runs::management_service_stop::plan_service_stop;
use crate::what_happens_when_you_type_a_command::reading_a_typed_command_and_deciding_what_runs::management_service_stop_units_of_removed_worktrees::plan_stop_units_of_removed_worktrees;
use crate::asking_the_commit_service_to_save_a_commit::choosing_which_git_each_start_runs::real_git::ResolutionInputs;
use crate::asking_the_commit_service_to_save_a_commit::choosing_which_git_each_start_runs::real_git_resolution::{ResolvedGit, resolve_real_git};
use crate::understanding_the_git_command_you_typed::the_control_words_policy_names_and_process_start_directory::control_words_for_the_wrapper::Controls;
/// The listing of the references the wrapper keeps commits on,
/// and one pruning of them.
use crate::what_happens_when_you_type_a_command::reading_a_typed_command_and_deciding_what_runs::kept_reference_command::plan_kept_references;
use crate::asking_the_commit_service_to_save_a_commit::sending_a_commit_request_to_the_service_and_starting_it::service_route_what_the_status_answers::service_status;
use crate::understanding_the_git_command_you_typed::the_control_words_policy_names_and_process_start_directory::names_of_the_built_in_policies::PolicyId;
use crate::converting_the_main_checkout::subvolume_arguments::MigrateArguments;
#[cfg(target_os = "linux")]
use crate::converting_the_main_checkout::subvolume_command::migrate_action;
use crate::waits_logs_names_and_checksums_used_everywhere::the_hooks_off_arguments_and_the_request_and_reply_of_one_git_run::transaction_git_request_and_reply_types::GitContext;
use crate::extra_working_folders_for_one_project::converting_a_linked_worktree::worktree_convert_arguments::ConvertArguments;
/// The two ZFS route words the grammar admits,
/// and the answer each prints.
use crate::removing_a_worktree_clone_and_settling_what_it_leaves::the_commands_that_cancel_a_clone_removal_and_settle_a_clone_record::a_cancel_command_answered::a_cancel_command_answered;
use crate::removing_a_worktree_clone_and_settling_what_it_leaves::the_commands_that_cancel_a_clone_removal_and_settle_a_clone_record::a_settling_command_answered::a_settling_command_answered;
use crate::removing_a_worktree_clone_and_settling_what_it_leaves::the_commands_that_cancel_a_clone_removal_and_settle_a_clone_record::the_answer_one_word_prints::AnAnswer;
use crate::removing_a_worktree_clone_and_settling_what_it_leaves::the_commands_that_cancel_a_clone_removal_and_settle_a_clone_record::the_place_the_two_commands_run_in::TheRoute;
use crate::removing_a_worktree_clone_and_settling_what_it_leaves::the_commands_that_cancel_a_clone_removal_and_settle_a_clone_record::the_settling_commands_word::SETTLE_COMMAND_WORD;
use crate::removing_a_worktree_clone_and_settling_what_it_leaves::cancelling_a_zfs_clone_removal::cancel_arguments::CANCEL_COMMAND_WORD;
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
///  The command word of a retired command.
/// Why:
///   The explanation names the command the caller typed.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function retiredName(command: RetiredCommand): string;
/// ```
fn retired_name(command: RetiredCommand) -> &'static str {
    // `match` must name every variant, so a new retired command cannot be forgotten.
    match command {
        RetiredCommand::Trust => return "trust",
        RetiredCommand::Untrust => return "untrust",
        RetiredCommand::Status => return "status",
    }
}

/// What:
///  Explain that a trust command is retired.
///       `String` is the owned,
///  line-terminated explanation.
/// Why:
///   Trust existed to approve executing a repository's configuration code.
///  JSONC
///       configuration is data,
///  so there is nothing to approve,
///  revoke or report.
///       Old trust records are neither read nor deleted.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function retiredExplanation(command: RetiredCommand): string;
/// ```
pub fn retired_explanation(command: RetiredCommand) -> String {
    // `format!` builds the owned text; `{}` interpolates the command word.
    return format!(
        "git monochromatic-git-policy-cli {} is retired. monochromatic-git-policy-cli now reads monochromatic-git-policy-cli.config.jsonc as data and runs no \
         repository-supplied code, so there is no code execution to approve, revoke or report. \
         Nothing was changed; existing trust records are left in place and are no longer read.\n",
        retired_name(command)
    );
}

/// What:
///  The pathspecs of a direct command's scope.
///  `all` is `--all`;
///  `Vec<OsString>`
///       is the owned list of pathspecs written after `--`.
/// Why:
///   `--all` selects the whole worktree from its top level,
///  which Git spells `:/`,
///       as the installed wrapper does.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const directPathspecs = all ? [':/'] : pathspecs;
/// ```
fn scope_pathspecs(
    all: bool,
    pathspecs: Vec<OsString>,
) -> Vec<OsString> {
    if all {
        // `vec![...]` builds the one-item list.
        return vec![OsString::from(":/")];
    }
    return pathspecs;
}

/// What:
///  Decide the action of `git monochromatic-git-policy-cli service status`.
/// Why:
///   The command is read-only:
/// it says whether the service of the worktree it runs in answers.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function planService(globalArguments, environment, inputs): Action;
/// ```
fn plan_service(
    global_arguments: &[OsString],
    environment: &[(OsString, OsString)],
    inputs: &ResolutionInputs,
) -> Action {
    let (real_git, notice): (Option<PathBuf>, Option<String>) = optional_real_git(inputs);
    let action: Action = plan_service_with(global_arguments, environment, real_git.as_deref());
    return with_leading_notice(action, notice.as_deref());
}

/// What:
///  Decide the action of `git monochromatic-git-policy-cli service settle-earlier-batches`.
/// Why:
///   The command needs no valid configuration;
/// it works on the commit service's earlier journals of the worktree it runs in,
///  with the real Git the wrapper forwards to (a recorded fallback owes its notice,
/// as for the status).
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function planSettle(globalArguments, environment, inputs): Action;
/// ```
fn plan_settle(
    global_arguments: &[OsString],
    environment: &[(OsString, OsString)],
    inputs: &ResolutionInputs,
) -> Action {
    let (real_git, notice): (Option<PathBuf>, Option<String>) = optional_real_git(inputs);
    let action: Action =
        plan_settle_earlier_batches(global_arguments, environment, real_git.as_deref());
    return with_leading_notice(action, notice.as_deref());
}

/// What:
///  Resolve the real Git for a command that can run without one.
///  The pair is the path,
///  if any,
///  and the notice owed when it came from the commit service's record.
/// Why:
///   The status and conversion commands answer from what they can read when Git is missing,
///  but a recorded fallback is the same resolution every other start uses,
///  so its notice is given here too.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function optionalRealGit(inputs: ResolutionInputs): [string | undefined, string | undefined];
/// ```
fn optional_real_git(inputs: &ResolutionInputs) -> (Option<PathBuf>, Option<String>) {
    // `match` on the resolution: both parts when found, neither when not.
    match resolve_real_git(inputs) {
        Ok(found) => return (Some(found.path), found.notice),
        Err(_) => return (None, None),
    }
}

/// What:
///  Decide the action of `git monochromatic-git-policy-cli service status` once the optional real Git is known.
/// Why:
///   `plan_service` adds the notice of a recorded fallback to the action this returns.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function planServiceWith(globalArguments, environment, realGit?: string): Action;
/// ```
fn plan_service_with(
    global_arguments: &[OsString],
    environment: &[(OsString, OsString)],
    real_git: Option<&Path>,
) -> Action {
    // An empty runtime directory is no directory.
    let runtime: Option<PathBuf> = match environment_value(environment, "XDG_RUNTIME_DIR") {
        Some(text) if !text.is_empty() => Some(PathBuf::from(text)),
        _ => None,
    };
    // The worktree the command runs in has its own service; outside a repository the answer counts any.
    let git_dir: Option<PathBuf> = match status_git_dir(global_arguments, environment, real_git) {
        Selection::Found(found) => Some(found),
        Selection::Outside => None,
        Selection::Unresolved(reason) => {
            return Action::Exit {
                code: 1,
                stdout: String::new(),
                stderr: format!(
                    "The commit service cannot be checked: {reason}, so it is not known which repository this invocation selects, and no service was counted.\n"
                ),
            };
        }
    };
    let report = service_status(runtime.as_deref(), git_dir.as_deref());
    return Action::Exit {
        code: report.code,
        stdout: report.stdout,
        stderr: report.stderr,
    };
}

/// What:
///  Decide the action of `git monochromatic-git-policy-cli migrate-to-subvolume`:
/// a refused invocation prints its reason,
/// anything else runs
///  from the working directory.
/// Why:
///   The command needs neither configuration nor Git:
/// it reads `.git` itself and calls the filesystem.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function planMigrate(parsed: MigrateArguments | string): Action;
/// ```
fn plan_migrate(
    parsed: Result<MigrateArguments, String>,
    start: &crate::understanding_the_git_command_you_typed::the_control_words_policy_names_and_process_start_directory::start_directory::StartDirectory,
) -> Action {
    let arguments: MigrateArguments = match parsed {
        Ok(found) => found,
        Err(reason) => {
            return Action::Exit {
                code: ENGINE_FAILURE_EXIT_CODE,
                stdout: String::new(),
                stderr: format!(
                    "git monochromatic-git-policy-cli migrate-to-subvolume: {reason}\n"
                ),
            };
        }
    };
    let Some(cwd) = start.path() else {
        return failure(
            format!(
                "cannot determine the current directory: {}",
                start.reason().unwrap_or("it cannot be read")
            )
            .as_str(),
        );
    };
    return run_migrate(&arguments, cwd);
}

/// What:
///  Decide the action of `git monochromatic-git-policy-cli convert-worktree-to-subvolume`:
/// a refused invocation prints its reason,
/// anything else
///  runs from the working directory.
/// Why:
///   Like the migration,
/// the command needs no valid configuration and starts no Git.
/// It resolves the real Git the wrapper
///  forwards to,
/// as every forwarding path does,
/// because the wrapper's own environment does not name it (only its children's
///  does) and the content check needs to know where that Git reads its system files from.
/// Where no real Git is found the
///  command still runs,
/// and a worktree that needs the system files is refused with that reason instead of guessed.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function planConvert(parsed: ConvertArguments | string, globalArguments, environment, inputs): Action;
/// ```
fn plan_convert(
    parsed: Result<ConvertArguments, String>,
    global_arguments: &[OsString],
    environment: &[(OsString, OsString)],
    inputs: &ResolutionInputs,
    start: &crate::understanding_the_git_command_you_typed::the_control_words_policy_names_and_process_start_directory::start_directory::StartDirectory,
) -> Action {
    let arguments: ConvertArguments = match parsed {
        Ok(found) => ConvertArguments {
            command_line_attributes:
                crate::extra_working_folders_for_one_project::converting_a_linked_worktree::worktree_convert_arguments::selects_attribute_source(
                    global_arguments,
                ),
            ..found
        },
        Err(reason) => {
            return Action::Exit {
                code: ENGINE_FAILURE_EXIT_CODE,
                stdout: String::new(),
                stderr: format!(
                    "git monochromatic-git-policy-cli convert-worktree-to-subvolume: {reason}\n"
                ),
            };
        }
    };
    let Some(cwd) = start.path() else {
        return failure(
            format!(
                "cannot determine the current directory: {}",
                start.reason().unwrap_or("it cannot be read")
            )
            .as_str(),
        );
    };
    let (real_git, notice): (Option<PathBuf>, Option<String>) = optional_real_git(inputs);
    let action: Action = run_convert(&arguments, cwd, environment, real_git.as_deref());
    return with_leading_notice(action, notice.as_deref());
}

/// Run the conversion command where the platform has btrfs subvolumes.
#[cfg(target_os = "linux")]
fn run_convert(
    arguments: &ConvertArguments,
    cwd: &Path,
    environment: &[(OsString, OsString)],
    real_git: Option<&Path>,
) -> Action {
    return action_of_a_finished_command(
        crate::extra_working_folders_for_one_project::converting_a_linked_worktree::worktree_convert_command::convert_action(
            arguments,
            cwd,
            environment,
            real_git,
        ),
    );
}

/// Other platforms have no btrfs subvolumes,
/// so the command says so.
#[cfg(not(target_os = "linux"))]
fn run_convert(
    _arguments: &ConvertArguments,
    _cwd: &Path,
    _environment: &[(OsString, OsString)],
    _real_git: Option<&Path>,
) -> Action {
    return failure(
        "git monochromatic-git-policy-cli convert-worktree-to-subvolume works on Linux with btrfs only",
    );
}

/// What:
///  The doctor's filesystem section read from the running system:
///  its filesystem facts,
///  its line about the repository's link to the 860 drive below the home the
///  invocation names,
///  and its report on the account companion's group drop where the checkout stands
///  on a ZFS dataset.
/// Why:
///  This is the section the executable hands the report,
///  and every fact of it is read here rather than by the report's own body,
///  so a control passes text of its own and reads the same lines.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function hostFilesystemSection(viewpoint: CheckoutViewpoint): string;
/// ```
#[cfg(target_os = "linux")]
pub fn host_filesystem_section(viewpoint: &CheckoutViewpoint<'_>) -> String {
    // What: whether this checkout is where the ZFS clone route can serve an add.
    // Why: the group drop's report says every managed ZFS add goes ahead, so it is a sentence about such a host.
    let the_route_applies: bool =
        crate::the_doctor_report_of_your_setup::checking_that_your_setup_works::doctor_filesystem::the_checkout_is_a_zfs_dataset(viewpoint.checkout);
    return host_section_with(
        viewpoint,
        &crate::making_and_mounting_a_worktree_clone::the_account_companion_of_the_zfs_add::group_drop_report_line::group_drop_report,
        the_route_applies,
    );
}

/// What:
///  The same section with the group drop's report and that route verdict given,
///  the report being empty on a host that wrote the `deny`.
/// Why:
///  The executable passes the report this host answers and the verdict this
///  checkout answers (`host_filesystem_section`),
///  and a control passes its own,
///  so the test that the report lands in the doctor's own words does not depend on
///  the host it runs on,
///  and the test that it is left out where the route cannot apply does not depend
///  on the file system the fixtures are made on.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function hostSectionWith(viewpoint: CheckoutViewpoint, report: () => string, theRouteApplies: boolean): string;
/// ```
#[cfg(target_os = "linux")]
pub fn host_section_with(
    viewpoint: &CheckoutViewpoint<'_>,
    report: &dyn Fn() -> String,
    the_route_applies: bool,
) -> String {
    // What: the report, or nothing where the route cannot serve an add on this checkout.
    // Why: a person on another file system would otherwise read four lines about every managed ZFS add.
    let said: String = match the_route_applies {
        true => report(),
        false => String::new(),
    };
    return format!("{}{}", filesystem_section_with_link_line(viewpoint), said);
}

/// The doctor's filesystem section followed by its line about the repository's link to the 860 drive (plan item W15),
/// read from the identity file below the home the invocation names.
///  Nothing is read about a file system when Git named no checkout.
#[cfg(target_os = "linux")]
pub fn filesystem_section_with_link_line(viewpoint: &CheckoutViewpoint<'_>) -> String {
    let facts: String = match viewpoint.checkout {
        Some(checkout) => {
            crate::the_doctor_report_of_your_setup::checking_that_your_setup_works::doctor_filesystem::checkout_section(checkout, viewpoint.layout)
        }
        None => String::new(),
    };
    return format!(
        "{}{}",
        facts,
        crate::rules_about_what_a_command_may_do::checking_the_repository_link::repository_link_doctor_line::doctor_link_line(viewpoint.home)
    );
}

/// Other platforms have no btrfs or overlayfs section.
#[cfg(not(target_os = "linux"))]
pub fn host_filesystem_section(_viewpoint: &CheckoutViewpoint<'_>) -> String {
    return String::new();
}
/// Run the migration command where the platform has btrfs subvolumes.
#[cfg(target_os = "linux")]
fn run_migrate(
    arguments: &MigrateArguments,
    cwd: &Path,
) -> Action {
    return action_of_a_finished_command(migrate_action(arguments, cwd));
}

/// Other platforms have no btrfs subvolumes,
/// so the command says so.
#[cfg(not(target_os = "linux"))]
fn run_migrate(
    _arguments: &MigrateArguments,
    _cwd: &Path,
) -> Action {
    return failure(
        "git monochromatic-git-policy-cli migrate-to-subvolume works on Linux with btrfs only",
    );
}

/// What:
///  The doctor's action with the two host sections the caller supplies.
/// Why:
///  The executable passes the sections this machine answers,
///  and a control passes text of its own,
///  so one body decides whether the report runs at all and neither caller
///  reaches the other's reads.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function planDoctor(gitGlobalArgs, environment, inputs, sections, start): Action;
/// ```
fn plan_doctor(
    git_global_arguments: &[OsString],
    environment: &[(OsString, OsString)],
    inputs: &ResolutionInputs,
    sections: TheDoctorsSections<'_>,
    start: &crate::understanding_the_git_command_you_typed::the_control_words_policy_names_and_process_start_directory::start_directory::StartDirectory,
) -> Action {
    let resolved: ResolvedGit = match resolve_real_git(inputs) {
        Ok(found) => found,
        Err(error) => return failure(error.to_string().as_str()),
    };
    let real_git: PathBuf = resolved.path;
    let Some(cwd) = start.path() else {
        return failure(
            format!(
                "cannot determine the current directory: {}",
                start.reason().unwrap_or("it cannot be read")
            )
            .as_str(),
        );
    };
    let overlay: Vec<(OsString, OsString)> =
        child_environment_overlay(environment, real_git.as_path());
    let context: GitContext = GitContext {
        real_git,
        overlay,
        global_prefix: git_global_arguments.to_vec(),
        // The doctor sends no input, so no scratch directory is needed.
        common_dir: None,
        step_record: CurrentStepRecord::nothing(),
    };
    let home: Option<PathBuf> = environment_home(environment);
    // The doctor's report is built on the runtime, so every Git question of it is awaited there instead of
    // entering the runtime per step; this command is still synchronous, so the enter happens once, here.
    let action: Action = action_of_a_finished_command(
        match run_on_runtime(doctor_action_with_sections(
            &context,
            cwd,
            home.as_deref(),
            sections,
        )) {
            Ok(report) => report,
            Err(refusal) => {
                doctor_failure(format!("the doctor could not ask Git: {refusal}").as_str())
            }
        },
    );
    let batches_noted: Action = with_earlier_batches_note(
        action,
        git_global_arguments,
        environment,
        context.real_git.as_path(),
    );
    let noted: Action = with_units_note(batches_noted, environment);
    return with_leading_notice(noted, resolved.notice.as_deref());
}

/// What:
///  The place a ZFS route word runs in:
///  the checkout Git names,
///  the repository's common directory and the account's home.
/// Why:
///  Both commands read records under one common directory and name a slot below
///  one checkout,
///  and the wrapper resolves real Git and its environment for every command that
///  needs them,
///  so the grammar hands the reader the same two and never a path of its own.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// theRouteOf('cancel-worktree-removal', gitGlobalArguments, environment, inputs);
/// ```
fn the_route_of(
    word: &str,
    git_global_arguments: &[OsString],
    environment: &[(OsString, OsString)],
    inputs: &ResolutionInputs,
) -> Result<TheRoute, AnAnswer> {
    let (found, _notice): (Option<PathBuf>, Option<String>) = optional_real_git(inputs);
    let Some(real_git) = found else {
        return Err(AnAnswer::on_standard_error(
            ENGINE_FAILURE_EXIT_CODE,
            format!(
                "git monochromatic-git-policy-cli {word}: the real Git this wrapper forwards to could not be found, so the repository this invocation selects cannot be named."
            ),
        ));
    };
    let overlay: Vec<(OsString, OsString)> =
        child_environment_overlay(environment, real_git.as_path());
    return TheRoute::of(
        word,
        git_global_arguments,
        overlay.as_slice(),
        real_git.as_path(),
        environment_home(environment),
    );
}

/// What:
///  One of the two ZFS route words' answers as the action this process ends in.
/// Why:
///  The commands answer with a status and the text each stream carries,
///  and the process's own exit is what the grammar builds from any other
///  command's answer too.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// answer({ code: 0, stdout: 'settled the records of `one`\n', stderr: '' });
/// ```
fn answer(answer: AnAnswer) -> Action {
    return Action::Exit {
        code: answer.code,
        stdout: answer.stdout,
        stderr: answer.stderr,
    };
}

/// What:
///  Decide the action for the arguments after `git monochromatic-git-policy-cli`.
///       `&[OsString]` borrows argument lists;
///  `&Controls` borrows what the wrapper
///       controls written before `monochromatic-git-policy-cli` asked for;
///  `&ResolutionInputs` borrows process facts.
/// Why:
///   Help,
///  refusals and retired commands answer without resolving Git or reading
///       any repository.
///  A direct command validates its selection,
///  asks Git once where it
///       runs,
///  refuses beside commit transactions it cannot recover,
///  loads that
///       worktree's configuration and runs one policy pass.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function planManagement(args, gitGlobalArgs, controls, environment, inputs): Action;
/// ```
pub fn plan_management(
    arguments: &[OsString],
    git_global_arguments: &[OsString],
    controls: &Controls,
    environment: &[(OsString, OsString)],
    inputs: &ResolutionInputs,
    start: &crate::understanding_the_git_command_you_typed::the_control_words_policy_names_and_process_start_directory::start_directory::StartDirectory,
) -> Action {
    // What:     the two host sections a caller that supplies none prints, which are both empty.
    // Why:      This face stands for a caller that wants the report of hooks and notes and no host facts.
    let sections: TheDoctorsSections<'_> = TheDoctorsSections {
        filesystem: &no_filesystem_section,
        route: &no_route_section,
    };
    return plan_management_with_sections(
        arguments,
        git_global_arguments,
        controls,
        environment,
        inputs,
        sections,
        start,
    );
}

/// What:
///  The same decision with the doctor's filesystem section supplied by the caller.
///  `&dyn Fn(&CheckoutViewpoint) -> String` is a borrowed function from the checkout Git named,
/// how that checkout is laid
///  out and the home the invocation names to the section text.
/// Why:
///   The executable passes the section read from the running system (`host_filesystem_section`);
/// the controls of the
///  doctor and of the management command pass an empty one,
/// so their exact output does not depend on the host.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function planManagementWithSection(args, gitGlobalArgs, controls, environment, inputs, filesystemSection): Action;
/// ```
pub fn plan_management_with_section(
    arguments: &[OsString],
    git_global_arguments: &[OsString],
    controls: &Controls,
    environment: &[(OsString, OsString)],
    inputs: &ResolutionInputs,
    filesystem_section: &dyn Fn(&CheckoutViewpoint<'_>) -> String,
    start: &crate::understanding_the_git_command_you_typed::the_control_words_policy_names_and_process_start_directory::start_directory::StartDirectory,
) -> Action {
    // What:     the filesystem section this caller supplied, and no route section, which that caller prints none of.
    // Why:      One body decides every command, so this face hands the report the section it was given and an empty route.
    let sections: TheDoctorsSections<'_> = TheDoctorsSections {
        filesystem: filesystem_section,
        route: &no_route_section,
    };
    return plan_management_with_sections(
        arguments,
        git_global_arguments,
        controls,
        environment,
        inputs,
        sections,
        start,
    );
}

/// What:
///  The same decision with both host sections of the doctor supplied by the
///  caller.
/// Why:
///  The executable reads both from the running system,
///  and the doctor's own control hands in a fixture's text for each,
///  so the lines a person reads and the lines a control compares are built by
///  one body.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function planManagementWithSections(args, gitGlobalArgs, controls, environment, inputs, sections, start): Action;
/// ```
pub(crate) fn plan_management_with_sections(
    arguments: &[OsString],
    git_global_arguments: &[OsString],
    controls: &Controls,
    environment: &[(OsString, OsString)],
    inputs: &ResolutionInputs,
    sections: TheDoctorsSections<'_>,
    start: &crate::understanding_the_git_command_you_typed::the_control_words_policy_names_and_process_start_directory::start_directory::StartDirectory,
) -> Action {
    // What: `match` on the parse `Result`: keep the action or return the refusal.
    // Why:  Nothing else may run for an invocation the grammar rejects.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const parsed = parseManagementArgs(args); if (parsed === MANAGEMENT_REFUSED) return usage();
    // ```
    let parsed: ManagementAction = match parse_management_arguments(arguments) {
        Ok(action) => action,
        Err(reason) => return refusal(reason),
    };
    // `match` picks by variant and binds the fields each one carries.
    let (fix, policies, scope): (bool, Vec<String>, Vec<OsString>) = match parsed {
        ManagementAction::Help => {
            return Action::Exit {
                code: 0,
                stdout: String::from(MANAGEMENT_HELP),
                stderr: String::new(),
            };
        }
        ManagementAction::Retired {
            command,
            help,
        } => {
            // Help goes to standard output; an attempted action is explained on standard error.
            if help {
                return Action::Exit {
                    code: 0,
                    stdout: retired_explanation(command),
                    stderr: String::new(),
                };
            }
            return Action::Exit {
                code: 0,
                stdout: String::new(),
                stderr: retired_explanation(command),
            };
        }
        ManagementAction::Doctor => {
            return plan_doctor(git_global_arguments, environment, inputs, sections, start);
        }
        ManagementAction::ServiceStatus => {
            return plan_service(git_global_arguments, environment, inputs);
        }
        ManagementAction::ServiceStop => {
            // What: the real Git is resolved as the status resolves it, and a recorded fallback owes the same notice.
            // Why:  the worktree whose service is stopped is the one real Git names, and the command runs with no
            //      configuration and no Git of its own.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // const [realGit, notice] = optionalRealGit(inputs);
            // return withLeadingNotice(planServiceStop(globalArguments, environment, realGit), notice);
            // ```
            let (real_git, notice): (Option<PathBuf>, Option<String>) = optional_real_git(inputs);
            let action: Action =
                plan_service_stop(git_global_arguments, environment, real_git.as_deref());
            return with_leading_notice(action, notice.as_deref());
        }
        ManagementAction::SettleEarlierBatches => {
            return plan_settle(git_global_arguments, environment, inputs);
        }
        ManagementAction::StopUnitsOfRemovedWorktrees => {
            return plan_stop_units_of_removed_worktrees(environment);
        }
        ManagementAction::KeptReferences {
            prune,
        } => {
            return plan_kept_references(prune, git_global_arguments, environment, inputs);
        }
        ManagementAction::CancelWorktreeRemoval(invocation) => {
            let route: Result<TheRoute, AnAnswer> = the_route_of(
                CANCEL_COMMAND_WORD,
                git_global_arguments,
                environment,
                inputs,
            );
            return answer(a_cancel_command_answered(invocation, route));
        }
        ManagementAction::SettleWorktreeCloneRecord(invocation) => {
            let route: Result<TheRoute, AnAnswer> = the_route_of(
                SETTLE_COMMAND_WORD,
                git_global_arguments,
                environment,
                inputs,
            );
            return answer(a_settling_command_answered(invocation, route));
        }
        ManagementAction::MigrateToSubvolume(migrate_parse) => {
            return plan_migrate(migrate_parse, start);
        }
        ManagementAction::ConvertWorktree(convert_parse) => {
            return plan_convert(
                convert_parse,
                git_global_arguments,
                environment,
                inputs,
                start,
            );
        }
        ManagementAction::Direct {
            fix,
            all,
            policies,
            pathspecs,
        } => (fix, policies, scope_pathspecs(all, pathspecs)),
    };
    let selected: Vec<PolicyId> = match selected_policies(policies.as_slice()) {
        Ok(ids) => ids,
        // `&error` lends the error to the renderer.
        Err(error) => return direct_config_failure(&error),
    };
    let resolved: ResolvedGit = match resolve_real_git(inputs) {
        Ok(found) => found,
        Err(error) => return failure(error.to_string().as_str()),
    };
    let action: Action = plan_direct(
        fix,
        selected,
        scope,
        controls,
        environment,
        git_global_arguments,
        resolved.path,
        start,
    );
    // `.as_deref()` lends the optional owned notice as an optional borrowed one.
    return with_leading_notice(action, resolved.notice.as_deref());
}

/// Decision controls stay out of the release executable.
#[cfg(test)]
#[path = "deciding_what_a_cli_git_command_does_tests.rs"]
mod tests;
