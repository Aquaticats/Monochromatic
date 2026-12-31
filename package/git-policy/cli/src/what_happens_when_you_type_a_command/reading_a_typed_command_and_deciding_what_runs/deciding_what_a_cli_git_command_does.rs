//! What:
//!  Decide what one `git monochromatic-git-policy-cli ...` invocation does.
//! Why:
//!  Help,
//!  refusals and retired commands need no repository;
//!  `check` and `fix` validate their policy selection and configuration,
//!  then run one policy pass over the selected repository and report its events on standard output.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // const action = planManagement(managementArgs, gitGlobalArgs, controls, environment, inputs);
//! ```

/// The checkout a doctor report is asked about,
///  which a caller hands its section the view of.
use crate::extra_working_folders_for_one_project::running_the_doctor_command_and_deciding_its_exit_status::doctor::CheckoutViewpoint;
/// The host sections the report ends with,
/// which this file hands to it.
use crate::extra_working_folders_for_one_project::running_the_doctor_command_and_deciding_its_exit_status::doctor::{
    TheDoctorsSections,
    no_another_home_service_section,
    no_failed_work_section,
    no_filesystem_section,
    no_owed_index_records_section,
    no_route_section,
    no_worktree_place_section,
};
use crate::what_happens_when_you_type_a_command::reading_a_typed_command_and_deciding_what_runs::the_decision_one_command_ends_in::{
    Action,
    failure,
    with_leading_notice,
};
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
use crate::what_happens_when_you_type_a_command::reading_a_typed_command_and_deciding_what_runs::management_service_stop::plan_service_stop;
use crate::what_happens_when_you_type_a_command::reading_a_typed_command_and_deciding_what_runs::management_service_stop_units_of_removed_worktrees::plan_stop_units_of_removed_worktrees;
use crate::asking_the_commit_service_to_save_a_commit::choosing_which_git_each_start_runs::real_git::ResolutionInputs;
use crate::asking_the_commit_service_to_save_a_commit::choosing_which_git_each_start_runs::real_git_resolution::{ResolvedGit, resolve_real_git};
use crate::understanding_the_git_command_you_typed::the_control_words_policy_names_and_process_start_directory::control_words_for_the_wrapper::Controls;
/// The listing of the references the wrapper keeps commits on,
/// and one pruning of them.
use crate::what_happens_when_you_type_a_command::reading_a_typed_command_and_deciding_what_runs::kept_reference_command::plan_kept_references;
/// The listing of parked merges,
/// and taking one back.
use crate::what_happens_when_you_type_a_command::reading_a_typed_command_and_deciding_what_runs::parked_merge_command::plan_parked_merges;
use crate::understanding_the_git_command_you_typed::the_control_words_policy_names_and_process_start_directory::names_of_the_built_in_policies::PolicyId;
/// The two ZFS route words the grammar admits,
/// and the answer each prints.
use crate::removing_a_worktree_clone_and_settling_what_it_leaves::the_commands_that_cancel_a_clone_removal_and_settle_a_clone_record::a_cancel_command_answered::a_cancel_command_answered;
use crate::removing_a_worktree_clone_and_settling_what_it_leaves::the_commands_that_cancel_a_clone_removal_and_settle_a_clone_record::a_settling_command_answered::a_settling_command_answered;
use crate::removing_a_worktree_clone_and_settling_what_it_leaves::the_commands_that_cancel_a_clone_removal_and_settle_a_clone_record::the_answer_one_word_prints::AnAnswer;
use crate::removing_a_worktree_clone_and_settling_what_it_leaves::the_commands_that_cancel_a_clone_removal_and_settle_a_clone_record::the_place_the_two_commands_run_in::TheRoute;
use crate::removing_a_worktree_clone_and_settling_what_it_leaves::the_commands_that_cancel_a_clone_removal_and_settle_a_clone_record::the_settling_commands_word::SETTLE_COMMAND_WORD;
use crate::removing_a_worktree_clone_and_settling_what_it_leaves::cancelling_a_zfs_clone_removal::cancel_arguments::CANCEL_COMMAND_WORD;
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
///  Its sibling `Path` borrows one,
///  which nothing in this file names.
use std::path::PathBuf;
/// The plans of the service words and of the conversion,
///  which the dispatcher below names.
use crate::what_happens_when_you_type_a_command::reading_a_typed_command_and_deciding_what_runs::deciding_what_a_cli_git_command_does_the_direct_and_service_plans::{
    answer,
    optional_real_git,
    plan_service,
    plan_settle,
};
use crate::what_happens_when_you_type_a_command::reading_a_typed_command_and_deciding_what_runs::deciding_what_a_cli_git_command_does_the_subvolume_and_doctor_plans::{
    plan_convert,
    plan_doctor,
    plan_migrate,
    the_route_of,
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
///  JSONC configuration is data,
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
///  `Vec<OsString>` is the owned list of pathspecs written after `--`.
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
///  Decide the action for the arguments after `git monochromatic-git-policy-cli`.
///       `&[OsString]` borrows argument lists;
///  `&Controls` borrows what the wrapper controls written before `monochromatic-git-policy-cli` asked for;
///  `&ResolutionInputs` borrows process facts.
/// Why:
///   Help,
///  refusals and retired commands answer without resolving Git or reading any repository.
///  A direct command validates its selection,
///  asks Git once where it runs,
///  refuses beside commit transactions it cannot recover,
///  loads that worktree's configuration and runs one policy pass.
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
    // What:     the host sections a caller that supplies none prints, which are all empty.
    // Why:      This face stands for a caller that wants the report of hooks and notes and no host facts.
    let sections: TheDoctorsSections<'_> = TheDoctorsSections {
        filesystem: &no_filesystem_section,
        route: &no_route_section,
        owed_index_records: &no_owed_index_records_section,
        failed_work: &no_failed_work_section,
        worktree_place: &no_worktree_place_section,
        another_home_service: &no_another_home_service_section,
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
/// how that checkout is laid out and the home the invocation names to the section text.
/// Why:
///   The executable passes the section read from the running system (`host_filesystem_section`);
/// the controls of the doctor and of the management command pass an empty one,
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
        owed_index_records: &no_owed_index_records_section,
        failed_work: &no_failed_work_section,
        worktree_place: &no_worktree_place_section,
        another_home_service: &no_another_home_service_section,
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
///  The same decision with the host sections of the doctor supplied by the caller.
/// Why:
///  The executable reads both from the running system,
///  and the doctor's own control hands in a fixture's text for each,
///  so the lines a person reads and the lines a control compares are built by one body.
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
        ManagementAction::Doctor {
            every_line,
        } => {
            return plan_doctor(
                git_global_arguments,
                environment,
                inputs,
                sections,
                start,
                every_line,
            );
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
        ManagementAction::ParkedMerges {
            take_back,
        } => {
            return plan_parked_merges(take_back, git_global_arguments, environment, inputs);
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
            // The pool code that ends an origin snapshot is the commit service's, so it is handed in here.
            return answer(a_settling_command_answered(
                invocation,
                route,
                &crate::the_background_commit_helper::settling_a_proof_refused_clone_whose_worktree_is_gone::the_live_settling_clone_pool::TheLivePoolThatEndsAnOrigin,
            ));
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
