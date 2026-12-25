//! What:
//!  The thin native monochromatic-git-policy-cli executable.
//! Why:
//!  Process facts are gathered once here;
//!  every decision lives in the library.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! process.exit(runProcess(process.argv.slice(2), Object.entries(process.env), startDirectory));
//! ```

/// The wait at the end of this process for the diagnostic lines it handed to their own thread.
use git_policy_cli::waits_logs_names_and_checksums_used_everywhere::lines_printed_for_the_person::diagnostic_lines_off_the_calling_thread::write_what_waits as write_every_diagnostic_line_that_waits;
/// The wait at the end of this process for the log lines it handed to their own thread.
use git_policy_cli::what_the_wrapper_and_the_commit_helper_say_to_each_other::log_lines_of_the_commit_service::service_log_lines_off_the_calling_thread::{
    WAIT_BEFORE_AN_EXIT,
    write_what_waits,
};
/// The one module that decides a root-mode start,
/// in a Linux build only.
#[cfg(target_os = "linux")]
use git_policy_cli::the_parts_that_run_as_root_and_the_scans_they_make::the_root_modes_that_attach_and_unmount_zfs_clones::root_mode_names::{
    self,
    RootModeStart,
};
/// What:
///  `OsString` is owned operating-system text of raw OS bytes (sibling `String` must be UTF-8).
/// Why:
///   Arguments and environment values reach Git exactly as the caller gave them.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // process.argv / process.env, but byte-preserving.
/// ```
use std::ffi::OsString;

/// What:
///  The program entry point:
///  collect arguments and environment,
///  run,
///  exit.
/// Why:
///   `args_os`/`vars_os` never decode,
///  so non-UTF-8 arguments neither panic nor change.
///  A forwarded command replaces this process and never reaches the exit.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function main(): never { const code = runProcess(argv, env, startDirectory); writeWhatWaits(WAIT_BEFORE_AN_EXIT); process.exit(code); }
/// ```
fn main() {
    // What: the words and the bound this program's diagnostics are said under, stated once before any line.
    // Why:  the prefix and the ceiling are this program's own, so the library that writes the lines spells neither,
    //       and a line said before this call would carry the wrong word in its program field.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // stateTheWords({ messagePrefix: MESSAGE_PREFIX.current, longestWait: WAIT_BEFORE_AN_EXIT });
    // ```
    git_policy_cli::waits_logs_names_and_checksums_used_everywhere::lines_printed_for_the_person::diagnostic_lines_off_the_calling_thread::state_the_words(
        git_policy_cli::waits_logs_names_and_checksums_used_everywhere::lines_printed_for_the_person::diagnostic_lines_off_the_calling_thread::DiagnosticWords {
            message_prefix: git_policy_cli::waits_logs_names_and_checksums_used_everywhere::every_name_this_program_answers_to_and_keeps_on_disk::wrapper_names_old_and_new::MESSAGE_PREFIX
                .current,
            longest_wait: WAIT_BEFORE_AN_EXIT,
        },
    );
    // What: the one output layer this program installs, so every line said through a tracer reaches the person in the
    //       shape this program has always printed.
    // Why:  a lifted library names no file of this program, so its lines exist only after the program that runs it
    //       installs an output, and the first such line may come before any line of the program's own.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // installTheOutputLayer();
    // ```
    git_policy_cli::waits_logs_names_and_checksums_used_everywhere::lines_printed_for_the_person::debug_and_warning_lines_on_standard_error::install_the_output_layer();
    // What: the function that says one line as an entry of the service's log, which the output layer calls for a line
    //       that asks for that route.
    // Why:  the layer stands in `foundation/`, which may use no file of `service/`, and a process that states none says
    //       its plain diagnostic line instead; this is the program's answer, stated where it states its words.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // stateTheServiceLogEntry(sayItAsTheServiceLogSaysIt);
    // ```
    git_policy_cli::waits_logs_names_and_checksums_used_everywhere::lines_printed_for_the_person::debug_and_warning_lines_on_standard_error::state_the_service_log_entry(
        git_policy_cli::what_the_wrapper_and_the_commit_helper_say_to_each_other::log_lines_of_the_commit_service::service_timing_log_entry::say_it_as_the_service_log_says_it,
    );
    // What: the pause a control armed for the runtime's build, read here because the switch is this program's.
    // Why:  the library that builds the runtime names no program setting, so the value arrives from here
    //       (`what_happens_when_you_type_a_command/reading_a_typed_command_and_deciding_what_runs/deciding_what_one_git_command_does.rs`, `RUNTIME_BUILD_PAUSE_VARIABLE`).
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // stateThePause(thePauseAControlStates());
    // ```
    monochromatic_parallel_work_within_a_budget::running_independent_jobs_side_by_side::the_build_of_the_process_runtime::state_the_pause(
        git_policy_cli::what_happens_when_you_type_a_command::reading_a_typed_command_and_deciding_what_runs::deciding_what_one_git_command_does::the_pause_a_control_states(),
    );
    // The one argument-vector read the owner's answer needs; `clippy.toml` bans the call in every
    // other file, and this allow is the one it names.
    #[allow(clippy::disallowed_methods)]
    let arguments: Vec<OsString> = std::env::args_os().collect();
    // The handler is the crate's Linux-only module, like the mount table it reads, so the root
    // modes exist only in a Linux build and every other target keeps the wrapper's one mode.
    #[cfg(target_os = "linux")]
    {
        match root_mode_names::root_mode_start(arguments.as_slice()) {
            RootModeStart::Wrapper => {}
            RootModeStart::Arguments(mode_arguments) => {
                git_policy_cli::what_happens_when_you_type_a_command::reading_a_typed_command_and_deciding_what_runs::message_when_the_program_panics::install_payload_free_panic_hook();
                let code: i32 = git_policy_cli::removing_a_worktree_clone_and_settling_what_it_leaves::running_the_root_handler_and_the_sweep_it_begins::run(mode_arguments);
                end_after_the_log(code);
            }
            RootModeStart::Refused(misuse) => {
                git_policy_cli::what_happens_when_you_type_a_command::reading_a_typed_command_and_deciding_what_runs::message_when_the_program_panics::install_payload_free_panic_hook();
                let code: i32 =
                    git_policy_cli::removing_a_worktree_clone_and_settling_what_it_leaves::running_the_root_handler_and_the_sweep_it_begins::refuse_root_mode_misuse(misuse);
                end_after_the_log(code);
            }
        }
    }
    // The service check and the wrapper's own entry both read the arguments after the program name,
    // and the whole vector is what the root-mode decision reads, so the name is dropped once here.
    let handed: &[OsString] = arguments.get(1..).unwrap_or_default();
    // The service mode is chosen by the leading words (`monochromatic-git-policy-cli service run`), never by the name
    // this program was started as, and before anything else of the wrapper runs: the service's process setup is its
    // own, and the wrapper's start never takes it (doc/planning/cli-git-resident-service.md, "One executable").
    if git_policy_cli::what_happens_when_you_type_a_command::running_the_background_commit_service_and_the_work_after_each_commit::service_main::is_service_start(handed) {
        let code: i32 = match git_policy_cli::what_happens_when_you_type_a_command::running_the_background_commit_service_and_the_work_after_each_commit::service_main::service_options(handed) {
            Ok(options) => git_policy_cli::what_happens_when_you_type_a_command::running_the_background_commit_service_and_the_work_after_each_commit::service_main::run(options.as_slice()),
            Err(word) => {
                git_policy_cli::service_error!(
                    "an argument of the service is not text: {}",
                    word.to_string_lossy()
                );
                git_policy_cli::what_happens_when_you_type_a_command::running_the_background_commit_service_and_the_work_after_each_commit::service_main::EXIT_REFUSED
            }
        };
        end_after_the_log(code);
    }
    // The linked scanner's catch boundaries run after the panic hook, so a hook that never
    // prints a panic's message is installed before anything can scan.
    git_policy_cli::what_happens_when_you_type_a_command::reading_a_typed_command_and_deciding_what_runs::message_when_the_program_panics::install_payload_free_panic_hook();
    // `vars_os` yields every environment entry as an undecoded name/value pair.
    let environment: Vec<(OsString, OsString)> = std::env::vars_os().collect();
    // The one read of the directory this command was started in: every reader of it is handed this value instead of
    //  asking the process again, so no second read can answer with a directory another thread of this process moved.
    let start_directory: git_policy_cli::understanding_the_git_command_you_typed::the_control_words_policy_names_and_process_start_directory::start_directory::StartDirectory =
        git_policy_cli::understanding_the_git_command_you_typed::the_control_words_policy_names_and_process_start_directory::start_directory::StartDirectory::read_from_the_process();
    // `i32` is the signed 32-bit type of process exit codes.
    // What: the one arm a removal carrying two forces hands its holders to, built here.
    // Why:  No folder on the removal's own command path may name the folder that holds the arm, and the
    //  crate root may, so the value starts here and is threaded down every frame to the removal's completion.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const forcedArm = new TheForcedArmThisBuildHas();
    // const code = runProcess(argv, env, startDirectory, forcedArm);
    // ```
    let forced_arm: git_policy_cli::removing_a_worktree_clone_and_settling_what_it_leaves::removing_a_clone_the_kernel_will_not_release::the_holders_a_force_ends::TheForcedArmThisBuildHas =
        git_policy_cli::removing_a_worktree_clone_and_settling_what_it_leaves::removing_a_clone_the_kernel_will_not_release::the_holders_a_force_ends::TheForcedArmThisBuildHas;
    let code: i32 = git_policy_cli::what_happens_when_you_type_a_command::reading_a_typed_command_and_deciding_what_runs::deciding_what_one_git_command_does_the_run_and_the_steps_it_drives::run_process(
        handed,
        environment.as_slice(),
        &start_directory,
        &forced_arm,
    );
    end_after_the_log(code);
}

/// What:
///  Waits,
///  bounded,
///  for the lines this process handed to its log thread,
///  then ends it.
/// Why:
///   A line written by a thread of its own is not written yet when the exit arrives,
/// and `std::process::exit` ends that thread where it stands:
/// the refusals of 2026-11-14 printed no byte at all in most runs,
/// so a person saw a status and no reason (`service_log_lines_off_the_calling_thread.rs`).
/// The bound keeps the promise a stream nobody drains was given in the first place:
/// no caller waits for the reader,
/// and the end of the process waits at most this once.
/// Nothing is started or waited for when no line was ever handed over,
/// which is every ordinary wrapper command.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function endAfterTheLog(code: number): never { writeWhatWaits(WAIT_BEFORE_AN_EXIT); process.exit(code); }
/// ```
fn end_after_the_log(code: i32) -> ! {
    // What: whatever each writer thread has not reached its stream yet, waited for once each.
    // Why:  a diagnostic and a service log line are both written by a thread of their own, and a process that ends at once
    //       would lose the last of them; each wait is bounded by the same figure, and a process that said no line starts no
    //       thread and waits for nothing.
    let _diagnosed: bool = write_every_diagnostic_line_that_waits(WAIT_BEFORE_AN_EXIT);
    let _written: bool = write_what_waits(WAIT_BEFORE_AN_EXIT);
    // What: the last lines this service wrote through its capped log's pipe, waited for under the same bound.
    // Why:  `std::process::exit` ends the log thread where it stands, so the last line of a refused or ended service would
    //       otherwise be lost.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // waitForTheCappedLog(WAIT_BEFORE_AN_EXIT);
    // ```
    git_policy_cli::what_the_wrapper_and_the_commit_helper_say_to_each_other::finding_starting_and_ending_the_commit_service_and_removing_the_scratch_tree_after_its_landing::service_server_log_file_of_an_instance::wait_for_the_capped_log(WAIT_BEFORE_AN_EXIT);
    std::process::exit(code);
}
