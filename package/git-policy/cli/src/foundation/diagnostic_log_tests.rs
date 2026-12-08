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

use super::*;
/// The program's own ceiling for one diagnostic line,
///  which is the bound each child body of this file hands the wait at its end.
use crate::service::wait_ceilings::WARNING_WRITE_CEILING;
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
const MANY_LINES: usize = crate::foundation::diagnostic_lines_off_the_calling_thread::QUEUED_LINES;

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
        crate::foundation::diagnostic_lines_off_the_calling_thread::write_what_waits(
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
        crate::foundation::diagnostic_lines_off_the_calling_thread::write_what_waits(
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
        verbose.contains(crate::lfs::lfs_output_mask_url_parts::CREDENTIALS_MASK),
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
    let mut child: std::process::Child = crate::monochromatic_disposable_test_folders::folders_child_processes_and_sinks_a_test_throws_away::child_test_process::started(
        crate::monochromatic_disposable_test_folders::folders_child_processes_and_sinks_a_test_throws_away::child_test_process::ChildTest {
            exact_test: path.as_str(),
            environment: &[(MANY_LINES_CHILD_VARIABLE, std::ffi::OsStr::new("1"))],
            cleared_environment: &["MONOCHROMATIC_WARN", "MONOCHROMATIC_VERBOSE"],
            ..crate::monochromatic_disposable_test_folders::folders_child_processes_and_sinks_a_test_throws_away::child_test_process::ChildTest::default()
        },
    );
    let mut reports: std::process::ChildStdout =
        child.stdout.take().expect("the child's report pipe");
    let reported: Option<String> =
        crate::monochromatic_disposable_test_folders::folders_child_processes_and_sinks_a_test_throws_away::a_child_that_reports_itself::wait_until_a_child_reports(
            &mut child,
            &mut reports,
            |line| return line.contains(MANY_LINES_REPORT_TAG),
            crate::monochromatic_disposable_test_folders::folders_child_processes_and_sinks_a_test_throws_away::child_test_process::CHILD_TEST_DEADLINE,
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
        crate::process::child_waited_for_within_a_ceiling::wait_within(
            child,
            crate::monochromatic_disposable_test_folders::folders_child_processes_and_sinks_a_test_throws_away::child_test_process::CHILD_TEST_DEADLINE,
        )
        .expect("the child ends within its deadline");
    let lines: String = draining
        .join()
        .expect("the reader of the child's lines ends with them");
    let output: std::process::Output = std::process::Output {
        status,
        stdout: crate::monochromatic_disposable_test_folders::folders_child_processes_and_sinks_a_test_throws_away::child_test_process::what_the_pipe_holds(Some(reports)),
        stderr: lines.clone().into_bytes(),
    };
    crate::monochromatic_disposable_test_folders::folders_child_processes_and_sinks_a_test_throws_away::child_test_process::the_one_test_it_ran_passed(path.as_str(), &output);
    let read: usize = lines
        .lines()
        .filter(|line| return line.starts_with("[warn]"))
        .count();
    assert_eq!(
        read, MANY_LINES,
        "every line the child said is in its stream before it ends: {read} of {MANY_LINES} were read"
    );
}
