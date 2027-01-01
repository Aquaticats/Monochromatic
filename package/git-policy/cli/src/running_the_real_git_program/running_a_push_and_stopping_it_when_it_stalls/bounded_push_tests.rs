//! Controls for the deadline-bound push runner:
//!  real child processes that finish,
//! fail,
//! stall,
//! ignore the stop request or flood their output,
//!  and the limits derived from the environment.

use super::*;
/// The push that clears a stale reference lock before it runs,
/// which this module's own run no longer reaches.
use crate::starting_our_own_push_and_clearing_the_locks_before_it::clearing_locks_around_a_push::run_bounded_push;
use monochromatic_starting_and_watching_programs::the_process_tree_the_device_and_inode_of_an_open_file_and_the_sockets::process_tree::{
    TreeMember,
    member_of,
};
use crate::waits_logs_names_and_checksums_used_everywhere::how_long_the_program_waits_for_git_steps::how_long_a_push_may_show_nothing::DEFAULT_PUSH_DEADLINE;
use crate::waits_logs_names_and_checksums_used_everywhere::how_long_the_program_waits_for_git_steps::how_long_a_push_may_show_nothing::PUSH_DEADLINE_VARIABLE;
use crate::waits_logs_names_and_checksums_used_everywhere::how_long_the_program_waits_for_git_steps::how_long_a_push_may_show_nothing::push_deadline;
use crate::waits_logs_names_and_checksums_used_everywhere::how_long_the_program_waits_for_git_steps::how_long_a_push_may_show_nothing::strip_one_line_break;
use monochromatic_starting_and_watching_programs::watching_a_started_program_until_it_stops_making_progress::measuring_progress_of_a_program_and_what_it_started::Patience;
use crate::running_the_real_git_program::running_a_push_and_stopping_it_when_it_stalls::push_wait_until_done::MAX_PUSH_OUTPUT;
use crate::running_the_real_git_program::running_a_push_and_stopping_it_when_it_stalls::push_wait_until_done::WAIT_NOTE_PHRASE;
use monochromatic_starting_and_watching_programs::watching_a_started_program_until_it_stops_making_progress::stop_cause_and_words::PUSH_QUEUED_LINE;
use monochromatic_starting_and_watching_programs::watching_a_started_program_until_it_stops_making_progress::stop_cause_and_words::STOPPED_EXIT_CODE;
use monochromatic_starting_and_watching_programs::watching_a_started_program_until_it_stops_making_progress::stop_cause_and_words::StopReport;
use monochromatic_starting_and_watching_programs::watching_a_started_program_until_it_stops_making_progress::stop_cause_and_words::StopWindow;
use crate::running_the_real_git_program::running_a_push_and_stopping_it_when_it_stalls::stop_of_a_push_and_sweep_of_its_locks::grace_remains;
use crate::running_the_real_git_program::running_a_push_and_stopping_it_when_it_stalls::stop_of_a_push_and_sweep_of_its_locks::settle_locks;
use crate::running_the_real_git_program::running_a_push_and_stopping_it_when_it_stalls::stop_of_a_push_and_sweep_of_its_locks::sweep_after_exit;
use std::time::Instant;
// The flood look's own test reads the size rule, which the wait's module owns.
use crate::running_the_real_git_program::running_a_push_and_stopping_it_when_it_stalls::push_wait_until_done::is_flood;
use monochromatic_git_policy_test_fixtures::the_fixtures_a_git_policy_test_starts::git_fixtures_shared_by_the_controls::scratch_environment;
// The floor a connected stop is judged on, and the window a connected run is stopped by, which the wait line names.
use crate::running_the_real_git_program::running_a_push_and_stopping_it_when_it_stalls::push_minimum_rate::PUSH_MINIMUM_RATE_VARIABLE;
use monochromatic_starting_and_watching_programs::watching_a_started_program_until_it_stops_making_progress::stop_cause_and_words::PushStopWords;
use crate::waits_logs_names_and_checksums_used_everywhere::how_long_the_program_waits_for_git_steps::longest_waits::CONNECTED_PUSH_QUIET_WINDOW;

/// An environment holding the given pairs.
fn environment(pairs: &[(&str, &str)]) -> Vec<(OsString, OsString)> {
    let mut built: Vec<(OsString, OsString)> = Vec::new();
    for (name, value) in pairs {
        built.push((OsString::from(name), OsString::from(value)));
    }
    return built;
}

/// A shell command running `script`.
#[cfg(unix)]
fn shell(script: &str) -> Command {
    let mut command: Command = Command::new("sh");
    command.arg("-c").arg(script);
    return command;
}

/// The deadline is the default without the variable and the variable's whole seconds with it,
///  and the last of repeated entries wins.
#[test]
fn the_deadline_comes_from_the_variable_or_the_default() {
    assert_eq!(push_deadline(&[]), DEFAULT_PUSH_DEADLINE);
    // The default only has to bound the push: a zero default would stop every push at once.
    assert!(DEFAULT_PUSH_DEADLINE > Duration::ZERO);
    assert_eq!(
        push_deadline(&environment(&[(PUSH_DEADLINE_VARIABLE, "45")])),
        Duration::from_secs(45)
    );
    assert_eq!(
        push_deadline(&environment(&[(PUSH_DEADLINE_VARIABLE, " 7 ")])),
        Duration::from_secs(7)
    );
    assert_eq!(
        push_deadline(&environment(&[
            (PUSH_DEADLINE_VARIABLE, "10"),
            ("OTHER", "99"),
            (PUSH_DEADLINE_VARIABLE, "20"),
        ])),
        Duration::from_secs(20)
    );
}

/// A zero,
/// negative,
/// fractional,
/// empty or non-numeric value never means "no deadline".
#[test]
fn an_unusable_deadline_falls_back_to_the_default() {
    for value in ["0", "-5", "1.5", "", "soon", "10s"] {
        assert_eq!(
            push_deadline(&environment(&[(PUSH_DEADLINE_VARIABLE, value)])),
            DEFAULT_PUSH_DEADLINE,
            "{value:?}"
        );
    }
}

/// A value that is not valid text is unusable too.
#[cfg(unix)]
#[test]
fn a_non_text_deadline_falls_back_to_the_default() {
    use std::os::unix::ffi::OsStringExt;
    let pairs: Vec<(OsString, OsString)> = vec![(
        OsString::from(PUSH_DEADLINE_VARIABLE),
        OsString::from_vec(vec![0xff, 0xfe]),
    )];
    assert_eq!(push_deadline(&pairs), DEFAULT_PUSH_DEADLINE);
}

/// A run goes by the file name of its program and its first word that is not an option,
/// with the values of `-c` and `-C` skipped;
/// a program with no such word goes by its name alone.
#[test]
fn a_run_goes_by_its_program_and_its_first_subcommand() {
    let mut push: Command = Command::new("/nonexistent/bin/git");
    push.args([
        "-c",
        "core.example=1",
        "-C",
        "/nonexistent/repository",
        "--no-pager",
        "push",
        "origin",
        "main",
    ]);
    assert_eq!(command_label(&push), "git push");
    let mut upload: Command = Command::new("git-lfs");
    upload.args(["push", "--all", "origin"]);
    assert_eq!(command_label(&upload), "git-lfs push");
    let mut bare: Command = Command::new("git");
    bare.args(["--version"]);
    assert_eq!(command_label(&bare), "git");
}

/// Exactly one trailing line break goes,
/// of either kind.
#[test]
fn one_trailing_line_break_is_removed() {
    assert_eq!(strip_one_line_break("a\n"), "a");
    assert_eq!(strip_one_line_break("a\r\n"), "a");
    assert_eq!(strip_one_line_break("a\n\n"), "a\n");
    assert_eq!(strip_one_line_break("a"), "a");
    assert_eq!(strip_one_line_break("a\r"), "a\r");
    assert_eq!(strip_one_line_break(""), "");
}

/// A push that ends in time reports its exit code and both streams in the order written.
#[cfg(unix)]
#[test]
fn a_finished_push_keeps_the_interleaved_output_and_exit_code() {
    let attempt: PushAttempt = run_bounded_push(
        shell("echo one; echo two >&2; echo three; exit 3"),
        Patience::Fixed(Duration::from_secs(60)),
        Duration::from_secs(1),
        scratch_environment().as_slice(),
    )
    .expect("runs");
    assert_eq!(attempt.exit_code, 3);
    assert_eq!(attempt.output, "one\ntwo\nthree");
    let clean: PushAttempt = run_bounded_push(
        shell("echo remote: done"),
        Patience::Fixed(Duration::from_secs(60)),
        Duration::from_secs(1),
        scratch_environment().as_slice(),
    )
    .expect("runs");
    assert_eq!(clean.exit_code, 0);
    assert_eq!(clean.output, "remote: done");
}

/// What:
///  A push ended by a signal keeps the signal:
///  the attempt carries it and its code is `128 + N`,
///  which is what the push path prints for a run a signal ended,
///  and it is not mistaken for a stopped push.
/// Why:
///   `1` was the old answer to a status the process never chose,
///  and it is also a status Git chooses everywhere;
///  the words a person reads must say which of the two happened.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// expect(attempt.signal).toBe(9); expect(attempt.exitCode).toBe(128 + 9)
/// ```
#[cfg(unix)]
#[test]
fn a_push_ended_by_a_signal_keeps_the_signal() {
    let attempt: PushAttempt = run_bounded_push(
        shell("echo before; kill -9 $$"),
        Patience::Fixed(Duration::from_secs(60)),
        Duration::from_secs(1),
        scratch_environment().as_slice(),
    )
    .expect("runs");
    assert_eq!(attempt.signal, Some(9));
    assert_eq!(
        attempt.exit_code,
        i64::from(crate::running_the_real_git_program::running_a_git_command_reading_its_answers_and_naming_git_processes::starting_git_with_the_callers_arguments::SIGNAL_EXIT_BASE + 9)
    );
    assert_eq!(attempt.output, "before");
}

/// A stalled push is stopped at its deadline and becomes a failed attempt that says why,
///  keeping what it printed first.
#[cfg(unix)]
#[test]
fn a_stalled_push_is_stopped_at_its_deadline() {
    let deadline: Duration = Duration::from_millis(300);
    let started: Instant = Instant::now();
    let attempt: PushAttempt = run_bounded_push(
        shell("echo started; exec sleep 8"),
        Patience::Fixed(deadline),
        Duration::from_secs(10),
        scratch_environment().as_slice(),
    )
    .expect("runs");
    let elapsed: Duration = started.elapsed();
    assert!(elapsed >= deadline, "{elapsed:?}");
    assert!(elapsed < Duration::from_secs(20), "{elapsed:?}");
    assert_eq!(attempt.exit_code, STOPPED_EXIT_CODE);
    assert!(
        attempt.output.starts_with("started\n"),
        "{}",
        attempt.output
    );
    assert!(
        attempt.output.contains(
            format!(
                "did not finish within {} seconds and was stopped",
                deadline.as_secs()
            )
            .as_str()
        ),
        "{}",
        attempt.output
    );
    assert!(
        attempt.output.contains(PUSH_DEADLINE_VARIABLE),
        "{}",
        attempt.output
    );
}

/// A stalled push that printed nothing reports only the reason.
#[cfg(unix)]
#[test]
fn a_silent_stalled_push_reports_only_the_reason() {
    let attempt: PushAttempt = run_bounded_push(
        shell("exec sleep 8"),
        Patience::Fixed(Duration::from_millis(200)),
        Duration::from_secs(10),
        scratch_environment().as_slice(),
    )
    .expect("runs");
    assert_eq!(attempt.exit_code, STOPPED_EXIT_CODE);
    assert!(
        attempt
            .output
            .starts_with("monochromatic-git-policy-cli: git push did not finish"),
        "{}",
        attempt.output
    );
}

/// A push that ignores the stop request is killed once the grace passes.
#[cfg(unix)]
#[test]
fn a_push_that_ignores_the_stop_request_is_killed_after_the_grace() {
    let deadline: Duration = Duration::from_millis(200);
    let grace: Duration = Duration::from_millis(400);
    let started: Instant = Instant::now();
    let attempt: PushAttempt = run_bounded_push(
        shell("trap '' TERM; echo up; exec sleep 8"),
        Patience::Fixed(deadline),
        grace,
        scratch_environment().as_slice(),
    )
    .expect("runs");
    let elapsed: Duration = started.elapsed();
    // The claim is the lower bound: the stop request is asked, and the kill comes only once the grace it was given has passed.
    assert!(elapsed >= deadline + grace, "{elapsed:?}");
    // The ceiling is a liveness guard and not a claim about a host: nothing the child does after it stops answering the request
    //  is a sign of progress this control could read. Measured on this host at a load average of 47: the attempt took 0.66 s for
    //  a deadline and grace of 0.6 s, so the 20 s ceiling carries 30 times the figure it was measured at.
    assert!(elapsed < Duration::from_secs(20), "{elapsed:?}");
    assert_eq!(attempt.exit_code, STOPPED_EXIT_CODE);
    assert!(attempt.output.starts_with("up\n"), "{}", attempt.output);
}

/// A push that honors the stop request is asked first:
///  it sees the request and ends by itself before the grace is used up.
#[cfg(unix)]
#[test]
fn a_push_that_honors_the_stop_request_ends_within_the_grace() {
    let attempt: PushAttempt = run_bounded_push(
        shell("trap 'echo got-the-request; exit 0' TERM; echo up; while :; do sleep 0.05; done"),
        Patience::Fixed(Duration::from_millis(200)),
        Duration::from_secs(3),
        scratch_environment().as_slice(),
    )
    .expect("runs");
    assert_eq!(attempt.exit_code, STOPPED_EXIT_CODE);
    assert!(
        attempt.output.contains("got-the-request\n"),
        "{}",
        attempt.output
    );
}

/// The grace is over exactly when the time since the request reaches it.
#[test]
fn the_grace_is_over_at_its_length_exactly() {
    let grace: Duration = Duration::from_millis(400);
    assert!(grace_remains(Duration::from_millis(399), grace));
    assert!(!grace_remains(grace, grace));
    assert!(!grace_remains(Duration::from_millis(401), grace));
}

/// An output is a flood only when it is larger than the cap it was given,
/// so a caller that reads a larger answer gets it.
#[test]
fn an_output_is_a_flood_only_past_the_cap() {
    assert!(!is_flood(MAX_PUSH_OUTPUT - 1, MAX_PUSH_OUTPUT));
    assert!(!is_flood(MAX_PUSH_OUTPUT, MAX_PUSH_OUTPUT));
    assert!(is_flood(MAX_PUSH_OUTPUT + 1, MAX_PUSH_OUTPUT));
    let larger: u64 = MAX_PUSH_OUTPUT * 4;
    assert!(
        !is_flood(MAX_PUSH_OUTPUT + 1, larger),
        "a ceiling the caller raised is the one that stops the output"
    );
    assert!(is_flood(larger + 1, larger));
}

/// A push that floods its output is stopped,
///  and only the capped part is kept.
#[cfg(unix)]
#[test]
fn a_flooding_push_is_stopped_and_its_output_capped() {
    // The producer writes twice the cap, so the case holds for any cap the constant takes.
    let flood: String = format!("head -c {} /dev/zero; exec sleep 8", MAX_PUSH_OUTPUT * 2);
    let attempt: PushAttempt = run_bounded_push(
        shell(flood.as_str()),
        Patience::Fixed(Duration::from_secs(60)),
        Duration::from_secs(10),
        scratch_environment().as_slice(),
    )
    .expect("runs");
    assert_eq!(attempt.exit_code, STOPPED_EXIT_CODE);
    assert!(
        attempt.output.contains(
            "bytes of output and was stopped. Hint: if a hook or the remote prints this much"
        ),
        "{}",
        &attempt.output[attempt.output.len().saturating_sub(120)..]
    );
    assert!(
        attempt.output.len() < 2 * MAX_PUSH_OUTPUT as usize,
        "{}",
        attempt.output.len()
    );
}

/// A program that cannot start is a start failure,
/// not a push result.
#[test]
fn a_program_that_cannot_start_is_a_start_failure() {
    let failure: SingleFlightError = run_bounded_push(
        Command::new("/nonexistent/cli-git-push-fixture"),
        Patience::Fixed(Duration::from_secs(5)),
        Duration::from_secs(1),
        scratch_environment().as_slice(),
    )
    .expect_err("no such program");
    assert!(matches!(failure, SingleFlightError::Start(_)), "{failure}");
}

/// A child the kernel releases only after the push was reported is swept on a thread of its own when it ends,
/// and the lock it left stays,
/// because the pid file beside it names a number and neither that number nor the birth order of the two files proves
/// whose writer made it
/// (cross-vendor review of 2026-11-09,
/// finding 3;
/// `Proof::PidGone` is removed).
/// What replaced the removal is the notice:
/// the sweep names the lock,
/// its size and age,
/// and the `rm --` command that clears it with its pid file,
/// and the next push that meets it prints that line before Git refuses.
#[cfg(unix)]
#[test]
fn a_child_released_late_is_swept_and_its_lock_stays_named() {
    let root: std::path::PathBuf =
        monochromatic_git_policy_test_fixtures::the_fixtures_a_git_policy_test_starts::git_fixtures_shared_by_the_controls::fixture("sweep-after-exit");
    let heads: std::path::PathBuf = root.join(".git").join("refs").join("heads");
    std::fs::create_dir_all(heads.as_path()).expect("ref directory");
    let lock: std::path::PathBuf = heads.join("late.lock");
    // The child takes its lock and writes the pid file Git writes beside it, then keeps running as the same process.
    let mut command: Command = shell(": > \"$LOCK\"; echo \"pid $$\" > \"$PIDFILE\"; exec sleep 1");
    command
        .current_dir(root.as_path())
        .env("LOCK", lock.as_os_str())
        .env("PIDFILE", heads.join("late~pid.lock").as_os_str());
    let locks: LockLedger = LockLedger::before_start(&command)
        .with_judge(crate::running_the_real_git_program::clearing_leftover_reference_locks::stale_ref_lock_killed_git::judge());
    let child: Child =
        monochromatic_disposable_test_folders::folders_child_processes_and_sinks_a_test_throws_away::test_process_owner::spawn_owned(&mut command).expect("start the child");
    let member: TreeMember =
        member_of(i32::try_from(child.id()).expect("pid")).expect("a running child");
    let sweeper = sweep_after_exit(child, vec![member], locks).expect("the sweeping task starts");
    monochromatic_parallel_work_within_a_budget::running_independent_jobs_side_by_side::lazy_runtime::run_on_runtime(sweeper)
        .expect("the runtime runs the wait")
        .expect("the sweeping task ends");
    assert!(
        lock.exists(),
        "the lock the child left stays: no number in a pid file proves its writer gone"
    );
    assert!(
        heads.join("late~pid.lock").exists(),
        "its pid file stays with it, so the pre-removal words can quote it"
    );
    // The judgement that this sweep ran is the one the earlier rounds pinned; here the outcome is what the person meets:
    // the lock is still on disk, and the notice of the next command names it with the command that clears it.
    let git_dir: std::path::PathBuf = root.join(".git");
    let judged = crate::running_the_real_git_program::clearing_leftover_reference_locks::clearing_all_stale_reference_locks::clear_stale_ref_locks(
        std::slice::from_ref(&git_dir),
        &crate::running_the_real_git_program::clearing_leftover_reference_locks::stale_ref_lock_killed_git::judge(),
    );
    assert!(
        judged.notice().contains("rm -- ") && judged.notice().contains("late.lock"),
        "the notice names the file and the command: {}",
        judged.notice()
    );
    monochromatic_disposable_test_folders::folders_child_processes_and_sinks_a_test_throws_away::disposable_test_folders::remove(root.as_path());
}

/// How long the control below holds its own thread before it settles the locks,
/// far longer than the grace it gives:
/// a member that
///  lived for a fixed time would have ended by then (the gate of the branch merged with main at `944bdd30b5` read 81.9 s for a control
///  that needs a few milliseconds,
/// and its one-second member had ended),
/// so the member lives until the control lets go of its input.
const HELD_UP_TEST_THREAD: Duration = Duration::from_millis(1500);

/// The longest a control here waits for its own child to end.
/// Why:
///  Every child here is this control's own:
///  a `true` that ends at once,
///  a `sleep`,
///  and a `cat` whose input the control closes.
///  Its ending is therefore the control's wait and not a promise of the code:
///  six times `STOP_GRACE`,
///  the grace a stopped child is given before it is killed (`push/child_watch_clock_marks_and_stopping.rs`),
///  because a child the kernel holds is reaped inside that grace,
///  and a control's wait is a multiple of the bound the code owes.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const SWEEP_CONTROL_CHILD_DEADLINE = STOP_GRACE.multipliedBy(6);
/// ```
const SWEEP_CONTROL_CHILD_DEADLINE: Duration = Duration::from_secs(
    monochromatic_starting_and_watching_programs::watching_a_started_program_until_it_stops_making_progress::watch_clock_marks_and_stopping::STOP_GRACE.as_secs() * 6,
);

/// A tree that has not ended when the grace is over is not swept then,
/// which would leave its lock and never try again:
/// the sweep waits for it on a thread of its own,
/// runs once it has ended,
/// and leaves the lock it left,
/// because the pid file beside it proves nothing about its writer
/// (cross-vendor review of 2026-11-09,
/// finding 3;
/// `Proof::PidGone` is removed).
/// What replaced the removal is the notice that names the lock and the command that clears it.
#[cfg(unix)]
#[test]
fn a_tree_still_running_after_the_grace_is_swept_when_it_ends_and_its_lock_stays() {
    let root: std::path::PathBuf =
        monochromatic_git_policy_test_fixtures::the_fixtures_a_git_policy_test_starts::git_fixtures_shared_by_the_controls::fixture("sweep-lingering-member");
    let heads: std::path::PathBuf = root.join(".git").join("refs").join("heads");
    std::fs::create_dir_all(heads.as_path()).expect("ref directory");
    let lock: std::path::PathBuf = heads.join("lingering.lock");
    let mut command: Command = Command::new("true");
    command.current_dir(root.as_path());
    let locks: LockLedger = LockLedger::before_start(&command)
        .with_judge(crate::running_the_real_git_program::clearing_leftover_reference_locks::stale_ref_lock_killed_git::judge());
    // What: `test_process_owner::spawn_owned` starts the process in a group of its own and hands it to the test
    //       thread's fixtures, and the child is bound without `mut` because the bounded wait below takes it by value.
    // Why: `wait_within` owns the child, so nothing here changes it after the start.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const ended = spawnOwned(command);
    // ```
    let ended: Child = monochromatic_disposable_test_folders::folders_child_processes_and_sinks_a_test_throws_away::test_process_owner::spawn_owned(&mut command)
        .expect("start the collected child");
    // `cat` lives until its input is closed, which the control does when it wants the member to end.
    let mut lingering: Child = monochromatic_disposable_test_folders::folders_child_processes_and_sinks_a_test_throws_away::test_process_owner::spawn_owned(
        Command::new("cat")
            .stdin(std::process::Stdio::piped())
            .stdout(std::process::Stdio::null()),
    )
    .expect("start the member");
    let member: TreeMember =
        member_of(i32::try_from(lingering.id()).expect("pid")).expect("a running member");
    std::fs::write(lock.as_path(), "").expect("an empty lock the tree left");
    std::fs::write(
        heads.join("lingering~pid.lock"),
        format!("pid {}\n", member.pid),
    )
    .expect("the pid file of the member");
    // What: `wait_within` reaps the child on this thread, and at its bound it kills the child and names the program it
    //       left running.
    // Why: `Child::wait` waits with no end, and a child the kernel held would hold the whole run.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const collected = waitWithin(ended, SWEEP_CONTROL_CHILD_DEADLINE);
    // ```
    monochromatic_starting_and_watching_programs::holding_a_child_waiting_for_it_and_reading_an_open_file_through_it::child_waited_for_within_a_ceiling::wait_within(
        ended,
        SWEEP_CONTROL_CHILD_DEADLINE,
    )
    .expect("the child is collected");
    std::thread::sleep(HELD_UP_TEST_THREAD);
    let started = monochromatic_parallel_work_within_a_budget::running_independent_jobs_side_by_side::lazy_runtime::run_on_runtime(settle_locks(
        None,
        vec![member],
        locks,
        Duration::from_millis(100),
    ))
    .expect("the runtime runs the settling");
    assert!(lock.exists(), "a tree that still runs is not swept");
    let sweeper = started.expect("the sweep waits for the tree in a task of its own");
    drop(lingering.stdin.take());
    // What: `wait_within` reaps the member on this thread, and at its bound it kills the member and names the program it
    //       left running.
    // Why: `Child::wait` waits with no end, and a member the kernel held would hold the whole run.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const memberEnding = waitWithin(lingering, SWEEP_CONTROL_CHILD_DEADLINE);
    // ```
    monochromatic_starting_and_watching_programs::holding_a_child_waiting_for_it_and_reading_an_open_file_through_it::child_waited_for_within_a_ceiling::wait_within(
        lingering,
        SWEEP_CONTROL_CHILD_DEADLINE,
    )
    .expect("the member ends");
    monochromatic_parallel_work_within_a_budget::running_independent_jobs_side_by_side::lazy_runtime::run_on_runtime(sweeper)
        .expect("the runtime runs the wait")
        .expect("the sweeping task ends");
    assert!(
        lock.exists(),
        "the sweep ran once the tree ended and left the lock: no number in a pid file proves its writer gone"
    );
    assert!(
        heads.join("lingering~pid.lock").exists(),
        "its pid file stays with it"
    );
    let git_dir: std::path::PathBuf = root.join(".git");
    let judged = crate::running_the_real_git_program::clearing_leftover_reference_locks::clearing_all_stale_reference_locks::clear_stale_ref_locks(
        std::slice::from_ref(&git_dir),
        &crate::running_the_real_git_program::clearing_leftover_reference_locks::stale_ref_lock_killed_git::judge(),
    );
    assert!(
        judged.notice().contains("rm -- ") && judged.notice().contains("lingering.lock"),
        "the notice names the file and the command: {}",
        judged.notice()
    );
    monochromatic_disposable_test_folders::folders_child_processes_and_sinks_a_test_throws_away::disposable_test_folders::remove(root.as_path());
}

/// What:
///  A push that keeps printing past the cap while it still runs is stopped by the flood look,
///  and the attempt is the stop the wait already explains.
/// Why:
///   Without this stop a hook that prints without end keeps the push alive for ever;
///  the child stays alive after writing past the cap,
///  so the look is the ending this control is about and no timing of one look against one process decides it.
#[cfg(unix)]
#[test]
fn a_push_that_keeps_printing_past_the_cap_is_stopped_by_the_flood_look() {
    let attempt: PushAttempt = run_bounded_push_once(
        shell("head -c 4194305 /dev/zero; exec sleep 30"),
        Patience::Progress {
            stall: Duration::from_secs(60),
            connected: Duration::ZERO,
        },
        Duration::from_secs(1),
        monochromatic_git_policy_test_fixtures::the_fixtures_a_git_policy_test_starts::git_fixtures_shared_by_the_controls::scratch_environment().as_slice(),
    )
    .expect("a push attempt");
    assert_eq!(
        attempt.exit_code, STOPPED_EXIT_CODE,
        "the flood look stopped it: {}",
        attempt.output
    );
    assert!(
        attempt.output.contains("wrote more than"),
        "the stopped push says why: {}",
        attempt.output
    );
    assert!(
        !attempt.output.contains("only the whole lines that fit"),
        "a stopped push is not given an ended run's words: {}",
        attempt.output
    );
}

/// What:
///  A push that ended while its output was past the cap keeps its own status,
/// and the attempt says that only the head of its output is kept.
/// Why:
///   The output is the log a person reads,
/// not Git's answer,
/// so an attempt that ended is not turned into a stopped push;
/// but the text kept is the head of what was printed,
/// and passing that for all of it is the silence the query caller had.
///  The read and the attempt are driven from a prepared file,
///  because which of the two endings a write of just over the cap gets is the timing of one look against one process;
///  the stop itself is controlled by `a_push_that_keeps_printing_past_the_cap_is_stopped_by_the_flood_look`,
///  and the whole lines the read keeps by `a_capped_output_keeps_whole_lines_and_says_it_was_cut`.
#[test]
fn an_ended_push_over_the_cap_keeps_its_status_and_says_its_output_was_cut() {
    use std::os::unix::process::ExitStatusExt;
    let root: std::path::PathBuf =
        monochromatic_git_policy_test_fixtures::the_fixtures_a_git_policy_test_starts::git_fixtures_shared_by_the_controls::fixture("bounded-push-ended-over-cap");
    let path: std::path::PathBuf = root.join("output.txt");
    let cap: usize = usize::try_from(MAX_PUSH_OUTPUT).expect("a cap");
    let line: String = format!("{}\n", "x".repeat(4095));
    let mut text: String = line.repeat(cap / 4096 + 1);
    text.push_str("the line the cap ends inside\n");
    std::fs::write(path.as_path(), text.as_bytes()).expect("output file");
    let mut file: std::fs::File = std::fs::File::open(path.as_path()).expect("open");
    let (captured, cut): (String, bool) = read_output(&mut file).expect("read");
    assert!(cut, "the read says the output was longer than the cap");
    // Two real endings: a program that exited by itself, and one a signal ended.
    let exited: PushAttempt = ended_attempt(
        std::process::ExitStatus::from_raw(0),
        kept_output_text(captured.as_str(), cut, "git push"),
    );
    assert_eq!(
        exited.exit_code, 0,
        "the push's own status is kept: {}",
        exited.output
    );
    assert_eq!(exited.signal, None, "nothing claims a signal ended it");
    assert!(exited.output.ends_with("the run itself was not stopped. Hint: if a hook or the remote prints this much, read the hook's own output by running it directly."), "the attempt says its output was cut: {}", exited.output);
    assert!(
        !exited.output.contains("the line the cap ends inside"),
        "the line the cap ends inside is dropped whole: {}",
        exited.output
    );
    let signalled: PushAttempt = ended_attempt(
        std::process::ExitStatus::from_raw(9),
        kept_output_text(captured.as_str(), cut, "git push"),
    );
    assert_eq!(
        signalled.signal,
        Some(9),
        "a push a signal ended keeps the signal beside the code"
    );
    assert_eq!(
        signalled.exit_code,
        i64::from(crate::running_the_real_git_program::running_a_git_command_reading_its_answers_and_naming_git_processes::starting_git_with_the_callers_arguments::SIGNAL_EXIT_BASE + 9),
        "and the code is 128 + N"
    );
    // A run the flood look stopped is not given the ended run's words.
    assert!(
        !kept_output_text(captured.as_str(), false, "git push")
            .contains("only the whole lines that fit"),
        "a stop keeps the stop's own words"
    );
    monochromatic_disposable_test_folders::folders_child_processes_and_sinks_a_test_throws_away::disposable_test_folders::remove(root.as_path());
}

//region The words of a stop name the window that fired

/// What:
///  The line that says a connected run is waiting names the window that will end it.
/// Why:
///   A run whose connection stays open is stopped at the connected window,
///  so a line that says no time limit applies promises a wait the wrapper does not keep.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// expect(waitLine(label, report)).toContain(`${CONNECTED_PUSH_QUIET_WINDOW}s is stopped as a stall`)
/// ```
#[test]
fn the_wait_line_names_the_connected_window_that_ends_the_wait() {
    let report = WaitReport {
        silent: CONNECTED_PUSH_QUIET_WINDOW,
        elapsed: CONNECTED_PUSH_QUIET_WINDOW * 2,
        window: CONNECTED_PUSH_QUIET_WINDOW,
    };
    let line: String = wait_line("git push", &report);
    assert!(
        line.contains(WAIT_NOTE_PHRASE),
        "the line names the wait: {line}"
    );
    assert!(
        !line.contains("no time limit"),
        "no promise of an unbounded wait: {line}"
    );
    assert!(
        line.contains(&format!(
            "{} seconds is stopped as a stall",
            CONNECTED_PUSH_QUIET_WINDOW.as_secs()
        )),
        "the connected window that ends it is named: {line}"
    );
    assert!(
        line.contains("the connection to the remote is open"),
        "the line says what the connection is to: {line}"
    );
}

/// What:
///  A stop's line begins with the word the caller stated for the program,
///  and a word that is not this program's is used as it stands.
/// Why:
///  The prefix is the program's,
///  so it arrives in `PushStopWords` since this round,
///  and a control that states another word is what shows the field is read.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// expect(stalledReason({ ...words, messagePrefix: 'another-program' }, report).startsWith('another-program: git push')).toBe(true)
/// ```
#[test]
fn a_stop_line_begins_with_the_word_the_caller_stated() {
    let stopped: String = stalled_reason(
        &PushStopWords {
            label: "git push",
            named: None,
            advice: extend_clause().as_str(),
            stall_variable: PUSH_DEADLINE_VARIABLE,
            minimum_rate_variable: PUSH_MINIMUM_RATE_VARIABLE,
            message_prefix: "another-program",
        },
        &StopReport {
            window: StopWindow::Stall,
            limit: Duration::from_secs(30),
            moved: 0,
            elapsed: Duration::from_secs(31),
            carried: 0,
            minimum: 0,
        },
    );
    assert!(
        stopped.starts_with("another-program: git push "),
        "the line begins with the caller's word: {stopped}"
    );
    assert!(
        !stopped.contains("monochromatic-git-policy-cli"),
        "no line of a library names the program it was not given: {stopped}"
    );
}

/// What:
///  A stop by the connected window names that window and does not offer the stall setting;
/// a stop by the stall window keeps the setting as its remedy.
/// Why:
///   `CLI_GIT_PUSH_DEADLINE_SECONDS` sets the stall window only,
///  so offering it after a connected stop sends its reader to a limit that cannot move.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// expect(connected).not.toContain('to allow longer'); expect(stalled).toContain('to allow longer');
/// ```
#[test]
fn a_connected_stop_says_its_window_is_fixed_and_a_stall_stop_offers_the_setting() {
    let window: Duration = CONNECTED_PUSH_QUIET_WINDOW;
    let connected: String = stalled_reason(
        &PushStopWords {
            label: "git push",
            named: None,
            advice: extend_clause().as_str(),
            stall_variable: PUSH_DEADLINE_VARIABLE,
            minimum_rate_variable: PUSH_MINIMUM_RATE_VARIABLE,
            message_prefix: "monochromatic-git-policy-cli",
        },
        &StopReport {
            window: StopWindow::Connected,
            limit: window,
            moved: 12,
            elapsed: window,
            carried: 0,
            minimum: 0,
        },
    );
    assert!(
        connected.contains("limit=connected"),
        "the window that fired is named: {connected}"
    );
    assert!(
        connected.contains(&format!(
            "{PUSH_DEADLINE_VARIABLE} does not change this window"
        )),
        "the setting is named as one that does not move this window: {connected}"
    );
    assert!(
        !connected.contains("to allow longer"),
        "no remedy that cannot work is offered: {connected}"
    );
    assert!(
        connected.contains(PUSH_QUEUED_LINE),
        "the retry that does settle it is named: {connected}"
    );
    assert!(
        connected.contains("held its connection to the remote open"),
        "a stop that knew no server says the remote: {connected}"
    );
    let named: String = stalled_reason(
        &PushStopWords {
            label: "git push",
            named: Some("127.0.0.1:8080"),
            advice: extend_clause().as_str(),
            stall_variable: PUSH_DEADLINE_VARIABLE,
            minimum_rate_variable: PUSH_MINIMUM_RATE_VARIABLE,
            message_prefix: "monochromatic-git-policy-cli",
        },
        &StopReport {
            window: StopWindow::Connected,
            limit: window,
            moved: 12,
            elapsed: window,
            carried: 0,
            minimum: 0,
        },
    );
    // The run that held the connection is the one the stop names, so an upload is not reported as a plain push.
    let upload: String = stalled_reason(
        &PushStopWords {
            label: "git-lfs push",
            named: None,
            advice: extend_clause().as_str(),
            stall_variable: PUSH_DEADLINE_VARIABLE,
            minimum_rate_variable: PUSH_MINIMUM_RATE_VARIABLE,
            message_prefix: "monochromatic-git-policy-cli",
        },
        &StopReport {
            window: StopWindow::Connected,
            limit: window,
            moved: 12,
            elapsed: window,
            carried: 0,
            minimum: 0,
        },
    );
    assert!(
        upload.contains("git-lfs push held its connection"),
        "the stop names the run that held the connection: {upload}"
    );
    assert!(
        !upload.contains("git push held its connection"),
        "the stop does not pass an upload for a push: {upload}"
    );
    assert!(
        named.contains("held its connection to the server `127.0.0.1:8080` open"),
        "a stop names the server the run waited for: {named}"
    );
    let stalled: String = stalled_reason(
        &PushStopWords {
            label: "git push",
            named: None,
            advice: extend_clause().as_str(),
            stall_variable: PUSH_DEADLINE_VARIABLE,
            minimum_rate_variable: PUSH_MINIMUM_RATE_VARIABLE,
            message_prefix: "monochromatic-git-policy-cli",
        },
        &StopReport {
            window: StopWindow::Stall,
            limit: window,
            moved: 12,
            elapsed: window,
            carried: 0,
            minimum: 0,
        },
    );
    assert!(
        stalled.contains("limit=stall"),
        "the window that fired is named: {stalled}"
    );
    assert!(
        stalled.contains("to allow longer"),
        "the setting that moves this window is offered: {stalled}"
    );
}

/// What:
///  A connected stop in which the connection did carry bytes says how many,
///  against the floor they were judged on,
///  and names the floor as the setting that lets a slower line through.
/// Why:
///   A keepalive keeps a connection alive and a trickle moves a byte now and then;
/// a stop that said "nothing moving" there would be untrue,
/// and a person on a line below the floor needs the variable that moves it,
///  not the window that is fixed.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const line = stalledReason('git push', { window: 'connected', carried: 150, minimum: 1024, limit: 150s });
/// expect(line).toContain('carried_bytes=150'); expect(line).toContain(PUSH_MINIMUM_RATE_VARIABLE);
/// ```
#[test]
fn a_connected_stop_that_carried_bytes_names_them_and_the_floor_that_judged_them() {
    let window: Duration = CONNECTED_PUSH_QUIET_WINDOW;
    let trickled: String = stalled_reason(
        &PushStopWords {
            label: "git push",
            named: None,
            advice: extend_clause().as_str(),
            stall_variable: PUSH_DEADLINE_VARIABLE,
            minimum_rate_variable: PUSH_MINIMUM_RATE_VARIABLE,
            message_prefix: "monochromatic-git-policy-cli",
        },
        &StopReport {
            window: StopWindow::Connected,
            limit: window,
            moved: 900,
            elapsed: window,
            carried: 150,
            minimum: 1024,
        },
    );
    assert!(
        trickled.contains("carried_bytes=150"),
        "the bytes carried are named: {trickled}"
    );
    assert!(
        trickled.contains("minimum_bytes_per_window=1024"),
        "the floor is named: {trickled}"
    );
    assert!(
        trickled.contains("keepalive"),
        "a keepalive is named as that kind of traffic: {trickled}"
    );
    assert!(
        !trickled.contains("with nothing moving"),
        "the line does not say nothing moved where bytes did: {trickled}"
    );
    assert!(
        trickled.contains(PUSH_MINIMUM_RATE_VARIABLE),
        "the setting that lets a slower line through is named: {trickled}"
    );
    let silent: String = stalled_reason(
        &PushStopWords {
            label: "git push",
            named: None,
            advice: extend_clause().as_str(),
            stall_variable: PUSH_DEADLINE_VARIABLE,
            minimum_rate_variable: PUSH_MINIMUM_RATE_VARIABLE,
            message_prefix: "monochromatic-git-policy-cli",
        },
        &StopReport {
            window: StopWindow::Connected,
            limit: window,
            moved: 900,
            elapsed: window,
            carried: 0,
            minimum: 1024,
        },
    );
    assert!(
        silent.contains("with nothing moving"),
        "a connection that carried nothing says so: {silent}"
    );
    assert!(
        !silent.contains(PUSH_MINIMUM_RATE_VARIABLE),
        "a server that sent nothing has no line speed to lower, and the floor is the only bound there is: {silent}"
    );
}

//endregion

/// What:
///  The words of a wait carry no program name of their own,
///  and the line that goes into an attempt's output names the program once.
/// Why:
///  A wait is logged through a line that already names this program,
///  and the same words are appended to the attempt's output;
///  a line that carried the name itself printed it twice in the service's log
///  (`[monochromatic-git-policy-cli] [monochromatic-git-policy-cli] monochromatic-git-policy-cli: ...`).
///
/// In TS you'd write (pseudocode):
/// ```ts
/// expect(waitLineWords('git push', report)).not.toContain('monochromatic-git-policy-cli')
/// ```
#[test]
fn the_words_of_a_wait_name_the_program_once() {
    let report = WaitReport {
        silent: CONNECTED_PUSH_QUIET_WINDOW,
        elapsed: CONNECTED_PUSH_QUIET_WINDOW * 2,
        window: CONNECTED_PUSH_QUIET_WINDOW,
    };
    let words: String = wait_line_words("git push", &report);
    assert!(
        !words.contains("monochromatic-git-policy-cli"),
        "the words carry no program name: {words}"
    );
    let line: String = wait_line("git push", &report);
    assert_eq!(
        line.matches("monochromatic-git-policy-cli").count(),
        1,
        "the line names the program once: {line}"
    );
    // The diagnostic names this program once in its own prefix and tags the wait itself, so no name is printed twice in a row.
    let diagnostic: String = crate::waits_logs_names_and_checksums_used_everywhere::lines_printed_for_the_person::the_words_of_a_diagnostic_line_and_the_lines_this_thread_wrote::diagnostic_line(
        "warn",
        "2026-11-19T00:00:00.000Z",
        "monochromatic-git-policy-cli",
        "wait_with_clock",
        &words,
    );
    assert_eq!(
        diagnostic.matches("monochromatic-git-policy-cli").count(),
        1,
        "the diagnostic names the program once: {diagnostic}"
    );
    assert!(
        diagnostic.contains("[wait_with_clock]"),
        "the wait itself is the tag: {diagnostic}"
    );
    assert!(
        line.ends_with(words.as_str()),
        "the line is the words with the name in front: {line}"
    );
}

/// What:
///  The output a bounded run printed past the cap is kept as whole lines only,
///  and the read says it was cut,
///  whatever the size the wait last looked at.
/// Why:
///  A cap applied to the raw bytes cut a URL in half,
///  and half a URL hides no secret;
///  the flag must come from the read,
///  because a run that ends between two looks is read after its size was last checked.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const { text, cut } = readOutput(file); expect(text).not.toContain('planted'); expect(cut).toBe(true)
/// ```
#[test]
fn a_capped_output_keeps_whole_lines_and_says_it_was_cut() {
    let root = monochromatic_git_policy_test_fixtures::the_fixtures_a_git_policy_test_starts::git_fixtures_shared_by_the_controls::fixture("bounded-push-capped-output");
    let path: std::path::PathBuf = root.join("output.txt");
    let secret: &str = "plantedsecretpassword";
    let url: String = format!("https://user:{secret}@lfs.example.invalid/objects/batch");
    // One line, then a line longer than the cap whose end is the URL: a cap applied to the raw bytes would cut the URL
    //  open in front of its `@`, and a userinfo the mask cannot see keeps the front of the password.
    let cap: usize = usize::try_from(MAX_PUSH_OUTPUT).expect("a cap");
    let filler: String = "x".repeat(cap);
    let text: String = format!("first line\n{filler}{url}\n");
    std::fs::write(&path, text.as_bytes()).expect("output file");
    let mut file: std::fs::File = std::fs::File::open(path.as_path()).expect("open");
    let (shown, cut): (String, bool) = read_output(&mut file).expect("read");
    assert!(cut, "the read says the output was longer than the cap");
    assert_eq!(
        shown, "first line\n",
        "only the whole line before the cut is kept"
    );
    assert!(
        !shown.contains("planted"),
        "no part of the password survives: {shown}"
    );
    monochromatic_disposable_test_folders::folders_child_processes_and_sinks_a_test_throws_away::disposable_test_folders::remove(root.as_path());
}
