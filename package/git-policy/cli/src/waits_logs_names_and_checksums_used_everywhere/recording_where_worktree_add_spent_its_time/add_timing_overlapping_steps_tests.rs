//! Controls for two steps that overlap in time:
//! each end closes its own begin,
//! on the calling thread,
//! awaited together on one task,
//! and begun or ended on another thread.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! begin(common); const first = beginStep('first'); const second = beginStep('second');
//! endStep(first); endStep(second); finish(0);
//! ```

use monochromatic_git_policy_test_fixtures::the_fixtures_a_git_policy_test_starts::git_fixtures_shared_by_the_controls::fixture;
use crate::waits_logs_names_and_checksums_used_everywhere::recording_where_worktree_add_spent_its_time::add_timing_steps::{
    begin,
    begin_step,
    end_step,
};
use crate::waits_logs_names_and_checksums_used_everywhere::recording_where_worktree_add_spent_its_time::where_worktree_add_spent_its_time::{
    ADD_TIMING_FILE,
    finish,
};
use monochromatic_disposable_test_folders::folders_child_processes_and_sinks_a_test_throws_away::disposable_test_folders::remove;
use monochromatic_parallel_work_within_a_budget::running_independent_jobs_side_by_side::process_wide_state_child_test_support::run_the_body_in_a_child_of_its_own;
use std::path::{
    Path,
    PathBuf,
};
use std::time::Duration;

/// How long one step stays open while the other has ended,
/// so the record must give that held time to the step that stayed open.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const EVENT_HOLD = 300;
/// ```
const EVENT_HOLD: Duration = Duration::from_millis(300);

/// The first step's name.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const FIRST = 'first';
/// ```
const FIRST: &str = "first";

/// The second step's name.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const SECOND = 'second';
/// ```
const SECOND: &str = "second";

/// What:
///  A fixture folder and its common Git directory.
/// Why:
///   Every control writes its record inside a disposable folder and removes it afterwards.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const folder = fixture(label); mkdir(folder + '/.git'); return [folder, folder + '/.git'];
/// ```
fn fixture_with_common(label: &str) -> (PathBuf, PathBuf) {
    let root: PathBuf = fixture(label);
    let common: PathBuf = root.join(".git");
    std::fs::create_dir_all(common.as_path()).expect("the common Git directory");
    return (root, common);
}

/// What:
///  The last timing line written to `common`.
/// Why:
///   A control that runs both ending orders writes one line per scenario and reads the latest.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const recordOf = (common) => JSON.parse(readFileSync(join(common, ADD_TIMING_FILE), 'utf8').trim().split('\n').at(-1));
/// ```
fn last_record(common: &Path) -> serde_json::Value {
    let text: String =
        std::fs::read_to_string(common.join(ADD_TIMING_FILE)).expect("the add timing record");
    let line: &str = text.lines().last().expect("one timing line");
    return serde_json::from_str(line).expect("one JSON record");
}

/// What:
///  One step's milliseconds in a record.
/// Why:
///   The controls compare the two steps' times,
///  fewest details between the record and the assertion.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const stepMs = (record, name) => record.steps[name].ms;
/// ```
fn step_ms(
    record: &serde_json::Value,
    name: &str,
) -> f64 {
    return record["steps"][name]["ms"]
        .as_f64()
        .expect("the step has milliseconds");
}

/// What:
///  The calls of one step in a record.
/// Why:
///   A step begun and left on another thread must appear,
///  not only its neighbour.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const stepCalls = (record, name) => record.steps[name].calls;
/// ```
fn step_calls(
    record: &serde_json::Value,
    name: &str,
) -> u64 {
    return record["steps"][name]["calls"]
        .as_u64()
        .expect("the step has calls");
}

/// What:
///  Both steps are recorded once and the held second step owns the hold,
/// in both orders of ending.
/// Why:
///   The old stack gave the first end the second step's name,
/// putting the held time under the first step and the short time under the second.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// crossing(); expect(second.held).toBeGreaterThanOrEqual(EVENT_HOLD); nested();
/// ```
#[test]
fn two_overlapping_steps_on_the_calling_thread_keep_their_own_times() {
    run_the_body_in_a_child_of_its_own(
        module_path!(),
        "two_overlapping_steps_on_the_calling_thread_keep_their_own_times",
        || {
            let (root, common): (PathBuf, PathBuf) = fixture_with_common("add-timing-calling");
            // First begun ends first, while the second stays open through the hold.
            begin(common.clone(), true);
            let first = begin_step(FIRST);
            let second = begin_step(SECOND);
            end_step(first);
            std::thread::sleep(EVENT_HOLD);
            end_step(second);
            finish(0);
            let crossing: serde_json::Value = last_record(common.as_path());
            assert_eq!(step_calls(&crossing, FIRST), 1, "{crossing}");
            assert_eq!(step_calls(&crossing, SECOND), 1, "{crossing}");
            let second_ms: f64 = step_ms(&crossing, SECOND);
            let first_ms: f64 = step_ms(&crossing, FIRST);
            assert!(
                second_ms >= EVENT_HOLD.as_millis() as f64,
                "the second step owned the hold: {crossing}"
            );
            assert!(
                second_ms > first_ms,
                "the second step took the held time and the first the short one: {crossing}"
            );

            // Second begun ends first, while the first stays open through the hold.
            begin(common.clone(), true);
            let first_nested = begin_step(FIRST);
            std::thread::sleep(EVENT_HOLD);
            let second_nested = begin_step(SECOND);
            end_step(second_nested);
            end_step(first_nested);
            finish(0);
            let nested: serde_json::Value = last_record(common.as_path());
            assert_eq!(step_calls(&nested, FIRST), 1, "{nested}");
            assert_eq!(step_calls(&nested, SECOND), 1, "{nested}");
            let first_ms_nested: f64 = step_ms(&nested, FIRST);
            let second_ms_nested: f64 = step_ms(&nested, SECOND);
            assert!(
                first_ms_nested >= EVENT_HOLD.as_millis() as f64,
                "the first step owned the hold: {nested}"
            );
            assert!(first_ms_nested > second_ms_nested, "{nested}");
            remove(root.as_path());
        },
    );
}

/// What:
///  Both steps are recorded once and the held second step owns the hold,
/// when both futures are awaited together on one task,
/// in both orders of ending.
/// Why:
///   The restore asks its two listings on one runtime task,
/// and the old stack swapped their names when the first listing ended first.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// await join(crossing()); expect(second.held >= EVENT_HOLD); await join(nested());
/// ```
#[test]
fn two_overlapping_steps_awaited_on_one_task_keep_their_own_times() {
    run_the_body_in_a_child_of_its_own(
        module_path!(),
        "two_overlapping_steps_awaited_on_one_task_keep_their_own_times",
        || {
            let (root, common): (PathBuf, PathBuf) = fixture_with_common("add-timing-task");
            // First begun ends first, while the second stays open through the hold.
            begin(common.clone(), true);
            monochromatic_parallel_work_within_a_budget::running_independent_jobs_side_by_side::lazy_runtime::run_on_runtime(
                async {
                    let (second_began_tx, second_began_rx) = tokio::sync::oneshot::channel();
                    let (first_ended_tx, first_ended_rx) = tokio::sync::oneshot::channel();
                    let first = async move {
                        let entered = begin_step(FIRST);
                        let _ = second_began_rx.await;
                        end_step(entered);
                        let _ = first_ended_tx.send(());
                    };
                    let second = async move {
                        let entered = begin_step(SECOND);
                        let _ = second_began_tx.send(());
                        let _ = first_ended_rx.await;
                        tokio::time::sleep(EVENT_HOLD).await;
                        end_step(entered);
                    };
                    let _ = tokio::join!(first, second);
                },
            )
            .expect("the process runtime");
            finish(0);
            let crossing: serde_json::Value = last_record(common.as_path());
            assert_eq!(step_calls(&crossing, FIRST), 1, "{crossing}");
            assert_eq!(step_calls(&crossing, SECOND), 1, "{crossing}");
            let second_ms: f64 = step_ms(&crossing, SECOND);
            let first_ms: f64 = step_ms(&crossing, FIRST);
            assert!(
                second_ms >= EVENT_HOLD.as_millis() as f64,
                "the second step owned the hold: {crossing}"
            );
            assert!(
                second_ms > first_ms,
                "the second step took the held time and the first the short one: {crossing}"
            );

            // Second begun ends first, while the first stays open through the hold.
            begin(common.clone(), true);
            monochromatic_parallel_work_within_a_budget::running_independent_jobs_side_by_side::lazy_runtime::run_on_runtime(
                async {
                    let (first_began_tx, first_began_rx) = tokio::sync::oneshot::channel();
                    let (second_began_tx, second_began_rx) = tokio::sync::oneshot::channel();
                    let (second_ended_tx, second_ended_rx) = tokio::sync::oneshot::channel();
                    let first = async move {
                        let entered = begin_step(FIRST);
                        let _ = first_began_tx.send(());
                        let _ = second_began_rx.await;
                        let _ = second_ended_rx.await;
                        tokio::time::sleep(EVENT_HOLD).await;
                        end_step(entered);
                    };
                    let second = async move {
                        let _ = first_began_rx.await;
                        let entered = begin_step(SECOND);
                        let _ = second_began_tx.send(());
                        end_step(entered);
                        let _ = second_ended_tx.send(());
                    };
                    let _ = tokio::join!(first, second);
                },
            )
            .expect("the process runtime");
            finish(0);
            let nested: serde_json::Value = last_record(common.as_path());
            assert_eq!(step_calls(&nested, FIRST), 1, "{nested}");
            assert_eq!(step_calls(&nested, SECOND), 1, "{nested}");
            let first_ms_nested: f64 = step_ms(&nested, FIRST);
            let second_ms_nested: f64 = step_ms(&nested, SECOND);
            assert!(
                first_ms_nested >= EVENT_HOLD.as_millis() as f64,
                "the first step owned the hold: {nested}"
            );
            assert!(first_ms_nested > second_ms_nested, "{nested}");
            remove(root.as_path());
        },
    );
}

/// What:
///  Both steps are recorded once and the held step owns the hold,
/// when an end or a whole step runs on another thread,
/// in both orders of ending.
/// Why:
///   The old recorder lived on the calling thread only,
/// so a step begun or ended on a worker thread was missing from the record.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// crossingOnWorker(); nestedOnWorker(); expect both steps calls 1 and held step >= EVENT_HOLD
/// ```
#[test]
fn two_overlapping_steps_across_threads_keep_their_own_times() {
    run_the_body_in_a_child_of_its_own(
        module_path!(),
        "two_overlapping_steps_across_threads_keep_their_own_times",
        || {
            let (root, common): (PathBuf, PathBuf) = fixture_with_common("add-timing-threads");
            // First begun ends first on another thread, while the second stays open.
            begin(common.clone(), true);
            let first = begin_step(FIRST);
            let second = begin_step(SECOND);
            std::thread::scope(|scope| {
                let ending = scope.spawn(move || {
                    end_step(first);
                });
                ending.join().expect("the thread ending the first step");
            });
            std::thread::sleep(EVENT_HOLD);
            end_step(second);
            finish(0);
            let crossing: serde_json::Value = last_record(common.as_path());
            assert_eq!(step_calls(&crossing, FIRST), 1, "{crossing}");
            assert_eq!(step_calls(&crossing, SECOND), 1, "{crossing}");
            let second_ms: f64 = step_ms(&crossing, SECOND);
            assert!(
                second_ms >= EVENT_HOLD.as_millis() as f64,
                "the second step owned the hold: {crossing}"
            );

            // Second begun ends first wholly on another thread, while the first stays open.
            begin(common.clone(), true);
            let first_nested = begin_step(FIRST);
            std::thread::sleep(EVENT_HOLD);
            std::thread::scope(|scope| {
                let second_step = scope.spawn(|| {
                    let entered = begin_step(SECOND);
                    end_step(entered);
                });
                second_step
                    .join()
                    .expect("the thread running the second step");
            });
            end_step(first_nested);
            finish(0);
            let nested: serde_json::Value = last_record(common.as_path());
            assert_eq!(step_calls(&nested, FIRST), 1, "{nested}");
            assert_eq!(step_calls(&nested, SECOND), 1, "{nested}");
            let first_ms_nested: f64 = step_ms(&nested, FIRST);
            let second_ms_nested: f64 = step_ms(&nested, SECOND);
            assert!(
                first_ms_nested >= EVENT_HOLD.as_millis() as f64,
                "the first step owned the hold: {nested}"
            );
            assert!(first_ms_nested > second_ms_nested, "{nested}");
            remove(root.as_path());
        },
    );
}
