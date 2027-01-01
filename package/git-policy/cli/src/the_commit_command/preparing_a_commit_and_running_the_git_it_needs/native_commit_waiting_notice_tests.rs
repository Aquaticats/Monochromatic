//! Controls for the waiting notice of the commit Git builds:
//! what the line names,
//! when the commit counts as signed,
//! and that a commit that opens an editor,
//! or that ends at once,
//! prints nothing.

use super::*;
use crate::the_commit_command::preparing_a_commit_and_running_the_git_it_needs::native_commit_waiting_notice_signing::signs_commit;
use crate::the_commit_command::preparing_a_commit_and_running_the_git_it_needs::native_commit_waiting_notice_watch::LOOK_INTERVAL;
#[cfg(all(test, target_os = "linux"))]
use crate::the_commit_command::preparing_a_commit_and_running_the_git_it_needs::native_commit_waiting_notice_watch::the_controls_window;
use crate::the_commit_command::preparing_a_commit_and_running_the_git_it_needs::scratch_step_ceiling_stop::{
    CeilingCame,
    ceiling_came,
};
use crate::the_commit_command::preparing_a_commit_and_running_the_git_it_needs::scratch_step_look_below::look_below;
use crate::the_commit_command::preparing_a_commit_and_running_the_git_it_needs::scratch_step_programs_below::{
    SeenBelow,
    credit_between_looks,
    seen_below,
};
/// The wait of a child this control started,
///  ended at a ceiling of its own.
use monochromatic_starting_and_watching_programs::holding_a_child_waiting_for_it_and_reading_an_open_file_through_it::child_waited_for_within_a_ceiling::wait_within;
use monochromatic_starting_and_watching_programs::the_process_tree_the_device_and_inode_of_an_open_file_and_the_sockets::process_tree::ProcessUse;
/// The grace the crate's own wait gives a child after its ceiling.
use monochromatic_starting_and_watching_programs::watching_a_started_program_until_it_stops_making_progress::watch_clock_marks_and_stopping::STOP_GRACE;

/// The longest a control here waits for a step it has killed to be reaped.
/// Why `STOP_GRACE`:
///  it is the grace the crate's own wait gives a child after its ceiling
///  (`push/child_watch_clock_marks_and_stopping.rs`),
///  so a killed step is given exactly the time the wait that owns it would give it,
///  and a step the kernel never lets go is handed to the reaper instead of holding the run.
const A_KILLED_STEP_SETTLES_WITHIN: Duration = STOP_GRACE;

/// The words of a command line as the notice reads them.
fn words(text: &[&str]) -> Vec<OsString> {
    return text.iter().map(OsString::from).collect();
}

/// A shared buffer the notice thread writes into.
#[derive(Clone, Default)]
struct Buffer(std::sync::Arc<std::sync::Mutex<Vec<u8>>>);

impl Write for Buffer {
    fn write(
        &mut self,
        bytes: &[u8],
    ) -> std::io::Result<usize> {
        self.0.lock().expect("buffer").extend_from_slice(bytes);
        return Ok(bytes.len());
    }

    fn flush(&mut self) -> std::io::Result<()> {
        return Ok(());
    }
}

/// The text the buffer holds.
fn text_of(buffer: &Buffer) -> String {
    return String::from_utf8_lossy(buffer.0.lock().expect("buffer").as_slice()).into_owned();
}

/// What:
///  `take_the_windows_a_notice_control_reads()` takes the two windows a notice control reads,
///  in the one order that cannot deadlock a threaded run:
///  the look's window first,
///  then the notice's.
/// Why:
///  Both are one window for the whole process,
///  so a control that plants a ceiling or a look that cannot be made changes the answer of every thread of the run,
///  and a control that reads them without taking them fails by which control ran first (issue 6509):
///  measured,
///  `the_notice_reports_the_programs_that_ran_below_the_step` credited one 250 ms interval of a step it had watched for 1.2 s,
///  because `commit_preparation_tests` planted blind looks while this control's notice looked.
///  Two orders in one process hold each other for ever in a threaded run
///  (`doc/troubleshooting/git-policy-cli-control-windows-taken-in-two-orders.md`).
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function takeTheWindowsANoticeControlReads() { const looks = takeTheLookWindow(); const notice = takeTheNoticeWindow(); return [looks, notice]; }
/// ```
fn take_the_windows_a_notice_control_reads() -> (
    std::sync::MutexGuard<'static, ()>,
    std::sync::MutexGuard<'static, ()>,
) {
    let looks: std::sync::MutexGuard<'static, ()> =
        crate::the_commit_command::preparing_a_commit_and_running_the_git_it_needs::scratch_step_look_below::the_controls_window::take_the_window();
    let notice: std::sync::MutexGuard<'static, ()> = the_controls_window::take_the_window();
    // The look's guard is held by the answer, so it is let go only when the answer is.
    return (looks, notice);
}

/// The command line can ask for a signature,
/// and `--no-gpg-sign` takes the request back;
/// the arguments after `--` are paths.
#[test]
fn the_command_line_can_ask_for_a_signature_and_take_it_back() {
    assert!(signs_commit(None, &words(&["-S", "-m", "x"])));
    assert!(signs_commit(None, &words(&["--gpg-sign=KEY", "-m", "x"])));
    assert!(signs_commit(None, &words(&["-SKEY", "-m", "x"])));
    assert!(!signs_commit(
        None,
        &words(&["-S", "--no-gpg-sign", "-m", "x"])
    ));
    assert!(!signs_commit(None, &words(&["-m", "x", "--", "-S"])));
    assert!(!signs_commit(None, &words(&["-m", "x"])));
}

/// A step that ends before the first notice is due prints nothing,
/// and one that lasts prints at the interval.
#[test]
fn a_step_that_ends_at_once_prints_nothing_and_a_long_one_prints_again() {
    let quick: Buffer = Buffer::default();
    let cadence: Cadence = Cadence {
        grace: Duration::from_millis(400),
        interval: Duration::from_millis(400),
    };
    let quick_notice: NativeCommitNotice =
        NativeCommitNotice::start(None, &words(&["-m", "x"]), cadence, Box::new(quick.clone()));
    quick_notice.finish();
    assert_eq!(text_of(&quick), "");
    let slow: Buffer = Buffer::default();
    let notice: NativeCommitNotice =
        NativeCommitNotice::start(None, &words(&["-m", "x"]), cadence, Box::new(slow.clone()));
    std::thread::sleep(Duration::from_millis(1300));
    notice.finish();
    let said: String = text_of(&slow);
    assert!(said.lines().count() >= 2, "{said}");
    assert_eq!(
        said.matches("Hint").count(),
        1,
        "only the first line carries the hint: {said}"
    );
}

/// A commit that opens the person's editor prints nothing however long it lasts.
#[test]
fn a_commit_that_opens_an_editor_prints_nothing() {
    let quiet: Buffer = Buffer::default();
    let cadence: Cadence = Cadence {
        grace: Duration::from_millis(50),
        interval: Duration::from_millis(50),
    };
    let notice: NativeCommitNotice = NativeCommitNotice::start(
        None,
        &words(&["-m", "x", "--edit"]),
        cadence,
        Box::new(quiet.clone()),
    );
    std::thread::sleep(Duration::from_millis(300));
    notice.finish();
    assert_eq!(text_of(&quiet), "");
}

/// A sleeping child of this test process,
/// which stands for the `git commit` of the step,
/// started by `test_support::spawn_owned` so the test thread's fixtures end it however the test ends.
fn sleeping_step() -> std::process::Child {
    return monochromatic_disposable_test_folders::folders_child_processes_and_sinks_a_test_throws_away::test_process_owner::spawn_owned(
        std::process::Command::new("sleep").arg("120"),
    )
    .expect("a long-running child");
}

/// The number of a child,
/// as the commit path tells it to the notice once the step has started.
fn step_number(child: &std::process::Child) -> i32 {
    return i32::try_from(child.id()).expect("a process number");
}

/// The signal that ended a child,
/// waiting at most a few seconds so a child that was never stopped fails the control instead of hanging it.
fn ended_by_signal(child: &mut std::process::Child) -> Option<i32> {
    use std::os::unix::process::ExitStatusExt;
    let give_up: Instant = Instant::now() + Duration::from_secs(10);
    while Instant::now() < give_up {
        if let Some(status) = child.try_wait().expect("status") {
            return status.signal();
        }
        std::thread::sleep(Duration::from_millis(20));
    }
    return None;
}

/// A commit whose message came with the command is stopped at its ceiling:
/// the `git commit` below this process is ended,
/// and the notice says it did so.
#[test]
fn a_commit_whose_message_came_with_the_command_is_stopped_at_its_ceiling() {
    let _windows: (
        std::sync::MutexGuard<'static, ()>,
        std::sync::MutexGuard<'static, ()>,
    ) = take_the_windows_a_notice_control_reads();
    let mut step: std::process::Child = sleeping_step();
    let sink: Buffer = Buffer::default();
    let cadence: Cadence = Cadence {
        grace: Duration::from_secs(60),
        interval: Duration::from_secs(60),
    };
    let notice: NativeCommitNotice = NativeCommitNotice::start_within(NoticeStart {
        snapshot: None,
        commit_arguments: &words(&["-m", "x"]),
        cadence,
        ceiling: Duration::from_millis(300),
        sink: Box::new(sink.clone()),
    });
    notice.step_started(step_number(&step));
    let ended: Option<i32> = ended_by_signal(&mut step);
    let seen: ScratchStepFacts = notice.finish();
    if ended.is_none() {
        step.kill().expect("cleanup");
    }
    assert!(
        ended.is_some(),
        "the step was still running after its ceiling"
    );
    let stopped: Option<Duration> = seen.stopped_after;
    assert!(
        stopped.is_some_and(|after| {
            return after >= Duration::from_millis(300);
        }),
        "{stopped:?}"
    );
    assert!(seen.armed, "a message on the command line arms the ceiling");
    assert!(
        seen.looks >= 1 && seen.looks_found >= 1,
        "the notice looked and found the step: {seen:?}"
    );
    // A `sleep` acts on the signal at once, so no look of this stop finds it held, and the notice says nothing of a kernel holding it.
    let said: String = text_of(&sink);
    assert!(
        !said.contains("has not released"),
        "a step that acted on its stop is said to be held by the kernel: {said}"
    );
}

/// A commit that may open the person's editor has no ceiling:
/// the person is the wait,
/// and a message typed into an editor would be lost by a stop.
#[test]
fn a_commit_that_may_open_an_editor_is_never_stopped() {
    let mut step: std::process::Child = sleeping_step();
    let cadence: Cadence = Cadence {
        grace: Duration::from_secs(60),
        interval: Duration::from_secs(60),
    };
    let notice: NativeCommitNotice = NativeCommitNotice::start_within(NoticeStart {
        snapshot: None,
        commit_arguments: &words(&["-m", "x", "--edit"]),
        cadence,
        ceiling: Duration::from_millis(100),
        sink: Box::new(Buffer::default()),
    });
    std::thread::sleep(Duration::from_millis(700));
    let still_running: bool = step.try_wait().expect("status").is_none();
    let stopped: Option<Duration> = notice.finish().stopped_after;
    step.kill().expect("cleanup");
    // What: the step this control started and killed is reaped under `A_KILLED_STEP_SETTLES_WITHIN`.
    // Why:  a child a control started is its own to end, and `wait_within` kills and reaps it rather than
    //       waiting on it without an end.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const reaped = waitWithin(step, A_KILLED_STEP_SETTLES_WITHIN).expect('reaped');
    // ```
    let _reaped = wait_within(step, A_KILLED_STEP_SETTLES_WITHIN).expect("reaped");
    assert!(still_running, "an editor commit was stopped");
    assert_eq!(stopped, None);
}

/// A step that has ended when the ceiling comes is not stopped,
/// and so reports no stop:
/// a commit that landed is never turned into a failure.
#[test]
fn a_step_that_ended_before_its_ceiling_reports_no_stop() {
    let cadence: Cadence = Cadence {
        grace: Duration::from_secs(60),
        interval: Duration::from_secs(60),
    };
    let notice: NativeCommitNotice = NativeCommitNotice::start_within(NoticeStart {
        snapshot: None,
        commit_arguments: &words(&["-m", "x"]),
        cadence,
        ceiling: Duration::from_millis(100),
        sink: Box::new(Buffer::default()),
    });
    std::thread::sleep(Duration::from_millis(500));
    assert_eq!(notice.finish().stopped_after, None);
}

/// What:
///  A step that was not there yet when the ceiling's look happened is still stopped once it runs.
/// Why:
///   A start the host held up (a full process table,
/// memory pressure,
/// a scheduling stall) puts the process below this one after the ceiling has passed,
/// and a look that finds nothing is then a statement about the start,
/// not about the step.
///  A commit whose step ran 36,651 ms landed under a 3,006 ms ceiling on 2026-11-08,
/// and the record could not say which of the two it was;
/// this control holds the reading that a missing process never takes the ceiling away.
#[test]
fn a_step_that_appeared_after_the_ceiling_look_is_still_stopped() {
    let _windows: (
        std::sync::MutexGuard<'static, ()>,
        std::sync::MutexGuard<'static, ()>,
    ) = take_the_windows_a_notice_control_reads();
    let cadence: Cadence = Cadence {
        grace: Duration::from_secs(60),
        interval: Duration::from_secs(60),
    };
    let notice: NativeCommitNotice = NativeCommitNotice::start_within(NoticeStart {
        snapshot: None,
        commit_arguments: &words(&["-m", "x"]),
        cadence,
        ceiling: Duration::from_millis(200),
        sink: Box::new(Buffer::default()),
    });
    // The start is held up past the ceiling, as a start on a host with no process to spare is.
    std::thread::sleep(Duration::from_millis(400));
    let mut step: std::process::Child = sleeping_step();
    notice.step_started(step_number(&step));
    let ended: Option<i32> = ended_by_signal(&mut step);
    let stopped: Option<Duration> = notice.finish().stopped_after;
    if ended.is_none() {
        step.kill().expect("cleanup");
        // The killed step is reaped under the same bound every killed step of this file is given.
        let _reaped = wait_within(step, A_KILLED_STEP_SETTLES_WITHIN).expect("reaped");
    }
    assert!(
        ended.is_some(),
        "a step that started after the ceiling's look ran on with no ceiling and was never stopped"
    );
    assert!(
        stopped.is_some_and(|after| {
            return after >= Duration::from_millis(200);
        }),
        "{stopped:?}"
    );
}

/// The entry the notice kept for the program `name`,
/// or a failure that names what it kept instead.
fn kept_below<'kept>(
    below: &'kept [crate::what_the_wrapper_and_the_commit_helper_say_to_each_other::log_lines_of_the_commit_service::service_timing_records::SeenProgram],
    name: &str,
) -> &'kept crate::what_the_wrapper_and_the_commit_helper_say_to_each_other::log_lines_of_the_commit_service::service_timing_records::SeenProgram{
    for program in below {
        if program.name == name {
            return program;
        }
    }
    panic!("the notice kept no entry for `{name}`: {below:?}");
}

/// What:
///  The stretch a host under load put between two looks of the notice,
///  which this control states so its figures are asked for under the schedule that failed a gate.
/// Why:
///  The gate run of 2026-11-27 that failed this control held `looks: 4, looks_found: 3`
///  and credited the `sleep` with 639.46873 ms,
///  which is two intervals of 319.734 ms each (issue 6592).
///  A look interval the host stretched to 319.7 ms is the one this control means.
///  Measured on 2026-11-27:
///  with the gate's own 69.7 ms planted,
///  the body this control had before the fix failed two of three runs,
///  which credited 640.68 ms and 640.58 ms where the control asserted 750 ms,
///  and passed the third,
///  because whether the notice's first look comes before the step's number is published
///  is a race the stretch does not decide.
///  The figures that body asserted needed a look
///  the 1,200 ms window held only while the notice waited exactly `LOOK_INTERVAL`,
///  so a stretch above 350 ms loses it whichever thread wakes first up to 500 ms,
///  and this control states one inside that band so it is never wrong for the race.
const A_STRETCH_A_LOADED_HOST_PUT_BETWEEN_TWO_LOOKS: Duration = Duration::from_millis(450);

/// What:
///  The looks that found the step before this control ends it.
/// Why:
///  The record credits a program below the step with the interval between two looks that both found it,
///  so the figure it proves is one interval for each look after the first,
///  and a control that waited for a clock had nothing to rest on when a loaded host held one look fewer (issue 6592).
///  The count is one more than the intervals this control asserts on,
///  so the assertion rests on a count the control waited for.
const LOOKS_THE_CONTROL_WAITS_FOR: u32 = 5;

/// What:
///  The notice reports which programs ran below the step and for how long.
/// Why:
///   Git starts the signing program below itself and the record held no figure for it,
/// so a commit whose step ran 36,651 ms on 2026-11-08 could not be told from one whose signing program waited,
/// and the owner asked for the logging that tells them apart (2026-11-08,
/// "About 16 seconds").
///  The child here is a `sleep` below this process,
/// named as the kernel names it,
/// and only this control ends it.
#[test]
fn the_notice_reports_the_programs_that_ran_below_the_step() {
    let _windows: (
        std::sync::MutexGuard<'static, ()>,
        std::sync::MutexGuard<'static, ()>,
    ) = take_the_windows_a_notice_control_reads();
    // What: The step, a `sleep` only this control ends.
    // Why:  A step that ended by itself took the looks this assertion rests on with it (issue 6592),
    //       so the program outlives every wait here and the control kills it once the looks are made.
    let mut step: std::process::Child = sleeping_step();
    let cadence: Cadence = Cadence {
        grace: Duration::from_secs(60),
        interval: Duration::from_secs(60),
    };
    let began: Instant = Instant::now();
    let notice: NativeCommitNotice = NativeCommitNotice::start_within(NoticeStart {
        snapshot: None,
        commit_arguments: &words(&["-m", "x"]),
        cadence,
        ceiling: A_CEILING_NO_SETUP_CAN_REACH,
        sink: Box::new(Buffer::default()),
    });
    notice.step_started(step_number(&step));
    // What: The stretch a loaded host put between this notice's looks, planted for the step it watches.
    // Why:  The gate's own figures show each look interval stretched to 319.7 ms (issue 6592),
    //       and this control states that schedule instead of waiting for a load to happen.
    the_controls_window::a_look_of_this_step_waits(
        step_number(&step),
        A_STRETCH_A_LOADED_HOST_PUT_BETWEEN_TWO_LOOKS,
    );
    // What: The looks the assertion rests on, waited for rather than slept out.
    // Why:  A loaded host fits fewer looks into a fixed window,
    //       and the count the record itself proves is what its figure must hold,
    //       so the control waits for that count.
    let enough_looks: bool =
        the_controls_window::until_looks_find_the_step(LOOKS_THE_CONTROL_WAITS_FOR, A_STATE_BOUND);
    let seen: ScratchStepFacts = notice.finish();
    let watched_for: Duration = began.elapsed();
    step.kill().expect("cleanup");
    // The killed step is reaped under the same bound every killed step of this file is given.
    let _reaped = wait_within(step, A_KILLED_STEP_SETTLES_WITHIN).expect("reaped");
    assert!(
        enough_looks,
        "the notice made fewer than {LOOKS_THE_CONTROL_WAITS_FOR} looks that found the step within \
         {A_STATE_BOUND:?}: {seen:?}"
    );
    assert_eq!(seen.stopped_after, None, "the ceiling never came: {seen:?}");
    let found: &crate::what_the_wrapper_and_the_commit_helper_say_to_each_other::log_lines_of_the_commit_service::service_timing_records::SeenProgram =
        kept_below(seen.below.as_slice(), "sleep");
    // What: The intervals the record's own counts prove it watched the sleep for.
    // Why:  Every interval between two looks is at least `LOOK_INTERVAL` and the stretch planted above,
    //       and a look that found nothing is credited with neither interval beside it,
    //       which the record's own `looks` minus `looks_found` counts.
    let missed_looks: u32 = seen.looks.saturating_sub(seen.looks_found);
    let intervals_proved: u32 = seen
        .looks_found
        .saturating_sub(1)
        .saturating_sub(missed_looks.saturating_mul(2));
    let proved: Duration = (LOOK_INTERVAL + A_STRETCH_A_LOADED_HOST_PUT_BETWEEN_TWO_LOOKS)
        .saturating_mul(intervals_proved);
    assert!(
        found.seen >= proved,
        "the sleep ran while the notice looked, and the record proved {proved:?} of it, which is one interval \
         of `LOOK_INTERVAL` plus the stretch this control planted for every look that found the step: {seen:?}"
    );
    assert!(
        found.seen <= watched_for,
        "a program cannot be seen for longer than the notice watched for it: {seen:?} was watched {watched_for:?}"
    );
}

/// One process a look saw below the step,
/// as `look_below` reports it.
fn seen(
    pid: i32,
    started: u64,
    name: &str,
) -> (i32, ProcessUse) {
    return (
        pid,
        ProcessUse {
            name: String::from(name),
            started,
            state: 'S',
            cpu: Duration::ZERO,
        },
    );
}

/// What:
///  A program's time is credited only when the same process was below the step at both looks.
/// Why:
///   Two programs can carry one name:
/// a signing program can end after one look and another of the same name start before the next,
/// and a name alone then credits the interval to a program that was not there for any of it.
///  The two looks here name the same program and hold two processes,
/// so a name match credits the interval and an identity match credits nothing.
#[test]
fn the_same_program_must_be_seen_at_both_looks_to_be_credited() {
    let mut facts: ScratchStepFacts = ScratchStepFacts::unarmed(Some(Duration::from_secs(60)));
    let before: Vec<SeenBelow> = seen_below(&[seen(100, 5, "ssh-keygen")]);
    let now: Vec<(i32, ProcessUse)> = vec![seen(200, 9, "ssh-keygen")];
    credit_between_looks(
        &mut facts,
        before.as_slice(),
        now.as_slice(),
        Duration::from_millis(250),
    );
    let kept: &crate::what_the_wrapper_and_the_commit_helper_say_to_each_other::log_lines_of_the_commit_service::service_timing_records::SeenProgram =
        kept_below(facts.below.as_slice(), "ssh-keygen");
    assert_eq!(
        kept.seen,
        Duration::ZERO,
        "a program that was not below the step at the look before it was credited with time no process ran: {facts:?}"
    );
}

/// What:
///  A program that takes the place of another between two looks is credited only from its own look.
/// Why:
///   Finding 7 of the second review:
/// a process number and its start time survive an `exec`,
/// so a shell that becomes the signing program keeps the identity the look before it recorded,
/// and the interval before the `exec` is credited to a program that was not running then.
///  One number and one start time hold two names here,
/// which is exactly what an `exec` leaves.
#[test]
fn a_program_that_takes_another_place_between_looks_is_credited_only_from_its_own() {
    let mut facts: ScratchStepFacts = ScratchStepFacts::unarmed(Some(Duration::from_secs(60)));
    let before: Vec<SeenBelow> = seen_below(&[seen(100, 5, "sh")]);
    let now: Vec<(i32, ProcessUse)> = vec![seen(100, 5, "ssh-keygen")];
    credit_between_looks(
        &mut facts,
        before.as_slice(),
        now.as_slice(),
        Duration::from_millis(250),
    );
    let kept: &crate::what_the_wrapper_and_the_commit_helper_say_to_each_other::log_lines_of_the_commit_service::service_timing_records::SeenProgram =
        kept_below(facts.below.as_slice(), "ssh-keygen");
    assert_eq!(
        kept.seen,
        Duration::ZERO,
        "a program was credited with an interval in which another program held its process: {facts:?}"
    );
}

/// What:
///  A program a look saw once is kept,
/// with a zero lower bound.
/// Why:
///   A signing program that runs and ends between two looks was below the step,
/// and a record that leaves it out says the step ran no signing program at all.
///  The look before it saw nothing,
/// so no interval can be credited to it,
/// and the entry it keeps is the lower bound of nothing.
#[test]
fn a_program_seen_once_is_kept_with_a_zero_lower_bound() {
    let mut facts: ScratchStepFacts = ScratchStepFacts::unarmed(Some(Duration::from_secs(60)));
    let before: Vec<SeenBelow> = Vec::new();
    let now: Vec<(i32, ProcessUse)> = vec![seen(300, 9, "ssh-keygen")];
    credit_between_looks(
        &mut facts,
        before.as_slice(),
        now.as_slice(),
        Duration::from_millis(250),
    );
    let kept: &crate::what_the_wrapper_and_the_commit_helper_say_to_each_other::log_lines_of_the_commit_service::service_timing_records::SeenProgram =
        kept_below(facts.below.as_slice(), "ssh-keygen");
    assert_eq!(
        kept.seen,
        Duration::ZERO,
        "a program seen once is kept with a zero lower bound: {facts:?}"
    );
}

/// What:
///  A look that could not be made keeps the ceiling armed instead of reading as "the step ended".
/// Why:
///   A descriptor or memory limit refuses both reads a look makes of `/proc`
/// (`read_dir`,
/// then one `stat` per process),
/// and an empty answer was read as the step having ended:
/// the notice returned,
/// the ceiling went with it,
/// and the step ran on while the command still waited for it.
///  The limit belongs to a whole process,
/// so it is lowered in a child process of this test's own,
/// and no other test of the run opens under it.
#[test]
fn a_look_that_could_not_be_made_keeps_the_ceiling_armed() {
    if !monochromatic_disposable_test_folders::folders_child_processes_and_sinks_a_test_throws_away::descriptor_limit_child_test_support::this_process_is_the_child() {
        monochromatic_disposable_test_folders::folders_child_processes_and_sinks_a_test_throws_away::descriptor_limit_child_test_support::started_this_test_in_a_child(
            module_path!(),
            "a_look_that_could_not_be_made_keeps_the_ceiling_armed",
            None,
        );
        return;
    }
    let baseline: usize = monochromatic_disposable_test_folders::folders_child_processes_and_sinks_a_test_throws_away::descriptor_limit_child_test_support::open_descriptors();
    let before = monochromatic_disposable_test_folders::folders_child_processes_and_sinks_a_test_throws_away::descriptor_limit_child_test_support::set_soft_limit(
        u64::try_from(baseline).expect("a count") + 16,
    );
    let held: Vec<std::fs::File> = monochromatic_disposable_test_folders::folders_child_processes_and_sinks_a_test_throws_away::descriptor_limit_child_test_support::leave_free(0);
    let own: i32 = i32::try_from(std::process::id()).unwrap_or(0);
    let look: Option<Vec<(i32, ProcessUse)>> = look_below(own);
    let watched: ChildNumber = ChildNumber::not_started_pinned();
    watched.publish(own);
    let came: CeilingCame = ceiling_came(&watched).came;
    drop(held);
    monochromatic_disposable_test_folders::folders_child_processes_and_sinks_a_test_throws_away::descriptor_limit_child_test_support::restore_limit(before);
    assert!(
        look.is_none(),
        "the look was made with no descriptor left free: {look:?}"
    );
    assert_eq!(
        came,
        CeilingCame::Unknown,
        "a look that could not be made was read as the step having ended, which takes the ceiling away"
    );
}

/// The longest a control waits for the notice to reach a state it means to test.
///  Longer than several look intervals (`LOOK_INTERVAL`),
/// so a starved thread delays the control rather than failing it.
#[cfg(all(test, target_os = "linux"))]
const A_STATE_BOUND: Duration = Duration::from_secs(30);

/// The ceiling this control gives the notice,
///  long enough that no setup before the window can reach it:
/// the window holds the notice past it and this control plants the ceiling that comes.
#[cfg(all(test, target_os = "linux"))]
const A_CEILING_NO_SETUP_CAN_REACH: Duration = Duration::from_secs(600);

/// The ceiling this control plants once its window is blind,
///  already behind the look that found the step,
/// so the next look counts as past it.
#[cfg(all(test, target_os = "linux"))]
const A_CEILING_ALREADY_COME: Duration = Duration::from_millis(1);

/// What:
///  The ceiling still ends the step when the look below it cannot be made,
///  and the record says the programs below it could not be listed.
/// Why:
///   The harm this control exists for is the ceiling going away with a look that failed,
/// so the step runs on with nothing left to stop it while the command still waits.
///  What this control measured before it was ordered:
/// the look interval is 250 ms,
/// so a 50 ms sleep after the number is published never contains the look that finds the step.
/// In the runs that passed,
/// the arm that starts the ceiling landed inside the descriptor-free window,
/// so nothing was armed there,
/// and the step was found and stopped only after the window ended:
/// the control passed without ever making a look fail at the ceiling.
/// When the setup slipped in front of that look instead,
/// the arm happened before the window and the ceiling came inside it,
/// which is the failure this control reported.
///  The order is the control's now:
///  it waits for the look that finds the step,
///  makes `/proc` unreadable,
///  plants the ceiling so it comes at the next look,
///  and reads the answer in the record.
///  A loaded host makes the control slower and never wrong.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // await untilALookFindsTheStep(); holdEveryDescriptor(); plantTheCeiling(); const seen = notice.finish(); expect(seen.stoppedAfterMs).toBeDefined(); expect(seen.belowUnlisted).toBe(true)
/// ```
#[cfg(all(test, target_os = "linux"))]
#[test]
fn a_step_is_still_stopped_after_a_look_that_could_not_be_made() {
    if !monochromatic_disposable_test_folders::folders_child_processes_and_sinks_a_test_throws_away::descriptor_limit_child_test_support::this_process_is_the_child() {
        monochromatic_disposable_test_folders::folders_child_processes_and_sinks_a_test_throws_away::descriptor_limit_child_test_support::started_this_test_in_a_child(
            module_path!(),
            "a_step_is_still_stopped_after_a_look_that_could_not_be_made",
            None,
        );
        return;
    }
    let _window: std::sync::MutexGuard<'_, ()> = the_controls_window::take_the_window();
    let mut step: std::process::Child = sleeping_step();
    let sink: Buffer = Buffer::default();
    let cadence: Cadence = Cadence {
        grace: Duration::from_secs(60),
        interval: Duration::from_secs(60),
    };
    let notice: NativeCommitNotice = NativeCommitNotice::start_within(NoticeStart {
        snapshot: None,
        commit_arguments: &words(&["-m", "x"]),
        cadence,
        ceiling: A_CEILING_NO_SETUP_CAN_REACH,
        sink: Box::new(sink.clone()),
    });
    notice.step_started(step_number(&step));
    assert!(
        the_controls_window::until_a_look_finds_the_step(A_STATE_BOUND),
        "no look found the step within {A_STATE_BOUND:?}, so the ceiling was never armed"
    );
    // The ceiling comes now, and `/proc` cannot be read at all, so the look that carries it out fails.
    let baseline: usize = monochromatic_disposable_test_folders::folders_child_processes_and_sinks_a_test_throws_away::descriptor_limit_child_test_support::open_descriptors();
    let before = monochromatic_disposable_test_folders::folders_child_processes_and_sinks_a_test_throws_away::descriptor_limit_child_test_support::set_soft_limit(
        u64::try_from(baseline).expect("a count") + 16,
    );
    let held: Vec<std::fs::File> = monochromatic_disposable_test_folders::folders_child_processes_and_sinks_a_test_throws_away::descriptor_limit_child_test_support::leave_free(0);
    assert!(
        std::fs::read_dir("/proc").is_err(),
        "the window this control makes is not blind: `/proc` was read with no descriptor left free"
    );
    the_controls_window::plant_the_ceiling(A_CEILING_ALREADY_COME);
    let ended: Option<i32> = ended_by_signal(&mut step);
    drop(held);
    monochromatic_disposable_test_folders::folders_child_processes_and_sinks_a_test_throws_away::descriptor_limit_child_test_support::restore_limit(before);
    let seen: ScratchStepFacts = notice.finish();
    if step.try_wait().expect("status").is_none() {
        step.kill().expect("cleanup");
        // The killed step is reaped under the same bound every killed step of this file is given.
        let _reaped = wait_within(step, A_KILLED_STEP_SETTLES_WITHIN).expect("reaped");
    }
    assert_eq!(
        ended,
        Some(libc::SIGKILL),
        "a look that could not be made took the ceiling away, so the step ran on: {seen:?}"
    );
    assert!(
        seen.stopped_after.is_some(),
        "the stop is recorded: {seen:?}"
    );
    assert!(
        seen.below_unlisted,
        "a walk that could not be made leaves what the step started unnamed, and the record says so: {seen:?}"
    );
}

/// What:
///  The signal a process ended with,
///  or nothing when it was still running at `bound`.
/// Why:
///   A control that shows a process was left alone must give a signal on its way the same bound,
/// so "alive" is an answer and not a race.
fn ended_within(
    child: &mut std::process::Child,
    bound: Duration,
) -> Option<i32> {
    use std::os::unix::process::ExitStatusExt;
    let deadline: Instant = Instant::now() + bound;
    loop {
        if let Some(status) = child.try_wait().expect("status") {
            return Some(status.signal().unwrap_or(0));
        }
        if Instant::now() >= deadline {
            return None;
        }
        std::thread::sleep(Duration::from_millis(10));
    }
}

/// How long a control waits before it calls a process it did not signal alive:
///  longer than a `SIGKILL` on its way takes,
/// and only a control pays it.
const STILL_RUNNING_BOUND: Duration = Duration::from_millis(500);

/// A child of this process that is nobody's step,
/// started by `test_support::spawn_owned` so the test thread's fixtures end it however the test ends.
fn a_process_beside_the_step() -> std::process::Child {
    return monochromatic_disposable_test_folders::folders_child_processes_and_sinks_a_test_throws_away::test_process_owner::spawn_owned(
        std::process::Command::new("sleep")
            .arg("600")
            .stdin(std::process::Stdio::null()),
    )
    .expect("a long-running child");
}

/// What:
///  A ceiling ends the step it watches,
/// and no process beside it.
/// Why:
///   The landing service runs landings of different repositories on worker threads of one process,
/// so another landing's Git is a child of this process at the same moment as this step.
/// The notice read every child of the process and sent `SIGKILL` to all of them,
/// which cuts the other landing's write in the middle,
/// and the owner's answer to that finding (2026-11-09,
/// "B:
/// let a branch write finish") is that a ceiling reaches only its own step.
#[test]
fn a_ceiling_ends_the_step_and_not_a_process_beside_it() {
    let _windows: (
        std::sync::MutexGuard<'static, ()>,
        std::sync::MutexGuard<'static, ()>,
    ) = take_the_windows_a_notice_control_reads();
    let mut beside: std::process::Child = a_process_beside_the_step();
    let mut step: std::process::Child = sleeping_step();
    let cadence: Cadence = Cadence {
        grace: Duration::from_secs(60),
        interval: Duration::from_secs(60),
    };
    let notice: NativeCommitNotice = NativeCommitNotice::start_within(NoticeStart {
        snapshot: None,
        commit_arguments: &words(&["-m", "x"]),
        cadence,
        ceiling: Duration::from_millis(300),
        sink: Box::new(Buffer::default()),
    });
    notice.step_started(step_number(&step));
    let ended: Option<i32> = ended_by_signal(&mut step);
    let beside_ended: Option<i32> = ended_within(&mut beside, STILL_RUNNING_BOUND);
    let seen: ScratchStepFacts = notice.finish();
    if beside_ended.is_none() {
        beside.kill().expect("cleanup");
        // The killed step is reaped under the same bound every killed step of this file is given.
        let _reaped = wait_within(beside, A_KILLED_STEP_SETTLES_WITHIN).expect("reaped");
    }
    assert!(
        ended.is_some(),
        "the ceiling did not end the step it watches: {seen:?}"
    );
    assert!(
        beside_ended.is_none(),
        "the ceiling ended a process beside the step ({beside_ended:?}); only the step it watches may be ended"
    );
}

/// What:
///  A ceiling that finds the step already ended reports no stop,
///  and one that finds it running does.
/// Why:
///   A commit that landed is refused as "stopped" when the notice records a stop it never made:
/// the step can finish between the look that armed the ceiling and the signal.
///  The ended step here really is a reaped process and the running one really is live,
/// so the two arms differ in nothing but whether a signal was taken.
#[test]
fn a_ceiling_reports_a_stop_only_when_the_step_was_signalled() {
    let mut ended_step: std::process::Child = sleeping_step();
    // The step is published while it is alive, which is the only moment the kernel makes its descriptor, and ends after.
    let already_over: ChildNumber = ChildNumber::not_started_pinned();
    already_over.publish(step_number(&ended_step));
    ended_step.kill().expect("the step ends");
    // The killed step is reaped under the same bound every killed step of this file is given.
    let _reaped_ended = wait_within(ended_step, A_KILLED_STEP_SETTLES_WITHIN).expect("reaped");
    let mut running_step: std::process::Child = sleeping_step();
    let running: ChildNumber = ChildNumber::not_started_pinned();
    running.publish(step_number(&running_step));
    let after_the_end: CeilingCame = ceiling_came(&already_over).came;
    let while_running: CeilingCame = ceiling_came(&running).came;
    let ended: Option<i32> = ended_by_signal(&mut running_step);
    if ended.is_none() {
        running_step.kill().expect("cleanup");
        // The killed step is reaped under the same bound every killed step of this file is given.
        let _reaped_running =
            wait_within(running_step, A_KILLED_STEP_SETTLES_WITHIN).expect("reaped");
    }
    assert_eq!(
        after_the_end,
        CeilingCame::TheStepEnded,
        "a step that already ended was reported as stopped, which refuses a commit that landed"
    );
    assert_eq!(
        while_running,
        CeilingCame::Stopped,
        "a step that was signalled is reported as stopped"
    );
    assert!(ended.is_some(), "the step the ceiling signalled ended");
}

/// A sink that stops taking bytes until it is let go,
/// standing for a standard error whose reader stopped reading:
/// a pager a person stopped,
/// or a terminal stopped with the flow control key.
struct StoppedReaderSink {
    /// Set once a write was entered,
    /// so a control knows the line reached the sink.
    entered: std::sync::Arc<std::sync::atomic::AtomicBool>,
    /// Set by the control to let the write return.
    released: std::sync::Arc<std::sync::atomic::AtomicBool>,
    /// What was written before the write returned.
    written: std::sync::Arc<std::sync::Mutex<Vec<u8>>>,
}

impl Write for StoppedReaderSink {
    fn write(
        &mut self,
        bytes: &[u8],
    ) -> std::io::Result<usize> {
        self.entered
            .store(true, std::sync::atomic::Ordering::SeqCst);
        while !self.released.load(std::sync::atomic::Ordering::SeqCst) {
            std::thread::sleep(Duration::from_millis(5));
        }
        self.written
            .lock()
            .expect("written")
            .extend_from_slice(bytes);
        return Ok(bytes.len());
    }

    fn flush(&mut self) -> std::io::Result<()> {
        return Ok(());
    }
}

/// The cadence the control gives the notice.
///  Short on purpose:
/// the notice hands over one line per look,
/// so every line a stopped reader costs is offered within the first few of them,
/// and a control that waited out the shipped ten-second cadence would be waiting on the notice's own wakeups.
const A_STALLED_READER_CADENCE: Cadence = Cadence {
    grace: Duration::from_millis(20),
    interval: Duration::from_millis(20),
};

/// What:
///  How long the control waits for the finish of a notice whose reader stopped reading,
///  before it counts the commit as held by that reader.
/// Why:
///   This is not the notice's promise.
///  `finish` waits no longer than twice `NOTICE_BOUND`,
/// once for the notice's answer and once for the line it handed over,
/// and this is how long a control waits before it stops waiting.
///  Measured on 2026-11-26 from this control's own record over six runs,
/// `finish` answered in 500.1 to 501.6 ms
/// (three runs alone,
/// one of its module,
/// one of the `commit::` module,
/// and one of `commit::` at 24 threads),
/// and the thread that ran it started within 0.99 ms of the window opening.
///  The recorded failure of 2026-11-26 lost more than a second of wall clock that way and reported a commit held
/// at two seconds,
/// which is twice the product's own maximum and nothing like a wide window.
///  Thirty times `NOTICE_BOUND` is thirty times the measured answer and fifteen times what `finish` may honestly wait,
/// so a host that wakes a thread late delays the control instead of failing it,
/// and a `finish` that really waits for the reader still fails,
/// naming the reader.
/// Gotcha:
///  A wider window is a weaker guard,
/// so it stays far below the reader's own stall:
/// the reader takes nothing until this control lets its line go,
/// which is after this window has passed.
const COMMIT_RETURN_BOUND: Duration = NOTICE_BOUND.saturating_mul(30);

/// What:
///  A standard error whose reader stopped reading keeps neither the notice nor the commit.
/// Why:
///   Finding 3 of the process and child lifetime audit on main:
/// the notice wrote its line on the thread that enforces the ceiling,
/// and `finish` joined that thread with no bound,
/// so a full standard error pipe held the commit after the commit itself had ended,
/// with its index lock and its transaction still held.
///  The sink here is the reader that stopped reading:
/// it says when a write was entered and takes nothing until the control lets it go.
#[test]
fn a_notice_whose_sink_stopped_reading_does_not_hold_the_commit() {
    let entered: std::sync::Arc<std::sync::atomic::AtomicBool> = std::sync::Arc::default();
    let released: std::sync::Arc<std::sync::atomic::AtomicBool> = std::sync::Arc::default();
    let written: std::sync::Arc<std::sync::Mutex<Vec<u8>>> = std::sync::Arc::default();
    let sink: StoppedReaderSink = StoppedReaderSink {
        entered: entered.clone(),
        released: released.clone(),
        written: written.clone(),
    };
    let cadence: Cadence = A_STALLED_READER_CADENCE;
    let notice: NativeCommitNotice = NativeCommitNotice::start_within(NoticeStart {
        snapshot: None,
        commit_arguments: &words(&["-m", "x"]),
        cadence,
        ceiling: Duration::from_secs(60),
        sink: Box::new(sink),
    });
    // Bounded, and by the event: the first line is due one cadence after the start, so this waits for that write and not for a time.
    let writing_started: Instant = Instant::now() + Duration::from_secs(10);
    while !entered.load(std::sync::atomic::Ordering::SeqCst) && Instant::now() < writing_started {
        std::thread::sleep(Duration::from_millis(10));
    }
    assert!(
        entered.load(std::sync::atomic::Ordering::SeqCst),
        "the notice never wrote a line"
    );
    // What: one line offered into the queue the writer takes its lines from, which the writer cannot take yet.
    // Why:  the state the record calls a reader that stopped taking lines is the writer holding one line
    //       while the queue cannot hold another, and one send reaches it.
    //       Waiting for the notice to reach it by its own looks took a wall clock the notice's own wakeups decide:
    //       measured 2026-11-26, a notice thread starved by a threaded `commit::` run made three looks in 400 ms,
    //       so the third line the control used to sleep out was never offered and the record counted no drop.
    let queued: Result<(), std::sync::mpsc::TrySendError<String>> = notice
        .lines_for_the_wait()
        .expect("a notice whose writer thread was started")
        .try_send(String::new());
    assert!(
        !matches!(&queued, Err(std::sync::mpsc::TrySendError::Disconnected(_))),
        "the writer's queue ended before the notice was over, so no line of it could be dropped: {queued:?}"
    );
    // One look interval is the longest the notice goes between two looks, so after one of those it has looked again
    // and offered the line the full queue costs. A starved thread makes that look later and never skips it, and the
    // record says what it offered.
    std::thread::sleep(LOOK_INTERVAL);
    let (sent, told) = std::sync::mpsc::channel::<ScratchStepFacts>();
    let began: Instant = Instant::now();
    let finishing: std::thread::JoinHandle<()> = std::thread::spawn(move || {
        let facts: ScratchStepFacts = notice.finish();
        let _told = sent.send(facts);
    });
    let heard: Option<ScratchStepFacts> = told.recv_timeout(COMMIT_RETURN_BOUND).ok();
    let waited: Duration = began.elapsed();
    // Let the line through, so a finish that is still waiting for it (the code this control exists for) returns and ends the test.
    released.store(true, std::sync::atomic::Ordering::SeqCst);
    let answered_in_time: bool = heard.is_some();
    let facts: ScratchStepFacts = match heard {
        Some(answered) => answered,
        None => told
            .recv_timeout(Duration::from_secs(30))
            .expect("the finish returns once the reader takes the line"),
    };
    finishing.join().expect("the finishing thread");
    assert!(
        answered_in_time,
        "the commit was still waiting for a reader that stopped reading {waited:?} after its step ended: {facts:?}"
    );
    assert!(
        facts.lines_dropped >= 1,
        "the record says a line was dropped because the reader was not taking it: {facts:?}"
    );
    assert_eq!(
        facts.looks_found, 0,
        "no step ran, so no look found one: {facts:?}"
    );
}

/// A sink that takes the first line at once and waits to be let go before every later one.
struct LateSink {
    /// What it took.
    written: std::sync::Arc<std::sync::Mutex<Vec<String>>>,
    /// Set once a later line is waiting to be let go.
    blocking: std::sync::Arc<std::sync::atomic::AtomicBool>,
    /// Set by the control to let the waiting line through.
    released: std::sync::Arc<std::sync::atomic::AtomicBool>,
}

impl Write for LateSink {
    fn write(
        &mut self,
        bytes: &[u8],
    ) -> std::io::Result<usize> {
        let after_the_first: bool = !self.written.lock().expect("written").is_empty();
        if after_the_first {
            self.blocking
                .store(true, std::sync::atomic::Ordering::SeqCst);
            while !self.released.load(std::sync::atomic::Ordering::SeqCst) {
                std::thread::sleep(Duration::from_millis(5));
            }
        }
        self.written
            .lock()
            .expect("written")
            .push(String::from_utf8_lossy(bytes).into_owned());
        return Ok(bytes.len());
    }

    fn flush(&mut self) -> std::io::Result<()> {
        return Ok(());
    }
}

/// What:
///  A command that ended prints nothing more.
/// Why:
///   Finding 5 of the second review:
/// the writer thread is detached and can be inside a write when the command ends,
/// so the line it holds and the line queued behind it were printed after the command had returned,
/// and a reader that resumes late reads "still waiting" for a step that is over.
///  The lines here are due every 60 ms,
/// the first is taken at once,
/// the second waits,
/// and the control ends the notice while it waits.
#[test]
fn a_finished_command_prints_nothing_more() {
    let written: std::sync::Arc<std::sync::Mutex<Vec<String>>> = std::sync::Arc::default();
    let blocking: std::sync::Arc<std::sync::atomic::AtomicBool> = std::sync::Arc::default();
    let released: std::sync::Arc<std::sync::atomic::AtomicBool> = std::sync::Arc::default();
    let sink: LateSink = LateSink {
        written: written.clone(),
        blocking: blocking.clone(),
        released: released.clone(),
    };
    let cadence: Cadence = Cadence {
        grace: Duration::from_millis(60),
        interval: Duration::from_millis(60),
    };
    let notice: NativeCommitNotice = NativeCommitNotice::start_within(NoticeStart {
        snapshot: None,
        commit_arguments: &words(&["-m", "x"]),
        cadence,
        ceiling: Duration::from_secs(60),
        sink: Box::new(sink),
    });
    // Bounded: the first line is due 60 ms after the start, and the second 60 ms after that.
    let deadline: Instant = Instant::now() + Duration::from_secs(10);
    while !blocking.load(std::sync::atomic::Ordering::SeqCst) && Instant::now() < deadline {
        std::thread::sleep(Duration::from_millis(10));
    }
    assert!(
        blocking.load(std::sync::atomic::Ordering::SeqCst),
        "the sink never had a second line to wait on"
    );
    // Two more cadences: the writer still waits, so one line is queued behind it and the later ones are dropped.
    std::thread::sleep(Duration::from_millis(150));
    let _facts: ScratchStepFacts = notice.finish();
    let when_over: usize = written.lock().expect("written").len();
    assert_eq!(when_over, 1, "one line was taken before the command ended");
    released.store(true, std::sync::atomic::Ordering::SeqCst);
    std::thread::sleep(Duration::from_millis(300));
    let after: usize = written.lock().expect("written").len();
    assert!(
        after <= when_over + 1,
        "a line was printed after the command was over: {} lines, {when_over} of them before it ended",
        after
    );
}

/// The ceiling a control gives a step that outlasts it:
/// short enough that a loaded host still reaches it.
const A_CEILING_A_STEP_OUTLASTS: Duration = Duration::from_millis(200);

/// The bound a control plants for a step the kernel holds:
/// no test waits the five minutes the shipped bound allows.
const A_STALL_BOUND: Duration = Duration::from_secs(30);

/// What:
///  The ceiling stands aside once for a step the kernel holds in a disk wait,
///  and the step runs on.
/// Why:
///   Ending a step that waits for the disk fails a commit that would have landed:
///  on 2026-11-11 two commits failed that way,
///  their steps held for 37,153 and 47,978 ms under a 16,332 ms ceiling.
///  The step here is a real child of this process;
///  what a control states is the kernel's answer about its state,
///  which no run on this host can make real (`scratch_step_look_below_control_window.rs`).
///  The record says the ceiling stood aside and names the bound the step then ran under,
///  so the next reading of the log can tell a slow step from a stopped one.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // plantTheStallCeiling(30_000); const step = sh('sleep 120'); theKernelHolds(step.pid); await sleep(1_000); expect(endedWithin(step)).toBeUndefined(); expect(seen.stoppedAfter).toBeUndefined(); expect(seen.stallCeilingMs).toBe(30_000)
/// ```
#[cfg(all(test, target_os = "linux"))]
#[test]
fn the_ceiling_stands_aside_for_a_step_the_kernel_holds() {
    let _windows: (
        std::sync::MutexGuard<'static, ()>,
        std::sync::MutexGuard<'static, ()>,
    ) = take_the_windows_a_notice_control_reads();
    crate::waits_logs_names_and_checksums_used_everywhere::how_long_the_program_waits_for_git_steps::longest_waits::the_stall_ceiling_control::plant_the_stall_ceiling(A_STALL_BOUND);
    let mut step: std::process::Child = sleeping_step();
    let sink: Buffer = Buffer::default();
    let cadence: Cadence = Cadence {
        grace: Duration::from_secs(60),
        interval: Duration::from_secs(60),
    };
    let notice: NativeCommitNotice = NativeCommitNotice::start_within(NoticeStart {
        snapshot: None,
        commit_arguments: &words(&["-m", "x"]),
        cadence,
        ceiling: A_CEILING_A_STEP_OUTLASTS,
        sink: Box::new(sink.clone()),
    });
    crate::the_commit_command::preparing_a_commit_and_running_the_git_it_needs::scratch_step_look_below::the_controls_window::the_kernel_holds(
        step_number(&step),
        "git",
    );
    notice.step_started(step_number(&step));
    std::thread::sleep(A_CEILING_A_STEP_OUTLASTS * 5);
    let ended: Option<i32> = ended_within(&mut step, A_CEILING_A_STEP_OUTLASTS);
    let seen: ScratchStepFacts = notice.finish();
    if ended.is_none() {
        step.kill().expect("cleanup");
        // The killed step is reaped under the same bound every killed step of this file is given.
        let _reaped = wait_within(step, A_KILLED_STEP_SETTLES_WITHIN).expect("reaped");
    }
    assert_eq!(
        ended, None,
        "the ceiling ended a step the kernel held past it: {seen:?}"
    );
    assert_eq!(
        seen.stopped_after, None,
        "the ceiling stood aside, so no stop is recorded: {seen:?}"
    );
    assert!(
        seen.held_after_ceiling.is_some_and(|waited| {
            return waited >= A_CEILING_A_STEP_OUTLASTS;
        }),
        "the record does not say when the ceiling stood aside: {seen:?}"
    );
    assert_eq!(
        seen.stall_ceiling,
        Some(A_STALL_BOUND),
        "the record names the bound the step then ran under: {seen:?}"
    );
}

/// What:
///  The thread that watches a step the kernel holds prints no line of its own about the stand-aside.
/// Why:
///   Finding 3 of the 2026-11-12 review of the stand-aside:
///  both enforcers stood aside for the same step and each handed the same sentence to the one writer,
///  so the person read it twice in one commit.
///  The line belongs to the wait that owns the child,
///  which always runs and is the one that lasts
///  (`process/child_awaited_until_it_exits_the_stop_or_the_ceiling.rs`);
///  this thread says the later bound in its waiting lines and nothing more.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // plantTheStallCeiling(30_000); const step = sh('sleep 120'); theKernelHolds(step.pid); await sleep(1_000); expect(sink).not.toContain('reached its ceiling')
/// ```
#[cfg(all(test, target_os = "linux"))]
#[test]
fn the_ceiling_that_stood_aside_prints_no_line_of_its_own() {
    let _windows: (
        std::sync::MutexGuard<'static, ()>,
        std::sync::MutexGuard<'static, ()>,
    ) = take_the_windows_a_notice_control_reads();
    crate::waits_logs_names_and_checksums_used_everywhere::how_long_the_program_waits_for_git_steps::longest_waits::the_stall_ceiling_control::plant_the_stall_ceiling(A_STALL_BOUND);
    let mut step: std::process::Child = sleeping_step();
    let sink: Buffer = Buffer::default();
    let cadence: Cadence = Cadence {
        grace: Duration::from_secs(60),
        interval: Duration::from_secs(60),
    };
    let notice: NativeCommitNotice = NativeCommitNotice::start_within(NoticeStart {
        snapshot: None,
        commit_arguments: &words(&["-m", "x"]),
        cadence,
        ceiling: A_CEILING_A_STEP_OUTLASTS,
        sink: Box::new(sink.clone()),
    });
    crate::the_commit_command::preparing_a_commit_and_running_the_git_it_needs::scratch_step_look_below::the_controls_window::the_kernel_holds(
        step_number(&step),
        "git",
    );
    notice.step_started(step_number(&step));
    std::thread::sleep(A_CEILING_A_STEP_OUTLASTS * 5);
    let seen: ScratchStepFacts = notice.finish();
    step.kill().expect("cleanup");
    // The killed step is reaped under the same bound every killed step of this file is given.
    let _reaped = wait_within(step, A_KILLED_STEP_SETTLES_WITHIN).expect("reaped");
    assert_eq!(
        seen.stall_ceiling,
        Some(A_STALL_BOUND),
        "the ceiling stood aside: {seen:?}"
    );
    let said: String = text_of(&sink);
    assert!(
        !said.contains("reached its ceiling"),
        "the thread that watches the step printed the wait's line: {said}"
    );
    assert!(
        !said.contains("waits for it instead of failing the commit"),
        "the stand-aside is said by the wait that owns the step, once: {said}"
    );
}

//region The wait after a stop, which a commit's notice is the caller of

/// What:
///  The controls of the wait after a stop stand here,
///  beside the notice whose thread they drive,
///  because every one of them starts this program's notice and reads what the library's wait says
///  (`doc/planning/cli-git-source-layout-target-tree.md`,
///  "Tests that name a higher crate").
/// Why:
///  A file the placement data gives `starting-and-watching-programs` may name no program file,
///  and this program's notice is the caller the wait answers,
///  so the controls of that pairing are the program's.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // a program control: the program's notice, the library's wait
/// ```
use monochromatic_parallel_work_within_a_budget::running_independent_jobs_side_by_side::lazy_runtime::run_on_runtime;
use monochromatic_starting_and_watching_programs::starting_programs_catching_signals_and_keeping_their_output::how_a_child_program_ended::ChildOutcome;
use monochromatic_starting_and_watching_programs::holding_a_child_waiting_for_it_and_reading_an_open_file_through_it::child_awaited_through_a_pidfd::adopt;
use monochromatic_starting_and_watching_programs::starting_programs_catching_signals_and_keeping_their_output::child_awaited_until_it_exits_the_stop_or_the_ceiling::{
    Ceilings,
    WhatTheCeilingIsTold,
    wait_until_it_exits_the_stop_or_the_ceiling,
};
use monochromatic_starting_and_watching_programs::watching_a_started_program_until_it_stops_making_progress::watch_step_limits_and_errors::values_a_control_hands::{
    ADecisionNothingIsDecidedAbout,
    ALookAControlStates,
    ALookWhoseFirstLookFails,
    TheWordsAControlWrites,
};
use monochromatic_starting_and_watching_programs::watching_a_started_program_until_it_stops_making_progress::watch_step_limits_and_errors::{
    ALookAtTheStep,
    TheLinesAboutAStep,
};
use monochromatic_starting_and_watching_programs::watching_a_started_program_until_it_stops_making_progress::wait_notice_clock::Cadence;
use crate::waits_logs_names_and_checksums_used_everywhere::lines_printed_for_the_person::fixture_notice_sinks::SharedSink;
use std::sync::atomic::{
    AtomicBool,
    Ordering,
};

/// The number of a child.
#[cfg(target_os = "linux")]
fn number_of(child: &std::process::Child) -> i32 {
    return i32::try_from(child.id()).expect("a process number");
}

/// How long a control gives the wait to say the line:
///  longer than the pause before its first look and one look interval of the wait it gives,
/// and only a control pays it.
#[cfg(target_os = "linux")]
const A_LINE_BOUND: Duration = Duration::from_secs(10);

/// How long a control holds a step the kernel is said to be holding,
/// so the wait has said its line and,
/// where the control counts lines,
/// said it more than once.
#[cfg(target_os = "linux")]
const A_HOLD_BOUND: Duration = Duration::from_millis(1500);

/// What:
///  The text `read` answers once it contains `needle`,
///  waited for no longer than `bound`,
///  so a command that never says it fails the control instead of hanging it.
/// Why:
///  A control reads the line while the wait still runs,
///  and a wait that is not going to say it must fail,
///  never block the run.
#[cfg(target_os = "linux")]
fn until_the_text(
    read: &dyn Fn() -> String,
    bound: Duration,
    needle: &str,
) -> String {
    let deadline: Instant = Instant::now() + bound;
    loop {
        let said: String = read();
        if said.contains(needle) || Instant::now() >= deadline {
            return said;
        }
        std::thread::sleep(Duration::from_millis(10));
    }
}

/// What:
///  Run the wait on `step` with the notice's own queue and the words handed over,
///  and answer what `read` says once the line was said.
/// Why:
///   Every control here runs the same wait,
///  and differs only in what the kernel answers,
///  in how the reader behaves,
///  and in the one value a control of the words hands over.
#[cfg(target_os = "linux")]
fn says_while_the_wait_lasts(
    lines: Option<&std::sync::mpsc::SyncSender<String>>,
    step: std::process::Child,
    read: &dyn Fn() -> String,
    words: &dyn TheLinesAboutAStep,
    look: &dyn ALookAtTheStep,
) -> String {
    let the_lines: &SyncSender<String> = lines.expect("the notice's writer thread runs");
    // The one decision this ceiling makes, which no notice thread of this control is told.
    let decision: ADecisionNothingIsDecidedAbout = ADecisionNothingIsDecidedAbout;
    // The two bounds a control pays: the ceiling comes at once, and the bound a step the kernel holds is waited for
    //  is short, so a control never waits the five minutes the shipped bound allows.
    let ceilings: Ceilings = Ceilings {
        usually: Duration::from_millis(300),
        while_the_kernel_holds_it: Duration::from_millis(600),
    };
    let (outcome, a_stop): (
        ChildOutcome,
        Option<monochromatic_starting_and_watching_programs::starting_programs_catching_signals_and_keeping_their_output::child_awaited_until_it_exits_the_stop_or_the_ceiling::CeilingStop>,
    ) = run_on_runtime(wait_until_it_exits_the_stop_or_the_ceiling(
        adopt(step),
        None,
        ceilings,
        "a step",
        WhatTheCeilingIsTold {
            look,
            stall: &decision,
            lines: Some(the_lines),
            lines_about_the_step: words,
        },
        // A step this control stops leaves nothing for a sweep, and no control of this file runs one.
        None,
    ))
    .expect("the runtime")
    .expect("the wait answers");
    assert_eq!(
        outcome,
        ChildOutcome::Signaled(libc::SIGKILL),
        "the ceiling ended the step the wait owns"
    );
    assert!(a_stop.is_some(), "the ceiling's stop is recorded");
    return until_the_text(read, A_LINE_BOUND, "has not released");
}

/// What:
///  The line about a step the kernel holds is the one the caller handed over,
///  and two callers' two lines each reach the person.
/// Why:
///   The words of a commit name a commit,
///  and the wait that lasts is the library's:
///  a line the library wrote itself would be a sentence about a commit in a file that knows no commit,
///  so the line must be the caller's and a second caller's line must be its own.
///  The notice's thread is refused,
///  so the wait is the only thing that says anything here.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // for (const line of first, second) { await wait(..., words: { line }); expect(said).toContain(line); expect(said).not.toContain(other) }
/// ```
#[test]
#[cfg(target_os = "linux")]
fn the_line_about_a_step_the_kernel_holds_is_the_one_its_caller_handed_over() {
    let _reap_window = monochromatic_starting_and_watching_programs::watching_a_started_program_until_it_stops_making_progress::wait_after_the_stop_saying_the_kernel_holds_it_control_window::take_the_window();
    let first: &str = "the first line this control wrote, and the kernel has not released it";
    let second: &str = "the second line this control wrote, and the kernel has not released it";
    for (stop_here, other) in [(first, second), (second, first)] {
        let sink: SharedSink = SharedSink::default();
        let cadence: Cadence = Cadence {
            grace: Duration::from_millis(50),
            interval: Duration::from_millis(200),
        };
        refuse_the_next_notice_thread(1);
        let notice: NativeCommitNotice = NativeCommitNotice::start_within(NoticeStart {
            snapshot: None,
            commit_arguments: &words(&["-m", "x"]),
            cadence,
            ceiling: Duration::from_millis(300),
            sink: Box::new(sink.clone()),
        });
        let step: std::process::Child = sleeping_step();
        let number: i32 = number_of(&step);
        let held: ALookAControlStates = ALookAControlStates::holding(number, "git");
        let words: TheWordsAControlWrites =
            TheWordsAControlWrites::of(stop_here, "a stall line this control never counts");
        monochromatic_starting_and_watching_programs::watching_a_started_program_until_it_stops_making_progress::wait_after_the_stop_saying_the_kernel_holds_it_control_window::hold_the_reap();
        let release = std::thread::spawn(|| {
            std::thread::sleep(A_HOLD_BOUND);
            monochromatic_starting_and_watching_programs::watching_a_started_program_until_it_stops_making_progress::wait_after_the_stop_saying_the_kernel_holds_it_control_window::let_the_reap_go();
        });
        let said: String = says_while_the_wait_lasts(
            notice.lines_for_the_wait(),
            step,
            &|| {
                return sink.text();
            },
            &words,
            &held,
        );
        release.join().expect("the control's thread");
        let _facts = notice.finish();
        assert!(
            said.contains(stop_here),
            "the wait did not say the line this control handed over: {said:?}"
        );
        assert!(
            !said.contains(other),
            "the wait said a line this control did not hand over in this arm: {said:?}"
        );
    }
}

/// What:
///  A reader that takes the first line it is given and stops taking more until a control lets it go,
///  standing for a standard error whose reader stopped reading.
/// Why:
///   A reader that stopped reading holds the writer thread and fills the queue behind it,
///  which is where a line that explains a wait used to be lost.
struct AReaderThatStops {
    /// Set once a write was entered,
    /// so a control knows the line reached the sink.
    entered: Arc<AtomicBool>,
    /// Set by the control to let the first write return.
    released: Arc<AtomicBool>,
    /// What was written.
    written: Arc<std::sync::Mutex<Vec<u8>>>,
}

impl Write for AReaderThatStops {
    fn write(
        &mut self,
        bytes: &[u8],
    ) -> std::io::Result<usize> {
        self.entered.store(true, Ordering::SeqCst);
        while !self.released.load(Ordering::SeqCst) {
            std::thread::sleep(Duration::from_millis(5));
        }
        self.written
            .lock()
            .unwrap_or_else(std::sync::PoisonError::into_inner)
            .extend_from_slice(bytes);
        return Ok(bytes.len());
    }

    fn flush(&mut self) -> std::io::Result<()> {
        return Ok(());
    }
}

/// What:
///  A notice thread the system refused leaves the wait that keeps waiting to say the kernel has not released the step.
/// Why:
///   A notice thread is what made a step end at its ceiling before the wait that owns the child did,
///  and a process at its thread limit starts none.
///  The line that explains the wait was said only from that thread,
///  so a commit whose thread was refused waited for the kernel with nothing said
///  (finding 1 of the 2026-11-10 review of the held-step notice).
///  The stop here is real and so is the step;
///  what the control states is the kernel's answer about the step's state and the step's unreaped end.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // refuseTheNextNoticeThread(); theKernelHolds(pid); holdTheReap(); await wait(...); expect(text).toContain(`(process ${pid})`)
/// ```
#[test]
#[cfg(target_os = "linux")]
fn a_wait_whose_notice_thread_was_refused_still_says_the_kernel_holds_the_step() {
    let _reap_window = monochromatic_starting_and_watching_programs::watching_a_started_program_until_it_stops_making_progress::wait_after_the_stop_saying_the_kernel_holds_it_control_window::take_the_window();
    let sink: SharedSink = SharedSink::default();
    let cadence: Cadence = Cadence {
        grace: Duration::from_millis(50),
        interval: Duration::from_millis(200),
    };
    refuse_the_next_notice_thread(1);
    let notice: NativeCommitNotice = NativeCommitNotice::start_within(NoticeStart {
        snapshot: None,
        commit_arguments: &words(&["-m", "x"]),
        cadence,
        ceiling: Duration::from_millis(300),
        sink: Box::new(sink.clone()),
    });
    let step: std::process::Child = sleeping_step();
    let number: i32 = number_of(&step);
    let held: ALookAControlStates = ALookAControlStates::holding(number, "git");
    let words: TheWordsAControlWrites = TheWordsAControlWrites::of(
        "the line this control wrote, and the kernel has not released it",
        "a stall line this control never counts",
    );
    monochromatic_starting_and_watching_programs::watching_a_started_program_until_it_stops_making_progress::wait_after_the_stop_saying_the_kernel_holds_it_control_window::hold_the_reap();
    let release = std::thread::spawn(|| {
        std::thread::sleep(A_HOLD_BOUND);
        monochromatic_starting_and_watching_programs::watching_a_started_program_until_it_stops_making_progress::wait_after_the_stop_saying_the_kernel_holds_it_control_window::let_the_reap_go();
    });
    let said: String = says_while_the_wait_lasts(
        notice.lines_for_the_wait(),
        step,
        &|| {
            return sink.text();
        },
        &words,
        &held,
    );
    release.join().expect("the control's thread");
    let _facts = notice.finish();
    assert!(
        said.contains("has not released"),
        "the command said nothing of the kernel holding the step: {said:?}"
    );
    assert_eq!(
        words.the_held_process_it_was_told(),
        Some((number, String::from("git"))),
        "the wait did not hand the line the process its look found: {said:?}"
    );
}

/// What:
///  The line is said once,
///  however long the wait lasts.
/// Why:
///   A person who met the same sentence three times in one failed commit read nothing new the second time
///  (2026-11-11,
///  a commit the installed wrapper failed in a disk wait),
///  and the command has already said how long the step lasted before it stopped it:
///  one stop is one sentence.
///  The wait here outlasts several notice intervals,
///  so a line said again would be counted again.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // theKernelHolds(pid); holdTheReap(1500); expect(count(text, 'has not released')).toBe(1)
/// ```
#[test]
#[cfg(target_os = "linux")]
fn the_line_is_said_once_however_long_the_wait_lasts() {
    let _reap_window = monochromatic_starting_and_watching_programs::watching_a_started_program_until_it_stops_making_progress::wait_after_the_stop_saying_the_kernel_holds_it_control_window::take_the_window();
    let sink: SharedSink = SharedSink::default();
    let cadence: Cadence = Cadence {
        grace: Duration::from_millis(50),
        interval: Duration::from_millis(200),
    };
    let notice: NativeCommitNotice = NativeCommitNotice::start_within(NoticeStart {
        snapshot: None,
        commit_arguments: &words(&["-m", "x"]),
        cadence,
        ceiling: Duration::from_millis(300),
        sink: Box::new(sink.clone()),
    });
    let step: std::process::Child = sleeping_step();
    let held: ALookAControlStates = ALookAControlStates::holding(number_of(&step), "git");
    let words: TheWordsAControlWrites = TheWordsAControlWrites::of(
        "the line this control wrote, and the kernel has not released it",
        "a stall line this control never counts",
    );
    monochromatic_starting_and_watching_programs::watching_a_started_program_until_it_stops_making_progress::wait_after_the_stop_saying_the_kernel_holds_it_control_window::hold_the_reap();
    let release = std::thread::spawn(|| {
        std::thread::sleep(A_HOLD_BOUND);
        monochromatic_starting_and_watching_programs::watching_a_started_program_until_it_stops_making_progress::wait_after_the_stop_saying_the_kernel_holds_it_control_window::let_the_reap_go();
    });
    let said: String = says_while_the_wait_lasts(
        notice.lines_for_the_wait(),
        step,
        &|| {
            return sink.text();
        },
        &words,
        &held,
    );
    release.join().expect("the control's thread");
    let _facts = notice.finish();
    let times: usize = said.matches("has not released").count();
    assert_eq!(
        times, 1,
        "a wait that outlasted several notice intervals said the kernel holds the step {times} time(s): {said:?}"
    );
}

/// What:
///  A look that could not be made is made again,
///  never read as the kernel having let go.
/// Why:
///   `/proc` can refuse a read for a moment (a descriptor limit,
///   a walk that named processes and let none of them be read),
///  and reading that as "the step is not held" lost the whole explanation for a wait that then lasted
///  (finding 2 of the 2026-11-10 review of the held-step notice).
///  The step still is held in this control,
///  and only the first look fails.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // plantOneLookThatCannotBeMade(); theKernelHolds(pid); holdTheReap(); await wait(...); expect(text).toContain('has not released')
/// ```
#[test]
#[cfg(target_os = "linux")]
fn a_look_that_could_not_be_made_is_made_again() {
    let _reap_window = monochromatic_starting_and_watching_programs::watching_a_started_program_until_it_stops_making_progress::wait_after_the_stop_saying_the_kernel_holds_it_control_window::take_the_window();
    let sink: SharedSink = SharedSink::default();
    let cadence: Cadence = Cadence {
        grace: Duration::from_millis(50),
        interval: Duration::from_millis(200),
    };
    let notice: NativeCommitNotice = NativeCommitNotice::start_within(NoticeStart {
        snapshot: None,
        commit_arguments: &words(&["-m", "x"]),
        cadence,
        ceiling: Duration::from_millis(300),
        sink: Box::new(sink.clone()),
    });
    let step: std::process::Child = sleeping_step();
    let number: i32 = number_of(&step);
    let held: ALookWhoseFirstLookFails = ALookWhoseFirstLookFails::then_holding(number, "git");
    let words: TheWordsAControlWrites = TheWordsAControlWrites::of(
        "the line this control wrote, and the kernel has not released it",
        "a stall line this control never counts",
    );
    monochromatic_starting_and_watching_programs::watching_a_started_program_until_it_stops_making_progress::wait_after_the_stop_saying_the_kernel_holds_it_control_window::hold_the_reap();
    let release = std::thread::spawn(|| {
        std::thread::sleep(A_HOLD_BOUND);
        monochromatic_starting_and_watching_programs::watching_a_started_program_until_it_stops_making_progress::wait_after_the_stop_saying_the_kernel_holds_it_control_window::let_the_reap_go();
    });
    let said: String = says_while_the_wait_lasts(
        notice.lines_for_the_wait(),
        step,
        &|| {
            return sink.text();
        },
        &words,
        &held,
    );
    release.join().expect("the control's thread");
    let _facts = notice.finish();
    assert!(
        said.contains("has not released"),
        "one look that could not be made took the whole explanation away from a wait that lasted: {said:?}"
    );
    assert_eq!(
        words.the_held_process_it_was_told(),
        Some((number, String::from("git"))),
        "the look made again did not hand the line the process it found: {said:?}"
    );
}

/// What:
///  A line the writer could not take is said again as soon as the writer can take it.
/// Why:
///   The queue holds one line,
///   and a reader that stopped reading fills it with an older advisory line,
///  so the line that explains a wait of unknown length was dropped and never handed over again
///  (finding 3 of the 2026-11-10 review of the held-step notice).
///  The reader here takes nothing until it is let go halfway through the wait,
///  and the interval the wait is given is far longer than the wait itself,
///  so only an immediate retry brings the line in time.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // readerStops(); theKernelHolds(pid); holdTheReap(2200); releaseReader(1200); expect(text).toContain('has not released')
/// ```
#[test]
#[cfg(target_os = "linux")]
fn a_line_the_writer_could_not_take_is_said_again_when_it_can() {
    let _reap_window = monochromatic_starting_and_watching_programs::watching_a_started_program_until_it_stops_making_progress::wait_after_the_stop_saying_the_kernel_holds_it_control_window::take_the_window();
    let entered: Arc<AtomicBool> = Arc::default();
    let released: Arc<AtomicBool> = Arc::default();
    let written: Arc<std::sync::Mutex<Vec<u8>>> = Arc::default();
    let reader: AReaderThatStops = AReaderThatStops {
        entered: entered.clone(),
        released: released.clone(),
        written: written.clone(),
    };
    // A line every tenth of a second, so the queue behind the stopped reader is full before the ceiling comes.
    let cadence: Cadence = Cadence {
        grace: Duration::from_millis(100),
        interval: Duration::from_millis(100),
    };
    let notice: NativeCommitNotice = NativeCommitNotice::start_within(NoticeStart {
        snapshot: None,
        commit_arguments: &words(&["-m", "x"]),
        cadence,
        ceiling: Duration::from_millis(300),
        sink: Box::new(reader),
    });
    let writing: Instant = Instant::now() + A_LINE_BOUND;
    while !entered.load(Ordering::SeqCst) && Instant::now() < writing {
        std::thread::sleep(Duration::from_millis(10));
    }
    assert!(
        entered.load(Ordering::SeqCst),
        "the notice never wrote a line, so no reader ever stopped"
    );
    // Two more intervals: the writer holds the first line, and the line behind it fills the one queue place.
    std::thread::sleep(Duration::from_millis(250));
    let step: std::process::Child = sleeping_step();
    let held: ALookAControlStates = ALookAControlStates::holding(number_of(&step), "git");
    let words: TheWordsAControlWrites = TheWordsAControlWrites::of(
        "the line this control wrote, and the kernel has not released it",
        "a stall line this control never counts",
    );
    monochromatic_starting_and_watching_programs::watching_a_started_program_until_it_stops_making_progress::wait_after_the_stop_saying_the_kernel_holds_it_control_window::hold_the_reap();
    let release = {
        let letting_go: Arc<AtomicBool> = released.clone();
        std::thread::spawn(move || {
            std::thread::sleep(Duration::from_millis(1200));
            letting_go.store(true, Ordering::SeqCst);
            std::thread::sleep(Duration::from_millis(1000));
            monochromatic_starting_and_watching_programs::watching_a_started_program_until_it_stops_making_progress::wait_after_the_stop_saying_the_kernel_holds_it_control_window::let_the_reap_go();
        })
    };
    let read = {
        let written_by_the_reader: Arc<std::sync::Mutex<Vec<u8>>> = written.clone();
        move || -> String {
            return String::from_utf8_lossy(
                written_by_the_reader
                    .lock()
                    .unwrap_or_else(std::sync::PoisonError::into_inner)
                    .as_slice(),
            )
            .into_owned();
        }
    };
    // Far longer than the wait lasts, so a line that waited for the next interval never arrives in it.
    let said: String =
        says_while_the_wait_lasts(notice.lines_for_the_wait(), step, &read, &words, &held);
    release.join().expect("the control's thread");
    let _facts = notice.finish();
    assert!(
        said.contains("has not released"),
        "the line that explains a wait of unknown length waited for a whole notice interval after the reader resumed: {said:?}"
    );
}

/// What:
///  A program below the step that the kernel is holding is the process the line names,
///  and the step itself is not said to be in uninterruptible sleep when it is not.
/// Why:
///   A `git commit` that started a signing program is blocked by that program's call,
///  not by a call of its own,
///  and a line that names the step states a specific false fact about it
///  (finding 4 of the 2026-11-10 review of the held-step notice).
///  The step here is a live `sleep` and the held process is another real one.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // theKernelHolds(helper, 'ssh-keygen'); holdTheReap(); await wait(...); expect(text).toContain(`(process ${helper})`)
/// ```
#[test]
#[cfg(target_os = "linux")]
fn a_helper_held_below_the_step_is_the_process_the_line_names() {
    let _reap_window = monochromatic_starting_and_watching_programs::watching_a_started_program_until_it_stops_making_progress::wait_after_the_stop_saying_the_kernel_holds_it_control_window::take_the_window();
    let sink: SharedSink = SharedSink::default();
    let cadence: Cadence = Cadence {
        grace: Duration::from_millis(50),
        interval: Duration::from_millis(200),
    };
    let notice: NativeCommitNotice = NativeCommitNotice::start_within(NoticeStart {
        snapshot: None,
        commit_arguments: &words(&["-m", "x"]),
        cadence,
        ceiling: Duration::from_millis(300),
        sink: Box::new(sink.clone()),
    });
    // The step starts a helper of its own and prints its number, so the helper a control holds is really below the step:
    //  the look this control hands over names the helper and no other process.
    let mut command: std::process::Command = std::process::Command::new("sh");
    command
        .arg("-c")
        .arg("sleep 600 & echo $!; wait")
        .stdout(std::process::Stdio::piped());
    let mut step: std::process::Child =
        monochromatic_disposable_test_folders::folders_child_processes_and_sinks_a_test_throws_away::test_process_owner::spawn_owned(&mut command)
            .expect("a step with a helper");
    let helper_number: i32 = {
        use std::io::{
            BufRead,
            BufReader,
        };
        let printed = step.stdout.take().expect("the helper's number");
        let mut line: String = String::new();
        BufReader::new(printed)
            .read_line(&mut line)
            .expect("a number");
        line.trim().parse::<i32>().expect("a process number")
    };
    let step_number: i32 = number_of(&step);
    let held: ALookAControlStates = ALookAControlStates::holding(helper_number, "ssh-keygen");
    let words: TheWordsAControlWrites = TheWordsAControlWrites::of(
        "the line this control wrote, and the kernel has not released it",
        "a stall line this control never counts",
    );
    monochromatic_starting_and_watching_programs::watching_a_started_program_until_it_stops_making_progress::wait_after_the_stop_saying_the_kernel_holds_it_control_window::hold_the_reap();
    let release = std::thread::spawn(|| {
        std::thread::sleep(A_HOLD_BOUND);
        monochromatic_starting_and_watching_programs::watching_a_started_program_until_it_stops_making_progress::wait_after_the_stop_saying_the_kernel_holds_it_control_window::let_the_reap_go();
    });
    let said: String = says_while_the_wait_lasts(
        notice.lines_for_the_wait(),
        step,
        &|| {
            return sink.text();
        },
        &words,
        &held,
    );
    release.join().expect("the control's thread");
    let _facts = notice.finish();
    assert_eq!(
        words.the_held_process_it_was_told(),
        Some((helper_number, String::from("ssh-keygen"))),
        "the line was not built from the program the look found below the step: {said:?}"
    );
    assert_ne!(
        words
            .the_held_process_it_was_told()
            .map(|told| return told.0),
        Some(step_number),
        "the line named the step itself as the process the kernel holds, which the look never found: {said:?}"
    );
}

//endregion
