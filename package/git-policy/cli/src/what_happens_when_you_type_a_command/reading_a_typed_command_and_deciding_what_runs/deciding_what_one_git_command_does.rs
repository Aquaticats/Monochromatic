//! What:
//!  Decide what one `git` invocation of the native wrapper does,
//!  and perform it.
//! Why:
//!  The executable stays thin:
//!  it gathers process facts,
//!  asks this module for an action,
//!  and performs it.
//!  The decision itself is testable without replacing the test process.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // const action = planInvocation(args, env, inputs); perform(action);
//! ```

/// The host sections the doctor's report ends with,
/// read from this machine,
/// which the plan below hands to the report.
use crate::extra_working_folders_for_one_project::running_the_doctor_command_and_deciding_its_exit_status::doctor::{
    TheDoctorsSections,
};
use crate::what_happens_when_you_type_a_command::reading_a_typed_command_and_deciding_what_runs::deciding_what_a_cli_git_command_does_the_host_sections::host_route_section;
use crate::what_happens_when_you_type_a_command::reading_a_typed_command_and_deciding_what_runs::the_decision_one_command_ends_in::{
    Action,
    failure,
    with_leading_notice,
};
use crate::waits_logs_names_and_checksums_used_everywhere::environment_variables_for_git_children::environment_variables_for_git_children::{
    FORWARD_TARGET_VARIABLE,
    environment_value,
};
use crate::what_happens_when_you_type_a_command::reading_a_typed_command_and_deciding_what_runs::entry_repository_link_stop::repository_link_stop;
use crate::understanding_the_git_command_you_typed::what_each_git_command_accepts::global_arguments::{
    GlobalLayout,
    GlobalOutcome,
    global_layout,
};
use crate::what_happens_when_you_type_a_command::reading_a_typed_command_and_deciding_what_runs::deciding_what_a_cli_git_command_does::plan_management_with_sections;
/// The doctor's filesystem section,
///  which the executable reads from the running system,
///  and its section of the owed index records the selected Git directory holds.
use crate::what_happens_when_you_type_a_command::reading_a_typed_command_and_deciding_what_runs::deciding_what_a_cli_git_command_does_the_host_sections::host_filesystem_section;
use crate::what_happens_when_you_type_a_command::reading_a_typed_command_and_deciding_what_runs::deciding_what_a_cli_git_command_does_the_host_sections::host_owed_index_records_section;
use crate::what_happens_when_you_type_a_command::reading_a_typed_command_and_deciding_what_runs::deciding_what_a_cli_git_command_does_the_host_sections::host_failed_work_section;
use crate::what_happens_when_you_type_a_command::reading_a_typed_command_and_deciding_what_runs::deciding_what_a_cli_git_command_does_the_host_sections::host_worktree_place_section;
use crate::what_happens_when_you_type_a_command::reading_a_typed_command_and_deciding_what_runs::deciding_what_a_cli_git_command_does_the_host_sections::host_another_home_service_section;
/// The plan of an invocation that is not a management command,
use crate::what_happens_when_you_type_a_command::reading_a_typed_command_and_deciding_what_runs::deciding_what_one_git_command_does_a_forwarded_command_is_planned::plan_with_real_git;
use crate::asking_the_commit_service_to_save_a_commit::choosing_which_git_each_start_runs::real_git::ResolutionInputs;
use crate::asking_the_commit_service_to_save_a_commit::choosing_which_git_each_start_runs::real_git_resolution::{
    ResolvedGit,
    resolve_real_git,
};
use crate::running_the_real_git_program::deciding_whether_one_path_entry_is_the_real_git::deciding_if_a_path_is_real_git::same_file;
use crate::pushing_after_a_commit_and_pushing_by_hand::working_out_what_a_typed_push_would_send::typed_push_that_lost_a_race::STACKED_PUSH_MARKER;
/// The environment variable that makes the executable run the runtime probe instead of a command.
/// It lives here,
/// in the program,
/// because a test-only switch's variable name is the program's
/// and no caller can name it for a library.
pub const RUNTIME_PROBE_VARIABLE: &str = "CLI_GIT_TEST_ONLY_RUNTIME_PROBE";

/// What:
///  The variable that makes the build of the multi-thread runtime wait before it starts its workers,
///  as a whole number of milliseconds,
///  so a control can produce a build that outlasts the build's deadline.
/// Why:
///  A real build takes milliseconds even under load,
///  so no control could reach the one state the gate of 2026-11-11T10:29-05:00 reached on a machine slow to give a
///  process its threads;
///  the pause stands in for that machine.
///  The name lives here,
///  in the program,
///  because a test-only switch's name is the program's,
///  and the library that builds the runtime takes the pause as a value and reads no environment.
///  A release build compiles no read of it:
///  `test_only_switches::text` answers nothing there.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const RUNTIME_BUILD_PAUSE_VARIABLE = 'CLI_GIT_TEST_ONLY_RUNTIME_BUILD_MILLIS';
/// ```
pub const RUNTIME_BUILD_PAUSE_VARIABLE: &str = "CLI_GIT_TEST_ONLY_RUNTIME_BUILD_MILLIS";

/// What:
///  The pause a control armed for this process's runtime build,
///  or none,
///  read from this process's own environment once at the start of the invocation.
/// Why:
///  The switch is this program's,
///  so the read stands here and the library,
///  which builds the runtime,
///  is handed the value
///  (`foundation/the_build_of_the_process_runtime.rs`,
///  `state_the_pause`).
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const thePauseAControlStates = () => { const text = switchText(RUNTIME_BUILD_PAUSE_VARIABLE); const ms = text?.trim(); return ms && /^\d+$/.test(ms) ? Number(ms) : 0; }
/// ```
pub fn the_pause_a_control_states() -> std::time::Duration {
    // What: the text the switch holds, parsed as a whole number of milliseconds, or nothing.
    // Why:  a value that is not a whole number names no pause, as every value of this kind does.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const milliseconds = name ? Number(name) : 0;
    // ```
    let milliseconds: Option<u64> = match crate::waits_logs_names_and_checksums_used_everywhere::the_one_read_every_test_only_switch_of_the_program_goes_through::test_only_switches::text(RUNTIME_BUILD_PAUSE_VARIABLE) {
        Some(text) => text.trim().parse::<u64>().ok(),
        None => None,
    };
    return std::time::Duration::from_millis(milliseconds.unwrap_or(0));
}
/// Where the command it runs starts.
use crate::waits_logs_names_and_checksums_used_everywhere::every_name_this_program_answers_to_and_keeps_on_disk::wrapper_names_old_and_new::COMMAND_WORD;
use crate::understanding_the_git_command_you_typed::the_control_words_policy_names_and_process_start_directory::control_words_for_the_wrapper::{
    Controls,
    no_controls,
    strip_global_controls,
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
use std::path::Path;

/// The management namespace:
///  `git monochromatic-git-policy-cli ...` is handled by the wrapper,
///  never by Git.
pub const MANAGEMENT_COMMAND: &str = COMMAND_WORD.current;

/// The line on standard error that an invocation spelled with the earlier word gets before the same output:
///  the earlier spelling works,
/// and the new one is named.
pub const EARLIER_COMMAND_WORD_NOTICE: &str = "monochromatic-git-policy-cli: `git cli-git` is the earlier spelling of this \
                                               command; `git monochromatic-git-policy-cli` does the same, so use that from now on.\n";

/// What:
///  Explain that another monochromatic-git-policy-cli wrapper selected this executable as real Git.
///       `&Path` borrows this executable's path for the message.
/// Why:
///   Forwarding again would bounce between the two wrappers forever;
///  stopping names this executable so the user can fix PATH.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function forwardedToSelf(ownExecutable: string): Action;
/// ```
fn forwarded_to_self(own_executable: &Path) -> Action {
    // `format!` builds owned text; `.as_str()` lends it to the helper.
    return failure(
        format!(
            "another monochromatic-git-policy-cli wrapper selected this monochromatic-git-policy-cli executable ({}) as real Git. \
             Forwarding again would never reach Git. Remove the extra monochromatic-git-policy-cli from PATH or \
             place the real Git executable on PATH.",
            own_executable.display()
        )
        .as_str(),
    );
}

/// What:
///  Decide the action for one invocation from injected process facts,
///  with the doctor's four host sections supplied by the caller:
///  its filesystem section,
///  its ZFS route section,
///  its owed index records section and its worktree-place section.
///       `&[OsString]` borrows the arguments after the program name;
///       `&[(OsString, OsString)]` borrows the environment as name/value pairs.
/// Why:
///   One body plans every command,
///  so the executable reads this machine's sections once and a control that compares two
///  spellings of the command word hands both the same fixture sections and one state.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function planInvocationWithSections(args: string[], environment: [string, string][], inputs: ResolutionInputs, sections: TheDoctorsSections): Action;
/// ```
pub(crate) fn plan_invocation_with_sections(
    arguments: &[OsString],
    environment: &[(OsString, OsString)],
    inputs: &ResolutionInputs,
    sections: &TheDoctorsSections<'_>,
) -> Action {
    // The directory this command was started in, already read once by the executable's entry and carried by the
    //  resolution inputs, so the planning hands it on rather than asking the process again.
    let start: crate::understanding_the_git_command_you_typed::the_control_words_policy_names_and_process_start_directory::start_directory::StartDirectory =
        crate::understanding_the_git_command_you_typed::the_control_words_policy_names_and_process_start_directory::start_directory::StartDirectory::at(inputs.current_directory.as_path());
    // `if let Some(target) = ... && cond` runs only when a forwarding wrapper left its
    // marker and that marker names this executable.
    if let Some(target) = environment_value(environment, FORWARD_TARGET_VARIABLE)
        && same_file(Path::new(&target), inputs.own_executable.as_path())
    {
        return forwarded_to_self(inputs.own_executable.as_path());
    }
    // `mut` allows the scan to record what the removed controls asked for.
    let mut global_controls: Controls = no_controls();
    // `&mut global_controls` lends the record for writing.
    let global_clean: Vec<OsString> = strip_global_controls(arguments, &mut global_controls);
    // `.as_slice()` lends the owned list as a borrowed view.
    let layout: GlobalLayout = global_layout(global_clean.as_slice());
    // What: Both spellings of the management word are answered by the wrapper; the earlier one adds one notice line.
    // Why:  The owner decided the earlier word "still works, with a one-line notice".
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const earlier = words[prefixLen] === COMMAND_WORD.earlier;
    // ```
    if layout.outcome == GlobalOutcome::Command
        && (global_clean[layout.prefix_len] == MANAGEMENT_COMMAND
            || global_clean[layout.prefix_len] == COMMAND_WORD.earlier)
    {
        let earlier_spelling: bool = global_clean[layout.prefix_len] == COMMAND_WORD.earlier;
        // What:     the four borrowed sections copied into the value the plan hands on.
        // Why:      The plan takes the sections by value, and this face borrows them so one control can hand the same sections to both spellings.
        let handed: TheDoctorsSections<'_> = TheDoctorsSections {
            filesystem: sections.filesystem,
            route: sections.route,
            owed_index_records: sections.owed_index_records,
            failed_work: sections.failed_work,
            worktree_place: sections.worktree_place,
            another_home_service: sections.another_home_service,
        };
        // `&list[a..]` borrows from index `a` on; `&list[..a]` borrows up to it.
        let answer: Action = plan_management_with_sections(
            &global_clean[layout.prefix_len + 1..],
            &global_clean[..layout.prefix_len],
            &global_controls,
            environment,
            inputs,
            handed,
            &start,
        );
        if earlier_spelling {
            return with_leading_notice(answer, Some(EARLIER_COMMAND_WORD_NOTICE));
        }
        return answer;
    }
    // A command that names the repository through a link to the 860 drive that does not resolve stops here with the plain
    // message, before Git prints its own; with no identity file the cost is one failed open.
    if let Some(stop) = repository_link_stop(
        global_clean.as_slice(),
        &layout,
        environment,
        inputs.current_directory.as_path(),
    ) {
        return stop;
    }
    // What: `match` on the resolver's `Result`: keep the selection or stop with its message.
    // Why:  Without real Git there is nothing to forward to.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // let resolved; try { resolved = resolveRealGit(inputs); } catch (e) { return failure(String(e)); }
    // ```
    let resolved: ResolvedGit = match resolve_real_git(inputs) {
        Ok(found) => found,
        Err(error) => return failure(error.to_string().as_str()),
    };
    // The merge push of an integrated race is planned again inside this process with the stacking marker set;
    //  the planning of the push it came from has already given the notice.
    let notice: Option<String> = if environment_value(environment, STACKED_PUSH_MARKER).is_some() {
        None
    } else {
        resolved.notice
    };
    let action: Action = plan_with_real_git(
        arguments,
        environment,
        resolved.path,
        global_clean,
        &layout,
        &start,
    );
    // `.as_deref()` lends the optional owned notice as an optional borrowed one.
    return with_leading_notice(action, notice.as_deref());
}

/// What:
///  Decide the action for one invocation from injected process facts,
///  reading the doctor's four host sections from this machine.
/// Why:
///   The executable supplies the host sections here,
///  and a control that compares two spellings of the command word calls `plan_invocation_with_sections`
///  with fixture sections instead,
///  so the computer's own state cannot move between its two answers.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function planInvocation(args: string[], environment: [string, string][], inputs: ResolutionInputs): Action {
///   return planInvocationWithSections(args, environment, inputs, hostSections());
/// }
/// ```
pub fn plan_invocation(
    arguments: &[OsString],
    environment: &[(OsString, OsString)],
    inputs: &ResolutionInputs,
) -> Action {
    // What:     the four sections this machine answers, which the doctor report prints after its notes.
    // Why:      The executable reads them here, so the report's own body reads no host fact.
    let sections: TheDoctorsSections<'_> = TheDoctorsSections {
        filesystem: &host_filesystem_section,
        route: &host_route_section,
        owed_index_records: &host_owed_index_records_section,
        failed_work: &host_failed_work_section,
        worktree_place: &host_worktree_place_section,
        another_home_service: &host_another_home_service_section,
    };
    return plan_invocation_with_sections(arguments, environment, inputs, &sections);
}

/// The two spellings of the management word:
///  the same behaviour,
///  and one notice line for the earlier one.
#[cfg(test)]
#[path = "entry_command_word_tests.rs"]
mod command_word_tests;

/// Plans of the announced queries,
///  `--version`,
/// `-v`,
/// `--help` and `-h`,
/// against the queries that stay exact.
#[cfg(test)]
#[path = "entry_announced_tests.rs"]
mod announced_tests;

/// Plans whose real Git is the one the commit service's unit records because `PATH` offers none.
#[cfg(test)]
#[path = "entry_fallback_tests.rs"]
mod fallback_tests;

/// Stop controls for a looping,
///  missing or uninterpretable real Git.
#[cfg(test)]
#[path = "entry_stop_tests.rs"]
mod stop_tests;

/// The slot refusals read one command line behind every global option Git accepts.
#[cfg(test)]
#[path = "entry_slot_refusals_read_every_spelling_tests.rs"]
mod slot_refusal_spellings;

/// A bare `!git` is judged for the worktree and the repository its caller's own words name.
#[cfg(test)]
#[path = "entry_shell_alias_judged_where_its_words_point_tests.rs"]
mod shell_alias_judged_where_its_words_point;

/// Decision controls and the shared fixtures stay out of the release executable.
#[cfg(test)]
#[path = "deciding_what_one_git_command_does_tests.rs"]
mod tests;
