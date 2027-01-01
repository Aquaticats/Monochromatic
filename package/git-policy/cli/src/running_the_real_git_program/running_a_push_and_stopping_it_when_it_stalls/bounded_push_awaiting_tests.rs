//! Controls that the waits of a push and of a query are awaited on the runtime and hold no thread:
//!  a task beside the wait keeps running while the child runs and while a stop ends it.

use super::*;
use monochromatic_starting_and_watching_programs::watching_a_started_program_until_it_stops_making_progress::measuring_progress_of_a_program_and_what_it_started::Patience;
use monochromatic_starting_and_watching_programs::watching_a_started_program_until_it_stops_making_progress::stop_cause_and_words::PUSH_QUEUED_LINE;
use monochromatic_starting_and_watching_programs::watching_a_started_program_until_it_stops_making_progress::stop_cause_and_words::STOPPED_EXIT_CODE;
use crate::running_the_real_git_program::running_a_push_and_stopping_it_when_it_stalls::stop_of_a_push_and_sweep_of_its_locks::stop_push;
use monochromatic_git_policy_test_fixtures::the_fixtures_a_git_policy_test_starts::git_fixtures_shared_by_the_controls::scratch_environment;
use monochromatic_disposable_test_folders::folders_child_processes_and_sinks_a_test_throws_away::ticker_beside_a_wait::with_a_ticker_beside;

/// A shell command running `script`.
#[cfg(unix)]
fn shell(script: &str) -> Command {
    let mut command: Command = Command::new("sh");
    command.arg("-c").arg(script);
    return command;
}

/// The service's stop,
/// told through the shutdown,
/// after `delay`:
/// the handler's record,
/// its wake,
/// and the shutdown task that tells the waiters,
/// run to the end.
/// Each caller runs it inside the child of its own,
/// so the stop it records is that child's alone.
#[cfg(unix)]
async fn the_stop_told_after(
    delay: Duration
) -> monochromatic_starting_and_watching_programs::watching_a_started_program_until_it_stops_making_progress::stop_of_the_service_noticed_by_its_children::Settled{
    use monochromatic_starting_and_watching_programs::watching_a_started_program_until_it_stops_making_progress::stop_of_the_service_noticed_by_its_children::{
        record_from_a_signal_handler,
        tell_the_stop_and_wait_for_the_work,
        wake_the_shutdown_from_a_signal_handler,
    };
    tokio::time::sleep(delay).await;
    assert!(record_from_a_signal_handler(libc::SIGTERM));
    assert!(wake_the_shutdown_from_a_signal_handler());
    return tell_the_stop_and_wait_for_the_work(Duration::from_secs(60)).await;
}

/// The wait for a push that runs for a while is the runtime's:
/// a task beside it runs while the push does.
#[cfg(unix)]
#[test]
fn the_wait_for_a_running_push_lets_other_tasks_run() {
    let (attempt, ticks): (Result<PushAttempt, SingleFlightError>, u32) =
        with_a_ticker_beside(run_bounded_push_awaiting(
            shell("sleep 0.3; echo done"),
            Patience::Fixed(Duration::from_secs(60)),
            Duration::from_secs(1),
            scratch_environment().as_slice(),
        ));
    let finished: PushAttempt = attempt.expect("runs");
    assert_eq!(finished.exit_code, 0);
    assert_eq!(finished.output, "done");
    assert!(
        ticks > 0,
        "the wait for the push held the thread: the task beside it never ran"
    );
}

/// The stop of a push that ignores the request is the runtime's too:
/// a task beside it runs through the grace,
/// the kill and the collection.
/// The stop is run alone,
/// so that ticks from the wait before it cannot stand for ticks of the stop.
#[cfg(unix)]
#[test]
fn the_stop_of_a_push_that_ignores_the_request_lets_other_tasks_run() {
    use std::io::BufRead;
    let mut command: Command = shell("trap '' TERM; echo ready; exec sleep 30");
    command.stdout(Stdio::piped());
    let locks: LockLedger = LockLedger::before_start(&command);
    let mut started: Child =
        monochromatic_disposable_test_folders::folders_child_processes_and_sinks_a_test_throws_away::test_process_owner::spawn_owned(&mut command).expect("start the push");
    // The request is sent only once the shell ignores it, so the stop has the whole grace to wait through.
    let mut ready: String = String::new();
    std::io::BufReader::new(started.stdout.take().expect("the piped output"))
        .read_line(&mut ready)
        .expect("the ready line");
    assert_eq!(ready, "ready\n");
    let ((), ticks): ((), u32) = with_a_ticker_beside(async move {
        stop_push(adopt(started), Duration::from_millis(300), locks).await;
    });
    assert!(
        ticks > 0,
        "the stop of the push held the thread: the task beside it never ran"
    );
}

/// The wait for a query is the runtime's:
/// a task beside it runs while the query does.
#[cfg(unix)]
#[test]
fn the_wait_for_a_running_query_lets_other_tasks_run() {
    let (output, ticks): (
        Result<crate::running_the_real_git_program::running_a_push_and_stopping_it_when_it_stalls::bounded_query_run_of_one_command::QueryOutput, SingleFlightError>,
        u32,
    ) = with_a_ticker_beside(crate::running_the_real_git_program::running_a_push_and_stopping_it_when_it_stalls::bounded_query::run_bounded_query_awaiting(
        shell("sleep 0.3; echo out"),
        "fixture",
        Duration::from_secs(60),
        Duration::from_secs(1),
        scratch_environment().as_slice(),
    ));
    assert_eq!(output.expect("runs").stdout, b"out\n".to_vec());
    assert!(
        ticks > 0,
        "the wait for the query held the thread: the task beside it never ran"
    );
}

/// A push that is running when the service is stopped is ended and queued for the next service,
/// as a push stopped at its deadline is:
/// the answer carries the stopped exit code and the queued line,
/// and the shutdown finds nothing left unfinished.
/// The stop and the pipe the handler wakes the shutdown through belong to the whole process,
/// so this control runs its body in a child of its own
/// (`monochromatic_parallel_work_within_a_budget::running_independent_jobs_side_by_side::process_wide_state_child_test_support`),
/// as issue 6530 found.
#[cfg(unix)]
#[test]
fn a_push_running_when_the_service_is_stopped_is_ended_and_queued() {
    monochromatic_parallel_work_within_a_budget::running_independent_jobs_side_by_side::process_wide_state_child_test_support::run_the_body_in_a_child_of_its_own(
        module_path!(),
        "a_push_running_when_the_service_is_stopped_is_ended_and_queued",
        || {
            use monochromatic_starting_and_watching_programs::watching_a_started_program_until_it_stops_making_progress::stop_of_the_service_noticed_by_its_children::{
                Settled,
                prepare_to_notice,
            };
            prepare_to_notice().expect("the wake pipe");
            let began: std::time::Instant = std::time::Instant::now();
            let environment = scratch_environment();
            let (attempt, settled): (Result<PushAttempt, SingleFlightError>, Settled) =
                monochromatic_parallel_work_within_a_budget::running_independent_jobs_side_by_side::lazy_runtime::run_on_runtime(async {
                    return tokio::join!(
                        run_bounded_push_awaiting(
                            shell("exec sleep 60"),
                            Patience::Fixed(Duration::from_secs(120)),
                            Duration::from_secs(2),
                            environment.as_slice()
                        ),
                        the_stop_told_after(Duration::from_millis(300))
                    );
                })
                .expect("the runtime");
            let finished: PushAttempt =
                attempt.expect("a stopped push is an answer, not a failure to start");
            assert_eq!(finished.exit_code, STOPPED_EXIT_CODE, "{}", finished.output);
            assert!(
                finished.output.contains("service was stopped")
                    && finished.output.contains(PUSH_QUEUED_LINE),
                "{}",
                finished.output
            );
            assert_eq!(settled, Settled::Completely);
            assert!(
                began.elapsed() < Duration::from_secs(30),
                "the push was ended, not waited for: {:?}",
                began.elapsed()
            );
        },
    );
}

/// A push that would begin after the stop is not started,
/// and is queued the same way.
/// The stop belongs to the whole process,
/// so this control runs its body in a child of its own
/// (`monochromatic_parallel_work_within_a_budget::running_independent_jobs_side_by_side::process_wide_state_child_test_support`),
/// as issue 6530 found.
#[cfg(unix)]
#[test]
fn a_push_that_would_begin_after_the_stop_is_not_started_and_is_queued() {
    monochromatic_parallel_work_within_a_budget::running_independent_jobs_side_by_side::process_wide_state_child_test_support::run_the_body_in_a_child_of_its_own(
        module_path!(),
        "a_push_that_would_begin_after_the_stop_is_not_started_and_is_queued",
        || {
            use monochromatic_starting_and_watching_programs::watching_a_started_program_until_it_stops_making_progress::stop_of_the_service_noticed_by_its_children::{
                prepare_to_notice,
                record_from_a_signal_handler,
            };
            prepare_to_notice().expect("the wake pipe");
            assert!(record_from_a_signal_handler(libc::SIGTERM));
            let marker: std::path::PathBuf =
                monochromatic_git_policy_test_fixtures::the_fixtures_a_git_policy_test_starts::git_fixtures_shared_by_the_controls::fixture_root().join("refused-push-ran");
            let attempt: Result<PushAttempt, SingleFlightError> =
                monochromatic_parallel_work_within_a_budget::running_independent_jobs_side_by_side::lazy_runtime::run_on_runtime(run_bounded_push_awaiting(
                    shell(format!("touch '{}'", marker.display()).as_str()),
                    Patience::Fixed(Duration::from_secs(60)),
                    Duration::from_secs(1),
                    scratch_environment().as_slice(),
                ))
                .expect("the runtime");
            let refused: PushAttempt = attempt.expect("a refused push is an answer");
            assert_eq!(refused.exit_code, STOPPED_EXIT_CODE, "{}", refused.output);
            assert!(
                refused.output.contains("not started") && refused.output.contains(PUSH_QUEUED_LINE),
                "{}",
                refused.output
            );
            assert!(!marker.exists(), "the push never ran");
        },
    );
}

/// A query that is running when the service is stopped is ended,
/// and the caller is told the stop did it.
/// The stop and the pipe the handler wakes the shutdown through belong to the whole process,
/// so this control runs its body in a child of its own
/// (`monochromatic_parallel_work_within_a_budget::running_independent_jobs_side_by_side::process_wide_state_child_test_support`),
/// as issue 6530 found.
#[cfg(unix)]
#[test]
fn a_query_running_when_the_service_is_stopped_is_ended_and_says_the_stop_did_it() {
    monochromatic_parallel_work_within_a_budget::running_independent_jobs_side_by_side::process_wide_state_child_test_support::run_the_body_in_a_child_of_its_own(
        module_path!(),
        "a_query_running_when_the_service_is_stopped_is_ended_and_says_the_stop_did_it",
        || {
            use monochromatic_starting_and_watching_programs::watching_a_started_program_until_it_stops_making_progress::stop_of_the_service_noticed_by_its_children::prepare_to_notice;
            prepare_to_notice().expect("the wake pipe");
            let environment = scratch_environment();
            let (output, _settled) = monochromatic_parallel_work_within_a_budget::running_independent_jobs_side_by_side::lazy_runtime::run_on_runtime(async {
                return tokio::join!(
                    crate::running_the_real_git_program::running_a_push_and_stopping_it_when_it_stalls::bounded_query::run_bounded_query_awaiting(
                        shell("exec sleep 60"),
                        "fixture",
                        Duration::from_secs(120),
                        Duration::from_secs(2),
                        environment.as_slice()
                    ),
                    the_stop_told_after(Duration::from_millis(300))
                );
            })
            .expect("the runtime");
            let error: SingleFlightError = output.expect_err("a stopped query has no output");
            match error {
                SingleFlightError::Start(cause) => {
                    assert!(
                        monochromatic_starting_and_watching_programs::watching_a_started_program_until_it_stops_making_progress::watch_step_limits_and_errors::is_ended_by_stop(&cause),
                        "{cause}"
                    )
                }
                other => panic!("the stop is told apart from a failure of the query: {other:?}"),
            }
        },
    );
}
