//! Controls for the watcher of waits that block on a child process:
//!  the limit from its variable,
//! the notices at the cadence,
//! the child stopped at the bound,
//!  and the one-shot run that captures a command's output under a watch.
#![cfg(unix)]

use super::*;
/// What:
///  `wait_within` collects a child this control owns,
///  ending it at the ceiling it is given
///  (the siblings a reader might expect:
///  `Child::wait`,
///  which waits for ever;
///  `try_wait`,
///  which only looks).
/// Why:
///  Every wait of this file that is not the watcher's own is a wait on a child this file started,
///  so each takes a bound of the crate's own instead of none.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { waitWithin } from '../process/child-waited-for-within-a-ceiling.ts'
/// ```
use crate::holding_a_child_waiting_for_it_and_reading_an_open_file_through_it::child_waited_for_within_a_ceiling::wait_within;
use crate::a_start_that_is_tried_again_and_output_that_outlives_the_command::output_capture::Capture;
/// What:
///  `STOP_GRACE` is the crate's own bound on how long a stop waits after the kill for a member the kernel holds
///  (sibling a reader might expect:
///  `CHILD_TEST_DEADLINE`,
///  which bounds a child that is expected to work).
/// Why:
///  Most reaps here follow the control's own `kill`,
///  which is the one state that constant's doc sizes.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { STOP_GRACE } from './child-watch-clock-marks-and-stopping.ts'
/// ```
use crate::watching_a_started_program_until_it_stops_making_progress::watch_clock_marks_and_stopping::STOP_GRACE;
use crate::watching_a_started_program_until_it_stops_making_progress::watch_clock_marks_and_stopping::WatchTerms;
use crate::the_watch_a_caller_starts_and_the_runs_that_use_it::child_watch_one_shot_run::{
    output_watched,
    output_watched_within,
};
use crate::watching_a_started_program_until_it_stops_making_progress::watch_step_limits_and_errors::is_ceiling;
use crate::watching_a_started_program_until_it_stops_making_progress::watch_step_limits_and_errors::is_not_known;
use crate::watching_a_started_program_until_it_stops_making_progress::watch_step_limits_and_errors::values_a_control_hands::{
    ASharedSink,
    AnActionSink,
};
use crate::watching_a_started_program_until_it_stops_making_progress::watch_step_limits_and_errors::{
    StepBound,
    output_of,
};
use crate::watching_a_started_program_until_it_stops_making_progress::wait_notice_clock::Cadence;
/// What:
///  `CHILD_TEST_DEADLINE` is the crate's own bound on how long a child of a control may run before the control counts it
///  as a child that did not end (sibling:
///  `STOP_GRACE`,
///  which bounds only the reap after a kill).
/// Why:
///  The child the watcher stops and the `sh` this file runs end by themselves,
///  so their waits take the deadline the crate gives a test child.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { CHILD_TEST_DEADLINE } from '../testing/child-test-process.ts'
/// ```
use monochromatic_disposable_test_folders::folders_child_processes_and_sinks_a_test_throws_away::child_test_process::CHILD_TEST_DEADLINE;
use std::io::Write;
use std::os::fd::AsFd as _;
use std::os::unix::process::ExitStatusExt;
use std::path::PathBuf;
use std::process::{
    Child,
    Command,
    Output,
    Stdio,
};

/// What:
///  The process number a step recorded,
///  or nothing while the file is absent or still empty.
/// Why:
///   The file exists from the redirection that makes it,
/// and the number arrives after,
/// so a control that reads on the file's existence alone can read nothing at all.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const recordedStepNumber = (file: string): number | undefined => { try { const text = readFileSync(file, 'utf8').trim(); return text === '' ? undefined : Number(text); } catch { return undefined; } };
/// ```
fn recorded_step_number(pid_file: &std::path::Path) -> Option<i32> {
    return std::fs::read_to_string(pid_file).ok()?.trim().parse().ok();
}

/// A cadence of a 60 ms grace and a 60 ms interval,
/// so a notice comes fast.
const QUICK: Cadence = Cadence {
    grace: Duration::from_millis(60),
    interval: Duration::from_millis(60),
};

/// How many intervals of the quick cadence a control offers a watch that has no wait running,
/// each an end mark read in order:
/// more than two,
/// so a watcher that went on counting a finished wait is due a notice on one of them.
const INTERVALS_OFFERED: usize = 3;

/// The ceiling a control states:
/// longer than every wait here,
/// so a wait is ended by its own window and never by this bound.
const A_CEILING: Duration = Duration::from_secs(60);

/// The connected window a control states:
/// longer than any wait here,
/// so no wait is read as a stall of a silent connection.
const A_CONNECTED_WINDOW: Duration = Duration::from_secs(3600);

/// The name of the variable that would change the window,
/// which the control states rather than reading the program's own.
const THE_WINDOW_VARIABLE: &str = "MONOCHROMATIC_TEST_CHILD_WAIT_SECONDS";

/// Terms of a limit,
/// the quick cadence and a shared sink the test reads,
/// with the connected window and the variable's name the control states,
/// because the watcher's terms are its caller's and this file names no part of the program.
fn terms(
    limit: Duration,
    sink: &ASharedSink,
) -> WatchTerms {
    return WatchTerms {
        limit,
        cadence: QUICK,
        notices: Box::new(sink.clone()),
        on_a_landing: false,
        connected_window: A_CONNECTED_WINDOW,
        window_variable: THE_WINDOW_VARIABLE,
        message_prefix: "monochromatic-git-policy-cli",
    };
}

/// What:
///  A notice begins with the word the caller stated for the program,
///  and not with this program's own.
/// Why:
///  The prefix is the program's,
///  so it arrives in `WatchTerms` since this round,
///  and a control that states another word is what shows the field is read:
///  a library line that wrote the program's name itself would fail here.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const watch = ChildWatch.start('the sleeper', child.pid, { ...terms(450), messagePrefix: 'another-program' });
/// expect(sink.text().lines().every((line) => line.startsWith('another-program: still waiting for the sleeper'))).toBe(true)
/// ```
#[test]
fn a_notice_begins_with_the_word_the_caller_stated() {
    let sink: ASharedSink = ASharedSink::default();
    let child: Child =
        monochromatic_disposable_test_folders::folders_child_processes_and_sinks_a_test_throws_away::test_process_owner::spawn_owned(Command::new("sleep").arg("30"))
            .expect("sleeper");
    let mut stated: WatchTerms = terms(Duration::from_millis(450), &sink);
    statement::set_message_prefix(&mut stated, "another-program");
    let watch: ChildWatch = ChildWatch::start("the sleeper", child.id(), stated);
    watch.begin();
    // What: the child's own end, waited for under this control's bound.
    // Why:  a wait without a bound is what the guard over this crate's tests refuses, and the watch stops the child anyway.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const status = waitWithin(child, A_BOUND_OF_THIS_CONTROL);
    // ```
    let _status: std::process::ExitStatus =
        crate::holding_a_child_waiting_for_it_and_reading_an_open_file_through_it::child_waited_for_within_a_ceiling::wait_within(
            child,
            A_BOUND_OF_THIS_CONTROL,
        )
        .expect("the stopped child is collected");
    watch.end();
    let text: String = sink.text();
    assert!(!text.is_empty(), "{text}");
    for line in text.lines() {
        assert!(
            line.starts_with("another-program: still waiting for the sleeper (process "),
            "{text}"
        );
    }
}

/// The bound this control gives the child it stops,
/// which only keeps a hang from holding the run.
const A_BOUND_OF_THIS_CONTROL: Duration = Duration::from_secs(30);

/// What a control changes of another's terms:
/// the word the notices begin with.
/// Why:
///  `WatchTerms` is a value with a sink in it,
/// which a control cannot clone,
///  so the one field this control states is written where the value is its own.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const setMessagePrefix = (terms, prefix) => { terms.messagePrefix = prefix; };
/// ```
mod statement {
    use super::*;

    /// States the word the notices of this control's wait begin with.
    pub(super) fn set_message_prefix(
        terms: &mut WatchTerms,
        prefix: &'static str,
    ) {
        terms.message_prefix = prefix;
    }
}

/// What:
///  The longest a wait for a step whose output a program the step started holds open may last.
/// Why:
///   Each part of that path has a bound of its own in the release code:
/// the build of the runtime the read runs on (`BUILD_DEADLINE`),
///  the drain after the step ended (`OUTPUT_DRAIN_AFTER_EXIT`),
/// and the scan of the process table that names the program still holding the stream
///  (`PROCESS_SCAN_CEILING`).
/// A control's own window is a multiple of what the code owes,
/// so a host that wakes the control's own thread late spends its own slack and never the code's promise
/// (`doc/how-to-write-this-packages-code-and-tests.md`,
/// "Every wait has a deadline").
///  Every control that timed this path before issue 6590 gave the wait three seconds of its own,
/// which is less
///  than the four the code may spend on it:
/// `a_step_that_finishes_inside_its_ceiling_is_answered` failed the container gate of
///  2026-11-27T04:59:28-05:00 after 4.189895897 s at a host load average of 96 to 48,
/// and that child's own
///  lines put one second of the wait in the drain the code grants a held stream and the rest in the
///  scan at its ceiling.
/// Twice the sum is the window,
/// so it covers every bound the path owes and the one descriptor read of the
///  scan that cannot be interrupted and so overruns its deadline.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const THE_WAIT_FOR_A_HELD_STREAM_OWES = BUILD_DEADLINE + OUTPUT_DRAIN_AFTER_EXIT + PROCESS_SCAN_CEILING; // 4 s
/// const A_CONTROLS_WINDOW = THE_WAIT_FOR_A_HELD_STREAM_OWES * 2; // 8 s
/// ```
const THE_WAIT_FOR_A_HELD_STREAM_OWES: Duration = monochromatic_parallel_work_within_a_budget::running_independent_jobs_side_by_side::the_build_of_the_process_runtime::BUILD_DEADLINE
    .saturating_add(crate::starting_programs_catching_signals_and_keeping_their_output::step_output_held_open_by_a_program_the_step_started::OUTPUT_DRAIN_AFTER_EXIT)
    .saturating_add(crate::which_programs_are_running_and_since_when::process_use_targets_and_answers::PROCESS_SCAN_CEILING);

/// The window a control that times the wait for a step whose output is held open gives it:
/// twice what the code owes,
/// as `THE_WAIT_FOR_A_HELD_STREAM_OWES` says.
const A_CONTROLS_WINDOW: Duration =
    Duration::from_secs(THE_WAIT_FOR_A_HELD_STREAM_OWES.as_secs() * 2);

/// How long the program a step started holds a stream open in the controls below:
/// longer than the window,
/// so an answer inside the window is one the drain gave and not the end of that program,
/// and the program still ends by itself,
/// so nothing here is signalled.
const THE_HOLDERS_LIFE: Duration = Duration::from_secs(
    A_CONTROLS_WINDOW.as_secs()
        + 2 * crate::starting_programs_catching_signals_and_keeping_their_output::step_output_held_open_by_a_program_the_step_started::OUTPUT_DRAIN_AFTER_EXIT
            .as_secs(),
);

/// A sink that tells a channel each time a line is finished,
/// and keeps the text for the test.
struct LineSignal {
    /// The text written so far.
    shared: ASharedSink,
    /// Told once per finished line.
    lines: std::sync::mpsc::Sender<()>,
}

/// Writes are copied and each finished line is signalled.
impl Write for LineSignal {
    /// Copy the bytes and signal the lines they finish.
    fn write(
        &mut self,
        bytes: &[u8],
    ) -> std::io::Result<usize> {
        Write::write(&mut self.shared, bytes)?;
        for _line in bytes.iter().filter(|byte| {
            return **byte == b'\n';
        }) {
            self.lines.send(()).ok();
        }
        return Ok(bytes.len());
    }

    /// Nothing is buffered.
    fn flush(&mut self) -> std::io::Result<()> {
        return Ok(());
    }
}

/// A wait that crosses the bound is announced,
/// then the child is stopped,
/// which ends the blocked wait.
///  The notice that is due goes out before the bound is checked,
/// so at least one notice is out however slowly the host runs the watcher.
#[test]
fn a_wait_past_the_bound_is_announced_then_the_child_is_stopped() {
    let sink: ASharedSink = ASharedSink::default();
    let child: Child =
        monochromatic_disposable_test_folders::folders_child_processes_and_sinks_a_test_throws_away::test_process_owner::spawn_owned(Command::new("sleep").arg("30"))
            .expect("sleeper");
    let watch: ChildWatch = ChildWatch::start(
        "the sleeper",
        child.id(),
        terms(Duration::from_millis(450), &sink),
    );
    watch.begin();
    // What: `wait_within(child, CHILD_TEST_DEADLINE)` collects the child the watch stops at its bound, and the assertion
    //  below judges the signal it ended with.
    // Why:  the stopped child ends by the watch's own signal, and a child the stop never reached must fail here at the
    //  crate's deadline rather than hold the module.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const status = waitWithin(child, CHILD_TEST_DEADLINE).expect('the stopped child is collected');
    // ```
    let status = wait_within(child, CHILD_TEST_DEADLINE).expect("the stopped child is collected");
    watch.end();
    assert!(watch.expired());
    // A child that does not catch the request ends from it, in the grace, before any kill.
    assert_eq!(status.signal(), Some(libc::SIGTERM), "{status:?}");
    let text: String = sink.text();
    let lines: Vec<&str> = text.lines().collect();
    assert!(!lines.is_empty(), "{text}");
    for line in &lines {
        assert!(
            line.starts_with(
                "monochromatic-git-policy-cli: still waiting for the sleeper (process "
            ),
            "{text}"
        );
        assert!(
            line.contains(&format!("({THE_WINDOW_VARIABLE} changes this)")),
            "{text}"
        );
    }
    assert_eq!(text.matches("Hint:").count(), 1, "{text}");
}

/// A wait that ends inside the grace prints nothing and does not stop the child;
/// an idle watch prints nothing either.
///  The grace is an hour,
/// so no host is slow enough to make the wait outlast it.
#[test]
fn a_wait_that_ends_inside_the_grace_prints_nothing() {
    let sink: ASharedSink = ASharedSink::default();
    let mut child: Child =
        monochromatic_disposable_test_folders::folders_child_processes_and_sinks_a_test_throws_away::test_process_owner::spawn_owned(Command::new("sleep").arg("30"))
            .expect("sleeper");
    let watch: ChildWatch = ChildWatch::start(
        "the sleeper",
        child.id(),
        WatchTerms {
            limit: Duration::from_secs(7200),
            cadence: Cadence {
                grace: Duration::from_secs(3600),
                interval: Duration::from_secs(3600),
            },
            notices: Box::new(sink.clone()),
            on_a_landing: false,
            connected_window: A_CONNECTED_WINDOW,
            window_variable: THE_WINDOW_VARIABLE,
            message_prefix: "monochromatic-git-policy-cli",
        },
    );
    std::thread::sleep(Duration::from_millis(50));
    watch.begin();
    std::thread::sleep(Duration::from_millis(50));
    watch.end();
    assert!(!watch.expired());
    assert_eq!(sink.text(), "");
    drop(watch);
    child.kill().expect("kill");
    // What: `wait_within(child, STOP_GRACE)` collects the child this control killed, under the crate's stop grace.
    // Why:  the child that ends inside its grace is this value's to reap, and a child the kernel will not release must not
    //  hold the module; the answer is let go because these lines are the control's cleanup.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const reaped = waitWithin(child, STOP_GRACE);
    // ```
    let _reaped = wait_within(child, STOP_GRACE);
}

/// A wait that has ended is not announced any more:
/// the watcher goes back to sleeping until the next wait begins.
///  The wait ends on its first notice.
/// Then the ended wait is offered turns of the watcher,
/// each an end mark that is read in order and that resets nothing,
/// and the notices must stay at that count.
/// A watcher that went on counting the finished wait is due a notice on one of those turns,
/// however slowly the host runs it,
/// because the next wait's notice cannot come before every mark above it has been read.
#[test]
fn a_wait_that_has_ended_is_announced_no_more() {
    let shared: ASharedSink = ASharedSink::default();
    let (sender, receiver) = std::sync::mpsc::channel::<()>();
    let mut child: Child =
        monochromatic_disposable_test_folders::folders_child_processes_and_sinks_a_test_throws_away::test_process_owner::spawn_owned(Command::new("sleep").arg("30"))
            .expect("sleeper");
    let watch: ChildWatch = ChildWatch::start(
        "the sleeper",
        child.id(),
        WatchTerms {
            limit: Duration::from_secs(3600),
            cadence: QUICK,
            notices: Box::new(LineSignal {
                shared: shared.clone(),
                lines: sender,
            }),
            on_a_landing: false,
            connected_window: A_CONNECTED_WINDOW,
            window_variable: THE_WINDOW_VARIABLE,
            message_prefix: "monochromatic-git-policy-cli",
        },
    );
    watch.begin();
    receiver.recv().expect("a notice announces the wait");
    watch.end();
    let settled: usize = shared.text().lines().count();
    assert!(
        settled > 0,
        "the waiting notice was announced: {:?}",
        shared.text()
    );
    // The ended wait is offered more than two intervals of the watcher's cadence: a watcher that went on counting it
    //  prints on one of these turns, and one that went back to sleeping prints nothing.
    for turn in 0..INTERVALS_OFFERED {
        watch.end();
        std::thread::sleep(QUICK.interval);
        assert_eq!(
            shared.text().lines().count(),
            settled,
            "turn {turn} after the wait ended: a finished wait went on being announced: {}",
            shared.text()
        );
    }
    // The next wait is announced from its own start, which the watcher can only do after it has read every mark above.
    watch.begin();
    receiver.recv().expect("the next wait is announced");
    watch.end();
    let later: String = shared.text();
    let expired: bool = watch.expired();
    drop(watch);
    // Collected before the checks, so a failing check does not leave the sleeper running.
    child.kill().expect("kill");
    // What: `wait_within` collects the killed sleeper under `STOP_GRACE`.
    // Why:  the same cleanup as the control above: a child the kernel will not release must not hold the module.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const reaped = waitWithin(child, STOP_GRACE);
    // ```
    let _reaped = wait_within(child, STOP_GRACE);
    assert_eq!(
        later.lines().count(),
        settled.saturating_add(1),
        "a finished wait went on being announced: {later}"
    );
    assert!(!expired);
}

/// Each wait gets its own clock:
/// a second wait on the same child is announced from its own start,
/// with its own hint.
///  Each wait ends on its first notice,
/// so every wait has at least one notice,
/// however slowly the host runs the watcher.
#[test]
fn each_wait_is_announced_from_its_own_start() {
    let shared: ASharedSink = ASharedSink::default();
    let (sender, receiver) = std::sync::mpsc::channel::<()>();
    let mut child: Child =
        monochromatic_disposable_test_folders::folders_child_processes_and_sinks_a_test_throws_away::test_process_owner::spawn_owned(Command::new("sleep").arg("30"))
            .expect("sleeper");
    let watch: ChildWatch = ChildWatch::start(
        "the sleeper",
        child.id(),
        WatchTerms {
            limit: Duration::from_secs(3600),
            cadence: QUICK,
            notices: Box::new(LineSignal {
                shared: shared.clone(),
                lines: sender,
            }),
            on_a_landing: false,
            connected_window: A_CONNECTED_WINDOW,
            window_variable: THE_WINDOW_VARIABLE,
            message_prefix: "monochromatic-git-policy-cli",
        },
    );
    for _wait in 0..2 {
        watch.begin();
        receiver.recv().expect("a notice announces the wait");
        watch.end();
    }
    let text: String = shared.text();
    assert_eq!(
        text.matches("Hint:").count(),
        2,
        "the hint opens each wait: {text}"
    );
    assert!(!watch.expired());
    drop(watch);
    child.kill().expect("kill");
    // What: `wait_within` collects the killed sleeper under `STOP_GRACE`.
    // Why:  the last wait this control announced is over, so its child is reaped with the crate's stop grace and nothing holds
    //  the module.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const reaped = waitWithin(child, STOP_GRACE);
    // ```
    let _reaped = wait_within(child, STOP_GRACE);
}

/// A command that runs long has its output collected untouched while the wait is announced.
///  The command waits for a release file that the second notice creates,
/// so the wait ends on that event and at least two notices are out,
/// however slowly the host runs the watcher.
#[test]
fn a_command_that_runs_long_is_announced_and_its_output_is_kept() {
    let shared: ASharedSink = ASharedSink::default();
    let root: PathBuf = monochromatic_disposable_test_folders::folders_child_processes_and_sinks_a_test_throws_away::disposable_test_folders::fixture("child-watch-long");
    let release: PathBuf = root.join("release");
    let mut command: Command = Command::new("sh");
    command
        .arg("-c")
        .arg(format!(
            "while [ ! -e \"$1\" ] && {}; do sleep 0.02; done; printf out; printf err >&2",
            monochromatic_disposable_test_folders::folders_child_processes_and_sinks_a_test_throws_away::test_alive::while_test_lives(root.as_path())
        ))
        .arg("sh")
        .arg(&release)
        .stdin(Stdio::null());
    let release_file: PathBuf = release.clone();
    let counted: AnActionSink = AnActionSink::new(&shared, 2, move || {
        std::fs::write(&release_file, b"").expect("release the command");
    });
    let output: Output = output_watched(
        &mut command,
        "the slow command",
        WatchTerms {
            limit: Duration::from_secs(3600),
            cadence: QUICK,
            notices: Box::new(counted),
            on_a_landing: false,
            connected_window: A_CONNECTED_WINDOW,
            window_variable: THE_WINDOW_VARIABLE,
            message_prefix: "monochromatic-git-policy-cli",
        },
        StepBound::EndAt(A_CEILING),
        None,
    )
    .expect("finished");
    assert_eq!(
        (output.stdout, output.stderr),
        (b"out".to_vec(), b"err".to_vec())
    );
    assert!(output.status.success());
    let text: String = shared.text();
    assert!(text.lines().count() >= 2, "{text}");
    assert!(
        text.starts_with(
            "monochromatic-git-policy-cli: still waiting for the slow command (process "
        ),
        "{text}"
    );
    monochromatic_disposable_test_folders::folders_child_processes_and_sinks_a_test_throws_away::disposable_test_folders::remove(root.as_path());
}

/// A command that outlasts the bound is stopped and reported as a timeout that names it,
/// after at least one notice.
#[test]
fn a_command_past_the_bound_is_stopped_and_reported() {
    let sink: ASharedSink = ASharedSink::default();
    let mut command: Command = Command::new("sleep");
    command.arg("30").stdin(Stdio::null());
    let failure: std::io::Error = output_watched(
        &mut command,
        "git rev-parse HEAD",
        terms(Duration::from_millis(400), &sink),
        StepBound::EndAt(A_CEILING),
        None,
    )
    .expect_err("stopped at the bound");
    assert_eq!(failure.kind(), std::io::ErrorKind::TimedOut);
    assert!(
        failure
            .to_string()
            .starts_with("git rev-parse HEAD showed no sign of work for 0 seconds and was stopped"),
        "{failure}"
    );
    assert!(sink.text().lines().count() >= 1, "{}", sink.text());
}

/// Whether `pid` still names the holder this control started,
/// named by a path its command line holds:
/// the number may have been given to another process since,
/// and only the holder is signalled.
fn is_the_holder(
    pid: i32,
    held: &std::path::Path,
) -> bool {
    let Ok(line) = std::fs::read(format!("/proc/{pid}/cmdline")) else {
        return false;
    };
    let words: String = String::from_utf8_lossy(line.as_slice()).into_owned();
    return words.contains(held.to_string_lossy().as_ref());
}

/// Answers a wait while a holder stays held behind `release`,
/// and opens `release` after the wait answered.
/// The guard opens it at the hang limit instead and answers `false`,
/// so a wait that waits for the holder fails there rather than passing on a holder that ended first.
fn answered_while_holder_held<T>(
    release: &std::path::Path,
    answer: impl FnOnce() -> T,
) -> (T, bool) {
    let (finished, finished_waiting) = std::sync::mpsc::channel::<()>();
    let released_at_the_hang: std::sync::Arc<std::sync::atomic::AtomicBool> =
        std::sync::Arc::new(std::sync::atomic::AtomicBool::new(false));
    let released_flag: std::sync::Arc<std::sync::atomic::AtomicBool> =
        std::sync::Arc::clone(&released_at_the_hang);
    let release_for_guard: PathBuf = release.to_path_buf();
    let guard = std::thread::spawn(move || {
        if finished_waiting
            .recv_timeout(monochromatic_waiting_in_tests::A_HANG)
            .is_err()
        {
            released_flag.store(true, std::sync::atomic::Ordering::SeqCst);
            let _opened = std::fs::write(release_for_guard, b"");
        }
    });
    let value: T = answer();
    let still_held: bool =
        !release.exists() && !released_at_the_hang.load(std::sync::atomic::Ordering::SeqCst);
    let _sent = finished.send(());
    guard.join().expect("the release guard ends");
    let _let_the_holder_go = std::fs::write(release, b"");
    return (value, still_held);
}

/// Whether the process `pid` still runs.
/// A process that was killed and is waiting to be reaped is a zombie,
/// and `kill` with signal 0 succeeds for it.
/// On a host where the process that adopts an orphan is the user's service manager,
/// which reaps a moment after the signal landed,
/// the helper of the control below was a zombie when it was looked at.
/// The process table says what the process is:
/// a zombie has exited (`process_birth_identity` answers nothing for one),
/// so the observation does not depend on how fast the reaper is.
fn helper_is_running(pid: i32) -> bool {
    return !matches!(
        crate::which_programs_are_running_and_since_when::telling_one_process_from_a_reused_number::process_birth_identity(i64::from(pid)),
        Ok(None)
    );
}

/// A killed process that nobody has reaped yet is not running,
/// though `kill` with signal 0 still reaches it,
/// and a process that runs is running.
/// This is the observation the control below makes of the helper a stopped step started.
/// The host's reaper makes the zombie window wide enough to fall into,
/// and this makes it deterministic.
#[test]
fn a_killed_process_that_is_not_yet_reaped_is_not_running() {
    let child: std::process::Child = monochromatic_disposable_test_folders::folders_child_processes_and_sinks_a_test_throws_away::test_process_owner::spawn_owned(
        Command::new("sleep").arg("30").stdin(Stdio::null()),
    )
    .expect("a process");
    let pid: i32 = i32::try_from(child.id()).expect("a process ID");
    assert!(helper_is_running(pid), "a sleeping process runs");
    // SAFETY: `kill` takes two integers and touches no memory of this process.
    unsafe { libc::kill(pid, libc::SIGKILL) };
    let began: Instant = Instant::now();
    while std::fs::read_to_string(format!("/proc/{pid}/stat")).is_ok_and(|text| {
        return !text.contains(") Z ");
    }) {
        assert!(
            began.elapsed() < Duration::from_secs(10),
            "the process never became a zombie"
        );
        std::thread::sleep(Duration::from_millis(2));
    }
    // SAFETY: `kill` with signal 0 only checks that the process exists.
    assert_eq!(
        unsafe { libc::kill(pid, 0) },
        0,
        "the premise: a zombie still answers signal 0"
    );
    assert!(!helper_is_running(pid), "a zombie has exited");
    // What: `wait_within(child, STOP_GRACE)` collects the killed process this control reaps to show it is gone, under the
    //  crate's stop grace.
    // Why:  the reap follows this control's own `SIGKILL`, which is the state that constant sizes.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const reaped = waitWithin(child, STOP_GRACE);
    // ```
    let _reaped = wait_within(child, STOP_GRACE);
    assert!(!helper_is_running(pid), "a reaped process is gone");
}

/// What a command that started a process of its own must not leave behind when it is stopped at the bound:
/// a step of a commit
///  (`git gc`,
/// a `git push` with its transport) has helpers,
/// and a helper that outlives its step holds the step's output open,
///  so the wait for the output outlasts the bound by as long as the helper lives.
#[test]
fn a_command_past_the_bound_is_stopped_with_the_processes_it_started() {
    let root: PathBuf = monochromatic_disposable_test_folders::folders_child_processes_and_sinks_a_test_throws_away::disposable_test_folders::fixture("child-watch-tree");
    let helper_file: PathBuf = root.join("helper-pid");
    let told: PathBuf = root.join("told");
    let helper_script: PathBuf = root.join("helper.sh");
    let helper_seconds: u64 = 25;
    std::fs::write(
        helper_script.as_path(),
        format!(
            "trap 'touch \"{}\"; exit 0' TERM\nsleep {helper_seconds}\n",
            told.display()
        ),
    )
    .expect("the helper script");
    let sink: ASharedSink = ASharedSink::default();
    let mut command: Command = Command::new("sh");
    command
        .arg("-c")
        .arg(format!(
            "sh '{}' & echo $! > '{}'; wait",
            helper_script.display(),
            helper_file.display()
        ))
        .stdin(Stdio::null());
    let failure: std::io::Error = output_watched(
        &mut command,
        "a step with a helper",
        terms(Duration::from_millis(600), &sink),
        StepBound::EndAt(A_CEILING),
        None,
    )
    .expect_err("stopped at the bound");
    assert_eq!(failure.kind(), std::io::ErrorKind::TimedOut);
    let helper: i32 = std::fs::read_to_string(&helper_file)
        .expect("the helper's process ID")
        .trim()
        .parse()
        .expect("a process ID");
    // A process that was killed stays a zombie until whoever inherited it has waited for it, and a zombie is not running
    //  (`helper_is_running`). The kill lands before the process is scheduled to die, so the control waits for that event, with the
    //  hang limit a helper that was never stopped reaches.
    let running = || -> bool {
        return helper_is_running(helper) && is_the_holder(helper, helper_script.as_path());
    };
    let patience: Instant = Instant::now();
    while running() && patience.elapsed() < monochromatic_waiting_in_tests::A_HANG {
        std::thread::sleep(Duration::from_millis(20));
    }
    let helper_alive: bool = running();
    let asked: bool = told.exists();
    // The assertions come after the cleanup, so a failure leaves no helper running. Only a process that is still the helper is
    //  signalled: its number may have been given to another process since.
    if helper_alive {
        // SAFETY: `kill` takes two integers and touches no memory of this process.
        unsafe { libc::kill(helper, libc::SIGKILL) };
    }
    assert!(
        asked,
        "the helper the step started was never asked to end politely"
    );
    assert!(
        !helper_alive,
        "the helper the step started is still running after the step was stopped"
    );
    monochromatic_disposable_test_folders::folders_child_processes_and_sinks_a_test_throws_away::disposable_test_folders::remove(root.as_path());
}

/// What:
///  A root nothing could be pinned for is not signalled at all,
/// and says so.
/// Why:
///  A record that could not be read says nothing about which process holds the number,
/// and a number that was not pinned may name an unrelated process by now.
/// The stop says which signal the step was not sent,
/// and finding 1 of the third review was a signal sent to whatever held the root's number *after* the root was reaped.
#[cfg(target_os = "linux")]
#[test]
fn a_root_that_could_not_be_pinned_is_not_signalled() {
    let mut sleeper: Child = monochromatic_disposable_test_folders::folders_child_processes_and_sinks_a_test_throws_away::test_process_owner::spawn_owned(
        Command::new("sleep").arg("600").stdin(Stdio::null()),
    )
    .expect("a sleeper");
    let pid: i32 = i32::try_from(sleeper.id()).expect("a process number");
    assert!(helper_is_running(pid), "the premise: the process runs");
    // The state of a stop whose read proved nothing about the root.
    let delivered: crate::watching_a_started_program_until_it_stops_making_progress::member_signalled_through_its_pidfd::Delivered =
        crate::watching_a_started_program_until_it_stops_making_progress::child_watch_signalling_only_the_child_that_was_started::send_to_the_root(
            &crate::watching_a_started_program_until_it_stops_making_progress::member_signalled_through_its_pidfd::Pinned::Unproven,
            pid,
            libc::SIGKILL,
        );
    std::thread::sleep(Duration::from_millis(300));
    let survived: bool = helper_is_running(pid);
    sleeper.kill().expect("the control ends its sleeper");
    // What: `wait_within(sleeper, STOP_GRACE)` collects the killed sleeper under the crate's stop grace.
    // Why:  the reap follows this control's own `kill`, and a child the kernel will not release must not hold the module.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const reaped = waitWithin(sleeper, STOP_GRACE);
    // ```
    let _reaped = wait_within(sleeper, STOP_GRACE);
    assert_eq!(
        delivered,
        crate::watching_a_started_program_until_it_stops_making_progress::member_signalled_through_its_pidfd::Delivered::Unproven,
        "a signal nothing was pinned for is not taken"
    );
    assert!(
        survived,
        "a number nothing was pinned for was signalled: it may have named an unrelated process"
    );
}

/// What:
///  The root's pin is taken where the child starts,
/// and no stop pins a record it reads at stopping time.
/// Why:
///  A pin taken at stopping time pins whoever holds the number then,
/// and the thread that waits for the child reaps it as soon as it ends,
/// so the child's number can name another command by the moment the stop begins
/// (the third review's finding 1).
/// The watch takes the pin at the start,
/// while the child is this process's own unreaped child,
/// and every signal of the stop goes through that pin.
#[test]
fn the_root_is_pinned_when_its_child_starts() {
    let watch: &str = include_str!("child_watch.rs");
    // The stopping is two files since the pin of a step's root moved beside it, and a pin taken at stopping time would be in either.
    let stopping: String = format!(
        "{}\n{}\n",
        include_str!(
            "../watching_a_started_program_until_it_stops_making_progress/watch_clock_marks_and_stopping.rs"
        ),
        include_str!(
            "../watching_a_started_program_until_it_stops_making_progress/child_watch_signalling_only_the_child_that_was_started.rs"
        )
    );
    let watch_code: String = watch
        .lines()
        .filter(|line| {
            return !line.trim_start().starts_with("//");
        })
        .collect::<Vec<&str>>()
        .join("\n");
    let stop_code: String = stopping
        .lines()
        .filter(|line| {
            return !line.trim_start().starts_with("//");
        })
        .collect::<Vec<&str>>()
        .join("\n");
    assert!(
        watch_code.contains("pin_at_start("),
        "the watch does not pin its child where the child starts"
    );
    // The needle is built at run time, so this control's own text does not contain it.
    let at_stop: String = format!("pin_of_the{}", "_root");
    assert!(
        !stop_code.contains(at_stop.as_str()),
        "a stop still pins a record it reads at stopping time"
    );
}

/// What:
///  A step's root is pinned when the child starts,
/// and that pin never follows the number.
/// Why:
///  The third review's finding 1 was a pin taken at stopping time:
/// by then the child can have ended and been reaped,
/// and the number can name another command,
///  which the stop would then signal.
/// A pin taken while the child is this process's own unreaped child names that child for good,
/// so once the child has ended the pin sends nothing,
/// whatever holds the number afterwards.
#[cfg(target_os = "linux")]
#[test]
fn a_root_pinned_at_its_start_never_follows_the_number() {
    let mut child: Child = monochromatic_disposable_test_folders::folders_child_processes_and_sinks_a_test_throws_away::test_process_owner::spawn_owned(
        Command::new("sleep").arg("600").stdin(Stdio::null()),
    )
    .expect("a child of this control");
    let pid: u32 = child.id();
    let started: i32 = i32::try_from(pid).expect("a process number");
    // The pin is taken while this process's child is running and has not been reaped: the state of a watch at its start.
    let pin: crate::watching_a_started_program_until_it_stops_making_progress::child_watch_signalling_only_the_child_that_was_started::RootPin =
        crate::watching_a_started_program_until_it_stops_making_progress::child_watch_signalling_only_the_child_that_was_started::pin_at_start(pid);
    assert!(
        matches!(
            pin,
            crate::watching_a_started_program_until_it_stops_making_progress::member_signalled_through_its_pidfd::Pinned::Held(_)
        ),
        "the child that was just started was not pinned"
    );
    // The child ends and is reaped, so its number is free for another process; the pin still names the child that ended.
    child.kill().expect("the control ends its child");
    // What: `wait_within(child, STOP_GRACE)` collects the killed child under the crate's stop grace.
    // Why:  the pin is taken while this process's child runs, and the child must be reaped here without holding the module.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const reaped = waitWithin(child, STOP_GRACE);
    // ```
    let _reaped = wait_within(child, STOP_GRACE);
    let delivered: crate::watching_a_started_program_until_it_stops_making_progress::member_signalled_through_its_pidfd::Delivered =
        crate::watching_a_started_program_until_it_stops_making_progress::child_watch_signalling_only_the_child_that_was_started::send_to_the_root(
            &pin,
            started,
            libc::SIGKILL,
        );
    assert_eq!(
        delivered,
        crate::watching_a_started_program_until_it_stops_making_progress::member_signalled_through_its_pidfd::Delivered::Gone,
        "the pin of a child that has ended signalled something"
    );
}

/// What:
///  A step's output that a program the step started still holds open ends the wait one drain after the step,
///  and the failure names the program.
/// Why:
///   A pipe ends at end of file,
/// which needs every write end closed,
/// so a program that inherited the step's streams and outlived it kept the read open for as long as it lived,
/// past the step's ceiling,
/// with the command holding its locks and its transaction meanwhile.
/// The holder stays behind a gate the control opens only after the wait answered,
///  so a wait that waited for the holder shows.
#[test]
fn a_pipe_a_program_the_step_started_holds_ends_the_wait_and_is_named() {
    let root: PathBuf = monochromatic_disposable_test_folders::folders_child_processes_and_sinks_a_test_throws_away::disposable_test_folders::fixture("child-watch-held-output");
    let holder_file: PathBuf = root.join("holder-pid");
    let release: PathBuf = root.join("release");
    let sink: ASharedSink = ASharedSink::default();
    let mut command: Command = Command::new("sh");
    command
        .arg("-c")
        .arg(format!(
            "sh -c 'while [ ! -e \"$1\" ]; do sleep 0.05; done' sh '{}' & echo $! > '{}'",
            release.display(),
            holder_file.display()
        ))
        .stdin(Stdio::null());
    let (result, still_held): (std::io::Result<Output>, bool) =
        answered_while_holder_held(release.as_path(), || {
            return output_watched_within(
                &mut command,
                "a step with a holder",
                "a step with a holder",
                terms(Duration::from_secs(3600), &sink),
                true,
                StepBound::EndAt(Duration::from_secs(60)),
                None,
            );
        });
    let failure: std::io::Error =
        result.expect_err("the output a program held open is not the step's answer");
    let holder: i32 = std::fs::read_to_string(&holder_file)
        .expect("the holder's process ID")
        .trim()
        .parse()
        .expect("a process ID");
    // The assertions come after the cleanup, so a failure leaves nothing running. Only the holder the step started is signalled.
    let ending: Instant = Instant::now();
    while helper_is_running(holder) && ending.elapsed() < monochromatic_waiting_in_tests::A_HANG {
        std::thread::sleep(Duration::from_millis(20));
    }
    if helper_is_running(holder) && is_the_holder(holder, release.as_path()) {
        // SAFETY: `kill` takes two integers and touches no memory of this process.
        unsafe { libc::kill(holder, libc::SIGKILL) };
    }
    monochromatic_disposable_test_folders::folders_child_processes_and_sinks_a_test_throws_away::disposable_test_folders::remove(root.as_path());
    assert!(
        still_held,
        "the wait answered only after the holder behind its gate was let go"
    );
    assert!(
        crate::starting_programs_catching_signals_and_keeping_their_output::step_output_held_open_by_a_program_the_step_started::is_output_held_open(
            &failure
        ),
        "the wait names the program that held the output open: {failure}"
    );
    assert!(
        failure
            .to_string()
            .contains("still holds the step's output open"),
        "{failure}"
    );
    assert!(
        failure
            .to_string()
            .contains(format!("process {holder}").as_str()),
        "the holder is named by its number: {failure}"
    );
}

/// What:
///  A step that printed its whole answer and ended succeeds though a program it started still holds its standard error open,
/// and what it printed to standard error before the drain ended comes back with it.
/// Why:
///  A step's answer is its exit status and its standard output,
/// so a program that inherited only the standard error must not
///  decide that the step failed and take the answer away with it.
/// A program that holds the standard output open still yields no answer at all,
/// which the control above this one checks.
/// The holder stays behind a gate the control opens only after the wait answered,
/// so nothing here is signalled and an answer is one the drain gave and not the holder's end.
#[test]
fn a_step_whose_standard_error_is_held_open_returns_its_answer() {
    let sink: ASharedSink = ASharedSink::default();
    let root: PathBuf = monochromatic_disposable_test_folders::folders_child_processes_and_sinks_a_test_throws_away::disposable_test_folders::fixture("child-watch-held-error");
    let release: PathBuf = root.join("release");
    let mut command: Command = Command::new("sh");
    // The helper inherits the step's standard error alone: its standard output is the step's answer and closes with the step.
    command
        .arg("-c")
        .arg(format!(
            "sh -c 'while [ ! -e \"$1\" ]; do sleep 0.05; done' sh '{}' >/dev/null & printf 'answer\\n'; printf 'warned\\n' >&2",
            release.display()
        ))
        .stdin(Stdio::null());
    let (result, still_held): (std::io::Result<Output>, bool) =
        answered_while_holder_held(release.as_path(), || {
            return output_watched_within(
                &mut command,
                "a step with a helper on its standard error",
                "a step with a helper on its standard error",
                terms(Duration::from_secs(3600), &sink),
                true,
                StepBound::EndAt(Duration::from_secs(60)),
                None,
            );
        });
    let output: std::process::Output =
        result.expect("the step's exit status and standard output are its answer");
    monochromatic_disposable_test_folders::folders_child_processes_and_sinks_a_test_throws_away::disposable_test_folders::remove(root.as_path());
    assert!(
        still_held,
        "the wait answered only after the holder behind its gate was let go"
    );
    assert!(
        output.status.success(),
        "the step succeeded: {:?}",
        output.status
    );
    assert_eq!(
        output.stdout,
        b"answer\n".to_vec(),
        "the whole answer comes back"
    );
    assert_eq!(
        output.stderr,
        b"warned\n".to_vec(),
        "what the step printed to standard error before the drain ended comes back"
    );
}

/// What:
///  A step whose watch could not start still ends at its ceiling,
/// and the failure says no thread could watch it.
/// Why:
///   `spawn_on_runtime` returning nothing left the step with no task at all:
/// nothing announced it,
/// nothing ended it,
///  and the wait was unbounded,
/// so a step that keeps quiet was waited for until it ended by itself,
/// with nothing saying why
///  (`doc/planning/cli-git-process-and-child-lifetime-route-findings-on-main.md`,
/// finding 8).
/// The fixture would outlive the control's own bound if the ceiling were not carried,
/// so a wait that outlasts the step shows.
///  The stand-in that refuses every task belongs to this whole process,
/// so this control's body runs in a child of its own
///  (`monochromatic_parallel_work_within_a_budget::running_independent_jobs_side_by_side::process_wide_state_child_test_support`),
/// where no other control's watcher is refused with it
/// (issue 6511).
#[test]
fn a_step_whose_watch_had_no_task_ends_at_its_ceiling_and_says_so() {
    monochromatic_parallel_work_within_a_budget::running_independent_jobs_side_by_side::process_wide_state_child_test_support::run_the_body_in_a_child_of_its_own(
        module_path!(),
        "a_step_whose_watch_had_no_task_ends_at_its_ceiling_and_says_so",
        || {
            let refused: monochromatic_parallel_work_within_a_budget::running_independent_jobs_side_by_side::lazy_runtime::RefusalForTheControl =
                monochromatic_parallel_work_within_a_budget::running_independent_jobs_side_by_side::lazy_runtime::a_control_refuses_every_task();
            let sink: ASharedSink = ASharedSink::default();
            let mut command: Command = Command::new("sleep");
            command.arg("6").stdin(Stdio::null());
            let began: Instant = Instant::now();
            let failure: std::io::Error = output_watched_within(
                &mut command,
                "a step nobody watches",
                "a step nobody watches",
                terms(Duration::from_secs(3600), &sink),
                true,
                StepBound::EndAt(Duration::from_millis(700)),
                None,
            )
            .expect_err("the ceiling ended it");
            let waited: Duration = began.elapsed();
            drop(refused);
            // The positive control: a worker can run the watch, and the step ends at the ceiling through it.
            let mut watched: Command = Command::new("sleep");
            watched.arg("6").stdin(Stdio::null());
            let began_watched: Instant = Instant::now();
            let through_the_watch: std::io::Error = output_watched_within(
                &mut watched,
                "a step a watch follows",
                "a step a watch follows",
                terms(Duration::from_secs(3600), &sink),
                true,
                StepBound::EndAt(Duration::from_millis(700)),
                None,
            )
            .expect_err("the ceiling ended it");
            let waited_watched: Duration = began_watched.elapsed();
            assert!(
                is_ceiling(&through_the_watch),
                "the watch ends the step at its ceiling: {through_the_watch}"
            );
            assert!(
                waited_watched < Duration::from_secs(3),
                "the watched step ended at its ceiling after {waited_watched:?}"
            );
            assert!(
                waited < Duration::from_secs(3),
                "a step nobody could watch outlasted its ceiling by {waited:?}"
            );
            assert_eq!(failure.kind(), std::io::ErrorKind::TimedOut, "{failure}");
            assert!(
                failure.to_string().contains("refused a thread"),
                "the failure says no thread could watch the step: {failure}"
            );
            assert!(
                failure.to_string().contains("a step nobody watches"),
                "the failure names the step: {failure}"
            );
        },
    );
}

/// What:
///  The first whole number a line named `name` of a kernel status file holds,
///  or nothing where the text has no such line.
/// Why:
///  A `status` line names its field,
/// then holds numbers in columns,
/// so one reader of the kernel's own answer serves both the count and the owner.
fn number_after(
    text: &str,
    name: &str,
) -> Option<u64> {
    for line in text.lines() {
        if let Some(rest) = line.strip_prefix(name) {
            return rest.split_whitespace().next()?.parse().ok();
        }
    }
    return None;
}

/// What:
///  The real user this process runs as,
///  from the kernel's own answer in its `status`.
/// Why:
///  `ulimit -u` limits the tasks of one real user,
/// and the kernel's count for each process is what that limit compares against.
fn real_user_of_this_process() -> u32 {
    let status: String = std::fs::read_to_string("/proc/self/status")
        .expect("the kernel answers this process's status");
    let uid: u64 = number_after(status.as_str(), "Uid:")
        .expect("the kernel answers the real user of this process");
    return u32::try_from(uid).expect("a user number this host can name");
}

/// What:
///  The tasks this account holds and the tasks this machine holds,
///  each summed from the kernel's own count in every process's `status`.
/// Why:
///  `ulimit -u` limits the tasks of one real user and `threads-max` the tasks of the whole machine,
///  and only the kernel knows how many tasks each process carries.
///  A count read here is the state the refusal stood in,
/// never a figure of the load.
fn tasks_of_this_account_and_this_machine() -> (u64, u64) {
    let owner: u32 = real_user_of_this_process();
    let mut of_this_account: u64 = 0;
    let mut of_this_machine: u64 = 0;
    for entry in std::fs::read_dir("/proc")
        .expect("the kernel lists its process table")
        .flatten()
    {
        let named: Option<i64> = entry.file_name().to_string_lossy().parse().ok();
        if named.is_none() {
            continue;
        }
        let Ok(status) = std::fs::read_to_string(entry.path().join("status")) else {
            continue;
        };
        let Some(threads) = number_after(status.as_str(), "Threads:") else {
            continue;
        };
        of_this_machine = of_this_machine.saturating_add(threads);
        if number_after(status.as_str(), "Uid:") == Some(u64::from(owner)) {
            of_this_account = of_this_account.saturating_add(threads);
        }
    }
    return (of_this_account, of_this_machine);
}

/// What:
///  The soft value of the row `name` of `/proc/self/limits`,
///  or nothing where the kernel says `unlimited`.
/// Why:
///  `ulimit -u` is that file's `Max processes` row,
/// which is the first limit the sentence a refused thread gives a person names.
fn soft_limit_of(name: &str) -> Option<u64> {
    let limits: String = std::fs::read_to_string("/proc/self/limits")
        .expect("the kernel answers this process's limits");
    for line in limits.lines() {
        if let Some(rest) = line.strip_prefix(name) {
            let soft: &str = rest
                .split_whitespace()
                .next()
                .expect("every row of the limits file holds a soft value");
            return soft.parse().ok();
        }
    }
    panic!("the kernel's limits file has no row named `{name}`");
}

/// What:
///  The most tasks this machine may hold,
///  from the kernel's own answer.
/// Why:
///  It is the widest limit a thread's creation can meet,
/// and a count under it proves that it refused nothing.
fn tasks_this_machine_may_hold() -> u64 {
    let most: String = std::fs::read_to_string("/proc/sys/kernel/threads-max")
        .expect("the kernel answers the most tasks it may hold");
    return most
        .trim()
        .parse()
        .expect("the most tasks this machine may hold is a number");
}

/// What:
///  The folder,
///  task count and limit of the nearest control group above this process that enables the kernel's pids controller,
///  or nothing where no group above this process enables it.
/// Why:
///  The pids controller counts every task of a group's subtree at the nearest ancestor where the controller is enabled,
///  so a group that does not enable it has no `pids.current` of its own.
///  A rented Beam machine's `workload.slice/cgroup.subtree_control` enables only `memory`,
///  so its `exec` group has no `pids.current` while `workload.slice` holds the `pids.max` that applies to this process.
///  The sentence a refused thread gives a person names the control group's `pids.max`,
///  so the control reads the limit that applied in the group where the refusal stood.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function processesOfThisControlGroup(): { directory: string; current: number; most: number | null } | undefined {
///   let directory = `/sys/fs/cgroup${ownCgroupPath()}`;
///   while (true) {
///     if (exists(`${directory}/pids.current`)) return { directory, current: readNumber(`${directory}/pids.current`), most: readNumberOrNull(`${directory}/pids.max`) };
///     if (directory === '/sys/fs/cgroup') return undefined;
///     directory = parentOf(directory);
///   }
/// }
/// ```
fn processes_of_this_control_group() -> Option<(PathBuf, u64, Option<u64>)> {
    let groups: String = std::fs::read_to_string("/proc/self/cgroup")
        .expect("the kernel answers this process's control group");
    let path: &str = groups
        .lines()
        .find_map(|line| return line.strip_prefix("0::"))
        .expect("this process is in a cgroup v2 group of its own");
    // What: the cgroup v2 mount's root, which ends the walk upward through this process's ancestors.
    // Why:  a control group whose ancestors enable no pids controller has no pids limit to read.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const root = '/sys/fs/cgroup';
    // ```
    let root: &std::path::Path = std::path::Path::new("/sys/fs/cgroup");
    // What: the directory of this process's own control group, which the walk moves upward from.
    // Why:  the first directory up this chain that holds `pids.current` is the group whose counter and limit apply.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // let directory = path.join(root, ownCgroupPath);
    // ```
    let mut directory: PathBuf = root.join(path.trim_start_matches('/'));
    loop {
        // What: the kernel's file for the task count of this group, absent where this group does not enable pids.
        // Why:  whether the file is there is how the walk tells a group with the pids controller from one without it.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const currentPath = path.join(directory, 'pids.current');
        // ```
        let current_path: PathBuf = directory.join("pids.current");
        match std::fs::read_to_string(current_path.as_path()) {
            Ok(current_text) => {
                // What: the task count the kernel gives this group, read as a whole number.
                // Why:  the assertion compares it with the limit the kernel gives the same group.
                //
                // In TS you'd write (pseudocode):
                // ```ts
                // const current = Number(readFileSync(currentPath, 'utf8').trim());
                // ```
                let current: u64 = current_text
                    .trim()
                    .parse()
                    .expect("the tasks this control group holds are a number");
                // What: the group's task limit, or nothing when the kernel writes `max` there.
                // Why:  `max` parses to no number, which this control reads as no limit.
                //
                // In TS you'd write (pseudocode):
                // ```ts
                // const most: number | undefined = parseNumberOrUndefined(readFileSync(path.join(directory, 'pids.max'), 'utf8').trim());
                // ```
                let most: Option<u64> = std::fs::read_to_string(directory.join("pids.max"))
                    .expect("the kernel answers the most tasks this control group may hold")
                    .trim()
                    .parse()
                    .ok();
                // What: the group's folder, its task count and its limit, wrapped as the found answer.
                // Why:  the assertion's failure sentence names the folder and both kernel figures.
                //
                // In TS you'd write (pseudocode):
                // ```ts
                // return [directory, current, most];
                // ```
                return Some((directory, current, most));
            }
            Err(error) if error.kind() == std::io::ErrorKind::NotFound => {}
            Err(error) => panic!("the kernel answers the tasks a control group holds: {error}"),
        }
        if directory.as_path() == root {
            // What: no group up to the mount root enables the pids controller, which this control answers as no limit.
            // Why:  a subtree with no pids controller anywhere above it has no `pids.max` that could refuse a thread.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // return undefined;
            // ```
            return None;
        }
        // What: move the walk one group upward toward `/sys/fs/cgroup`.
        // Why:  the pids controller's counter belongs to the nearest ancestor that enables it.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // if (!directory.pop() || !directory.startsWith(root)) return undefined;
        // ```
        if !directory.pop() || !directory.starts_with(root) {
            return None;
        }
    }
}

/// What:
///  The thread a watch is refused is no limit this process,
/// this account or this machine reached:
///  every limit the kernel reports had room where that refusal stood.
/// Why:
///  `a_step_that_finishes_inside_its_ceiling_is_answered` failed the container gate of 2026-11-27T04:59:28-05:00,
/// and that child's own lines said
///  `a step with a holder on its standard error has no watcher: the system refused a thread for it`:
/// the round that ran the gate read that line as the failure's cause and could not tell which limit refused
///  the thread (issue 6590).
/// No limit did.
/// The refusal is `monochromatic_parallel_work_within_a_budget::running_independent_jobs_side_by_side::lazy_runtime::a_control_refuses_every_task`,
/// the stand-in a control arms for a system that cannot make another thread,
/// and that gate's own suite container held 504 to 576 of its 1,024 processes
///  while the line was said.
/// So a reader who meets the sentence in a log knows a control may have said it,
/// while a release that a
///  real limit refuses says the sentence `monochromatic_parallel_work_within_a_budget::running_independent_jobs_side_by_side::starting_a_job_on_a_helper_thread::refused_thread_sentence` words,
/// with the system's own error beside it (issue 6476).
///  This control reads the three limits that sentence sends a person to,
/// in the process the stand-in stands in,
/// and fails naming the one that had no room.
///  The stand-in belongs to the whole process,
/// so this body runs in a child of its own
/// (`monochromatic_parallel_work_within_a_budget::running_independent_jobs_side_by_side::process_wide_state_child_test_support`).
#[test]
fn the_thread_a_watch_is_refused_is_no_limit_this_process_reached() {
    monochromatic_parallel_work_within_a_budget::running_independent_jobs_side_by_side::process_wide_state_child_test_support::run_the_body_in_a_child_of_its_own(
        module_path!(),
        "the_thread_a_watch_is_refused_is_no_limit_this_process_reached",
        || {
            let refused: monochromatic_parallel_work_within_a_budget::running_independent_jobs_side_by_side::lazy_runtime::RefusalForTheControl =
                monochromatic_parallel_work_within_a_budget::running_independent_jobs_side_by_side::lazy_runtime::a_control_refuses_every_task();
            // What:     every figure below is read while the stand-in stands, which is the state a watch is refused in.
            // Why:      a limit read after the stand-in was dropped would answer for a state no watch met.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // const aTaskCanRun = tasksCanRun(); const tasks = tasksByOwner(); const limits = limitsOfThisProcess();
            // ```
            let a_task_can_run: bool = monochromatic_parallel_work_within_a_budget::running_independent_jobs_side_by_side::lazy_runtime::tasks_can_run();
            let (of_this_account, of_this_machine): (u64, u64) =
                tasks_of_this_account_and_this_machine();
            let max_processes: Option<u64> = soft_limit_of("Max processes");
            let threads_max: u64 = tasks_this_machine_may_hold();
            let group_limit: Option<(PathBuf, u64, Option<u64>)> =
                processes_of_this_control_group();
            drop(refused);
            assert!(
                !a_task_can_run,
                "the stand-in let a task run, so nothing here stood in for a system that refused a thread"
            );
            assert!(
                max_processes.is_none_or(|most| return of_this_account < most),
                "the limit `ulimit -u` names refused the thread: this account held {of_this_account} tasks, of the \
                 {of_this_machine} this machine held, against the `Max processes` row of `/proc/self/limits`, \
                 {max_processes:?}; the stand-in refused the thread in this process at that moment"
            );
            assert!(
                of_this_machine < threads_max,
                "the machine's own limit refused the thread: the processes of this machine held {of_this_machine} \
                 tasks against `/proc/sys/kernel/threads-max`, {threads_max}, and this account held {of_this_account} \
                 of them while the stand-in refused the thread"
            );
            assert!(
                group_limit.as_ref().is_none_or(|(_, in_this_group, most_in_this_group)| {
                    return most_in_this_group.is_none_or(|most| return *in_this_group < most);
                }),
                "the control group's own limit refused the thread: {group_limit:?} was the nearest group above \
                 this process with a pids limit, while this account held {of_this_account} tasks of the \
                 {of_this_machine} this machine held"
            );
        },
    );
}

/// A command that finishes at once prints nothing;
/// the grace is an hour,
/// so no host is slow enough to outlast it.
#[test]
fn a_command_that_finishes_at_once_prints_nothing() {
    let sink: ASharedSink = ASharedSink::default();
    let mut command: Command = Command::new("true");
    command.stdin(Stdio::null());
    let output: Output = output_watched(
        &mut command,
        "true",
        WatchTerms {
            limit: Duration::from_secs(7200),
            cadence: Cadence {
                grace: Duration::from_secs(3600),
                interval: Duration::from_secs(3600),
            },
            notices: Box::new(sink.clone()),
            on_a_landing: false,
            connected_window: A_CONNECTED_WINDOW,
            window_variable: THE_WINDOW_VARIABLE,
            message_prefix: "monochromatic-git-policy-cli",
        },
        StepBound::EndAt(A_CEILING),
        None,
    )
    .expect("finished");
    assert!(output.status.success());
    assert_eq!(sink.text(), "");
}

/// The quiet window of the controls below:
/// past the sampling interval of the meter,
/// so a child that works shows its work at a sample before the window runs out.
const WORKING_WINDOW: Duration = Duration::from_millis(1200);

/// How often the working fixture shows a sign of work:
/// well inside the window.
const WORKING_PAUSE_SECONDS: &str = "0.2";

/// How many times the working fixture works,
/// so that it runs for a multiple of the window.
const WORKING_ROUNDS: u32 = 15;

/// A shell command that writes a byte and pauses,
/// `WORKING_ROUNDS` times:
/// a slow child that keeps making progress,
/// with no busy loop.
fn working_command() -> Command {
    let mut command: Command = Command::new("sh");
    command
        .arg("-c")
        .arg(format!("n=0; while [ $n -lt {WORKING_ROUNDS} ]; do printf x; sleep {WORKING_PAUSE_SECONDS}; n=$((n + 1)); done"))
        .stdin(Stdio::null());
    return command;
}

/// A child that keeps making progress is never ended however long it runs:
/// the window judges quiet time,
/// not wall time.
///  The fixture runs for a multiple of the window and shows a sign of work every pause.
#[test]
fn a_child_that_keeps_working_is_never_ended_however_long_it_runs() {
    let sink: ASharedSink = ASharedSink::default();
    let started: Instant = Instant::now();
    let output: Output = output_watched(
        &mut working_command(),
        "a working step",
        terms(WORKING_WINDOW, &sink),
        StepBound::EndAt(A_CEILING),
        None,
    )
    .expect("a step that keeps working is never ended");
    assert!(
        started.elapsed() > WORKING_WINDOW * 2,
        "the fixture ran only {:?}",
        started.elapsed()
    );
    assert_eq!(
        output.stdout.len(),
        usize::try_from(WORKING_ROUNDS).expect("rounds fit")
    );
    assert!(output.status.success());
}

/// A silent child is ended once it has shown no sign of work for the window,
/// and the processes beside it are left alone:
///  the stop reaches the child and what it started,
/// never a sibling.
#[test]
fn a_silent_child_is_ended_after_the_quiet_window_and_a_sibling_is_left_alone() {
    let sink: ASharedSink = ASharedSink::default();
    let mut sibling: Child = monochromatic_disposable_test_folders::folders_child_processes_and_sinks_a_test_throws_away::test_process_owner::spawn_owned(
        Command::new("sleep").arg("31").stdin(Stdio::null()),
    )
    .expect("sibling");
    let mut command: Command = Command::new("sleep");
    command.arg("30").stdin(Stdio::null());
    let failure: std::io::Error = output_watched(
        &mut command,
        "a silent step",
        terms(WORKING_WINDOW, &sink),
        StepBound::EndAt(A_CEILING),
        None,
    )
    .expect_err("a silent step is ended");
    let sibling_ended: bool = sibling.try_wait().expect("look at the sibling").is_some();
    sibling.kill().expect("kill the sibling");
    // What: `wait_within(sibling, STOP_GRACE)` collects the killed sibling under the crate's stop grace.
    // Why:  the sibling was started to prove it is left alone, and this cleanup must not hold the module.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const reaped = waitWithin(sibling, STOP_GRACE);
    // ```
    let _reaped = wait_within(sibling, STOP_GRACE);
    assert_eq!(failure.kind(), std::io::ErrorKind::TimedOut);
    assert!(
        failure
            .to_string()
            .contains("showed no sign of work for 1 seconds"),
        "{failure}"
    );
    assert!(!sibling_ended, "the stop reached a process beside the step");
}

/// A command that keeps showing work (it writes a little every moment) is ended at the ceiling,
/// though the quiet window is an hour:
/// the step that works is no longer waited for however long it takes.
/// The error is the ceiling's,
/// which a step that may be run again is not run again after.
#[test]
fn a_step_that_keeps_working_is_ended_at_its_ceiling() {
    let sink: ASharedSink = ASharedSink::default();
    let mut command: Command = Command::new("sh");
    command.args(["-c", "while true; do echo working; sleep 0.05; done"]);
    let began: Instant = Instant::now();
    let error = output_watched_within(
        &mut command,
        "a working step",
        "a working step",
        terms(Duration::from_secs(3600), &sink),
        true,
        StepBound::EndAt(Duration::from_millis(700)),
        None,
    )
    .expect_err("the ceiling ended it");
    assert_eq!(error.kind(), std::io::ErrorKind::TimedOut);
    assert!(is_ceiling(&error), "{error}");
    assert!(
        error.to_string().contains("a working step ran for")
            && error.to_string().contains("was ended"),
        "{error}"
    );
    assert!(
        began.elapsed() >= Duration::from_millis(700) && began.elapsed() < Duration::from_secs(30),
        "{:?}",
        began.elapsed()
    );
}

/// A step that may not be ended for being quiet (a reference update) is ended at the ceiling all the same.
#[test]
fn a_step_that_is_never_ended_for_being_quiet_is_ended_at_its_ceiling() {
    let sink: ASharedSink = ASharedSink::default();
    let mut command: Command = Command::new("sleep");
    command.arg("600");
    let began: Instant = Instant::now();
    let error = output_watched_within(
        &mut command,
        "a quiet step",
        "a quiet step",
        terms(Duration::from_millis(200), &sink),
        false,
        StepBound::EndAt(Duration::from_millis(700)),
        None,
    )
    .expect_err("the ceiling ended it");
    assert!(is_ceiling(&error), "{error}");
    assert!(
        began.elapsed() < Duration::from_secs(30),
        "{:?}",
        began.elapsed()
    );
}

/// What:
///  A sink that holds the watch inside its first notice until the step it watches has ended.
/// Why:
///  The watch writes a due notice before it judges the ceiling,
/// on a thread of the blocking pool,
/// so the notice is one
///  place the watch can be held back while the wait for the step's output reaches its own deadline.
/// The hold ends with the step,
///  which is what "the watch was too late" means:
/// the wait for the output has ended the step by then,
/// and the watch has nothing left to do but read the marks.
/// A fixed hold would either end before the wait answered,
/// and give the watch its ending after all,
/// or keep the drop of the watch waiting for as long again.
struct AWriteTheControlHolds {
    /// Told once the watch is inside the write.
    began: std::sync::mpsc::Sender<()>,
    /// Where the step wrote its process number.
    pid_file: PathBuf,
}

/// How often the sink above looks for the end of the step.
///
/// Short beside the ceiling of the control it serves,
/// so the hold does not outlast the answer the wait gives,
/// and never a wait without a bound.
const HELD_POLL: Duration = Duration::from_millis(50);

/// How long the sink above holds the watch at most:
/// twice the ending a watch is given,
/// so a fixture that never records its process holds the watch for no longer than one that does.
const THE_WATCH_IS_HELD_FOR: Duration =
    crate::watching_a_started_program_until_it_stops_making_progress::child_watch_running_task::THE_WATCH_HAS_ITS_ENDING.saturating_mul(2);

/// Whether the process the step wrote down is gone;
/// a step that recorded none is not gone,
/// so the hold goes on until its own bound.
fn the_process_the_step_recorded_has_gone(pid_file: &std::path::Path) -> bool {
    let Ok(recorded) = std::fs::read_to_string(pid_file) else {
        return false;
    };
    let Ok(pid) = recorded.trim().parse::<i32>() else {
        return false;
    };
    // SAFETY: signal 0 only asks whether the process exists.
    return unsafe { libc::kill(pid, 0) } != 0;
}

impl Write for AWriteTheControlHolds {
    /// Tell the control the watch is here,
    /// then hold it until the step is gone.
    fn write(
        &mut self,
        bytes: &[u8],
    ) -> std::io::Result<usize> {
        let _told = self.began.send(());
        let held: Instant = Instant::now();
        while !the_process_the_step_recorded_has_gone(self.pid_file.as_path())
            && held.elapsed() < THE_WATCH_IS_HELD_FOR
        {
            std::thread::sleep(HELD_POLL);
        }
        return Ok(bytes.len());
    }

    /// Nothing is buffered.
    fn flush(&mut self) -> std::io::Result<()> {
        return Ok(());
    }
}

/// What:
///  A step whose watch is held back is still ended at its ceiling,
/// and the error is the ceiling's.
/// Why:
///   The watch and the wait for a step's output each had the step's ceiling as a deadline of their own,
/// so a watch that was a moment late lost to its own backstop:
/// the wait then ended the step and reported that its watch could not end it,
///  and that reason was false,
/// while its error was not the ceiling's (`is_ceiling`),
/// which a caller decides a rerun by
///  and the landing decides keeping a built commit by.
///  The watch is held inside the write of its first notice here,
/// so the wait certainly reaches the deadline first,
///  and nothing else is started to make it happen.
#[test]
fn a_step_whose_watch_is_held_back_is_still_ended_at_its_ceiling() {
    let directory: PathBuf =
        monochromatic_disposable_test_folders::folders_child_processes_and_sinks_a_test_throws_away::disposable_test_folders::fixture("child-watch-held-back");
    let pid_file: PathBuf = directory.join("pid");
    let (began, held): (std::sync::mpsc::Sender<()>, std::sync::mpsc::Receiver<()>) =
        std::sync::mpsc::channel();
    let watch_terms: WatchTerms = WatchTerms {
        limit: Duration::from_millis(200),
        cadence: QUICK,
        notices: Box::new(AWriteTheControlHolds {
            began,
            pid_file: pid_file.clone(),
        }),
        on_a_landing: false,
        connected_window: A_CONNECTED_WINDOW,
        window_variable: THE_WINDOW_VARIABLE,
        message_prefix: "monochromatic-git-policy-cli",
    };
    let (answer, the_end) = std::sync::mpsc::channel::<std::io::Result<Output>>();
    let step = std::thread::Builder::new()
        .name(String::from("child-watch-held-back-control"))
        .spawn(move || {
            let mut command: Command = Command::new("sh");
            command
                .arg("-c")
                .arg(format!("echo $$ > '{}'; sleep 600", pid_file.display()))
                .stdin(Stdio::null());
            let _sent = answer.send(output_watched_within(
                &mut command,
                "a step whose watch is held back",
                "a step whose watch is held back",
                watch_terms,
                true,
                StepBound::EndAt(Duration::from_millis(700)),
                None,
            ));
        });
    held.recv_timeout(Duration::from_secs(30))
        .expect("the watch reached the write of its first notice");
    let result: std::io::Result<Output> = the_end
        .recv_timeout(Duration::from_secs(120))
        .expect("the step ended; a wait that never ends is reported here");
    let _joined = step.expect("the control's thread").join();
    monochromatic_disposable_test_folders::folders_child_processes_and_sinks_a_test_throws_away::disposable_test_folders::remove(directory.as_path());
    let error: std::io::Error = result.expect_err("a step past its ceiling is not an answer");
    assert_eq!(error.kind(), std::io::ErrorKind::TimedOut, "{error}");
    assert!(is_ceiling(&error), "{error}");
    assert!(
        error
            .to_string()
            .contains("the longest the wrapper lets one step run"),
        "{error}"
    );
    assert!(
        !error
            .to_string()
            .contains("nothing proved which process to stop"),
        "nothing refused the watch its proof: {error}"
    );
}

/// A step with no ceiling (a write in place that is not safe to run twice) is waited for as long as it lives,
/// though a ceiling of the length that ended the control above would have ended it,
/// and though it was quiet for longer than the window:
/// it is never ended
/// for being quiet either,
/// because it may not be run twice.
#[test]
fn a_step_with_no_ceiling_is_waited_for_until_it_ends_by_itself() {
    let sink: ASharedSink = ASharedSink::default();
    let mut command: Command = Command::new("sh");
    command.args(["-c", "sleep 2; echo done"]);
    let output = output_watched_within(
        &mut command,
        "a write",
        "a write",
        terms(Duration::from_millis(300), &sink),
        false,
        StepBound::Unbounded,
        None,
    )
    .expect("waited for");
    assert!(String::from_utf8_lossy(output.stdout.as_slice()).contains("done"));
}

/// A step left running:
/// the command stops waiting at its bound plus the extra wait and gets the error that says the result is not known,
/// the step is not ended,
/// and it is reaped when it ends by itself.
#[test]
fn a_step_that_outlasts_its_bound_and_the_extra_wait_is_left_running() {
    let sink: ASharedSink = ASharedSink::default();
    let directory: PathBuf =
        monochromatic_disposable_test_folders::folders_child_processes_and_sinks_a_test_throws_away::disposable_test_folders::fixture("child-watch-left-running");
    let pid_file: PathBuf = directory.join("pid");
    let mut command: Command = Command::new("sh");
    command.args([
        "-c",
        format!("echo $$ > '{}'; sleep 20", pid_file.display()).as_str(),
    ]);
    let bound: StepBound = StepBound::LeaveRunning {
        after: Duration::from_millis(500),
        extra: Duration::from_millis(500),
    };
    let began: Instant = Instant::now();
    let error = output_watched_within(
        &mut command,
        "a write",
        "a write",
        terms(Duration::from_secs(3600), &sink),
        false,
        bound,
        None,
    )
    .expect_err("the command stopped waiting");
    let waited: Duration = began.elapsed();
    assert!(
        is_not_known(&error) && error.kind() == std::io::ErrorKind::TimedOut,
        "{error}"
    );
    assert!(
        error.to_string().contains("a write") && error.to_string().contains("left running"),
        "{error}"
    );
    assert!(
        waited >= Duration::from_secs(1) && waited < Duration::from_secs(10),
        "{waited:?}"
    );
    let pid: i32 = std::fs::read_to_string(&pid_file)
        .expect("the step recorded its process")
        .trim()
        .parse()
        .expect("a process number");
    // SAFETY: signal 0 only asks whether the process exists.
    assert_eq!(unsafe { libc::kill(pid, 0) }, 0, "the step was not ended");
    // SAFETY: the control ends the process it started, by the number it recorded.
    let _ended = unsafe { libc::kill(pid, libc::SIGKILL) };
    monochromatic_disposable_test_folders::folders_child_processes_and_sinks_a_test_throws_away::disposable_test_folders::remove(directory.as_path());
}

/// A step that ends within the extra wait is not an error:
/// its output is the answer.
#[test]
fn a_step_that_ends_within_the_extra_wait_returns_its_output() {
    let sink: ASharedSink = ASharedSink::default();
    let mut command: Command = Command::new("sh");
    command.args(["-c", "sleep 1; echo done"]);
    let bound: StepBound = StepBound::LeaveRunning {
        after: Duration::from_millis(500),
        extra: Duration::from_secs(20),
    };
    let output = output_watched_within(
        &mut command,
        "a write",
        "a write",
        terms(Duration::from_secs(3600), &sink),
        false,
        bound,
        None,
    )
    .expect("finished within the extra wait");
    assert!(String::from_utf8_lossy(output.stdout.as_slice()).contains("done"));
}

/// A quiet step is ended for being quiet,
/// and that error is not the ceiling's.
#[test]
fn a_quiet_step_is_not_reported_as_the_ceiling() {
    let sink: ASharedSink = ASharedSink::default();
    let mut command: Command = Command::new("sleep");
    command.arg("600");
    let error = output_watched_within(
        &mut command,
        "a quiet step",
        "a quiet step",
        terms(Duration::from_millis(300), &sink),
        true,
        StepBound::EndAt(Duration::from_secs(600)),
        None,
    )
    .expect_err("the quiet window ended it");
    assert!(!is_ceiling(&error), "{error}");
}

/// The variable that makes `left_running_helper` do its work:
/// the test that spawns it names a directory.
const HELPER_DIRECTORY: &str = "CLI_GIT_LEFT_RUNNING_DIRECTORY";

/// The command that leaves a step running and then exits,
/// run in a process of its own by the control below.
/// A test run without the variable does nothing,
/// so this is a no-op in a normal run.
#[test]
fn left_running_helper() {
    let Some(named) = std::env::var_os(HELPER_DIRECTORY) else {
        return;
    };
    let directory: PathBuf = PathBuf::from(named);
    let script: PathBuf = directory.join("step.sh");
    let mut command: Command = Command::new("sh");
    command.arg(script.as_path());
    let sink: ASharedSink = ASharedSink::default();
    let bound: StepBound = StepBound::LeaveRunning {
        after: Duration::from_millis(300),
        extra: Duration::from_millis(300),
    };
    let error = output_watched_within(
        &mut command,
        "a write",
        "a write",
        terms(Duration::from_secs(3600), &sink),
        false,
        bound,
        None,
    )
    .expect_err("the command stopped waiting");
    assert!(is_not_known(&error), "{error}");
    // The command exits now, with the step still running, as the wrapper does after it reports that the result is not known.
    std::process::exit(0);
}

/// "Left running" survives the exit of the command (sol-1:
/// the pipes the command held closed with it,
/// and the step died of SIGPIPE
/// when it wrote):
/// the step is started with output that outlives the command,
/// the command is a real process that exits,
/// and the step writes after that and finishes.
/// The control runs the command as a separate process of this test binary.
#[test]
fn a_step_left_running_survives_the_exit_of_the_command_that_left_it() {
    let directory: PathBuf =
        monochromatic_disposable_test_folders::folders_child_processes_and_sinks_a_test_throws_away::disposable_test_folders::fixture("child-watch-survives-exit");
    let release: PathBuf = directory.join("release");
    let finished: PathBuf = directory.join("finished");
    let pid_file: PathBuf = directory.join("pid");
    std::fs::write(
        directory.join("step.sh"),
        format!(
            "echo $$ > '{pid}'\nwhile [ ! -e '{release}' ] && [ -d '{directory}' ]; do sleep 0.05; done\necho late-output || exit 3\necho late-error >&2 || exit 4\n: > '{finished}'\n",
            pid = pid_file.display(),
            release = release.display(),
            directory = directory.display(),
            finished = finished.display()
        ),
    )
    .expect("the step");
    // The command is this test binary on its own helper, owned by this thread, and its streams answer nothing read here.
    let environment: [(&str, &std::ffi::OsStr); 1] = [(HELPER_DIRECTORY, directory.as_os_str())];
    let mut running = monochromatic_disposable_test_folders::folders_child_processes_and_sinks_a_test_throws_away::child_test_process::started(
        monochromatic_disposable_test_folders::folders_child_processes_and_sinks_a_test_throws_away::child_test_process::ChildTest {
            exact_test: "the_watch_a_caller_starts_and_the_runs_that_use_it::child_watch::tests::left_running_helper",
            environment: environment.as_slice(),
            standard_output: Stdio::null(),
            standard_error: Stdio::null(),
            ..monochromatic_disposable_test_folders::folders_child_processes_and_sinks_a_test_throws_away::child_test_process::ChildTest::default()
        },
    );
    // A command that waits for the step it left (the defect under test) must fail this test and not hang it (sol-1 round 2).
    let command_began: Instant = Instant::now();
    let helper = loop {
        if let Some(status) = running.try_wait().expect("ask the command") {
            break status;
        }
        if command_began.elapsed() > Duration::from_secs(30) {
            let _ended = running.kill();
            // What: `wait_within(running, STOP_GRACE)` collects the command this control killed, under the crate's stop grace.
            // Why:  the command is ended here because it outlived the control's own window, and the reap must not become a
            //  second unbounded wait.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // const reaped = waitWithin(running, STOP_GRACE);
            // ```
            let _reaped = wait_within(running, STOP_GRACE);
            panic!("the command did not exit after it left the step running");
        }
        std::thread::sleep(Duration::from_millis(20));
    };
    assert!(
        helper.success(),
        "the command that left the step running exited cleanly: {helper:?}"
    );
    let pid: i32 = std::fs::read_to_string(&pid_file)
        .expect("the step recorded its process")
        .trim()
        .parse()
        .expect("a process number");
    // SAFETY: signal 0 only asks whether the process exists.
    assert_eq!(
        unsafe { libc::kill(pid, 0) },
        0,
        "the step outlived the command"
    );
    std::fs::write(&release, b"").expect("let the step go on");
    let waiting_since: Instant = Instant::now();
    while !finished.exists() {
        assert!(
            waiting_since.elapsed() < Duration::from_secs(20),
            "the step died when it wrote after the command had exited"
        );
        std::thread::sleep(Duration::from_millis(50));
    }
    monochromatic_disposable_test_folders::folders_child_processes_and_sinks_a_test_throws_away::disposable_test_folders::remove(directory.as_path());
}

/// What a step wrote is released once it is read (sol-1 round 3,
/// P2 E):
/// a descendant that keeps the files open cannot keep the pages the reader no longer needs.
#[test]
fn the_output_of_a_step_is_released_once_it_is_read() {
    let capture: Capture = Capture::new().expect("the files");
    let (out, err) = capture.stdio().expect("the streams");
    // What: `command` is the `sh` this control runs, built first so the bounded run can take it by reference.
    // Why:  `Command::status` waits for ever, and a builder chain cannot be handed to the bounded run.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const command = new Command('sh').args(['-c', 'echo kept-for-the-reader; echo and-this >&2']).stdout(out).stderr(err);
    // ```
    let mut command: Command = Command::new("sh");
    command
        .args(["-c", "echo kept-for-the-reader; echo and-this >&2"])
        .stdout(out)
        .stderr(err);
    // What: `spawn_owned` starts that command as this test's child, and `wait_within` collects its status under
    //  `CHILD_TEST_DEADLINE`, which `output_of` then judges.
    // Why:  the streams the command was given are the control's own capture, so the wait is the child's own and the capture
    //  still receives what the step wrote.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const child = spawnOwned(command).expect('the child');
    // const status = waitWithin(child, CHILD_TEST_DEADLINE).expect('the child');
    // command = undefined;
    // ```
    let child = monochromatic_disposable_test_folders::folders_child_processes_and_sinks_a_test_throws_away::test_process_owner::spawn_owned(&mut command).expect("the child");
    let status = wait_within(child, CHILD_TEST_DEADLINE).expect("the child");
    // What: `drop(command)` closes the command's own copies of the capture's write ends before the read below.
    // Why:  the bytes and the closed write end are both what the snapshot reads.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // command = undefined;
    // ```
    drop(command);
    let output: Output = output_of(status, Some(&capture), "monochromatic-git-policy-cli");
    assert!(String::from_utf8_lossy(output.stdout.as_slice()).contains("kept-for-the-reader"));
    let again: crate::a_start_that_is_tried_again_and_output_that_outlives_the_command::output_capture::Captured = capture.snapshot(1024);
    assert!(
        again.stdout.is_empty() && again.stderr.is_empty(),
        "the files were emptied after the read"
    );
}

/// What:
///  The wait after the kill ends,
/// and it still gives the grace the stop promises.
/// Why:
///  The wait after the kill had no bound of its own,
/// so a member whose record could not be read kept the stop waiting for as
///  long as the process lived against a kill that was never sent.
/// The three answers this has to give are the wait inside the grace,
/// the wait past the grace with nothing in uninterruptible sleep,
/// and the wait past the stop's ceiling.
#[cfg(target_os = "linux")]
#[test]
fn the_wait_after_the_kill_is_bounded() {
    let mut sleeper: Child = monochromatic_disposable_test_folders::folders_child_processes_and_sinks_a_test_throws_away::test_process_owner::spawn_owned(
        Command::new("sleep").arg("600").stdin(Stdio::null()),
    )
    .expect("a sleeper");
    let pid: i32 = i32::try_from(sleeper.id()).expect("a process number");
    let member: crate::the_process_tree_the_device_and_inode_of_an_open_file_and_the_sockets::process_tree::TreeMember =
        match crate::the_process_tree_the_device_and_inode_of_an_open_file_and_the_sockets::process_tree::member_read(pid) {
            crate::the_process_tree_the_device_and_inode_of_an_open_file_and_the_sockets::process_tree::MemberRead::Found {
                member,
                ..
            } => member,
            other => panic!("the control's process is found: {other:?}"),
        };
    let tree: [crate::the_process_tree_the_device_and_inode_of_an_open_file_and_the_sockets::process_tree::TreeMember; 1] = [member];
    let inside: bool = crate::watching_a_started_program_until_it_stops_making_progress::watch_clock_marks_and_stopping::the_wait_after_the_kill(
        Duration::from_millis(1),
        tree.as_slice(),
    );
    let past_the_grace: bool =
        crate::watching_a_started_program_until_it_stops_making_progress::watch_clock_marks_and_stopping::the_wait_after_the_kill(
            crate::watching_a_started_program_until_it_stops_making_progress::watch_clock_marks_and_stopping::STOP_GRACE + Duration::from_secs(1),
            tree.as_slice(),
        );
    let past_the_ceiling: bool =
        crate::watching_a_started_program_until_it_stops_making_progress::watch_clock_marks_and_stopping::the_wait_after_the_kill(
            crate::watching_a_started_program_until_it_stops_making_progress::stop_waits_while_a_member_cannot_be_interrupted::STOP_CEILING
                + Duration::from_secs(1),
            tree.as_slice(),
        );
    let nothing: bool = crate::watching_a_started_program_until_it_stops_making_progress::watch_clock_marks_and_stopping::the_wait_after_the_kill(
        Duration::from_millis(1),
        &[],
    );
    sleeper.kill().expect("the control ends its sleeper");
    // What: `wait_within(sleeper, STOP_GRACE)` collects the killed sleeper under the crate's stop grace.
    // Why:  the control read what the wait after the kill did, and the sleeper must be reaped without holding the module.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const reaped = waitWithin(sleeper, STOP_GRACE);
    // ```
    let _reaped = wait_within(sleeper, STOP_GRACE);
    assert!(
        inside,
        "a stop inside the grace after the kill waited for nothing"
    );
    assert!(
        !past_the_grace,
        "a stop waited past its grace with nothing left to wait for"
    );
    assert!(!past_the_ceiling, "a stop waited past its own ceiling");
    assert!(!nothing, "a stop with nothing left in its tree waited");
}

/// What:
///  A step whose watch cannot prove which process to stop is still ended at its ceiling,
/// and says so.
/// Why:
///  A watch exists,
/// so the wait for the output used to carry no ceiling of its own:
/// when the watch's own signals proved nothing,
/// the step ran for as long as it lived,
/// which is the third review's finding 2.
/// Whatever the watch could not do,
/// the wait for the output keeps the step's ceiling.
///  The watch's descriptor is refused here,
/// which is the state its signals cannot leave:
/// `refuse_the_next_descriptors` is armed on this thread,
/// where the pin of the child is taken.
/// The step runs on a thread of its own and is taken with a deadline,
/// so a wait that never ends is reported here rather than hanging the run.
#[test]
fn a_step_the_watch_cannot_end_is_ended_at_its_ceiling() {
    let sink: ASharedSink = ASharedSink::default();
    let ceiling: Duration = Duration::from_millis(300);
    let mut command: Command = Command::new("sh");
    command.arg("-c").arg("sleep 30").stdin(Stdio::null());
    let (sender, receiver) = std::sync::mpsc::channel::<std::io::Result<std::process::Output>>();
    let running = std::thread::Builder::new()
        .name(String::from("child-watch-ceiling-control"))
        .spawn(move || {
            // The descriptor of the pin the watch takes at the child's start is refused: nothing can prove which process to
            //  stop, so the watch cannot end this step.
            crate::watching_a_started_program_until_it_stops_making_progress::member_signalled_through_its_pidfd::refuse_the_next_descriptors(1);
            let _abandoned = sender.send(output_watched_within(
                &mut command,
                "a step the watch cannot end",
                "a step the watch cannot end",
                terms(ceiling, &sink),
                true,
                StepBound::EndAt(ceiling),
                None,
            ));
        })
        .expect("the control's thread");
    let began: Instant = Instant::now();
    let answer: Result<std::io::Result<std::process::Output>, std::sync::mpsc::RecvTimeoutError> =
        receiver.recv_timeout(Duration::from_secs(20));
    let waited: Duration = began.elapsed();
    let _joined = running.join();
    let failure: std::io::Error = answer
        .expect("the step ended; a step the watch cannot end ran until this control's deadline")
        .expect_err("a step past its ceiling is not an answer");
    assert_eq!(failure.kind(), std::io::ErrorKind::TimedOut, "{failure}");
    // The step reached its ceiling and was ended there; whether the sentence names the watch or the wait that carried the
    //  ceiling, it must say which limit the step met.
    assert!(
        failure
            .to_string()
            .contains("the longest the wrapper lets one step run"),
        "{failure}"
    );
    assert!(
        waited < Duration::from_secs(10),
        "the step outlasted its ceiling by {waited:?}"
    );
}

/// What:
///  A member in uninterruptible I/O cannot keep the stop waiting past its ceiling,
/// and one that can act on its signal is not waited for after the grace at all.
/// Why:
///  After the escalation ceiling and the kill,
/// a loop with no elapsed-time check of its own waited for as long as a member sat in uninterruptible I/O,
/// which is the third review's finding 2 in one place and the locks-and-transactions review's finding in another:
/// the stop waited without a bound after the last signal it could send.
/// The state cannot be produced on this host,
/// so the control says which members count as uninterruptible and how long the
///  ceiling is (`stop_waits_while_a_member_cannot_be_interrupted`).
#[cfg(target_os = "linux")]
#[test]
fn a_member_in_uninterruptible_io_cannot_hold_the_stop_past_its_ceiling() {
    let mut sleeper: Child = monochromatic_disposable_test_folders::folders_child_processes_and_sinks_a_test_throws_away::test_process_owner::spawn_owned(
        Command::new("sleep").arg("600").stdin(Stdio::null()),
    )
    .expect("a sleeper");
    let pid: i32 = i32::try_from(sleeper.id()).expect("a process number");
    let member: crate::the_process_tree_the_device_and_inode_of_an_open_file_and_the_sockets::process_tree::TreeMember =
        match crate::the_process_tree_the_device_and_inode_of_an_open_file_and_the_sockets::process_tree::member_read(pid) {
            crate::the_process_tree_the_device_and_inode_of_an_open_file_and_the_sockets::process_tree::MemberRead::Found {
                member,
                ..
            } => member,
            other => panic!("the control's process is found: {other:?}"),
        };
    let tree: [crate::the_process_tree_the_device_and_inode_of_an_open_file_and_the_sockets::process_tree::TreeMember; 1] = [member];
    // The stop's ceiling is a multiple of the longest delay measured, so it sits above the grace; a control keeps that order.
    let ceiling: Duration = crate::watching_a_started_program_until_it_stops_making_progress::watch_clock_marks_and_stopping::STOP_GRACE * 2;
    let inside_grace: bool;
    let after_the_grace: bool;
    let past_the_ceiling: bool;
    {
        let _rules =
            crate::watching_a_started_program_until_it_stops_making_progress::stop_waits_while_a_member_cannot_be_interrupted::rules_for_this_thread(
                crate::watching_a_started_program_until_it_stops_making_progress::stop_waits_while_a_member_cannot_be_interrupted::ControlRules {
                    blocked: |_member| {
                        return true;
                    },
                    ceiling,
                },
            );
        inside_grace = crate::watching_a_started_program_until_it_stops_making_progress::watch_clock_marks_and_stopping::the_wait_after_the_kill(
            Duration::ZERO,
            tree.as_slice(),
        );
        after_the_grace =
            crate::watching_a_started_program_until_it_stops_making_progress::watch_clock_marks_and_stopping::the_wait_after_the_kill(
                crate::watching_a_started_program_until_it_stops_making_progress::watch_clock_marks_and_stopping::STOP_GRACE,
                tree.as_slice(),
            );
        past_the_ceiling =
            crate::watching_a_started_program_until_it_stops_making_progress::watch_clock_marks_and_stopping::the_wait_after_the_kill(
                ceiling + Duration::from_millis(1),
                tree.as_slice(),
            );
    }
    sleeper.kill().expect("the control ends its sleeper");
    // What: `wait_within(sleeper, STOP_GRACE)` collects the killed sleeper under the crate's stop grace.
    // Why:  the sleeper stands for a member the kernel holds, and its reap must not become an unbounded wait.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const reaped = waitWithin(sleeper, STOP_GRACE);
    // ```
    let _reaped = wait_within(sleeper, STOP_GRACE);
    assert!(inside_grace, "the stop did not wait at all after the kill");
    assert!(
        after_the_grace,
        "a member in uninterruptible I/O was given up at the grace rather than at the ceiling"
    );
    assert!(
        !past_the_ceiling,
        "a member in uninterruptible I/O held the stop past its ceiling"
    );
}

/// What:
///  A step that finished inside its ceiling is answered,
/// though a program it started still holds its standard error open.
/// Why:
///  The fallback ceiling — the one this wait carries when no watch could run — wrapped the wait for the child
/// *and* the reads of its streams,
/// so a step that ended inside the ceiling was reported as ended at it when a program held its
///  standard error past the ceiling
/// (the third review's finding 5).
/// The ceiling bounds the wait for the child;
/// the drain after its end is bounded by `OUTPUT_DRAIN_AFTER_EXIT`,
/// which is much shorter.
/// The ceiling here is below
///  that drain,
/// and no watch runs,
/// so the state the review describes is the one this step is in.
///  The stand-in that refuses every task belongs to this whole process,
/// so this control's body runs in a child of its own
///  (`monochromatic_parallel_work_within_a_budget::running_independent_jobs_side_by_side::process_wide_state_child_test_support`),
/// where no other control's watcher is refused with it
/// (issue 6511).
///  What that refusal is,
/// and what it is not,
/// is measured by `the_thread_a_watch_is_refused_is_no_limit_this_process_reached`:
///  no limit of this process is near,
/// so the sentence the child says is the stand-in's and names no kernel limit.
/// The window this control gives the wait is `A_CONTROLS_WINDOW`,
/// twice the bounds the release code owes the path,
///  because three seconds of its own was less than the four the code may spend
/// (issue 6590).
#[test]
fn a_step_that_finishes_inside_its_ceiling_is_answered() {
    monochromatic_parallel_work_within_a_budget::running_independent_jobs_side_by_side::process_wide_state_child_test_support::run_the_body_in_a_child_of_its_own(
        module_path!(),
        "a_step_that_finishes_inside_its_ceiling_is_answered",
        || {
            let refused: monochromatic_parallel_work_within_a_budget::running_independent_jobs_side_by_side::lazy_runtime::RefusalForTheControl =
                monochromatic_parallel_work_within_a_budget::running_independent_jobs_side_by_side::lazy_runtime::a_control_refuses_every_task();
            let sink: ASharedSink = ASharedSink::default();
            let mut command: Command = Command::new("sh");
            // The helper holds the standard error alone, and the step finishes at once with its whole answer on the standard output.
            command
                .arg("-c")
                .arg(format!(
                    "sleep {} >/dev/null & printf answer; exit 0",
                    THE_HOLDERS_LIFE.as_secs()
                ))
                .stdin(Stdio::null());
            let began: Instant = Instant::now();
            let output: std::process::Output = output_watched_within(
                &mut command,
                "a step with a holder on its standard error",
                "a step with a holder on its standard error",
                terms(Duration::from_secs(3600), &sink),
                true,
                StepBound::EndAt(Duration::from_millis(500)),
                None,
            )
            .expect("the step's exit status and standard output are its answer");
            let waited: Duration = began.elapsed();
            drop(refused);
            assert!(output.status.success(), "{:?}", output.status);
            assert_eq!(
                output.stdout,
                b"answer".to_vec(),
                "the step's answer comes back"
            );
            assert!(
                waited < A_CONTROLS_WINDOW,
                "the wait for a step whose output a program it started held open did not answer inside the window this \
                 control gives it, {A_CONTROLS_WINDOW:?}: twice the build of the runtime's {:?}, the drain after the step \
                 ended of {:?} and the scan of the process table that names the holder of {:?}. It took {waited:?}, and no \
                 watch ran for it, because this control refused every task as a system that refuses a thread does",
                monochromatic_parallel_work_within_a_budget::running_independent_jobs_side_by_side::the_build_of_the_process_runtime::BUILD_DEADLINE,
                crate::starting_programs_catching_signals_and_keeping_their_output::step_output_held_open_by_a_program_the_step_started::OUTPUT_DRAIN_AFTER_EXIT,
                crate::which_programs_are_running_and_since_when::process_use_targets_and_answers::PROCESS_SCAN_CEILING
            );
        },
    );
}

/// What:
///  A watched step that finished inside its ceiling is answered,
/// though the ceiling passes while its standard error is still held open.
/// Why:
///  A watcher exists here,
/// so the watch's own ceiling fires while the wait is in its post-exit drain,
/// and `ending_of_a_watched_step` replaced the collected status with `CeilingReached`
/// (the fourth review's finding 2).
///  A status already collected decides:
/// the pin of the child reports it has ended,
/// so nothing of the stop replaces its answer.
///  Its window is `A_CONTROLS_WINDOW`,
/// twice the bounds the release code owes the wait for a held stream,
/// because a hand-picked three seconds is less than the four the code may spend on that path (issue 6590).
#[test]
fn a_watched_step_that_finished_inside_its_ceiling_is_answered() {
    let sink: ASharedSink = ASharedSink::default();
    let mut command: Command = Command::new("sh");
    command
        .arg("-c")
        .arg(format!(
            "sleep {} >/dev/null & printf answer; exit 0",
            THE_HOLDERS_LIFE.as_secs()
        ))
        .stdin(Stdio::null());
    let began: Instant = Instant::now();
    let output: std::process::Output = output_watched_within(
        &mut command,
        "a watched step with a holder on its standard error",
        "a watched step with a holder on its standard error",
        terms(Duration::from_secs(3600), &sink),
        true,
        // Below the one second the read of a held stream may go on after the step ended: the ceiling passes during that drain.
        StepBound::EndAt(Duration::from_millis(300)),
        None,
    )
    .expect("the step's exit status and standard output are its answer");
    let waited: Duration = began.elapsed();
    assert!(output.status.success(), "{:?}", output.status);
    assert_eq!(
        output.stdout,
        b"answer".to_vec(),
        "the step's answer comes back"
    );
    assert!(
        waited < A_CONTROLS_WINDOW,
        "the wait for a watched step whose output a program it started held open did not answer inside the window this \
         control gives it, {A_CONTROLS_WINDOW:?}, made of twice the build of the runtime's {:?}, the drain after the step \
         ended of {:?} and the scan of the process table that names the holder of {:?}: it took {waited:?}",
        monochromatic_parallel_work_within_a_budget::running_independent_jobs_side_by_side::the_build_of_the_process_runtime::BUILD_DEADLINE,
        crate::starting_programs_catching_signals_and_keeping_their_output::step_output_held_open_by_a_program_the_step_started::OUTPUT_DRAIN_AFTER_EXIT,
        crate::which_programs_are_running_and_since_when::process_use_targets_and_answers::PROCESS_SCAN_CEILING
    );
}

/// What:
///  Each stream of a step is looked for through its own pipe,
/// so a program holding only the standard error is found there.
/// Why:
///  The identity of the standard output's pipe was given to the reader of the standard error too,
/// so a program holding only the standard error was never found,
/// and the sentence said it no longer shows in the process table
/// (the third review's finding 7).
/// The first half of this control reads the module's own wiring;
/// the second shows that the identity of a pipe is what finds the program holding it,
/// so the reader that is given the wrong pipe cannot find that program at all.
#[cfg(target_os = "linux")]
#[test]
fn each_stream_is_found_by_its_own_pipe() {
    let module: String = include_str!("../starting_programs_catching_signals_and_keeping_their_output/step_output_read_whole_through_pipes.rs")
        .lines()
        .filter(|line| {
            return !line.trim_start().starts_with("//");
        })
        .collect::<Vec<&str>>()
        .join("\n");
    assert!(
        module.contains("standard_output.as_fd()"),
        "the standard output's pipe identity is not taken from it"
    );
    assert!(
        module.contains("standard_error.as_fd()"),
        "the standard error's pipe identity is not taken from it"
    );
    // A program of this control holds the write end of one pipe as its standard error and writes nothing into it.
    let (error_read, error_write) = std::io::pipe().expect("a pipe");
    let mut holder: Child = monochromatic_disposable_test_folders::folders_child_processes_and_sinks_a_test_throws_away::test_process_owner::spawn_owned(
        Command::new("sleep")
            .arg("6")
            .stdin(Stdio::null())
            .stdout(Stdio::null())
            .stderr(Stdio::from(error_write)),
    )
    .expect("a holder of the pipe");
    let holder_pid: i32 = i32::try_from(holder.id()).expect("a process number");
    let identity: Option<(u64, u64)> =
        crate::starting_programs_catching_signals_and_keeping_their_output::step_output_read_whole_through_pipes::pipe_identity(error_read.as_fd());
    let named: Vec<i64> = match identity {
        Some((mount, inode)) => crate::which_programs_are_running_and_since_when::which_programs_use_a_file_or_folder::processes_using(
            &crate::which_programs_are_running_and_since_when::process_use_targets_and_answers::UseTarget::Mounted {
                mount,
                inode,
            },
        )
        .users
        .iter()
        .map(|user| {
            return user.pid;
        })
        .collect(),
        None => Vec::new(),
    };
    let _ended = holder.kill();
    // What: `wait_within(holder, STOP_GRACE)` collects the killed holder under the crate's stop grace.
    // Why:  the program holding the pipe is ended here, and its reap must not hold the module.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const reaped = waitWithin(holder, STOP_GRACE);
    // ```
    let _reaped = wait_within(holder, STOP_GRACE);
    assert!(
        named.contains(&i64::from(holder_pid)),
        "the program holding the pipe was not found through that pipe: {named:?}"
    );
}

/// What:
///  A root the pin reports gone has no tree read for it,
/// and a root that is still there has one.
/// Why:
///  Once the root is reaped its number may name another process,
/// and the children of that process are not this step's;
/// enumerating them would signal a command of the person's that has nothing to do with the stop
/// (the fourth review's finding 1).
/// The control process below stands for whatever took the number.
#[cfg(target_os = "linux")]
#[test]
fn the_tree_of_a_root_that_has_ended_is_not_read() {
    // A control process with a child of its own: the tree a reused number could offer.
    let mut shell: Child = monochromatic_disposable_test_folders::folders_child_processes_and_sinks_a_test_throws_away::test_process_owner::spawn_owned(
        Command::new("sh")
            .args(["-c", "sleep 600 & echo $!; wait"])
            .stdin(Stdio::null())
            .stdout(Stdio::piped()),
    )
    .expect("the control's process");
    let mut line: String = String::new();
    std::io::BufRead::read_line(
        &mut std::io::BufReader::new(shell.stdout.take().expect("piped stdout")),
        &mut line,
    )
    .expect("the child's number");
    let shell_pid: i32 = i32::try_from(shell.id()).expect("a process number");
    // A child of this control, pinned at its start and then ended and reaped: its pin names a process that has gone.
    let mut gone_child: Child = monochromatic_disposable_test_folders::folders_child_processes_and_sinks_a_test_throws_away::test_process_owner::spawn_owned(
        Command::new("sleep").arg("600").stdin(Stdio::null()),
    )
    .expect("a child");
    let gone_pin: crate::watching_a_started_program_until_it_stops_making_progress::child_watch_signalling_only_the_child_that_was_started::RootPin =
        crate::watching_a_started_program_until_it_stops_making_progress::child_watch_signalling_only_the_child_that_was_started::pin_at_start(
            gone_child.id(),
        );
    gone_child.kill().expect("the control ends its child");
    // What: `wait_within(gone_child, STOP_GRACE)` collects the killed child under the crate's stop grace.
    // Why:  the pin must name a process that has gone, and the child's reap must not hold the module.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const reaped = waitWithin(gone_child, STOP_GRACE);
    // ```
    let _reaped = wait_within(gone_child, STOP_GRACE);
    // A root that is still there is the positive control: its tree is read.
    let live_pin: crate::watching_a_started_program_until_it_stops_making_progress::child_watch_signalling_only_the_child_that_was_started::RootPin =
        crate::watching_a_started_program_until_it_stops_making_progress::child_watch_signalling_only_the_child_that_was_started::pin_at_start(
            u32::try_from(shell_pid).expect("a process number"),
        );
    let for_a_gone_root: Vec<crate::the_process_tree_the_device_and_inode_of_an_open_file_and_the_sockets::process_tree::TreeMember> =
        crate::watching_a_started_program_until_it_stops_making_progress::child_watch_signalling_only_the_child_that_was_started::descendants_of_a_root_that_still_runs(
            &gone_pin, shell_pid,
        );
    let for_a_live_root: Vec<crate::the_process_tree_the_device_and_inode_of_an_open_file_and_the_sockets::process_tree::TreeMember> =
        crate::watching_a_started_program_until_it_stops_making_progress::child_watch_signalling_only_the_child_that_was_started::descendants_of_a_root_that_still_runs(
            &live_pin, shell_pid,
        );
    // SAFETY: `kill` takes two integers and touches no memory; the number is this control's own process group leader.
    let _ended = unsafe { libc::kill(-shell_pid, libc::SIGKILL) };
    // What: `wait_within(shell, STOP_GRACE)` collects the killed shell under the crate's stop grace.
    // Why:  the shell leads the group this control just killed, and its reap must not hold the module.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const collected = waitWithin(shell, STOP_GRACE);
    // ```
    let _collected = wait_within(shell, STOP_GRACE);
    assert!(
        for_a_gone_root.is_empty(),
        "the tree of a root that has ended was read: {for_a_gone_root:?}"
    );
    assert_eq!(
        for_a_live_root.len(),
        1,
        "the tree of the root that is still there was not read: {for_a_live_root:?}"
    );
}

/// What:
///  A watcher whose child has ended,
/// and whose ceiling has passed,
/// waits for a mark instead of taking the ceiling branch again.
/// Why:
///  The branch that stopped for a root the pin reports gone went round the loop without receiving a mark and without
///  sleeping,
/// while the wait stayed begun and the ceiling stayed passed,
/// so every turn took the same branch again:
///  the watcher held a worker of the runtime and never received the end mark queued behind it
///  (the fifth review's finding 3).
///  The sender is dropped,
/// which is how a dropped watch ends the loop,
/// and the task must answer that.
#[cfg(target_os = "linux")]
#[test]
fn a_watcher_whose_child_has_ended_waits_for_a_mark_instead_of_taking_its_ceiling_again() {
    // A child this control started and then ended and reaped: the pin taken at its start reports it gone, which is the state
    //  a step that finished before its ceiling leaves.
    let mut child: Child = monochromatic_disposable_test_folders::folders_child_processes_and_sinks_a_test_throws_away::test_process_owner::spawn_owned(
        Command::new("sleep").arg("600").stdin(Stdio::null()),
    )
    .expect("a child of this control");
    let pid: u32 = child.id();
    let pin: crate::watching_a_started_program_until_it_stops_making_progress::child_watch_signalling_only_the_child_that_was_started::RootPin =
        crate::watching_a_started_program_until_it_stops_making_progress::child_watch_signalling_only_the_child_that_was_started::pin_at_start(pid);
    child.kill().expect("the control ends its child");
    // What: `wait_within(child, STOP_GRACE)` collects the killed child under the crate's stop grace.
    // Why:  the pin must report a child that has ended, and this control's own reap must not hold the module.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const reaped = waitWithin(child, STOP_GRACE);
    // ```
    let _reaped = wait_within(child, STOP_GRACE);
    assert!(
        !crate::watching_a_started_program_until_it_stops_making_progress::child_watch_signalling_only_the_child_that_was_started::the_root_is_still_there(&pin),
        "the control's child ended, so its pin must report it gone"
    );
    let answering: Result<Result<(), tokio::task::JoinError>, tokio::time::error::Elapsed> =
        monochromatic_parallel_work_within_a_budget::running_independent_jobs_side_by_side::lazy_runtime::run_on_runtime(async move {
            let sink: ASharedSink = ASharedSink::default();
            let flags: WatchFlags = WatchFlags {
                expired: Arc::new(AtomicBool::new(false)),
                stoppable: Arc::new(AtomicBool::new(true)),
                longest: Arc::new(AtomicU64::new(0)),
                // A ceiling of nothing: it has passed at the first look.
                ceiling: Arc::new(AtomicU64::new(0)),
                ceiling_hit: Arc::new(AtomicBool::new(false)),
                stopped: Arc::new(AtomicBool::new(false)),
                left_running_after: Arc::new(AtomicU64::new(0)),
            };
            let terms: WatchTerms = WatchTerms {
                limit: Duration::from_secs(3600),
                // No notice comes due, so a loop that took its ceiling branch again would have nothing to await.
                cadence: Cadence {
                    grace: Duration::from_secs(3600),
                    interval: Duration::from_secs(3600),
                },
                notices: Box::new(sink),
                on_a_landing: false,
                connected_window: A_CONNECTED_WINDOW,
                window_variable: THE_WINDOW_VARIABLE,
                message_prefix: "monochromatic-git-policy-cli",
            };
            let (marks, incoming) = unbounded_channel::<Mark>();
            let task: tokio::task::JoinHandle<()> = tokio::spawn(watch_loop(
                incoming,
                flags,
                String::from("a step that already ended"),
                pid,
                terms,
                None,
                None,
                pin,
            ));
            let _began = marks.send(Mark::Begin(Instant::now()));
            // The watch is dropped, as a command that stopped waiting drops it, and the watcher reads that as its last mark.
            drop(marks);
            return tokio::time::timeout(Duration::from_secs(5), task).await;
        })
        .expect("the runtime");
    assert!(
        answering.is_ok(),
        "a watcher whose child had ended spun on its ceiling branch instead of waiting for the mark that ends it"
    );
    answering
        .expect("the task answered")
        .expect("the watcher ended normally");
}

/// What:
///  A step ended at the ceiling carried by its own wait takes the processes it started with it.
/// Why:
///  The fallback ceiling ended the leader alone,
/// and a helper the step started kept running after the wrapper reported the step ended,
/// though `StepBound::EndAt` says a step ends with its whole process tree
///  (the fifth review's finding 2).
///  The step's own shell waits for a helper that outlives every control here,
/// so a helper still alive at the end of this control shows that nothing reached it.
///  The stand-in that refuses every task belongs to this whole process,
/// so this control's body runs in a child of its own
///  (`monochromatic_parallel_work_within_a_budget::running_independent_jobs_side_by_side::process_wide_state_child_test_support`),
/// where no other control's watcher is refused with it
/// (issue 6511).
#[cfg(target_os = "linux")]
#[test]
fn a_step_ended_at_the_ceiling_its_wait_carried_takes_the_processes_it_started_with_it() {
    monochromatic_parallel_work_within_a_budget::running_independent_jobs_side_by_side::process_wide_state_child_test_support::run_the_body_in_a_child_of_its_own(
        module_path!(),
        "a_step_ended_at_the_ceiling_its_wait_carried_takes_the_processes_it_started_with_it",
        || {
            let refused: monochromatic_parallel_work_within_a_budget::running_independent_jobs_side_by_side::lazy_runtime::RefusalForTheControl =
                monochromatic_parallel_work_within_a_budget::running_independent_jobs_side_by_side::lazy_runtime::a_control_refuses_every_task();
            let directory: PathBuf =
                monochromatic_disposable_test_folders::folders_child_processes_and_sinks_a_test_throws_away::disposable_test_folders::fixture("child-watch-tree-at-the-ceiling");
            let helper_file: PathBuf = directory.join("helper");
            let sink: ASharedSink = ASharedSink::default();
            let mut command: Command = Command::new("sh");
            command
                .args([
                    "-c",
                    format!("sleep 600 & echo $! > '{}'; wait", helper_file.display()).as_str(),
                ])
                .stdin(Stdio::null());
            let failure: std::io::Error = output_watched_within(
                &mut command,
                "a step with a helper",
                "a step with a helper",
                terms(Duration::from_secs(3600), &sink),
                true,
                StepBound::EndAt(Duration::from_millis(400)),
                None,
            )
            .expect_err("the ceiling ended the step");
            drop(refused);
            let helper: i32 = std::fs::read_to_string(&helper_file)
                .expect("the helper's process ID")
                .trim()
                .parse()
                .expect("a process number");
            // A process that has ended is collected by the system's init, or waits as a zombie of a subreaper; neither is a
            //  process that still runs, and `member_read` answers both with `Gone`.
            let looked_from: Instant = Instant::now();
            while looked_from.elapsed() < Duration::from_secs(2)
                && crate::the_process_tree_the_device_and_inode_of_an_open_file_and_the_sockets::process_tree::member_read(helper)
                    != crate::the_process_tree_the_device_and_inode_of_an_open_file_and_the_sockets::process_tree::MemberRead::Gone
            {
                std::thread::sleep(Duration::from_millis(20));
            }
            let gone: bool = crate::the_process_tree_the_device_and_inode_of_an_open_file_and_the_sockets::process_tree::member_read(helper)
                == crate::the_process_tree_the_device_and_inode_of_an_open_file_and_the_sockets::process_tree::MemberRead::Gone;
            // The assertions come after the cleanup, so a failing control leaves nothing running.
            if !gone {
                // SAFETY: `kill` takes two integers and touches no memory; the number is the helper this control started.
                let _ended = unsafe { libc::kill(helper, libc::SIGKILL) };
            }
            monochromatic_disposable_test_folders::folders_child_processes_and_sinks_a_test_throws_away::disposable_test_folders::remove(directory.as_path());
            assert!(
                failure
                    .to_string()
                    .contains("the longest the wrapper lets one step run"),
                "the step ended at its ceiling: {failure}"
            );
            assert!(
                gone,
                "the process the step started was left running after the step was reported ended at its ceiling"
            );
        },
    );
}

/// What:
///  A step left running whose waiter thread the system refuses is still collected when it ends.
/// Why:
///  The child was moved into the closure of the refused start,
/// and the start's failure dropped that closure and the child with it.
/// A dropped `Child` is neither ended nor reaped,
/// so the step the command had just started ran on with an owner,
///  and became a zombie of this process for the rest of its life once it ended
///  (the fifth review's finding 3).
///  The step ends when this control releases it,
/// and nothing may keep it a zombie afterwards.
#[cfg(target_os = "linux")]
#[test]
fn a_step_left_running_whose_waiter_thread_is_refused_is_still_collected() {
    let directory: PathBuf =
        monochromatic_disposable_test_folders::folders_child_processes_and_sinks_a_test_throws_away::disposable_test_folders::fixture("child-watch-refused-waiter");
    let pid_file: PathBuf = directory.join("pid");
    let release: PathBuf = directory.join("release");
    let script: PathBuf = directory.join("step.sh");
    std::fs::write(
        &script,
        format!(
            "echo $$ > '{pid}'\nwhile [ ! -e '{release}' ]; do sleep 0.02; done\n",
            pid = pid_file.display(),
            release = release.display()
        ),
    )
    .expect("the step");
    crate::watching_a_started_program_until_it_stops_making_progress::child_watch_running_task::refuse_the_next_left_running_waiter(1);
    let sink: ASharedSink = ASharedSink::default();
    let mut command: Command = Command::new("sh");
    command.arg(script.as_path());
    let bound: StepBound = StepBound::LeaveRunning {
        after: Duration::from_millis(300),
        extra: Duration::from_millis(300),
    };
    let failure: std::io::Error = output_watched_within(
        &mut command,
        "a write",
        "a write",
        terms(Duration::from_secs(3600), &sink),
        false,
        bound,
        None,
    )
    .expect_err("no thread could be started to wait for the step");
    // The step was started before the thread was refused, and it writes its number as it begins.
    // The shell's redirection makes the file before the number reaches it, so the wait is for a number and not for the
    //  name: waiting for the name made this control fail under a loaded suite with an empty read.
    let waited_for_the_number: Instant = Instant::now();
    let mut recorded: Option<i32> = recorded_step_number(pid_file.as_path());
    while recorded.is_none() && waited_for_the_number.elapsed() < Duration::from_secs(5) {
        std::thread::sleep(Duration::from_millis(20));
        recorded = recorded_step_number(pid_file.as_path());
    }
    let pid: i32 = recorded.expect("the step recorded its process");
    // The start time proves which process the number names, so a number that passed to another one is not read as the step.
    let started: u64 = crate::the_process_tree_the_device_and_inode_of_an_open_file_and_the_sockets::process_tree::use_of(pid)
        .expect("the step runs as it waits")
        .started;
    // The step ends now, and its end must be collected by whoever owns it.
    std::fs::write(&release, b"").expect("let the step end");
    let looked_from: Instant = Instant::now();
    let mut collected: bool = false;
    while !collected && looked_from.elapsed() < Duration::from_secs(10) {
        match crate::the_process_tree_the_device_and_inode_of_an_open_file_and_the_sockets::process_tree::use_of(pid) {
            // The step is gone, or its number names a process that started later: this one's end was collected.
            None => collected = true,
            Some(seen) if seen.started != started => collected = true,
            // A process that is still there is the step, waiting as a zombie for a wait that never comes.
            Some(_still_there) => std::thread::sleep(Duration::from_millis(20)),
        }
    }
    // The assertions come after the cleanup, so a failing control leaves nothing running.
    if !collected {
        // SAFETY: `kill` takes two integers and touches no memory; the number is the step this control started, and a zombie
        //  ignores it.
        let _ended = unsafe { libc::kill(pid, libc::SIGKILL) };
    }
    monochromatic_disposable_test_folders::folders_child_processes_and_sinks_a_test_throws_away::disposable_test_folders::remove(directory.as_path());
    assert!(
        failure
            .to_string()
            .contains("no thread could be started to wait for it"),
        "the refusal is what this control armed: {failure}"
    );
    assert!(
        collected,
        "the step that was left running stayed a zombie after it ended: nothing collected it"
    );
}

/// What:
///  A step left running whose waiter thread is refused ends the wait with a sentence that names the limit.
/// Why:
///  The step has already started,
/// so the refusal costs the command the answer and nothing else:
///  the step runs on and a reaper collects it.
///  A person who meets this has to be told which limit refused the thread,
/// because nothing in the command can be changed to work around it.
/// The refusal is armed rather than made of a real limit,
/// and it has to be:
///  the step is a process of this very process,
/// which `RLIMIT_NPROC` refuses as well,
/// and the waiter's start comes a moment after the child starts,
///  so a limit lowered once the child exists
/// (measured:
/// the step's number is visible 30 ms after it starts) never arrives before the start it has to refuse.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // arm the refusal, then: expect(watched(...)).rejects.toContain('ulimit -u');
/// ```
#[cfg(target_os = "linux")]
#[test]
fn a_step_left_running_whose_waiter_is_refused_names_the_limit() {
    let directory: PathBuf = monochromatic_disposable_test_folders::folders_child_processes_and_sinks_a_test_throws_away::disposable_test_folders::fixture(
        "child-watch-refused-waiter-names-the-limit",
    );
    let pid_file: PathBuf = directory.join("pid");
    let release: PathBuf = directory.join("release");
    let script: PathBuf = directory.join("step.sh");
    std::fs::write(
        &script,
        format!(
            "echo $$ > '{pid}'\nwhile [ ! -e '{release}' ]; do sleep 0.02; done\n",
            pid = pid_file.display(),
            release = release.display()
        ),
    )
    .expect("the step");
    crate::watching_a_started_program_until_it_stops_making_progress::child_watch_running_task::refuse_the_next_left_running_waiter(1);
    let mut command: Command = Command::new("sh");
    command.arg(script.as_path());
    let sink: ASharedSink = ASharedSink::default();
    let bound: StepBound = StepBound::LeaveRunning {
        after: Duration::from_millis(300),
        extra: Duration::from_millis(300),
    };
    let refused: Result<Output, std::io::Error> = output_watched_within(
        &mut command,
        "a write",
        "a write",
        terms(Duration::from_secs(3600), &sink),
        false,
        bound,
        None,
    );
    let waited_for_the_number: Instant = Instant::now();
    let mut recorded: Option<i32> = recorded_step_number(pid_file.as_path());
    while recorded.is_none() && waited_for_the_number.elapsed() < Duration::from_secs(5) {
        std::thread::sleep(Duration::from_millis(20));
        recorded = recorded_step_number(pid_file.as_path());
    }
    // The step ends now, and the control waits for its own end before the fixture holding the marker goes: a step that
    //  read the removed marker stayed in its loop for ever, and one such `step.sh` was still running hours later
    //  (the suite of 2026-11-10).
    std::fs::write(&release, b"").expect("let the step end");
    if let Some(pid) = recorded {
        let looked_from: Instant = Instant::now();
        while looked_from.elapsed() < Duration::from_secs(10)
            && crate::the_process_tree_the_device_and_inode_of_an_open_file_and_the_sockets::process_tree::member_read(pid)
                != crate::the_process_tree_the_device_and_inode_of_an_open_file_and_the_sockets::process_tree::MemberRead::Gone
        {
            std::thread::sleep(Duration::from_millis(20));
        }
        // A step still there after its release is ended here, so the fixture goes with nothing running in it.
        if crate::the_process_tree_the_device_and_inode_of_an_open_file_and_the_sockets::process_tree::member_read(pid)
            != crate::the_process_tree_the_device_and_inode_of_an_open_file_and_the_sockets::process_tree::MemberRead::Gone
        {
            // SAFETY: `kill` takes two integers and touches no memory; the number is the step this control started.
            let _ended = unsafe { libc::kill(pid, libc::SIGKILL) };
        }
    }
    monochromatic_disposable_test_folders::folders_child_processes_and_sinks_a_test_throws_away::disposable_test_folders::remove(directory.as_path());
    let failure: std::io::Error =
        refused.expect_err("no thread could be started to wait for the step");
    let said: String = failure.to_string();
    assert!(
        said.contains("no thread could be started to wait for it"),
        "the refusal is what this control made: {said}"
    );
    assert!(
        said.contains("ulimit -u") && said.contains("pids.max"),
        "the refusal names the limits that refused the thread: {said}"
    );
}
