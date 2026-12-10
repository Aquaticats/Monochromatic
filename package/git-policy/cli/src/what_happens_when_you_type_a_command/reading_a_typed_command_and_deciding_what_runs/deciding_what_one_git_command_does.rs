//! What:
//!  Decide what one `git` invocation of the native wrapper does,
//!  and perform it.
//! Why:
//!  The executable stays thin:
//!  it gathers process facts,
//!  asks this module for an
//!      action,
//!  and performs it.
//!  The decision itself is testable without replacing
//!      the test process.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // const action = planInvocation(args, env, inputs); perform(action);
//! ```

use crate::rules_about_what_a_command_may_do::rules_about_where_a_command_may_run::rule_require_root::{
    RequireRootDecision,
    decide_require_root,
};
/// The second measurement of an abort or a skip,
/// owed immediately before Git starts.
use crate::saving_copies_of_what_a_command_would_throw_away::keeping_the_copies_and_audit_of_discarded_work::abort_recheck::recheck_before_the_command;
/// The command a step hands the top level to run next.
use crate::running_the_real_git_program::running_a_git_command_reading_its_answers_and_naming_git_processes::a_command_to_run_next::NextCommand;
/// The status a usage,
/// configuration or wrapper failure ends with.
use crate::waits_logs_names_and_checksums_used_everywhere::how_long_the_program_waits_for_git_steps::an_engine_failure_exit_code::ENGINE_FAILURE_EXIT_CODE;
/// What a test-only probe of the runtime asks for.
use monochromatic_parallel_work_within_a_budget::running_independent_jobs_side_by_side::runtime_probe;
/// The seam a removal carrying two forces hands its holders over through,
/// which the crate root builds the arm for and this file carries down.
use crate::the_parts_that_run_as_root_and_the_scans_they_make::the_values_and_refusals_of_a_holder_answer_and_the_forced_removal_seam::the_holders_a_forced_removal_hands_over::TheHoldersAForceEnds;
/// The two host sections the doctor's report ends with,
/// read from this machine,
/// which the plan below hands to the report.
use crate::extra_working_folders_for_one_project::running_the_doctor_command_and_deciding_its_exit_status::doctor::{
    TheDoctorsSections,
    host_route_section,
};
use crate::what_happens_when_you_type_a_command::reading_a_typed_command_and_deciding_what_runs::the_decision_one_command_ends_in::{
    Action,
    REJECTED_EXIT_CODE,
    failure,
    with_leading_notice,
};
use crate::running_the_real_git_program::the_git_repository_and_worktree_one_command_works_on::announced_query::{
    WRAPPER_VERSION,
    announced_query,
    announcement,
};
use crate::waits_logs_names_and_checksums_used_everywhere::environment_variables_for_git_children::environment_variables_for_git_children::{
    FORWARD_TARGET_VARIABLE,
    environment_value,
    invocation_overlay,
};
use crate::running_the_real_git_program::the_git_repository_and_worktree_one_command_works_on::effective_target::default_allowed_worktree_dirs;
/// Import the sibling modules the decision combines.
use crate::what_happens_when_you_type_a_command::reading_a_typed_command_and_deciding_what_runs::entry_forward_action_planning::forward_action;
use crate::what_happens_when_you_type_a_command::reading_a_typed_command_and_deciding_what_runs::entry_push_stacking_and_lfs_upload::stack_if_push;
use crate::what_happens_when_you_type_a_command::reading_a_typed_command_and_deciding_what_runs::entry_repository_link_stop::repository_link_stop;
/// The endings of a settled or announced command,
/// and the one writer every diagnostic line of this file goes through.
use crate::what_happens_when_you_type_a_command::reading_a_typed_command_and_deciding_what_runs::entry_run_forwarded_actions::{
    finish_forwarded,
    run_announced,
    write_stream,
};
/// The report a command that stops without running its request writes.
use crate::what_happens_when_you_type_a_command::reading_a_typed_command_and_deciding_what_runs::exit_report_written::write_exit;
/// Beginning a real Git as this process.
use crate::running_the_real_git_program::running_a_git_command_reading_its_answers_and_naming_git_processes::starting_git_with_the_callers_arguments::replace_process_with_real_git;
use crate::understanding_the_git_command_you_typed::what_each_git_command_accepts::global_arguments::{
    GlobalLayout,
    GlobalOutcome,
    global_layout,
};
/// The command Git will run,
/// and where that command acts.
use crate::rules_about_what_a_command_may_do::rules_about_where_a_command_may_run::guarded_forwarded_command::GuardedForwarded;
use crate::what_happens_when_you_type_a_command::reading_a_typed_command_and_deciding_what_runs::deciding_what_a_cli_git_command_does::plan_management_with_sections;
/// The doctor's filesystem section,
///  which the executable reads from the running system.
use crate::what_happens_when_you_type_a_command::reading_a_typed_command_and_deciding_what_runs::deciding_what_a_cli_git_command_does_the_host_sections::host_filesystem_section;
/// The facts a planner needs about this process.
use crate::asking_the_commit_service_to_save_a_commit::choosing_which_git_each_start_runs::real_git::process_resolution_inputs;
use crate::asking_the_commit_service_to_save_a_commit::choosing_which_git_each_start_runs::real_git::ResolutionInputs;
use crate::asking_the_commit_service_to_save_a_commit::choosing_which_git_each_start_runs::real_git_resolution::{ResolvedGit, resolve_real_git};
use crate::running_the_real_git_program::deciding_whether_one_path_entry_is_the_real_git::deciding_if_a_path_is_real_git::same_file;
/// The locks a killed command of this repository left,
/// which are met before this command reaches Git.
use crate::waiting_your_turn_to_change_git_files::clearing_the_locks_left_by_processes_that_have_ended::abandoned_locks::meet_the_locks_of_the_working_directory;
/// The coordinated run and its one command,
/// which are steps of their own.
use crate::what_happens_when_you_type_a_command::reading_a_typed_command_and_deciding_what_runs::index_writer_forward_step::{
    CoordinatedForwardStep,
    CoordinatedStep,
    a_coordinated_run_started,
    coordinated_step,
};
/// How many finishes are entered and have not answered.
use crate::combining_two_versions_of_the_same_file::rerunning_a_merge_word_by_word::merge_second_pass_finish_nesting::FinishingDepth;
/// The linter the executable gives the Markdown policy.
/// The shipped checks and their constructor.
use crate::running_every_check_in_order::the_list_of_checks_every_commit_runs::the_list_of_shipped_checks::{
    ShippedChecks,
    guarded_forwarded,
    shipped_checks,
};
/// A forwarded command starts with no candidate content.
use crate::running_every_check_in_order::running_the_policies_at_one_point_and_deciding_the_outcome::content_offered_to_policies::LifecycleContent;
use crate::pushing_after_a_commit_and_pushing_by_hand::working_out_what_a_typed_push_would_send::typed_push_that_lost_a_race::STACKED_PUSH_MARKER;
use crate::names_kept_from_the_earlier_release::the_provider_that_asks_real_git_for_a_repository_fact::repository_facts_git_provider::{GitFacts, git_facts};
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
    let milliseconds: Option<u64> =
        crate::waits_logs_names_and_checksums_used_everywhere::the_one_read_every_test_only_switch_of_the_program_goes_through::test_only_switches::text(RUNTIME_BUILD_PAUSE_VARIABLE)
            .and_then(|text| return text.trim().parse::<u64>().ok());
    return std::time::Duration::from_millis(milliseconds.unwrap_or(0));
}
/// The variable that names the forbidden-strings rules list.
use crate::reading_what_a_commit_would_save::scanning_those_bytes_for_forbidden_strings::which_rules_files_the_scanner_loads::RULES_VARIABLE;
/// The end of a settled or plain run of the forwarded command.
use crate::running_the_real_git_program::what_a_finished_command_hands_back_and_what_a_forward_carries::a_finished_command::ForwardedRun;
/// Where the command it runs starts.
use crate::understanding_the_git_command_you_typed::the_control_words_policy_names_and_process_start_directory::start_directory::StartDirectory;
use crate::waits_logs_names_and_checksums_used_everywhere::every_name_this_program_answers_to_and_keeps_on_disk::wrapper_names_old_and_new::COMMAND_WORD;
/// The refusal of a command this wrapper is itself running as Git.
use crate::waits_logs_names_and_checksums_used_everywhere::the_chain_of_starts_and_the_cached_git_version::started_as_git::refusal_when_started_as_git;
use crate::what_happens_when_you_type_a_command::reading_a_typed_command_and_deciding_what_runs::deciding_what_a_wrapped_command_does::{
    WrappedOutcome,
    run_wrapped_command,
};
use crate::understanding_the_git_command_you_typed::the_control_words_policy_names_and_process_start_directory::control_words_for_the_wrapper::{
    Controls,
    no_controls,
    strip_global_controls,
};
use crate::extra_working_folders_for_one_project::reading_the_wrapper_words_out_of_one_invocation::wrapper_invocation::{
    StrippedInvocation,
    strip_wrapper_controls,
    the_answer_takes_no_lock,
};
/// The push of an explicit push that lost a race,
/// which is a step of its own.
use crate::what_happens_when_you_type_a_command::reading_a_typed_command_and_deciding_what_runs::the_stacking_of_a_failed_push::{
    StackingState,
    StackingStep,
    stacking_step,
};
use crate::what_happens_when_you_type_a_command::reading_a_typed_command_and_deciding_what_runs::worktree_copy_forward::run_forwarded_git;
/// What:
///  `OsString` is owned operating-system text of raw OS bytes (sibling `String`
///       must be UTF-8).
/// Why:
///   Arguments and environment values are never decoded.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // process.argv and process.env, but byte-preserving.
/// ```
use std::ffi::OsString;
/// `Path`/`PathBuf` are borrowed/owned filesystem paths of raw OS bytes.
use std::path::{
    Path,
    PathBuf,
};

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
///  stopping
///       names this executable so the user can fix PATH.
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
///  The caller's home directory from the environment,
///  if it names one.
///       `Option<PathBuf>` is "an owned path or nothing".
/// Why:
///   The tool caches exempt from linked-worktree enforcement live under the home
///       directory;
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

/// What:
///  Decide the action for one invocation from injected process facts.
///       `&[OsString]` borrows the arguments after the program name;
///       `&[(OsString, OsString)]` borrows the environment as name/value pairs.
/// Why:
///   Order matters.
///  The recursion check runs before anything else.
///  Wrapper controls
///       written before the subcommand are removed first,
///  because Git's own reading of
///       the arguments stops at them and would hide the subcommand from every later
///       decision.
///  The management namespace is answered by the wrapper.
///  Every other
///       command goes through the wrapped-command lifecycle with real Git behind it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function planInvocation(args: string[], environment: [string, string][], inputs: ResolutionInputs): Action;
/// ```
pub fn plan_invocation(
    arguments: &[OsString],
    environment: &[(OsString, OsString)],
    inputs: &ResolutionInputs,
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
        // `&list[a..]` borrows from index `a` on; `&list[..a]` borrows up to it.
        // What:     the two sections this machine answers, which the report prints after its notes.
        // Why:      The executable reads them here, so the report's own body reads no host fact and a control hands in its own.
        let sections: TheDoctorsSections<'_> = TheDoctorsSections {
            filesystem: &host_filesystem_section,
            route: &host_route_section,
        };
        let answer: Action = plan_management_with_sections(
            &global_clean[layout.prefix_len + 1..],
            &global_clean[..layout.prefix_len],
            &global_controls,
            environment,
            inputs,
            sections,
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
fn plan_with_real_git(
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
                environment,
                copy_bypassed,
                &mut checks,
            );
            return stack_if_push(action, environment, checks.push_destination.clone(), start);
        }
        WrappedOutcome::Exit {
            code,
            stderr,
        } => {
            return Action::Exit {
                code,
                // `String::new()` is empty owned text: wrapped commands report on standard error.
                stdout: String::new(),
                stderr,
            };
        }
    }
}

/// What:
///  Run one invocation with the real process facts and return its exit code.
///       `&StartDirectory` borrows the directory this command was started in,
///  read once by the executable's entry.
///       `i32` is a signed 32-bit integer,
///  the type of process exit codes.
///       Returns only when Git was not started;
///  a forwarded command never returns.
/// Why:
///   This is everything the executable's `main` does;
///  keeping it in the library
///       lets the same code be measured by tests and mutation runs.
///  It runs the invocation,
///  and then the loop below drives every step that invocation handed its work to,
///  so every command a part of the program hands up is run here
///       (`doc/planning/cli-git-source-layout-target-tree.md`,
///       "Run this next").
///
///  `forcedArm` is the arm a removal carrying two forces hands its holders to,
///  built by the crate root because no folder on the removal's own path may name the folder that holds it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function runProcess(args: string[], environment: [string, string][], start: StartDirectory, forcedArm: TheHoldersAForceEnds): number;
/// ```
pub fn run_process(
    arguments: &[OsString],
    environment: &[(OsString, OsString)],
    start: &crate::understanding_the_git_command_you_typed::the_control_words_policy_names_and_process_start_directory::start_directory::StartDirectory,
    forced_arm: &dyn TheHoldersAForceEnds,
) -> i32 {
    return drive(
        run_an_invocation(
            arguments,
            environment,
            start,
            HowItRuns::AsThePersonTyped,
            forced_arm,
        ),
        forced_arm,
    );
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub(crate) enum HowItRuns {
    /// As this process runs the command a person typed:
    /// the start's own work first,
    /// and a plain forward replaces this process.
    AsThePersonTyped,
    /// Keeping the wrapper alive:
    /// the command is planned as a person's would be,
    /// its plain forward runs as a child,
    /// and its status comes back to the step that handed it up.
    KeepingTheWrapperAlive,
}

/// What:
///  What one invocation did:
///  end with a status,
///  or hand its work to a step.
/// Why:
///   A coordinated run and a push that may stack are not finished when their command starts,
///  so the action they planned hands back the step that carries them.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type Ending = { done: number } | { handed: Pending };
/// ```
pub(crate) enum Ending {
    /// The invocation ended with this status.
    Done(i32),
    /// The action handed its work to a step.
    Handed(Pending),
}

/// What:
///  The step the loop is driving.
/// Why:
///   Each part of the program that hands commands up has its own state and its own step,
///  and the loop holds one of them at a time,
///  so the answer to all of them is one vocabulary.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type Pending = { stacking: StackingState } | { coordinated: CoordinatedForwardStep };
/// ```
pub(crate) enum Pending {
    /// The push of an explicit push that lost a race.
    Stacking(Box<StackingState>),
    /// A coordinated forwarded index writer and what follows it.
    Coordinated(Box<CoordinatedForwardStep>),
}

/// What:
///  What a step answers when it is asked what to do next.
/// Why:
///   A `Done` ends that step with a status the step below it reads,
///  and a `RunThis` hands up a command with the state to resume from.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type Answer = { done: number } | { runThis: { command: NextCommand; resume: Pending; how: HowItRuns } };
/// ```
pub(crate) enum Answer {
    /// The step ended with this status.
    Done(i32),
    /// Run this command,
    /// then ask the step again with its status.
    RunThis {
        /// The command to run.
        command: NextCommand,
        /// What to go on with once that command answered.
        resume: Box<Pending>,
        /// How the command is run.
        how: HowItRuns,
    },
}

/// What:
///  What the loop holds while it drives one run.
/// Why:
///   A step is asked for its next thing with the status of the command it handed up,
///  and a finish is entered and left on the loop's own stack,
///  so the depth every finish is held to is a value here.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type Driving = { answered?: number; finishes: FinishingDepth };
/// ```
pub(crate) struct Driving {
    /// The status of the command the step about to be asked handed up,
    /// and nothing when that step has not handed one up.
    answered: Option<i32>,
    /// How many finishes are entered and have not answered.
    finishes: FinishingDepth,
}

impl Driving {
    /// What:
    ///  A loop about to ask its first step,
    ///  with no command answered yet and no finish entered.
    /// Why:
    ///   Every run starts there,
    ///  and a finish's depth is counted from the moment it is entered.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// static nothing(): Driving { return { finishes: FinishingDepth.nothing() }; }
    /// ```
    pub(crate) fn nothing() -> Driving {
        return Driving {
            answered: None,
            finishes: FinishingDepth::nothing(),
        };
    }

    /// What:
    ///  The status the command this step handed up answered with,
    ///  taken out so one answer serves one question.
    /// Why:
    ///   A status read twice would be read by a step that never asked for it.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// takeTheAnsweredStatus(): number | undefined { const held = this.answered; this.answered = undefined; return held; }
    /// ```
    fn take_the_answered_status(&mut self) -> Option<i32> {
        let held: Option<i32> = self.answered;
        self.answered = None;
        return held;
    }

    /// What:
    ///  The status the step below reads,
    ///  once the step now being asked has answered.
    /// Why:
    ///   The loop hands each step the status of the command it handed up,
    ///  and keeps it until that step is asked.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// answeredWith(code): void { this.answered = code; }
    /// ```
    pub(crate) fn answered_with(
        &mut self,
        code: i32,
    ) {
        self.answered = Some(code);
    }
}

/// What:
///  Ask `pending` what the loop does next.
/// Why:
///   Each part of the program hands up what only it knows how to build,
///  and this is the one place that says what that answer means to the loop:
///  the merge push keeps the wrapper alive,
///  and a finish's commands are the command path a person's own command takes.
///   The coordinated step is handed this module's own ending for the command nothing had to be coordinated around,
///  because the file that decides that ending may not name this folder.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function ask(pending: Pending, driving: Driving, forcedArm: TheHoldersAForceEnds): Answer
/// ```
pub(crate) fn ask(
    pending: Pending,
    driving: &mut Driving,
    forced_arm: &dyn TheHoldersAForceEnds,
) -> Answer {
    let answered: Option<i32> = driving.take_the_answered_status();
    return match pending {
        Pending::Stacking(state) => {
            match stacking_step(*state, answered, &mut std::io::stderr(), forced_arm) {
                StackingStep::Done(code) => Answer::Done(code),
                StackingStep::RunThis {
                    command,
                    resume,
                } => Answer::RunThis {
                    command,
                    resume: Box::new(Pending::Stacking(resume)),
                    how: HowItRuns::KeepingTheWrapperAlive,
                },
            }
        }
        Pending::Coordinated(state) => {
            match coordinated_step(
                state,
                answered,
                &mut driving.finishes,
                forced_arm,
                become_the_persons_command,
            ) {
                CoordinatedStep::Done(code) => Answer::Done(code),
                CoordinatedStep::RunThis {
                    command,
                    resume,
                } => Answer::RunThis {
                    command,
                    resume: Box::new(Pending::Coordinated(resume)),
                    how: HowItRuns::AsThePersonTyped,
                },
            }
        }
    };
}

fn status_of_forwarded(run: ForwardedRun) -> i32 {
    return match run {
        ForwardedRun::Ran(code) => code,
        // A push the person's Git was killed in keeps a status of its own here: what the stacked run needs is whether the
        //  push failed, and a shell's report of the death is 128 + the signal.
        ForwardedRun::Killed(signal) => crate::running_the_real_git_program::running_a_git_command_reading_its_answers_and_naming_git_processes::starting_git_with_the_callers_arguments::SIGNAL_EXIT_BASE + signal,
        ForwardedRun::Failed {
            stderr,
            code,
        } => {
            write_stream(&mut std::io::stderr(), stderr.as_str());
            code
        }
    };
}

/// What:
///  The overlay a command a step handed up runs with:
///  what the planner asked for and the marker of a push of an integrated merge.
/// Why:
///   Git and its hooks must see the marker,
///   as they did when the merge push was a separate process,
///  and the child inherits this process's environment rather than the marked one the planner read.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const overlay = [...askedFor, [CLI_GIT_STACKED_PUSH, '1']];
/// ```
fn overlay_with_the_marker(mut overlay: Vec<(OsString, OsString)>) -> Vec<(OsString, OsString)> {
    overlay.push((OsString::from(STACKED_PUSH_MARKER), OsString::from("1")));
    return overlay;
}

/// What:
///  Run the command the person typed as this process:
///  the second measurement of an abort,
///  the relay a typed network command gets,
///  and the process replacement.
/// Why:
///   A plain forward is what a person's command has always been,
///  and the coordinated run's own fallback is that same ending,
///  so both ask this one function rather than repeating it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function becomeThePersonsCommand(git, argv, env): number
/// ```
pub(crate) fn become_the_persons_command(
    real_git: &Path,
    arguments: &[OsString],
    overlay: &[(OsString, OsString)],
) -> i32 {
    // The second measurement of an abort or a skip, immediately before the command the person typed:
    //  work that appeared after the policy pass stops the command here, and nothing was changed.
    let refusal: Option<String> = recheck_before_the_command();
    if let Some(text) = refusal.as_deref() {
        write_stream(&mut std::io::stderr(), text);
        return REJECTED_EXIT_CODE;
    }
    // What: A typed network command whose remote ssh carries relays Git's error stream and names the next step
    //       after a refusal; every other command keeps the process replacement it has today.
    // Why:  Only a command ssh carries is relayed
    //       (`doc/decision/cli-git-typed-network-command-relays-at-a-new-host-key.md`).
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const relayed = relayWhenSshCarries(git, argv, env, 'person');
    // if (relayed?.ran !== undefined) return relayed.ran; if (relayed?.error) return reportCannotStart(relayed.error);
    // ```
    #[cfg(unix)]
    match crate::relaying_what_git_writes_while_a_typed_command_runs::relaying_gits_error_stream_while_a_typed_network_command_runs::relay_when_ssh_carries(
        real_git,
        arguments,
        overlay,
        crate::waits_logs_names_and_checksums_used_everywhere::the_hooks_off_arguments_and_the_request_and_reply_of_one_git_run::hooks_off::StartOwner::Person,
    ) {
        Some(Ok(ending)) => return ending.exit_code(),
        Some(Err(error)) => return become_report(real_git, &error),
        None => {}
    }
    return become_git(real_git, arguments, overlay);
}

/// What:
///  Become real Git,
///  or report why this process could not.
/// Why:
///   A plain forward is the process replacement a person's command has always been,
///  and a Git that cannot be started is one report in every arm that starts one.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function becomeGit(realGit, arguments, overlay): number { try { exec(realGit, arguments, overlay); } catch (e) { report(e); } return ENGINE_FAILURE_EXIT_CODE; }
/// ```
fn become_git(
    real_git: &Path,
    arguments: &[OsString],
    overlay: &[(OsString, OsString)],
) -> i32 {
    let error: std::io::Error = replace_process_with_real_git(real_git, arguments, overlay);
    write_stream(
        &mut std::io::stderr(),
        format!(
            "monochromatic-git-policy-cli: cannot start {}: {error}. Hint: if you moved or upgraded Git, check that the file exists and is executable with `ls -l {}`, \
             then reinstall Git or the wrapper; no Git command ran.\n",
            real_git.display(),
            monochromatic_fix_packages_after_copying_a_folder::repairing_installed_packages::quoting_bytes_for_a_shell_command::shell_quote(real_git.as_os_str().as_encoded_bytes())
        )
        .as_str(),
    );
    return ENGINE_FAILURE_EXIT_CODE;
}

/// What:
///  Perform the action one invocation planned,
///  and say whether it ended or handed a step up.
/// Why:
///   Every arm is the one a person's own command takes,
///  and the only difference the loop's two ways of running a command make is in a plain forward:
///  keeping the wrapper alive means running it as a child and answering its status.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function runTheAction(action: Action, how: HowItRuns, forcedArm: TheHoldersAForceEnds): Ending
/// ```
pub(crate) fn run_the_action(
    action: Action,
    how: HowItRuns,
    forced_arm: &dyn TheHoldersAForceEnds,
) -> Ending {
    return match action {
        Action::Forward {
            real_git,
            arguments,
            overlay,
            stderr,
        } => {
            write_stream(&mut std::io::stderr(), stderr.as_str());
            if how == HowItRuns::KeepingTheWrapperAlive {
                return Ending::Done(status_of_forwarded(run_forwarded_git(
                    real_git.as_path(),
                    arguments.as_slice(),
                    overlay_with_the_marker(overlay).as_slice(),
                    None,
                    forced_arm,
                )));
            }
            Ending::Done(become_the_persons_command(
                real_git.as_path(),
                arguments.as_slice(),
                overlay.as_slice(),
            ))
        }
        Action::ForwardCoordinated {
            forward,
            stderr,
        } => {
            write_stream(&mut std::io::stderr(), stderr.as_str());
            // What: the coordinated run is a step, so what follows its command waits for the top level to run each command.
            // Why:  A finish of a stopped operation makes commands only the top level runs.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // return { handed: { coordinated: aCoordinatedRunStarted(forward) } };
            // ```
            Ending::Handed(Pending::Coordinated(a_coordinated_run_started(forward)))
        }
        Action::ForwardAnnounced {
            real_git,
            arguments,
            overlay,
            announcement,
            stderr,
        } => {
            write_stream(&mut std::io::stderr(), stderr.as_str());
            Ending::Done(run_announced(
                real_git.as_path(),
                arguments.as_slice(),
                overlay.as_slice(),
                announcement.as_str(),
            ))
        }
        Action::ForwardSettled {
            real_git,
            arguments,
            overlay,
            copy,
            stderr,
        } => {
            write_stream(&mut std::io::stderr(), stderr.as_str());
            let copy_facts = Some(&*copy);
            if how == HowItRuns::KeepingTheWrapperAlive {
                return Ending::Done(status_of_forwarded(run_forwarded_git(
                    real_git.as_path(),
                    arguments.as_slice(),
                    overlay_with_the_marker(overlay).as_slice(),
                    copy_facts,
                    forced_arm,
                )));
            }
            Ending::Done(finish_forwarded(run_forwarded_git(
                real_git.as_path(),
                arguments.as_slice(),
                overlay.as_slice(),
                copy_facts,
                forced_arm,
            )))
        }
        Action::ForwardPush {
            forward,
            stderr,
        } => {
            write_stream(&mut std::io::stderr(), stderr.as_str());
            Ending::Handed(Pending::Stacking(Box::new(
                StackingState::TheCommandItself(forward),
            )))
        }
        Action::Exit {
            code,
            stdout,
            stderr,
        } => Ending::Done(write_exit(code, stdout.as_bytes(), stderr.as_bytes())),
        Action::ExitBytes {
            code,
            stdout,
            stderr,
        } => Ending::Done(write_exit(code, stdout.as_slice(), stderr.as_slice())),
    };
}

/// What:
///  The one report a Git that could not be started gets,
///  whichever way this process tried to start it.
/// Why:
///   The relayed start and the process replacement fail for the same reasons,
///  and one refusal must not be worded two ways.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function reportCannotStart(git, error): number
/// ```
fn become_report(
    real_git: &Path,
    error: &std::io::Error,
) -> i32 {
    write_stream(
        &mut std::io::stderr(),
        format!(
            "monochromatic-git-policy-cli: cannot start {}: {error}. Hint: if you moved or upgraded Git, check that the file exists and is executable with `ls -l {}`, \
             then reinstall Git or the wrapper; no Git command ran.\n",
            real_git.display(),
            monochromatic_fix_packages_after_copying_a_folder::repairing_installed_packages::quoting_bytes_for_a_shell_command::shell_quote(real_git.as_os_str().as_encoded_bytes())
        )
        .as_str(),
    );
    return ENGINE_FAILURE_EXIT_CODE;
}

pub(crate) fn run_an_invocation(
    arguments: &[OsString],
    environment: &[(OsString, OsString)],
    start: &StartDirectory,
    how: HowItRuns,
    forced_arm: &dyn TheHoldersAForceEnds,
) -> Ending {
    if how == HowItRuns::AsThePersonTyped {
        // The test-only runtime probe answers before anything else of the wrapper runs (nothing in production sets its
        // variable).
        // The switch is read here, in the program, and the probe is asked for by the value it holds
        //  (`foundation/runtime_probe.rs` names no variable of this program's).
        let probe_asked: Option<OsString> =
            crate::waits_logs_names_and_checksums_used_everywhere::the_one_read_every_test_only_switch_of_the_program_goes_through::test_only_switches::value_in(environment, RUNTIME_PROBE_VARIABLE);
        if runtime_probe::is_requested(probe_asked) {
            return Ending::Done(runtime_probe::run());
        }
        // From here on every real-Git start of this process runs with traditional hooks off.
        crate::waits_logs_names_and_checksums_used_everywhere::the_hooks_off_arguments_and_the_request_and_reply_of_one_git_run::hooks_off::activate();
        // What: The locks a killed command of this repository left are met here, before this command reaches Git, unless
        //  the invocation's whole answer takes no lock of the repository.
        // Why:  A lock whose holder the wrapper's own record proves gone protects nothing, and waiting a minute for that
        //       process would be a wait the wrapper could have known to skip. Nothing is cleared on a proof that is not
        //       complete, so a lock of a live Git, of an editor, or of another machine keeps the bounded wait and the
        //       report it always had. The invocations that skip it take no lock and meet none, so the pass changes
        //       nothing they could say: the namespace's own help question, whose answer is a constant (measured
        //       2026-11-29, that pass cost 1158.2 ms of a 1163.3 ms `--help` answer under this machine's I/O pressure and
        //       the same answer in a folder outside any repository took 5.1 ms,
        //       `doc/troubleshooting/pi-run-starts-that-ended-without-a-run.md`,
        //       "A start refused because the wrapper answered slowly", and the launcher's preflight asks exactly that
        //       question before it starts a session), one of Git's global queries, and a read-only subcommand that
        //       writes no index, reference, `HEAD`, `packed-refs`, shallow file or reftable list
        //       (`wrapper_invocation::the_answer_takes_no_lock`, and
        //       `doc/which-forwarded-commands-take-no-lock.md`).
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // if (!theAnswerTakesNoLock(arguments)) meetTheLocksOfTheWorkingDirectory(environment, start);
        // ```
        if !the_answer_takes_no_lock(arguments) {
            meet_the_locks_of_the_working_directory(environment, start);
        }
    }
    let action: Action = match process_resolution_inputs(environment, start) {
        // A monochromatic-git-policy-cli executable that a wrapper started as Git stops before it plans anything or
        // starts anything.
        Ok(inputs) => {
            match refusal_when_started_as_git(environment, inputs.own_executable.as_path()) {
                Some(refusal) => failure(refusal.as_str()),
                None => plan_invocation(arguments, environment, &inputs),
            }
        }
        Err(error) => failure(
            format!(
                "cannot determine this executable or the current directory, so real Git \
                 cannot be selected safely: {error}"
            )
            .as_str(),
        ),
    };
    return run_the_action(action, how, forced_arm);
}

fn run_what_a_step_handed_up(
    command: &NextCommand,
    how: HowItRuns,
    forced_arm: &dyn TheHoldersAForceEnds,
) -> Ending {
    let start: StartDirectory = StartDirectory::read_from_the_process();
    return run_an_invocation(
        command.arguments.as_slice(),
        command.environment.as_slice(),
        &start,
        how,
        forced_arm,
    );
}

/// What:
///  Drive one step,
///  and everything it hands up,
///  to its end,
///  and answer the status the outermost invocation ends with.
/// Why:
///   A step answers `Done` when it is over,
///  and then the step that handed a command up reads that status;
///  a command that stops and hands one up itself is run on the stack above the one that asked for it,
///  so the order of commands is the order the parts asked for them in.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function drive(first: Ending, forcedArm: TheHoldersAForceEnds): number
/// ```
pub(crate) fn drive(
    first: Ending,
    forced_arm: &dyn TheHoldersAForceEnds,
) -> i32 {
    let mut driving: Driving = Driving::nothing();
    // The steps that handed a command up and wait for its status, outermost first.
    let mut waiting: Vec<Box<Pending>> = Vec::new();
    let (mut pending, mut answered): (Option<Pending>, Option<i32>) = match first {
        Ending::Done(code) => return code,
        Ending::Handed(step) => (Some(step), None),
    };
    loop {
        // What: `held` is the step the loop asks, which is set on every path below.
        // Why:  A loop that lost it would ask a step that was never handed to it.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const held = pending; pending = undefined;
        // ```
        let Some(held) = pending.take() else {
            std::unreachable!("the loop asks a step it was handed");
        };
        if let Some(code) = answered.take() {
            driving.answered_with(code);
        }
        match ask(held, &mut driving, forced_arm) {
            Answer::Done(code) => match waiting.pop() {
                // A step answered, so the step below it reads that status.
                Some(below) => {
                    pending = Some(*below);
                    answered = Some(code);
                }
                // The outermost step answered, and that is the invocation's status.
                None => return code,
            },
            Answer::RunThis {
                command,
                resume,
                how,
            } => {
                waiting.push(resume);
                match run_what_a_step_handed_up(&command, how, forced_arm) {
                    // The command ended, so the step that handed it up reads its status.
                    Ending::Done(code) => {
                        let Some(below) = waiting.pop() else {
                            std::unreachable!(
                                "the step that handed a command up waits for its status"
                            );
                        };
                        pending = Some(*below);
                        answered = Some(code);
                    }
                    // The command stopped and handed one up itself, which the loop runs first.
                    Ending::Handed(inner) => {
                        pending = Some(inner);
                        answered = None;
                    }
                }
            }
        }
    }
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
