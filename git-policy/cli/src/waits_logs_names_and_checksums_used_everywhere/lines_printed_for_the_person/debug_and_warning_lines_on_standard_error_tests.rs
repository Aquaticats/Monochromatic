//! Controls for the door over a diagnostic line's words:
//! with the verbose switch on,
//! a debug record and a warning reach standard error with the userinfo of a URL masked,
//! and with it off only the warning appears.
//!
//! The words themselves are controlled beside the file that holds them
//! (`the_words_of_a_diagnostic_line_and_the_lines_this_thread_wrote_tests.rs`):
//! one line per record,
//! the exact values the two switches answer to,
//! and the userinfo staying off a line.
//!
//! A child of this file ends as the program ends
//! (`every_line_a_child_says_reaches_the_parent_when_the_child_ends_as_the_program_does`):
//! a line is written by a thread of its own,
//! so a body that returns and lets its process end loses the lines that thread had not reached,
//! and each body here writes what waits before it returns,
//! as `end_after_the_log` of `main.rs` does.
//! A body written without that wait is no theory:
//! whole library runs of 2026-12-08 lost a line that way three times,
//! once in each of the two bodies `44c763b158` mended,
//! and three times in the fall-back's own body,
//! which that commit did not touch.
//! No whole run lost many lines at once,
//! which is why the loss control below makes that loss happen on purpose.

use super::*;
/// The program's own ceiling for one diagnostic line,
///  which is the bound each child body of this file hands the wait at its end.
use crate::waits_logs_names_and_checksums_used_everywhere::how_long_the_program_waits_for_git_steps::longest_waits::WARNING_WRITE_CEILING;
/// Reading the child's stream of lines from a thread of this control's own,
///  which is what lets it drain while the child is still there to write.
use std::io::Read as _;

/// The user and the password of the URL in the fake Git output;
/// neither is a real credential.
const FAKE_USER: &str = "fake-user";
/// The fake password,
/// short enough that the repository scanner's `url-userinfo-credential` rule does not match it.
const FAKE_PASSWORD: &str = "fakepass1";

/// What Git says when a remote refuses:
/// its words carry the remote's URL with userinfo.
///
/// A copy of the function of the same name beside the words' own control:
/// the two controls sit in two sidecars after the words moved out of this file,
/// and neither sidecar reaches the other's items.
fn git_words_naming_a_remote() -> String {
    return format!(
        "git fetch said: fatal: unable to access 'https://{FAKE_USER}:{FAKE_PASSWORD}@example.invalid/team/repo.git/': 403"
    );
}

/// The variable that marks the child process of the stream controls.
const CHILD_VARIABLE: &str = "CLI_GIT_DIAGNOSTIC_CHILD";

/// What the child prints,
/// so the parent can tell that its stream was read.
const CHILD_TAG: &str = "streamControl";

/// The variable that marks the child process of the many-line control.
const MANY_LINES_CHILD_VARIABLE: &str = "CLI_GIT_DIAGNOSTIC_MANY_LINES_CHILD";

/// What the many-line child says on its standard output once it has said every line of its own:
/// the report this control waits for before it reads that child's standard error.
/// Gotcha:
///  libtest writes the line naming the test it runs on standard output before it runs it,
///  and that line carries no newline of its own,
///  so the report is found in a line and never at its start.
const MANY_LINES_REPORT_TAG: &str = "manyLinesSaid";

/// What:
///  How many warning lines the many-line child says:
///  the queue's own capacity (`QUEUED_LINES`).
/// Why:
///   The queue takes every line and drops none up to its capacity,
///  so a body that says exactly that many is short of nothing for a reason other than the end of its process,
///  and a parent that reads fewer has read what the writing thread lost.
///  A larger count would have the queue drop lines,
///  and a shortfall would then say nothing about the end.
const MANY_LINES: usize = crate::waits_logs_names_and_checksums_used_everywhere::lines_printed_for_the_person::diagnostic_lines_off_the_calling_thread::QUEUED_LINES;

/// What:
///  The bytes of filler each of those lines carries beyond its own fields.
/// Why:
///   `MANY_LINES` of these are sixteen times the 65,536 bytes a pipe holds
///  (`child_test_process::what_the_pipe_holds` names that figure for a child's stream),
///  so a body that hands them over leaves most of them unwritten when it returns:
///  the writing thread cannot have put more than a sixteenth of them in the stream,
///  and what it did put there is what a reader that starts at the end finds.
const MANY_LINE_FILLER_BYTES: usize = 4 * 1024;

/// What:
///  The path libtest answers to for this module's test `test_name`:
///  the module path without the crate's own first segment,
///  and the function's name.
/// Why:
///   `--exact` matches that text and nothing else,
///  so the path is built once here instead of at each control that starts a child of this file.
fn a_child_runs(test_name: &str) -> String {
    let module: &str = module_path!();
    return format!(
        "{}::{test_name}",
        module
            .split_once("::")
            .map_or(module, |(_, rest)| return rest)
    );
}

/// The body the parent starts in a child:
/// it prints one debug and one warning line carrying Git's words,
///  and ends as the program ends,
///  by writing what waits.
/// Run without the child's variable it returns at once and checks nothing.
#[test]
fn child_prints_a_debug_and_a_warning_line_naming_a_remote() {
    if std::env::var_os(CHILD_VARIABLE).is_none() {
        return;
    }
    debug(CHILD_TAG, git_words_naming_a_remote().as_str());
    warn(CHILD_TAG, git_words_naming_a_remote().as_str());
    // What: the end of this body is the end of the program's process, which waits once for what it handed over.
    // Why:  a diagnostic line is written by a thread of its own, and a process that ends at once ends that thread
    //       where it stands: whole library runs of 2026-12-08 lost this body's warning line that way, and the parent's
    //       assertion reads an empty stream for it.
    assert!(
        crate::waits_logs_names_and_checksums_used_everywhere::lines_printed_for_the_person::diagnostic_lines_off_the_calling_thread::write_what_waits(
            WARNING_WRITE_CEILING
        ),
        "the two lines this body said are in the stream before it returns"
    );
}

/// The body `every_line_a_child_says_reaches_the_parent_when_the_child_ends_as_the_program_does` starts:
/// it says `MANY_LINES` warning lines,
///  reports on its standard output when it has said them all,
///  and ends as the program ends,
///  by writing what waits.
/// Run without the child's variable it returns at once and checks nothing.
#[test]
fn child_says_many_warning_lines_and_reports_when_it_has_said_them() {
    if std::env::var_os(MANY_LINES_CHILD_VARIABLE).is_none() {
        return;
    }
    let filler: String = "x".repeat(MANY_LINE_FILLER_BYTES);
    for _line in 0..MANY_LINES {
        warn(CHILD_TAG, filler.as_str());
    }
    // The report comes before this body ends, and the parent reads the child's standard error only after it.
    println!("{MANY_LINES_REPORT_TAG} {MANY_LINES}");
    // What: the end of this body is the end of the program's process, which waits once for what it handed over.
    // Why:  without it most of the lines this body said are lost, which is what the parent counts
    //       (`every_line_a_child_says_reaches_the_parent_when_the_child_ends_as_the_program_does`).
    assert!(
        crate::waits_logs_names_and_checksums_used_everywhere::lines_printed_for_the_person::diagnostic_lines_off_the_calling_thread::write_what_waits(
            WARNING_WRITE_CEILING
        ),
        "every line this body said is in the stream before it returns"
    );
}

/// Standard error of a child that runs the test binary on `child_prints_a_debug_and_a_warning_line_naming_a_remote`,
///  with the verbose switch set or removed.
fn child_stderr(verbose: bool) -> String {
    let path: String = a_child_runs("child_prints_a_debug_and_a_warning_line_naming_a_remote");
    let mut environment: Vec<(&str, &std::ffi::OsStr)> =
        vec![(CHILD_VARIABLE, std::ffi::OsStr::new("1"))];
    if verbose {
        environment.push(("MONOCHROMATIC_VERBOSE", std::ffi::OsStr::new("true")));
    }
    // The warning switch is never inherited, and neither is the verbose one in the arm that must run without it.
    let mut cleared: Vec<&str> = vec!["MONOCHROMATIC_WARN"];
    if !verbose {
        cleared.push("MONOCHROMATIC_VERBOSE");
    }
    // The child's pass is this control's assertion; what this reads is its standard error.
    let output: std::process::Output =
        monochromatic_disposable_test_folders::folders_child_processes_and_sinks_a_test_throws_away::child_test_process::passed(monochromatic_disposable_test_folders::folders_child_processes_and_sinks_a_test_throws_away::child_test_process::ChildTest {
            exact_test: path.as_str(),
            environment: environment.as_slice(),
            cleared_environment: cleared.as_slice(),
            ..monochromatic_disposable_test_folders::folders_child_processes_and_sinks_a_test_throws_away::child_test_process::ChildTest::default()
        });
    return String::from_utf8_lossy(output.stderr.as_slice()).into_owned();
}

/// With the verbose switch on,
/// the debug line Git's words ride in reaches standard error with the userinfo masked;
///  the warning line is masked too,
///  and with the switch off only the warning appears.
#[test]
fn git_words_in_a_verbose_debug_line_reach_standard_error_without_the_userinfo() {
    let verbose: String = child_stderr(true);
    let debug_line: &str = verbose
        .lines()
        .find(|line| return line.starts_with("[debug]"))
        .expect(verbose.as_str());
    assert!(debug_line.contains(CHILD_TAG), "{verbose}");
    assert!(debug_line.contains("403"), "{verbose}");
    assert!(
        verbose
            .lines()
            .any(|line| return line.starts_with("[warn]")),
        "{verbose}"
    );
    assert!(!verbose.contains(FAKE_USER), "{verbose}");
    assert!(!verbose.contains(FAKE_PASSWORD), "{verbose}");
    assert!(
        verbose.contains(crate::waits_logs_names_and_checksums_used_everywhere::lines_about_worktrees_and_large_files::lfs_output_mask_url_parts::CREDENTIALS_MASK),
        "{verbose}"
    );
    // The positive control for the switch: without it the debug line is absent, so the line above came from the switch.
    let quiet: String = child_stderr(false);
    assert!(
        !quiet.lines().any(|line| return line.starts_with("[debug]")),
        "{quiet}"
    );
    assert!(
        quiet.lines().any(|line| return line.starts_with("[warn]")),
        "{quiet}"
    );
    assert!(!quiet.contains(FAKE_PASSWORD), "{quiet}");
}

/// What:
///  Every line the many-line child says reaches this control when that child ends as the program ends.
/// Why:
///   A diagnostic line is written by a thread of its own,
///  and a process that ends at once loses the lines that thread had not reached:
///  the warning line of `child_prints_a_debug_and_a_warning_line_naming_a_remote` was lost that way in whole
///  library runs of 2026-12-08,
///  and `git_words_in_a_verbose_debug_line_reach_standard_error_without_the_userinfo` failed at its warning
///  assertion with a stream that held nothing.
///  This control makes that loss a state of its own:
///  the body says more lines than a stream holds,
///  so the thread that writes them cannot have written them all when the body returns,
///  and this counts what it read against what the body said.
/// Gotcha:
///   The child's standard error is read by a thread of this control's own,
///  and that thread starts only once the child has reported that it said every line.
///  A reader that drained the stream from the start would let the writing thread keep up,
///  and the loss this control exists for would not be on purpose.
#[test]
fn every_line_a_child_says_reaches_the_parent_when_the_child_ends_as_the_program_does() {
    let path: String =
        a_child_runs("child_says_many_warning_lines_and_reports_when_it_has_said_them");
    // The child's pass is this control's assertion, so this control waits for it itself rather than through `passed`:
    //  `passed` reads both streams once the child is gone, and a child that says more than a stream holds blocks at
    //  its own last line until a reader makes room.
    let mut child: std::process::Child = monochromatic_disposable_test_folders::folders_child_processes_and_sinks_a_test_throws_away::child_test_process::started(
        monochromatic_disposable_test_folders::folders_child_processes_and_sinks_a_test_throws_away::child_test_process::ChildTest {
            exact_test: path.as_str(),
            environment: &[(MANY_LINES_CHILD_VARIABLE, std::ffi::OsStr::new("1"))],
            cleared_environment: &["MONOCHROMATIC_WARN", "MONOCHROMATIC_VERBOSE"],
            ..monochromatic_disposable_test_folders::folders_child_processes_and_sinks_a_test_throws_away::child_test_process::ChildTest::default()
        },
    );
    let mut reports: std::process::ChildStdout =
        child.stdout.take().expect("the child's report pipe");
    let reported: Option<String> =
        monochromatic_disposable_test_folders::folders_child_processes_and_sinks_a_test_throws_away::a_child_that_reports_itself::wait_until_a_child_reports(
            &mut child,
            &mut reports,
            |line| return line.contains(MANY_LINES_REPORT_TAG),
            monochromatic_disposable_test_folders::folders_child_processes_and_sinks_a_test_throws_away::child_test_process::CHILD_TEST_DEADLINE,
            std::time::Instant::now(),
        );
    assert!(
        reported.is_some(),
        "the child says {MANY_LINES_REPORT_TAG} once it has said every line, and it ended without saying it"
    );
    // What: the child's lines are read by a thread of this control's own from here on.
    // Why:  the child's stream is full when its body returns, so a child that ends as the program ends has lines to
    //       write only while a reader makes room, and this thread is that reader.
    let mut said: std::process::ChildStderr = child.stderr.take().expect("the child's line pipe");
    let draining: std::thread::JoinHandle<String> = std::thread::spawn(move || {
        let mut text: String = String::new();
        said.read_to_string(&mut text)
            .expect("the child's lines are read to the end of its stream");
        return text;
    });
    let status: std::process::ExitStatus =
        monochromatic_starting_and_watching_programs::holding_a_child_waiting_for_it_and_reading_an_open_file_through_it::child_waited_for_within_a_ceiling::wait_within(
            child,
            monochromatic_disposable_test_folders::folders_child_processes_and_sinks_a_test_throws_away::child_test_process::CHILD_TEST_DEADLINE,
        )
        .expect("the child ends within its deadline");
    let lines: String = draining
        .join()
        .expect("the reader of the child's lines ends with them");
    let output: std::process::Output = std::process::Output {
        status,
        stdout: monochromatic_disposable_test_folders::folders_child_processes_and_sinks_a_test_throws_away::child_test_process::what_the_pipe_holds(Some(reports)),
        stderr: lines.clone().into_bytes(),
    };
    monochromatic_disposable_test_folders::folders_child_processes_and_sinks_a_test_throws_away::child_test_process::the_one_test_it_ran_passed(path.as_str(), &output);
    let read: usize = lines
        .lines()
        .filter(|line| return line.starts_with("[warn]"))
        .count();
    assert_eq!(
        read, MANY_LINES,
        "every line the child said is in its stream before it ends: {read} of {MANY_LINES} were read"
    );
}

/// The tag the event of the layer's own control states,
///  so the line it reads can be told from every other line of the run.
const LAYER_TAG: &str = "outputLayer";

/// What:
///  The program's own field of every line,
///  which this control states in its own process and then holds the layer to.
/// Why:
///  The layer takes the field from the process's words,
///  and so would a builder called with those words:
///  a comparison of the two could not tell a layer that dropped the field from one that kept it.
///  Stated here and written out below,
///  the literal is the independent value,
///  and a layer that passed another word fails by name.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const THE_PROGRAMS_FIELD = 'monochromatic-git-policy-cli';
/// ```
const THE_PROGRAMS_FIELD: &str = "monochromatic-git-policy-cli";

/// What:
///  The longest a caller waits for its own line in this control,
///  which none of its assertions is about.
/// Why:
///  The words a process states carry the bound as well as the field,
///  and a bound no line here reaches keeps the queue's wait out of what this control measures.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const A_BOUND_NO_LINE_REACHES = 250;
/// ```
const A_BOUND_NO_LINE_REACHES: std::time::Duration = std::time::Duration::from_millis(250);

/// The variable that marks the child of the fall-back control.
const ROUTE_WITHOUT_AN_ENTRY_CHILD: &str = "CLI_GIT_ROUTE_WITHOUT_AN_ENTRY_CHILD";

/// The words the fall-back control's event says,
///  which the parent reads in the child's standard error.
const ROUTE_WITHOUT_AN_ENTRY_MESSAGE: &str = "a kept record could not be named for the person";

/// The variable that marks the child of the loss control,
///  which makes the fall-back's body say `MANY_LINES` lines instead of one.
///  Its sibling is `ROUTE_WITHOUT_AN_ENTRY_CHILD`,
///  the variable without which that body returns at once.
const MANY_ROUTED_LINES_CHILD_VARIABLE: &str = "CLI_GIT_MANY_ROUTED_LINES_CHILD";

/// What:
///  What the loss control's child prints on its standard output once it has said every line of its own:
///  the report its control waits for before it reads that child's standard error.
/// Why:
///  The control can start reading the child's stream only after the child has handed every line over,
///  or the reader would let the writing thread keep up and the loss the control exists for would not be on purpose.
/// Gotcha:
///  libtest writes the line naming the test it runs on standard output before it runs it,
///  and that line carries no newline of its own,
///  so the report is found in a line and never at its start.
const MANY_ROUTED_LINES_REPORT_TAG: &str = "manyRoutedLinesSaid";

/// What:
///  The body both controls of the fall-back start:
///  it installs the layer and says error events that ask for the service log's route,
///  in a process that states no function for that route,
///  and then ends as the program ends,
///  by writing what waits.
///  With `MANY_ROUTED_LINES_CHILD_VARIABLE` set it says `MANY_LINES` of them and reports on its standard output
///  when it has said them all;
///  without it,
///  it says one.
/// Why:
///  The stated function is the program's,
///  and this child's start is no `main`;
///  a routed line must not be lost there,
///  it must be said as the plain diagnostic line.
///  The many-line arm is the same loss made common:
///  one short line fits a pipe whole,
///  so only a body that says more than a stream holds can be shown to lose
///  what its thread had not written when it returned,
///  and that is why the wait at the end of this body is guarded by a control at all.
/// Run without the child's variable it returns at once and checks nothing.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// if (!env.CLI_GIT_ROUTE_WITHOUT_AN_ENTRY_CHILD) return; installTheOutputLayer(); if (env.CLI_GIT_MANY_ROUTED_LINES_CHILD) { for (let line = 0; line < MANY_LINES; line++) tracing.error({ tag: LAYER_TAG, message: filler, route: THE_SERVICE_LOG_ROUTE }); println(`${MANY_ROUTED_LINES_REPORT_TAG} ${MANY_LINES}`); } else { tracing.error({ tag: LAYER_TAG, message: ROUTE_WITHOUT_AN_ENTRY_MESSAGE, route: THE_SERVICE_LOG_ROUTE }); } writeWhatWaits(WARNING_WRITE_CEILING);
/// ```
#[test]
fn child_says_a_routed_line_in_a_process_that_states_no_entry() {
    if std::env::var_os(ROUTE_WITHOUT_AN_ENTRY_CHILD).is_none() {
        return;
    }
    // The layer, and no function for the route: this process states none, as a fuzz target's or a library child's
    //  start states none.
    install_the_output_layer();
    // What: whether this run is the loss control's, which says more lines than a stream holds.
    // Why:  the control reads a count, and this body is the one that must lose lines without its wait for that count
    //       to mean anything.
    let many: bool = std::env::var_os(MANY_ROUTED_LINES_CHILD_VARIABLE).is_some();
    if many {
        let filler: String = "x".repeat(MANY_LINE_FILLER_BYTES);
        // Each event asks for the service log's route and states no function for it, so each becomes the plain
        //  diagnostic line.
        for _line in 0..MANY_LINES {
            tracing::error!(
                tag = LAYER_TAG,
                message = filler.as_str(),
                route = THE_SERVICE_LOG_ROUTE
            );
        }
        // The report comes before this body ends, and the control reads the child's standard error only after it.
        println!("{MANY_ROUTED_LINES_REPORT_TAG} {MANY_LINES}");
    } else {
        // The one line the fall-back's own control reads in this child's standard error.
        tracing::error!(
            tag = LAYER_TAG,
            message = ROUTE_WITHOUT_AN_ENTRY_MESSAGE,
            route = THE_SERVICE_LOG_ROUTE
        );
    }
    // What: the end of this body is the end of the program's process, which waits once for what it handed over.
    // Why:  the fall-back's lines are plain diagnostic lines, and they are written by a thread of theirs, so a body
    //       that returns ends that thread where it stands: three whole library runs of 2026-12-08 read this child's
    //       standard error as nothing, and the many-line arm is that same loss made to happen on purpose.
    assert!(
        crate::waits_logs_names_and_checksums_used_everywhere::lines_printed_for_the_person::diagnostic_lines_off_the_calling_thread::write_what_waits(
            WARNING_WRITE_CEILING
        ),
        "every line this body said is in the stream before it returns"
    );
}

/// What:
///  `what_the_child_run_says(output, ran, name)` states everything a red leaves to read about one child run:
///  its ending,
///  its exit code,
///  how long it ran,
///  whether its own single test passed,
///  and its whole standard output and standard error with the byte length of each.
/// Why:
///  A routed line can be missing from the child's stream in more than one way,
///  and these facts tell them apart without another run:
///  a child whose own test passed and whose stream holds nothing lost the line between saying it and its own end;
///  a child whose own test failed lost it before its wait at the end answered;
///  and a stream this control did not read to its end holds fewer bytes than the child wrote.
///  The last is why the lengths are printed beside the text:
///  a length no reader can check against the text would hide exactly that.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const whatTheChildRunSays = (output, ran, name) => `the child ${name} ended with ${output.status} (exit code ${output.status.code}) after ${ran}; its own one passing test: ${output.stdout.includes(ONE_TEST_PASSED)}; ${output.stdout.length} bytes of standard output and ${output.stderr.length} bytes of standard error, which held:\n--- standard output ---\n${output.stdout}\n--- standard error ---\n${output.stderr}`;
/// ```
fn what_the_child_run_says(
    output: &std::process::Output,
    ran: std::time::Duration,
    name: &str,
) -> String {
    // What: the child's two streams as text, each read once so the length reported and the text reported are of one
    //       reading.
    // Why:  a failing control must be able to tell its reader which of the two streams was short.
    let said: String = String::from_utf8_lossy(output.stdout.as_slice()).into_owned();
    let heard: String = String::from_utf8_lossy(output.stderr.as_slice()).into_owned();
    // What: whether the child's own single test passed, which libtest prints as one line of its standard output.
    // Why:  the child's pass is this control's assertion, so a red that does not say whether it held says nothing about
    //       which of the two processes lost the line.
    let its_own_test_passed: bool =
        said.contains(monochromatic_disposable_test_folders::folders_child_processes_and_sinks_a_test_throws_away::child_test_process::ONE_TEST_PASSED);
    return format!(
        "the child {name} ended with {} (exit code {:?}) after {ran:?}; its own one passing test: \
{its_own_test_passed}; {} bytes of standard output and {} bytes of standard error, which held:\n\
--- standard output ---\n{said}\n--- standard error ---\n{heard}",
        output.status,
        output.status.code(),
        output.stdout.len(),
        output.stderr.len(),
    );
}

/// What:
///  The fall-back's control:
///  a line that asks for the service log's route in a process that stated no function for it says the plain
///  diagnostic line,
///  and loses nothing.
/// Why:
///  A process that installs the layer and states no entry is a test binary's child and a fuzz target,
///  and a routed line there must still reach the person rather than vanish:
///  the control reads the child's standard error for the line the builder builds for that very event.
///  It runs in a child of its own because the stated function and the layer are stated once for a process,
///  and another control of this suite states the function (`package/fix-packages-after-copying-a-folder/core-rust/src/repairing_installed_packages/package_repair_toolchain_copy_removal_tests.rs`).
///
/// In TS you'd write (pseudocode):
/// ```ts
/// expect(runChild('child_says_a_routed_line_in_a_process_that_states_no_entry').stderr).toMatch(new RegExp(`^\\[error\\] \\[[^\\]]+\\] \\[${LAYER_TAG}\\] ${ROUTE_WITHOUT_AN_ENTRY_MESSAGE}$`, 'm'));
/// ```
#[test]
fn a_routed_line_in_a_process_that_states_no_entry_says_the_plain_diagnostic_line() {
    let path: String = a_child_runs("child_says_a_routed_line_in_a_process_that_states_no_entry");
    let environment: Vec<(&str, &std::ffi::OsStr)> =
        vec![(ROUTE_WITHOUT_AN_ENTRY_CHILD, std::ffi::OsStr::new("1"))];
    // What: the moment this control starts the child, which its failure reports as how long the child ran.
    // Why:  a child that spent its whole deadline and one that ended at once are two different reds.
    let began: std::time::Instant = std::time::Instant::now();
    let mut child: std::process::Child = monochromatic_disposable_test_folders::folders_child_processes_and_sinks_a_test_throws_away::child_test_process::started(
        monochromatic_disposable_test_folders::folders_child_processes_and_sinks_a_test_throws_away::child_test_process::ChildTest {
            exact_test: path.as_str(),
            environment: environment.as_slice(),
            cleared_environment: &["MONOCHROMATIC_WARN", "MONOCHROMATIC_VERBOSE"],
            ..monochromatic_disposable_test_folders::folders_child_processes_and_sinks_a_test_throws_away::child_test_process::ChildTest::default()
        },
    );
    // What: the child's two pipes, taken before the wait so both are read from the descriptors this control holds.
    // Why:  the child's pass is this control's assertion, and a failure must state what a child that failed its own
    //       assertion left behind as well as what a child that ended without saying its line left behind.
    let reports: Option<std::process::ChildStdout> = child.stdout.take();
    let lines: Option<std::process::ChildStderr> = child.stderr.take();
    let status: std::process::ExitStatus =
        monochromatic_starting_and_watching_programs::holding_a_child_waiting_for_it_and_reading_an_open_file_through_it::child_waited_for_within_a_ceiling::wait_within(
            child,
            monochromatic_disposable_test_folders::folders_child_processes_and_sinks_a_test_throws_away::child_test_process::CHILD_TEST_DEADLINE,
        )
        .expect("the child ends within its deadline");
    let ran: std::time::Duration = began.elapsed();
    let output: std::process::Output = std::process::Output {
        status,
        stdout: monochromatic_disposable_test_folders::folders_child_processes_and_sinks_a_test_throws_away::child_test_process::what_the_pipe_holds(reports),
        stderr: monochromatic_disposable_test_folders::folders_child_processes_and_sinks_a_test_throws_away::child_test_process::what_the_pipe_holds(lines),
    };
    let said: String = String::from_utf8_lossy(output.stderr.as_slice()).into_owned();
    // What the control looks for: the line the builder builds for this very event.
    let found: Option<&str> = said.lines().find(|line| {
        return line.starts_with("[error] ")
            && line.contains(format!("[{LAYER_TAG}]").as_str())
            && line.ends_with(ROUTE_WITHOUT_AN_ENTRY_MESSAGE);
    });
    assert!(
        found.is_some(),
        "a routed line in a process that states no entry must say the plain diagnostic line, and the child's standard error held none: {}",
        what_the_child_run_says(&output, ran, path.as_str())
    );
    // The rule every child of this crate answers to, which this control reaches once its own assertion held.
    monochromatic_disposable_test_folders::folders_child_processes_and_sinks_a_test_throws_away::child_test_process::the_one_test_it_ran_passed(path.as_str(), &output);
}

/// What:
///  Every routed line a child that states no entry says reaches this control when that child ends as the program does.
/// Why:
///  The fall-back's control reads one line and met its loss only by luck:
///  three whole library runs of 2026-12-08 read that child's whole standard error as nothing.
///  This control makes that same loss a state of its own:
///  the body says more lines than a stream holds,
///  so the thread that writes them cannot have written them all when the body returns,
///  and this counts what it read against what the body said.
///  Without the wait at the end of the body it reads about a pipe's worth and no more.
///  With it,
///  every line.
/// Gotcha:
///  The child's standard error is read by a thread of this control's own,
///  and that thread starts only once the child has reported that it said every line.
///  A reader that drained the stream from the start would let the writing thread keep up,
///  and the loss this control exists for would not be on purpose.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const child = startChild('child_says_a_routed_line_in_a_process_that_states_no_entry', { CLI_GIT_ROUTE_WITHOUT_AN_ENTRY_CHILD: '1', CLI_GIT_MANY_ROUTED_LINES_CHILD: '1' });
/// expect(await waitForReport(child.stdout, MANY_ROUTED_LINES_REPORT_TAG)).toBeDefined();
/// const drain = readToEnd(child.stderr);
/// expect(await waitWithin(child, CHILD_TEST_DEADLINE).status).toSucceed();
/// expect((await drain).match(/^\[error\] /gm).length).toBe(MANY_LINES);
/// ```
#[test]
fn every_routed_line_a_child_says_reaches_the_parent_when_the_child_ends_as_the_program_does() {
    let path: String = a_child_runs("child_says_a_routed_line_in_a_process_that_states_no_entry");
    // The child's pass is this control's assertion, so this control waits for it itself rather than through `passed`:
    //  `passed` reads both streams once the child is gone, and a child that says more than a stream holds blocks at
    //  its own last line until a reader makes room.
    let mut child: std::process::Child = monochromatic_disposable_test_folders::folders_child_processes_and_sinks_a_test_throws_away::child_test_process::started(
        monochromatic_disposable_test_folders::folders_child_processes_and_sinks_a_test_throws_away::child_test_process::ChildTest {
            exact_test: path.as_str(),
            environment: &[
                (ROUTE_WITHOUT_AN_ENTRY_CHILD, std::ffi::OsStr::new("1")),
                (MANY_ROUTED_LINES_CHILD_VARIABLE, std::ffi::OsStr::new("1")),
            ],
            cleared_environment: &["MONOCHROMATIC_WARN", "MONOCHROMATIC_VERBOSE"],
            ..monochromatic_disposable_test_folders::folders_child_processes_and_sinks_a_test_throws_away::child_test_process::ChildTest::default()
        },
    );
    let mut reports: std::process::ChildStdout =
        child.stdout.take().expect("the child's report pipe");
    let reported: Option<String> =
        monochromatic_disposable_test_folders::folders_child_processes_and_sinks_a_test_throws_away::a_child_that_reports_itself::wait_until_a_child_reports(
            &mut child,
            &mut reports,
            |line| return line.contains(MANY_ROUTED_LINES_REPORT_TAG),
            monochromatic_disposable_test_folders::folders_child_processes_and_sinks_a_test_throws_away::child_test_process::CHILD_TEST_DEADLINE,
            std::time::Instant::now(),
        );
    assert!(
        reported.is_some(),
        "the child says {MANY_ROUTED_LINES_REPORT_TAG} once it has said every line, and it ended without saying it"
    );
    // What: the child's lines are read by a thread of this control's own from here on.
    // Why:  the child's stream is full when its body returns, so a child that ends as the program ends has lines to
    //       write only while a reader makes room, and this thread is that reader.
    let mut said: std::process::ChildStderr = child.stderr.take().expect("the child's line pipe");
    let draining: std::thread::JoinHandle<String> = std::thread::spawn(move || {
        let mut text: String = String::new();
        said.read_to_string(&mut text)
            .expect("the child's lines are read to the end of its stream");
        return text;
    });
    let status: std::process::ExitStatus =
        monochromatic_starting_and_watching_programs::holding_a_child_waiting_for_it_and_reading_an_open_file_through_it::child_waited_for_within_a_ceiling::wait_within(
            child,
            monochromatic_disposable_test_folders::folders_child_processes_and_sinks_a_test_throws_away::child_test_process::CHILD_TEST_DEADLINE,
        )
        .expect("the child ends within its deadline");
    let lines: String = draining
        .join()
        .expect("the reader of the child's lines ends with them");
    let output: std::process::Output = std::process::Output {
        status,
        stdout: monochromatic_disposable_test_folders::folders_child_processes_and_sinks_a_test_throws_away::child_test_process::what_the_pipe_holds(Some(reports)),
        stderr: lines.clone().into_bytes(),
    };
    monochromatic_disposable_test_folders::folders_child_processes_and_sinks_a_test_throws_away::child_test_process::the_one_test_it_ran_passed(path.as_str(), &output);
    let read: usize = lines
        .lines()
        .filter(|line| return line.starts_with("[error] "))
        .count();
    assert_eq!(
        read,
        MANY_LINES,
        "every routed line the child said is in its stream before it ends: {read} of {MANY_LINES} were read, \
         from {} bytes of standard error, and its standard output held {} bytes",
        lines.len(),
        output.stdout.len(),
    );
}

/// The character that begins a terminal's control sequences:
///  a line that kept it would let one record move the cursor or change the screen.
///  A tab is kept,
///  because a printed command whose name holds one is read with it.
const A_CONTROL_CHARACTER: &str = "\u{1b}";

/// What:
///  `the_time_of_a_line(level, line)` is the time a line of one level states,
///  or nothing when the line is not a line of that level in this layer's shape.
/// Why:
///  The layer stamps the time at the moment the event reaches it,
///  so the expected line can be rebuilt only from the time the line itself carries.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const theTimeOfALine = (level, line) => new RegExp(`^\\[${level}\\] \\[([^\\]]+)\\] `).exec(line)?.[1];
/// ```
fn the_time_of_a_line(
    level: &str,
    line: &str,
) -> Option<String> {
    // The line's own opening, which names its level and then its time.
    let after_the_level: &str = line.strip_prefix(format!("[{level}] [").as_str())?;
    // The line's own time, which the layer stamps at the moment the event reaches it.
    let (time, _rest): (&str, &str) = after_the_level.split_once("] ")?;
    return Some(String::from(time));
}

/// A line said through the output layer is the line the builder builds,
///  with the userinfo of the URL hidden and the control character a space.
#[test]
fn a_line_said_through_the_output_layer_is_the_line_the_builder_builds_with_the_userinfo_hidden() {
    // This thread's record, cleared so the line read below is this control's own.
    let _cleared: Vec<String> =
        crate::waits_logs_names_and_checksums_used_everywhere::lines_printed_for_the_person::the_words_of_a_diagnostic_line_and_the_lines_this_thread_wrote::take_lines_written();
    // The words this process's diagnostics are said under, stated as this program's start states them.
    crate::waits_logs_names_and_checksums_used_everywhere::lines_printed_for_the_person::diagnostic_lines_off_the_calling_thread::state_the_words(
        crate::waits_logs_names_and_checksums_used_everywhere::lines_printed_for_the_person::diagnostic_lines_off_the_calling_thread::DiagnosticWords {
            message_prefix: THE_PROGRAMS_FIELD,
            longest_wait: A_BOUND_NO_LINE_REACHES,
        },
    );
    // The field the layer will take, which this control's own process now holds, so the compare can fail on it.
    assert_eq!(
        prefix(),
        THE_PROGRAMS_FIELD,
        "this control's process states no program field, so the comparison below could not fail on it"
    );
    // The program's one output, installed before the event, as this program's start installs it.
    install_the_output_layer();
    // A message holding a URL with a user and a password, then one control character, then words.
    let message: String = format!(
        "git fetch said: https://{FAKE_USER}:{FAKE_PASSWORD}@example.invalid/team/repo.git/{A_CONTROL_CHARACTER}after the control character"
    );
    // One line of each of the two levels this crate says with a message, in the order they are said.
    tracing::warn!(tag = LAYER_TAG, message = message.as_str());
    tracing::error!(tag = LAYER_TAG, message = message.as_str());
    let said: Vec<String> =
        crate::waits_logs_names_and_checksums_used_everywhere::lines_printed_for_the_person::the_words_of_a_diagnostic_line_and_the_lines_this_thread_wrote::take_lines_written();
    assert_eq!(
        said.len(),
        2,
        "two lines said through the output layer reached the record {said:?}, and a line said through the layer is one line of the queue's"
    );
    for (index, level) in ["warn", "error"].iter().enumerate() {
        // The line itself, which is the subject of every assertion below.
        let line: &str = said[index].as_str();
        // The line's own time, which the layer stamped when the event reached it, so the builder rebuilds the rest.
        let time: String =
            the_time_of_a_line(level, line).expect("a line of this layer's shape at its level");
        let expected: String = diagnostic_line(
            level,
            time.as_str(),
            THE_PROGRAMS_FIELD,
            LAYER_TAG,
            message.as_str(),
        );
        assert_eq!(
            line, expected,
            "the layer's {level} line is not the line the builder builds for the same event"
        );
        assert!(
            line.contains(LAYER_TAG),
            "the line does not carry the event's tag: {line}"
        );
        assert!(
            !line.contains(FAKE_USER) && !line.contains(FAKE_PASSWORD),
            "the line carries the URL's userinfo: {line}"
        );
        assert!(
            line.contains(crate::waits_logs_names_and_checksums_used_everywhere::lines_about_worktrees_and_large_files::lfs_output_mask_url_parts::CREDENTIALS_MASK),
            "the line does not say that the userinfo was hidden: {line}"
        );
        assert!(
            !line.contains(A_CONTROL_CHARACTER),
            "the line carries the control character: {line:?}"
        );
        assert!(
            line.contains("after the control character"),
            "the words after the control character are gone: {line}"
        );
    }
}
