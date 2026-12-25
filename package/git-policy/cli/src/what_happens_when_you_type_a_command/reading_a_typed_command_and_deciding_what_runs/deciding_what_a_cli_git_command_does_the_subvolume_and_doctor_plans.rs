//! What:
//!  The plans of the words that convert a checkout into a btrfs subvolume
//!  and of the doctor's report:
//!  the migration of the main checkout,
//!  the conversion of a linked worktree,
//!  the report itself,
//!  and the place a ZFS route word runs in.
//! Why:
//!  Every one of them starts a route that reads the file system rather than a Git command,
//!  and the doctor's report is built on the runtime in one place,
//!  so they stand together in one file and the dispatcher names them.
//!  The routes that need btrfs answer a refusal on every other platform,
//!  and that refusal stays beside its route.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // planMigrate(...); planConvert(...); runMigrate(...); runConvert(...); planDoctor(...); theRouteOf(...)
//! ```

/// The box the report's sections write their counted lines into.
use std::cell::RefCell;
/// The counted lines at the end of the report.
use crate::what_happens_when_you_type_a_command::reading_a_typed_command_and_deciding_what_runs::management_action_notes::with_counted_lines;
use crate::waits_logs_names_and_checksums_used_everywhere::how_long_the_program_waits_for_git_steps::an_engine_failure_exit_code::ENGINE_FAILURE_EXIT_CODE;
/// Where the landing a run serves writes the step it is inside.
use crate::waits_logs_names_and_checksums_used_everywhere::recording_the_write_the_program_is_stuck_in::current_step_record::CurrentStepRecord;
/// The two host sections the report ends with,
/// which this file hands to it.
use crate::extra_working_folders_for_one_project::running_the_doctor_command_and_deciding_its_exit_status::doctor::{
    TheDoctorsSections,
    doctor_action_with_sections,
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
};
use crate::what_happens_when_you_type_a_command::reading_a_typed_command_and_deciding_what_runs::management_action_notes::with_earlier_batches_note;
use crate::what_happens_when_you_type_a_command::reading_a_typed_command_and_deciding_what_runs::management_action_notes::with_units_note;
use crate::asking_the_commit_service_to_save_a_commit::choosing_which_git_each_start_runs::real_git::ResolutionInputs;
use crate::asking_the_commit_service_to_save_a_commit::choosing_which_git_each_start_runs::real_git_resolution::{
    ResolvedGit,
    resolve_real_git,
};
use crate::converting_the_main_checkout::subvolume_arguments::MigrateArguments;
#[cfg(target_os = "linux")]
use crate::converting_the_main_checkout::subvolume_command::migrate_action;
use crate::waits_logs_names_and_checksums_used_everywhere::the_hooks_off_arguments_and_the_request_and_reply_of_one_git_run::transaction_git_request_and_reply_types::GitContext;
use crate::extra_working_folders_for_one_project::converting_a_linked_worktree::worktree_convert_arguments::ConvertArguments;
use crate::removing_a_worktree_clone_and_settling_what_it_leaves::the_commands_that_cancel_a_clone_removal_and_settle_a_clone_record::the_answer_one_word_prints::AnAnswer;
use crate::removing_a_worktree_clone_and_settling_what_it_leaves::the_commands_that_cancel_a_clone_removal_and_settle_a_clone_record::the_place_the_two_commands_run_in::TheRoute;
/// What:
///  `OsString` is owned operating-system text of raw OS bytes,
///  and its sibling `String` is the one that must be UTF-8.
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
/// The real Git a command that can run without one is given,
///  which the conversion plan and the route words both ask for.
use crate::what_happens_when_you_type_a_command::reading_a_typed_command_and_deciding_what_runs::deciding_what_a_cli_git_command_does_the_direct_and_service_plans::optional_real_git;

/// What:
///  Decide the action of `git monochromatic-git-policy-cli migrate-to-subvolume`:
/// a refused invocation prints its reason,
/// anything else runs from the working directory.
/// Why:
///   The command needs neither configuration nor Git:
/// it reads `.git` itself and calls the filesystem.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function planMigrate(parsed: MigrateArguments | string): Action;
/// ```
pub(super) fn plan_migrate(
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
/// anything else runs from the working directory.
/// Why:
///   Like the migration,
/// the command needs no valid configuration and starts no Git.
/// It resolves the real Git the wrapper forwards to,
/// as every forwarding path does,
/// because the wrapper's own environment does not name it (only its children's
///  does) and the content check needs to know where that Git reads its system files from.
/// Where no real Git is found the command still runs,
/// and a worktree that needs the system files is refused with that reason instead of guessed.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function planConvert(parsed: ConvertArguments | string, globalArguments, environment, inputs): Action;
/// ```
pub(super) fn plan_convert(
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
pub(super) fn run_convert(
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
pub(super) fn run_convert(
    _arguments: &ConvertArguments,
    _cwd: &Path,
    _environment: &[(OsString, OsString)],
    _real_git: Option<&Path>,
) -> Action {
    return failure(
        "git monochromatic-git-policy-cli convert-worktree-to-subvolume works on Linux with btrfs only",
    );
}
/// Run the migration command where the platform has btrfs subvolumes.
#[cfg(target_os = "linux")]
pub(super) fn run_migrate(
    arguments: &MigrateArguments,
    cwd: &Path,
) -> Action {
    return action_of_a_finished_command(migrate_action(arguments, cwd));
}

/// Other platforms have no btrfs subvolumes,
/// so the command says so.
#[cfg(not(target_os = "linux"))]
pub(super) fn run_migrate(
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
///  so one body decides whether the report runs at all and neither caller reaches the other's reads.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function planDoctor(gitGlobalArgs, environment, inputs, sections, start): Action;
/// ```
pub(super) fn plan_doctor(
    git_global_arguments: &[OsString],
    environment: &[(OsString, OsString)],
    inputs: &ResolutionInputs,
    sections: TheDoctorsSections<'_>,
    start: &crate::understanding_the_git_command_you_typed::the_control_words_policy_names_and_process_start_directory::start_directory::StartDirectory,
    every_line: bool,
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
    // What:     `RefCell` is a box whose contents can be changed through a shared reference.
    // Why:      each section of the report counts what needs nobody into this one list, which is printed
    //           after the notes below; with `--every-line` no list is handed over and nothing is counted.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const counted: string[] = [];
    // ```
    let counted: RefCell<Vec<String>> = RefCell::new(Vec::new());
    let action: Action = action_of_a_finished_command(doctor_action_with_sections(
        &context,
        cwd,
        home.as_deref(),
        sections,
        // `(!every_line).then_some(&counted)` is the list for a short report and nothing otherwise.
        (!every_line).then_some(&counted),
    ));
    let batches_noted: Action = with_earlier_batches_note(
        action,
        git_global_arguments,
        environment,
        context.real_git.as_path(),
    );
    let noted: Action = with_units_note(batches_noted, environment);
    // What:     `borrow` reads the list the sections wrote into.
    // Why:      the counts come last, after everything that needs a person.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const all = withCountedLines(noted, counted);
    // ```
    let all: Action = with_counted_lines(noted, counted.borrow().as_slice());
    return with_leading_notice(all, resolved.notice.as_deref());
}

/// What:
///  The place a ZFS route word runs in:
///  the checkout Git names,
///  the repository's common directory and the account's home.
/// Why:
///  Both commands read records under one common directory and name a slot below one checkout,
///  and the wrapper resolves real Git and its environment for every command that needs them,
///  so the grammar hands the reader the same two and never a path of its own.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// theRouteOf('cancel-worktree-removal', gitGlobalArguments, environment, inputs);
/// ```
pub(super) fn the_route_of(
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
