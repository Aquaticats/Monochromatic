//! Controls of the hand-over between the stop and the sweep of the markers made ahead:
//! an answer at once,
//! an answer that does not come at the ceiling,
//! and a system that refused the thread.
//! Why:
//!  The stop's own line and its raise of the signal are what a sweep that does not answer must not hold,
//!  and each of the three answers ends that wait differently:
//!  a sweep that finished removed the markers,
//!  one that gave no answer may have removed some,
//!  and one that never ran removed none.

use super::*;
use monochromatic_parallel_work_within_a_budget::running_independent_jobs_side_by_side::lazy_runtime::run_on_runtime;

/// A bound short enough for a control that expects to reach it.
const SHORT_BOUND: Duration = Duration::from_millis(50);

/// A bound far beyond what a control needs,
/// so only a defect reaches it.
const PATIENCE: Duration = Duration::from_secs(30);

/// What:
///  A sweep whose thread removes and returns answers `Completely` inside its ceiling.
/// Why:
///  The ordinary end of a stop is this answer,
///  and it is what lets the shutdown say nothing about a removal it made.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// expect(await startTheSweepWith(() => {}).ask(PATIENCE)).toBe('completely')
/// ```
#[test]
fn a_sweep_whose_thread_returns_answers_completely() {
    let mut sweep: TheSweepOfMarkersAtTheStop = start_the_sweep_with(|| {});
    let answered: Option<Swept> = run_on_runtime(async move {
        return sweep.ask(PATIENCE).await;
    })
    .ok();
    assert_eq!(answered, Some(Swept::Completely));
}

/// What:
///  A sweep whose thread does not answer gives no answer at the ceiling,
///  so the stop goes on to its line and its raise.
/// Why:
///   A step another thread or the kernel holds is what the ceiling exists for:
///  the stop stops waiting there and ends the service by its own signal,
///  and the thread is left behind to end with the process.
///  The stop asks once,
///  so the hand-over holds one answer for one ask.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const held = channel(); const sweep = startTheSweepWith(() => held.recv());
/// expect(await sweep.ask(SHORT_BOUND)).toBe('at the bound'); held.release()
/// ```
#[test]
fn a_sweep_whose_thread_does_not_answer_gives_none_at_the_ceiling() {
    let (release, held): (Sender<()>, Receiver<()>) = channel();
    let mut sweep: TheSweepOfMarkersAtTheStop = start_the_sweep_with(move || {
        // The thread waits for the control's release, as a making held in the step waits for a disk.
        let _released: Result<(), std::sync::mpsc::RecvError> = held.recv();
    });
    let at_the_ceiling: Option<Swept> = run_on_runtime(async move {
        return sweep.ask(SHORT_BOUND).await;
    })
    .ok();
    assert_eq!(at_the_ceiling, Some(Swept::AtTheBound));
    // The thread is let go, so it ends inside this control and not with the test process.
    drop(release);
}

/// What:
///  A sweep with no thread answers `NoThread` and asks nothing.
/// Why:
///   A system that refuses a thread removed no marker,
///  and the stop's line says that rather than that some were left:
///  the two are told apart so a person reads which removal never ran.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// expect(await aSweepThatWasNeverStarted().ask(PATIENCE)).toBe('no thread')
/// ```
#[test]
fn a_sweep_with_no_thread_says_so_and_removes_nothing() {
    let mut sweep: TheSweepOfMarkersAtTheStop = a_sweep_that_was_never_started();
    let answered: Option<Swept> = run_on_runtime(async move {
        return sweep.ask(PATIENCE).await;
    })
    .ok();
    assert_eq!(answered, Some(Swept::NoThread));
}
