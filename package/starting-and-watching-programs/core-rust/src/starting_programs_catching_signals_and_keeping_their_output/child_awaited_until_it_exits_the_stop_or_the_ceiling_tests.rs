//! What:
//!  Controls for the wait that keeps a step's ceiling when nothing the notice holds names the step:
//!  a child that ends by itself,
//!  one the ceiling ends here,
//!  and what that child had started.
//! Why:
//!   The point of this wait is that its signal cannot reach a process that took the step's number,
//!  so the controls must show the step itself ended and reaped,
//!  and the programs below it ended with it.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // const [outcome, stop] = await waitUntilItExitsTheStopOrTheCeiling(adopt(child), undefined, 200, 'a step');
//! ```

use super::*;
use crate::holding_a_child_waiting_for_it_and_reading_an_open_file_through_it::child_awaited_through_a_pidfd::adopt;
/// The values a control hands the watcher:
/// two looks it states,
/// two decisions it states,
/// and the one value of the words that says nothing,
/// all of them the control's own and none of them the commit's.
use crate::watching_a_started_program_until_it_stops_making_progress::watch_step_limits_and_errors::values_a_control_hands::{
    ADecisionAlreadyStoodAside,
    ADecisionNothingIsDecidedAbout,
    ALookAControlStates,
    ALookWhoseFirstLookFails,
    NO_WORDS,
};
use std::process::{
    Child,
    Command,
    Stdio,
};
use std::time::{
    Duration,
    Instant,
};

/// How long a control waits before it calls a process it did not end alive:
///  longer than a `SIGKILL` on its way takes.
const STILL_RUNNING_BOUND: Duration = Duration::from_millis(500);

/// What:
///  The value a control hands the wait when a stop of its step has nothing to run once the step's tree is gone.
///  `None` is `Option`'s absent variant,
///  the sibling of `Some(...)`,
///  so the wait runs no action at all rather than an empty one.
/// Why:
///   Every control of this file starts a throwaway child that leaves no lock file and writes no repository,
///  so a value built for it would be an action that finds nothing;
///  handing it here says so at the call site and keeps the wait's own body free of the program's folders.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const NOTHING_AFTER_THE_STOP: AfterTheStop | undefined = undefined;
/// ```
const NOTHING_AFTER_THE_STOP: Option<
    std::sync::Arc<dyn crate::watching_a_started_program_until_it_stops_making_progress::watch_clock_marks_and_stopping::AfterTheStop>,
> = None;

/// A step that would outlive every ceiling a control gives it.
fn a_step_that_never_answers() -> Child {
    return monochromatic_disposable_test_folders::folders_child_processes_and_sinks_a_test_throws_away::test_process_owner::spawn_owned(
        Command::new("sleep").arg("600").stdin(Stdio::null()),
    )
    .expect("a long-running child");
}

/// What:
///  What a control's ceiling is told:
///  the look the control handed over,
///  the decision it handed over,
///  no queue to say a line through,
///  and no words,
///  because no control of this file reads a line.
/// Why:
///   A control that states the kernel's answer hands its look here,
///  and a control that states a decision hands that,
///  so the values this wait reads are the control's and never a default it chose itself.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const toldThrough = (look, decision) => ({ look, stall: decision, lines: undefined, linesAboutTheStep: NO_WORDS });
/// ```
fn told_through<'a>(
    look: &'a dyn ALookAtTheStep,
    decision: &'a dyn TheOneDecisionTwoEnforcersMake,
) -> WhatTheCeilingIsTold<'a> {
    return WhatTheCeilingIsTold {
        look,
        stall: decision,
        lines: None,
        lines_about_the_step: &NO_WORDS,
    };
}

/// Whether a process number names no process any more,
/// which is also how a child that was reaped and one that never existed look.
fn is_gone(number: i32) -> bool {
    return crate::the_process_tree_the_device_and_inode_of_an_open_file_and_the_sockets::process_tree::member_read(number)
        == crate::the_process_tree_the_device_and_inode_of_an_open_file_and_the_sockets::process_tree::MemberRead::Gone;
}

/// The number of a process waits until it is gone,
/// answering whether it went within the bound.
fn went_within(
    number: i32,
    bound: Duration,
) -> bool {
    let deadline: Instant = Instant::now() + bound;
    while Instant::now() < deadline {
        if is_gone(number) {
            return true;
        }
        std::thread::sleep(Duration::from_millis(10));
    }
    return is_gone(number);
}

/// What:
///  A step that ends by itself is reported as it ended,
///  with no ceiling stop beside it.
/// Why:
///   A ceiling that records a stop for a step that landed would turn a commit that succeeded into a failure.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // expect(await wait(adopt(sh('true')), undefined, 30_000)).toEqual([{ exited: 0 }, undefined])
/// ```
#[cfg(unix)]
#[test]
fn a_step_that_ends_by_itself_is_reported_with_no_ceiling_stop() {
    let mut command: Command = Command::new("true");
    let step: Child =
        monochromatic_disposable_test_folders::folders_child_processes_and_sinks_a_test_throws_away::test_process_owner::spawn_owned(&mut command).expect("a child that ends");
    let (outcome, a_stop): (ChildOutcome, Option<CeilingStop>) =
        monochromatic_parallel_work_within_a_budget::running_independent_jobs_side_by_side::lazy_runtime::run_on_runtime(
            wait_until_it_exits_the_stop_or_the_ceiling(
                adopt(step),
                None,
                Ceilings::of(Duration::from_secs(30), Duration::from_secs(30)),
                "a step",
                told_through(
                    &ALookAControlStates::not_held(),
                    &ADecisionNothingIsDecidedAbout,
                ),
                NOTHING_AFTER_THE_STOP,
            ),
        )
        .expect("the runtime")
        .expect("the child ends");
    assert_eq!(outcome, ChildOutcome::Exited(0));
    assert_eq!(
        a_stop, None,
        "a step that ended by itself is no ceiling stop"
    );
}

/// What:
///  A step that outlasts its ceiling is ended and reaped by this wait,
///  and the stop says how long it lasted.
/// Why:
///   The reap is what makes the signal safe:
///   the step's number cannot pass to another process while this path owns it and has not reaped it,
///  so the control also shows the number names nothing afterwards,
///  which a killed but unreaped child would not.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // const pid = sh('sleep 600'); const [outcome, stop] = await wait(adopt(pid), undefined, 200); expect(outcome).toEqual({ signal: 9 }); expect(exists(`/proc/${pid}`)).toBe(false)
/// ```
#[cfg(unix)]
#[test]
fn a_step_that_outlasts_its_ceiling_is_ended_and_reaped_here() {
    let step: Child = a_step_that_never_answers();
    let number: i32 = i32::try_from(step.id()).expect("a process number");
    let ceiling: Duration = Duration::from_millis(200);
    let began: Instant = Instant::now();
    let (outcome, a_stop): (ChildOutcome, Option<CeilingStop>) =
        monochromatic_parallel_work_within_a_budget::running_independent_jobs_side_by_side::lazy_runtime::run_on_runtime(
            wait_until_it_exits_the_stop_or_the_ceiling(
                adopt(step),
                None,
                Ceilings::of(ceiling, ceiling),
                "a step",
                told_through(
                    &ALookAControlStates::not_held(),
                    &ADecisionNothingIsDecidedAbout,
                ),
                NOTHING_AFTER_THE_STOP,
            ),
        )
        .expect("the runtime")
        .expect("the wait answers");
    let lasted: Duration = began.elapsed();
    let stop: CeilingStop = a_stop.expect("the ceiling came");
    assert_eq!(
        outcome,
        ChildOutcome::Signaled(libc::SIGKILL),
        "the step was killed at its ceiling"
    );
    assert!(
        stop.waited >= ceiling,
        "the stop is counted from the step's start: {:?}",
        stop.waited
    );
    // The step lives 600 s and the ceiling is 200 ms: this bound is 30 times below the step's
    // life and far above the slowest wait seen on the four-suite runs.
    assert!(
        lasted < Duration::from_secs(20),
        "the ceiling did not end the step: {lasted:?}"
    );
    assert!(
        went_within(number, monochromatic_waiting_in_tests::A_HANG),
        "the step was killed and not reaped"
    );
}

/// What:
///  A step that ended by itself between the ceiling and the signal is reported by its own status,
///  with no ceiling stop beside it.
/// Why:
///   That interval is a few instructions wide on a real host,
///  and a step that finishes there landed:
///  reading its reaped status as a ceiling kill turns a preparation that succeeded into a failure with nothing committed.
///  A control holds the step at that instruction,
///  so the order is the control's and not a clock's.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // const pid = sh('sleep 0.2; exit 0'); endTheStepBeforeTheSignal(); const [outcome, stop] = await wait(adopt(pid), undefined, 20); expect(outcome).toEqual({ exited: 0 }); expect(stop).toBeUndefined()
/// ```
#[cfg(target_os = "linux")]
#[test]
fn a_step_that_ended_before_the_signal_is_reported_by_its_own_status() {
    let (outcome, a_stop): (ChildOutcome, Option<CeilingStop>) =
        monochromatic_parallel_work_within_a_budget::running_independent_jobs_side_by_side::lazy_runtime::run_on_runtime(async {
            // The step ends by itself well after the ceiling, and was adopted inside the runtime so the wait holds its
            //  descriptor, which is what the control looks at.
            let mut command: Command = Command::new("sh");
            command
                .arg("-c")
                .arg("sleep 0.2; exit 0")
                .stdin(Stdio::null());
            let step: Child = monochromatic_disposable_test_folders::folders_child_processes_and_sinks_a_test_throws_away::test_process_owner::spawn_owned(&mut command)
                .expect("a step that ends by itself");
            a_control_ends_the_step_here();
            return wait_until_it_exits_the_stop_or_the_ceiling(
                adopt(step),
                None,
                Ceilings::of(Duration::from_millis(20), Duration::from_millis(20)),
                "a step",
                told_through(
                    &ALookAControlStates::not_held(),
                    &ADecisionNothingIsDecidedAbout,
                ),
                None,
            )
            .await
            .expect("the wait answers");
        })
        .expect("the runtime");
    assert_eq!(
        outcome,
        ChildOutcome::Exited(0),
        "a step that finished between the ceiling and the signal landed, and its own status decides"
    );
    assert_eq!(
        a_stop, None,
        "a step that ended by itself is no ceiling stop"
    );
}

/// What:
///  A program below the step whose descriptor the kernel refused is recorded in the stop,
///  so the person is told it may still be running.
/// Why:
///   Round six of the review:
///  a ceiling that ends the `git commit` and silently fails to end the signing program
///  leaves that program holding the person's terminal and the agent's socket,
///  and a stop that says every program was ended leaves them to find it with `ps`.
///  The refusal stands where a descriptor limit makes it real,
///  and the helper really is left running,
///  which is what the record now says.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // const pid = sh('sleep 600 & echo $!; wait'); refuseTheNextDescriptor(); const [outcome, stop] = await wait(adopt(pid), undefined, 400); expect(stop.belowUnended).toBe(1)
/// ```
#[cfg(target_os = "linux")]
#[test]
fn a_program_the_kernel_refused_to_signal_is_recorded_in_the_stop() {
    let mut command: Command = Command::new("sh");
    command
        .arg("-c")
        .arg("sleep 600 & echo $!; wait")
        .stdout(Stdio::piped())
        .stdin(Stdio::null());
    let mut step: Child = monochromatic_disposable_test_folders::folders_child_processes_and_sinks_a_test_throws_away::test_process_owner::spawn_owned(&mut command)
        .expect("a step with a helper");
    let helper: i32 = number_below(&mut step);
    // The step's own descriptor is opened first, so the refusal falls on the helper's.
    let owned: OwnedChild = adopt(step);
    crate::watching_a_started_program_until_it_stops_making_progress::member_signalled_through_its_pidfd::refuse_the_next_descriptors(1);
    let (outcome, a_stop): (ChildOutcome, Option<CeilingStop>) =
        monochromatic_parallel_work_within_a_budget::running_independent_jobs_side_by_side::lazy_runtime::run_on_runtime(
            wait_until_it_exits_the_stop_or_the_ceiling(
                owned,
                None,
                Ceilings::of(Duration::from_millis(400), Duration::from_millis(400)),
                "a step",
                told_through(
                    &ALookAControlStates::not_held(),
                    &ADecisionNothingIsDecidedAbout,
                ),
                NOTHING_AFTER_THE_STOP,
            ),
        )
        .expect("the runtime")
        .expect("the wait answers");
    assert_eq!(
        outcome,
        ChildOutcome::Signaled(libc::SIGKILL),
        "the step itself is ended through the child this wait owns"
    );
    let stop: CeilingStop = a_stop.expect("the ceiling came");
    assert!(stop.below_listed, "the programs below the step were listed");
    assert_eq!(
        stop.below_unended, 1,
        "the program whose signal was refused is recorded, so the person is told it may still run"
    );
    assert!(
        !went_within(helper, STILL_RUNNING_BOUND),
        "the refusal this control injects is real: the helper was left running"
    );
}

/// What:
///  The ceiling asks the look its caller handed it,
///  and two looks make two different ends of one step.
/// Why:
///   The look is the caller's:
///  the kernel's answer about the step belongs to the commit that runs it,
///  so this wait must use the one it is given and not read the kernel itself.
///  A look that says the kernel holds the step leaves that step to land,
///  and a look that says nothing holds it has the usual ceiling end it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // const held = aStatedLook({ held: git }); const [outcome, stop] = await wait(..., toldThrough(held, decision)); expect(outcome).toEqual({ exited: 0 }); expect(held.asked).toBeGreaterThan(0)
/// ```
#[cfg(target_os = "linux")]
#[test]
fn the_ceiling_asks_the_look_its_caller_handed_it() {
    let ceilings: Ceilings = Ceilings {
        usually: Duration::from_millis(100),
        while_the_kernel_holds_it: Duration::from_secs(30),
    };
    let held: ALookAControlStates = ALookAControlStates::holding(0, "git");
    {
        let mut command: Command = Command::new("sh");
        command
            .arg("-c")
            .arg("sleep 0.4; exit 0")
            .stdin(Stdio::null());
        let step: Child = monochromatic_disposable_test_folders::folders_child_processes_and_sinks_a_test_throws_away::test_process_owner::spawn_owned(&mut command)
            .expect("a step that ends by itself");
        let (outcome, a_stop): (ChildOutcome, Option<CeilingStop>) =
            monochromatic_parallel_work_within_a_budget::running_independent_jobs_side_by_side::lazy_runtime::run_on_runtime(
                wait_until_it_exits_the_stop_or_the_ceiling(
                    adopt(step),
                    None,
                    ceilings,
                    "a step",
                    told_through(&held, &ADecisionNothingIsDecidedAbout),
                    NOTHING_AFTER_THE_STOP,
                ),
            )
            .expect("the runtime")
            .expect("the wait answers");
        assert_eq!(
            outcome,
            ChildOutcome::Exited(0),
            "the look this control handed over said the kernel holds the step, so it was waited for"
        );
        assert_eq!(
            a_stop, None,
            "the ceiling stood aside, so no stop is recorded"
        );
        assert!(
            held.asked() >= 1,
            "the ceiling asked the look it was handed"
        );
    }
    // The same bounds, and a look that says nothing holds the step: the usual ceiling ends it.
    let not_held: ALookAControlStates = ALookAControlStates::not_held();
    {
        let (outcome, a_stop): (ChildOutcome, Option<CeilingStop>) =
            monochromatic_parallel_work_within_a_budget::running_independent_jobs_side_by_side::lazy_runtime::run_on_runtime(
                wait_until_it_exits_the_stop_or_the_ceiling(
                    adopt(a_step_that_never_answers()),
                    None,
                    ceilings,
                    "a step",
                    told_through(&not_held, &ADecisionNothingIsDecidedAbout),
                    NOTHING_AFTER_THE_STOP,
                ),
            )
            .expect("the runtime")
            .expect("the wait answers");
        assert_eq!(
            outcome,
            ChildOutcome::Signaled(libc::SIGKILL),
            "the look this control handed over said nothing holds the step, so the usual ceiling ended it"
        );
        assert!(a_stop.is_some(), "the usual ceiling's stop is recorded");
        assert!(
            not_held.asked() >= 1,
            "the ceiling asked the other look it was handed"
        );
    }
}

/// What:
///  The ceiling reads the decision its caller made,
///  and two decisions run one step under two different bounds.
/// Why:
///   The one decision is shared with the notice's thread,
///  so the value the caller made is the value this wait reads:
///  a decision nothing was decided about ends the step at the usual ceiling,
///  and one that already stood aside runs it under the bound that decision named.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // const undecided = new TheStallDecidedOnce(); expect((await wait(..., told(undecided))).stop.waited < 1_000).toBe(true)
/// // const stood = new TheStallDecidedOnce(); stood.standAside({ bound: 1_000, why: 'its-state-could-not-be-read' }); expect((await wait(..., told(stood))).stop.waited >= 1_000).toBe(true)
/// ```
#[cfg(target_os = "linux")]
#[test]
fn the_ceiling_reads_the_decision_its_caller_made() {
    let ceilings: Ceilings = Ceilings {
        usually: Duration::from_millis(100),
        while_the_kernel_holds_it: Duration::from_secs(30),
    };
    let not_held: ALookAControlStates = ALookAControlStates::not_held();
    {
        let undecided: ADecisionNothingIsDecidedAbout = ADecisionNothingIsDecidedAbout;
        let (outcome, a_stop): (ChildOutcome, Option<CeilingStop>) =
            monochromatic_parallel_work_within_a_budget::running_independent_jobs_side_by_side::lazy_runtime::run_on_runtime(
                wait_until_it_exits_the_stop_or_the_ceiling(
                    adopt(a_step_that_never_answers()),
                    None,
                    ceilings,
                    "a step",
                    told_through(&not_held, &undecided),
                    NOTHING_AFTER_THE_STOP,
                ),
            )
            .expect("the runtime")
            .expect("the wait answers");
        assert_eq!(outcome, ChildOutcome::Signaled(libc::SIGKILL));
        let at_the_usual_ceiling: CeilingStop = a_stop.expect("the usual ceiling came");
        assert!(
            at_the_usual_ceiling.waited >= ceilings.usually
                && at_the_usual_ceiling.waited < Duration::from_secs(5),
            "a decision nothing was decided about ends the step at the usual ceiling: {:?}",
            at_the_usual_ceiling.waited
        );
    }
    // The decision this control made before the wait: the step ran under the bound that decision named.
    let stood_aside: ADecisionAlreadyStoodAside = ADecisionAlreadyStoodAside {
        stall: TheStallItWaitsThrough {
            stood_aside_after: Duration::from_millis(100),
            bound: Duration::from_secs(1),
            why: WhyTheStepWasWaitedFor::ItsStateCouldNotBeRead,
        },
    };
    {
        let (outcome, a_stop): (ChildOutcome, Option<CeilingStop>) =
            monochromatic_parallel_work_within_a_budget::running_independent_jobs_side_by_side::lazy_runtime::run_on_runtime(
                wait_until_it_exits_the_stop_or_the_ceiling(
                    adopt(a_step_that_never_answers()),
                    None,
                    ceilings,
                    "a step",
                    told_through(&not_held, &stood_aside),
                    NOTHING_AFTER_THE_STOP,
                ),
            )
            .expect("the runtime")
            .expect("the wait answers");
        assert_eq!(outcome, ChildOutcome::Signaled(libc::SIGKILL));
        let after_the_bound: CeilingStop = a_stop.expect("the bound came");
        assert!(
            after_the_bound.waited >= Duration::from_secs(1),
            "the decision this control made ran the step under the bound it named: {:?}",
            after_the_bound.waited
        );
    }
}

/// The number of the program a step printed below itself.
#[cfg(target_os = "linux")]
fn number_below(step: &mut Child) -> i32 {
    use std::io::{
        BufRead,
        BufReader,
    };
    let output = step.stdout.take().expect("the helper's number");
    let mut line: String = String::new();
    BufReader::new(output)
        .read_line(&mut line)
        .expect("a number");
    return line.trim().parse::<i32>().expect("a process number");
}

/// What:
///  A program the step started is ended with it,
///  and a walk that could not list the programs below the step says so.
/// Why:
///   A ceiling that ended only the `git commit` leaves a signing program holding the agent's socket and the terminal,
/// and the record must then say that something below may still run.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // const step = sh('sleep 600 & echo $!; wait'); const [outcome, stop] = await wait(adopt(step), undefined, 200); expect(stop.belowListed).toBe(true); expect(exists(helper)).toBe(false)
/// ```
#[cfg(target_os = "linux")]
#[test]
fn a_program_the_step_started_is_ended_with_it() {
    let mut command: Command = Command::new("sh");
    command
        .arg("-c")
        .arg("sleep 600 & echo $!; wait")
        .stdout(Stdio::piped())
        .stdin(Stdio::null());
    let mut step: Child = monochromatic_disposable_test_folders::folders_child_processes_and_sinks_a_test_throws_away::test_process_owner::spawn_owned(&mut command)
        .expect("a step with a helper");
    let ceiling: Duration = Duration::from_millis(400);
    let helper: i32 = {
        use std::io::{
            BufRead,
            BufReader,
        };
        let output = step.stdout.take().expect("the helper's number");
        let mut line: String = String::new();
        BufReader::new(output)
            .read_line(&mut line)
            .expect("a number");
        line.trim().parse::<i32>().expect("a process number")
    };
    let (outcome, a_stop): (ChildOutcome, Option<CeilingStop>) =
        monochromatic_parallel_work_within_a_budget::running_independent_jobs_side_by_side::lazy_runtime::run_on_runtime(
            wait_until_it_exits_the_stop_or_the_ceiling(
                adopt(step),
                None,
                Ceilings::of(ceiling, ceiling),
                "a step",
                told_through(
                    &ALookAControlStates::not_held(),
                    &ADecisionNothingIsDecidedAbout,
                ),
                NOTHING_AFTER_THE_STOP,
            ),
        )
        .expect("the runtime")
        .expect("the wait answers");
    assert_eq!(outcome, ChildOutcome::Signaled(libc::SIGKILL));
    let stop: CeilingStop = a_stop.expect("the ceiling came");
    assert!(stop.below_listed, "the programs below the step were listed");
    assert!(
        went_within(helper, monochromatic_waiting_in_tests::A_HANG),
        "the program the step started was left running"
    );
}

/// What:
///  A stop of the service ends the step first,
///  and the caller is told the stop did it.
/// Why:
///   The ceiling must not take over the answer when the service is shutting down:
///   that stop is reported as itself,
///   so the command says the service stopped it rather than that it ran too long.
///   The stop and the pipe the handler wakes the shutdown through belong to the whole process,
///   so this control runs its body in a child of its own
///   (`monochromatic_parallel_work_within_a_budget::running_independent_jobs_side_by_side::process_wide_state_child_test_support`),
///   as issue 6531 found.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // prepareToNotice(); arm; const [result] = await join([wait(adopt(sh('sleep 60')), arm, 60_000), stopAfter(300)]); expect(result).toBeEndedByStop()
/// ```
#[cfg(unix)]
#[test]
fn a_stop_of_the_service_ends_the_step_before_its_ceiling() {
    monochromatic_parallel_work_within_a_budget::running_independent_jobs_side_by_side::process_wide_state_child_test_support::run_the_body_in_a_child_of_its_own(
        module_path!(),
        "a_stop_of_the_service_ends_the_step_before_its_ceiling",
        || {
            use crate::watching_a_started_program_until_it_stops_making_progress::stop_of_the_service_noticed_by_its_children::{
                Settled,
                prepare_to_notice,
                record_from_a_signal_handler,
                tell_the_stop_and_wait_for_the_work,
                wake_the_shutdown_from_a_signal_handler,
            };
            prepare_to_notice().expect("the wake pipe");
            let step: Child = a_step_that_never_answers();
            let result: (
                std::io::Result<(ChildOutcome, Option<CeilingStop>)>,
                Settled,
            ) = monochromatic_parallel_work_within_a_budget::running_independent_jobs_side_by_side::lazy_runtime::run_on_runtime(async {
                // The count is held until the wait answers, as the relay holds it, so the shutdown sees this step as work in
                //  flight and nothing else.
                let (unfinished, stop): (
                    crate::watching_a_started_program_until_it_stops_making_progress::stop_of_the_service_noticed_by_its_children::Unfinished,
                    Option<crate::watching_a_started_program_until_it_stops_making_progress::stop_of_the_service_noticed_by_its_children::StopArm>,
                ) = crate::starting_programs_catching_signals_and_keeping_their_output::child_awaited_until_it_exits_or_the_service_is_stopped::begin_an_awaited_child(
                    "a step",
                )
                .expect("counted work");
                assert!(stop.is_some(), "the service hands each waiter an arm");
                return tokio::join!(
                    async move {
                        let answered = wait_until_it_exits_the_stop_or_the_ceiling(
                            adopt(step),
                            stop,
                            Ceilings::of(Duration::from_secs(60), Duration::from_secs(60)),
                            "a step",
                            told_through(&ALookAControlStates::not_held(), &ADecisionNothingIsDecidedAbout),
                            NOTHING_AFTER_THE_STOP,
                        )
                        .await;
                        drop(unfinished);
                        return answered;
                    },
                    async {
                        tokio::time::sleep(Duration::from_millis(300)).await;
                        assert!(record_from_a_signal_handler(libc::SIGTERM));
                        assert!(wake_the_shutdown_from_a_signal_handler());
                        return tell_the_stop_and_wait_for_the_work(Duration::from_secs(60)).await;
                    }
                );
            })
            .expect("the runtime");
            let error: std::io::Error = result.0.expect_err("a stopped step has no outcome");
            assert!(
                crate::watching_a_started_program_until_it_stops_making_progress::watch_step_limits_and_errors::is_ended_by_stop(&error),
                "{error}"
            );
            assert_eq!(result.1, Settled::Completely);
        },
    );
}

/// What:
///  A step the kernel holds in a disk wait past its ceiling is waited for,
///  and lands when it ends.
/// Why:
///   Ending a step that waits for the disk fails a commit that would have landed:
///  on 2026-11-11 two commits failed that way,
///  their steps held for 37,153 and 47,978 ms under a 16,332 ms ceiling.
///  The step here is a real child that ends by itself;
///  what a control states is the kernel's answer about that child's state,
///  which no run on this host can make real,
///  so the look is the control's own
///  (`push/child_watch_step_bounds_and_errors_values_a_control_hands.rs`).
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // const pid = sh('sleep 0.6'); const look = ALookAControlStates.holding(pid, 'git'); const [outcome, stop] = await wait(adopt(pid), undefined, { usually: 100, whileTheKernelHoldsIt: 30_000 }, toldThrough(look, ADecisionNothingIsDecidedAbout)); expect(outcome).toEqual({ exited: 0 }); expect(stop).toBeUndefined()
/// ```
#[cfg(target_os = "linux")]
#[test]
fn a_step_the_kernel_holds_past_its_ceiling_lands_when_it_ends() {
    let mut command: Command = Command::new("sh");
    command
        .arg("-c")
        .arg("sleep 0.6; exit 0")
        .stdin(Stdio::null());
    // The clock starts before the step does: the step's own sleep starts with the spawn, so a clock started after it
    // measured less than the step lasted whenever this thread was late between the two lines.
    let began: Instant = Instant::now();
    let step: Child = monochromatic_disposable_test_folders::folders_child_processes_and_sinks_a_test_throws_away::test_process_owner::spawn_owned(&mut command)
        .expect("a step that ends by itself");
    let number: i32 = i32::try_from(step.id()).expect("a process number");
    let ceilings: Ceilings = Ceilings {
        usually: Duration::from_millis(100),
        while_the_kernel_holds_it: Duration::from_secs(30),
    };
    let held: ALookAControlStates = ALookAControlStates::holding(number, "git");
    let (outcome, a_stop): (ChildOutcome, Option<CeilingStop>) =
        monochromatic_parallel_work_within_a_budget::running_independent_jobs_side_by_side::lazy_runtime::run_on_runtime(
            wait_until_it_exits_the_stop_or_the_ceiling(
                adopt(step),
                None,
                ceilings,
                "a step",
                told_through(&held, &ADecisionNothingIsDecidedAbout),
                NOTHING_AFTER_THE_STOP,
            ),
        )
        .expect("the runtime")
        .expect("the wait answers");
    let lasted: Duration = began.elapsed();
    assert_eq!(
        outcome,
        ChildOutcome::Exited(0),
        "a step the kernel held past its ceiling landed, and its own status decides"
    );
    assert!(
        held.asked() >= 1,
        "the ceiling asked the look the control handed it"
    );
    assert_eq!(
        a_stop, None,
        "the ceiling stood aside, so no stop is recorded"
    );
    assert!(
        lasted >= Duration::from_millis(600),
        "the step was ended at its ceiling and never waited for: {lasted:?}"
    );
    assert!(
        went_within(number, monochromatic_waiting_in_tests::A_HANG),
        "the step was killed instead of waited for: {lasted:?}"
    );
}

/// What:
///  A step the kernel never releases is ended at the bound it is waited for,
///  and the stop says how long it lasted.
/// Why:
///   A step that is really stuck is still ended:
///  the bound is six times the longest step the kernel ever held here,
///  so an ordinary slow disk never reaches it,
///  and a step it does reach is one nothing will release.
///  The step here is a real child that does not end by itself,
///  and the bound a control gives is a second.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // const pid = sh('sleep 600'); theKernelHolds(pid); const [outcome, stop] = await wait(adopt(pid), undefined, { usually: 100, whileTheKernelHoldsIt: 1_000 }); expect(outcome).toEqual({ signal: 9 }); expect(stop.waited >= 1_000).toBe(true)
/// ```
#[cfg(target_os = "linux")]
#[test]
fn a_step_the_kernel_never_releases_is_ended_at_the_bound_it_is_waited_for() {
    let step: Child = a_step_that_never_answers();
    let number: i32 = i32::try_from(step.id()).expect("a process number");
    let bound: Duration = Duration::from_secs(1);
    let ceilings: Ceilings = Ceilings {
        usually: Duration::from_millis(100),
        while_the_kernel_holds_it: bound,
    };
    let held: ALookAControlStates = ALookAControlStates::holding(number, "git");
    let began: Instant = Instant::now();
    let (outcome, a_stop): (ChildOutcome, Option<CeilingStop>) =
        monochromatic_parallel_work_within_a_budget::running_independent_jobs_side_by_side::lazy_runtime::run_on_runtime(
            wait_until_it_exits_the_stop_or_the_ceiling(
                adopt(step),
                None,
                ceilings,
                "a step",
                told_through(&held, &ADecisionNothingIsDecidedAbout),
                NOTHING_AFTER_THE_STOP,
            ),
        )
        .expect("the runtime")
        .expect("the wait answers");
    let lasted: Duration = began.elapsed();
    let stop: CeilingStop = a_stop.expect("the bound came, so the step was ended");
    assert_eq!(
        outcome,
        ChildOutcome::Signaled(libc::SIGKILL),
        "a step the kernel never released was ended here"
    );
    assert!(
        stop.waited >= bound,
        "the step was ended at its ceiling instead of the bound it is waited for: {:?}",
        stop.waited
    );
    // The step lives 600 s and the bound is 1 s: this ceiling is far below the step's life and
    // far above the slowest wait seen on the four-suite runs.
    assert!(
        lasted >= bound && lasted < Duration::from_secs(20),
        "the bound did not end the step: {lasted:?}"
    );
    assert!(
        went_within(number, monochromatic_waiting_in_tests::A_HANG),
        "the step was killed and not reaped"
    );
}

/// What:
///  A step the kernel holds that ends between the bound and the signal is reported by its own status,
///  with no ceiling stop beside it.
/// Why:
///   A step that finishes in that interval landed,
///  and reading its reaped status as a stop turns a preparation that succeeded into a failure with nothing committed.
///  A control holds the step at that instruction,
///  so the order is the control's and not a clock's.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // const pid = sh('sleep 0.6'); const look = ALookAControlStates.holding(pid, 'git'); endTheStepBeforeTheSignal(); const [outcome, stop] = await wait(adopt(pid), undefined, { usually: 50, whileTheKernelHoldsIt: 300 }, toldThrough(look, ADecisionNothingIsDecidedAbout)); expect(outcome).toEqual({ exited: 0 }); expect(stop).toBeUndefined()
/// ```
#[cfg(target_os = "linux")]
#[test]
fn a_step_the_kernel_holds_that_ends_after_the_bound_is_reported_by_its_own_status() {
    let (outcome, a_stop): (ChildOutcome, Option<CeilingStop>) =
        monochromatic_parallel_work_within_a_budget::running_independent_jobs_side_by_side::lazy_runtime::run_on_runtime(async {
            let mut command: Command = Command::new("sh");
            command
                .arg("-c")
                .arg("sleep 0.6; exit 0")
                .stdin(Stdio::null());
            let step: Child = monochromatic_disposable_test_folders::folders_child_processes_and_sinks_a_test_throws_away::test_process_owner::spawn_owned(&mut command)
                .expect("a step that ends by itself");
            let number: i32 = i32::try_from(step.id()).expect("a process number");
            let held: ALookAControlStates = ALookAControlStates::holding(number, "git");
            a_control_ends_the_step_here();
            let ceilings: Ceilings = Ceilings {
                usually: Duration::from_millis(50),
                while_the_kernel_holds_it: Duration::from_millis(300),
            };
            return wait_until_it_exits_the_stop_or_the_ceiling(
                adopt(step),
                None,
                ceilings,
                "a step",
                told_through(&held, &ADecisionNothingIsDecidedAbout),
                NOTHING_AFTER_THE_STOP,
            )
            .await
            .expect("the wait answers");
        })
        .expect("the runtime");
    assert_eq!(
        outcome,
        ChildOutcome::Exited(0),
        "a step that finished between the bound and the signal landed, and its own status decides"
    );
    assert_eq!(
        a_stop, None,
        "a step that ended by itself is no ceiling stop"
    );
}

/// What:
///  A step the kernel holds whose look at its ceiling could not be made is waited for,
///  and lands when it ends.
/// Why:
///   Finding 1 of the 2026-11-12 review of the stand-aside:
///  a look that failed answered `None`,
///  which was the same answer as a step the kernel does not hold,
///  so this wait killed a held step at the usual ceiling and a commit that would have landed failed.
///  A look that could not be made decides nothing:
///  the ceiling stays armed,
///  the look is made again,
///  and the step is waited for.
///  The look that cannot be made is the first one,
///  which is the ceiling's own;
///  the real state of a process cannot be stated on this host,
///  so the look is the control's own.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // const pid = sh('sleep 0.6'); const look = ALookWhoseFirstLookFails.thenHolding(pid, 'git'); const [outcome, stop] = await wait(adopt(pid), undefined, { usually: 100, whileTheKernelHoldsIt: 30_000 }, toldThrough(look, ADecisionNothingIsDecidedAbout)); expect(outcome).toEqual({ exited: 0 }); expect(stop).toBeUndefined()
/// ```
#[cfg(target_os = "linux")]
#[test]
fn a_step_the_kernel_holds_whose_look_failed_is_waited_for() {
    let mut command: Command = Command::new("sh");
    command
        .arg("-c")
        .arg("sleep 0.6; exit 0")
        .stdin(Stdio::null());
    // The clock starts before the step does: the step's own sleep starts with the spawn, so a clock started after it
    // measured less than the step lasted whenever this thread was late between the two lines.
    let began: Instant = Instant::now();
    let step: Child = monochromatic_disposable_test_folders::folders_child_processes_and_sinks_a_test_throws_away::test_process_owner::spawn_owned(&mut command)
        .expect("a step that ends by itself");
    let number: i32 = i32::try_from(step.id()).expect("a process number");
    let ceilings: Ceilings = Ceilings {
        usually: Duration::from_millis(100),
        while_the_kernel_holds_it: Duration::from_secs(30),
    };
    let held: ALookWhoseFirstLookFails = ALookWhoseFirstLookFails::then_holding(number, "git");
    let (outcome, a_stop): (ChildOutcome, Option<CeilingStop>) =
        monochromatic_parallel_work_within_a_budget::running_independent_jobs_side_by_side::lazy_runtime::run_on_runtime(
            wait_until_it_exits_the_stop_or_the_ceiling(
                adopt(step),
                None,
                ceilings,
                "a step",
                told_through(&held, &ADecisionNothingIsDecidedAbout),
                NOTHING_AFTER_THE_STOP,
            ),
        )
        .expect("the runtime")
        .expect("the wait answers");
    let lasted: Duration = began.elapsed();
    assert_eq!(
        outcome,
        ChildOutcome::Exited(0),
        "a look that failed decided nothing, so the step the kernel held was waited for: {lasted:?}"
    );
    assert_eq!(
        a_stop, None,
        "a step that ended by itself is no ceiling stop"
    );
    assert!(
        lasted >= Duration::from_millis(600),
        "the step was ended at its ceiling and never waited for: {lasted:?}"
    );
}

/// What:
///  A wait handed both of a step's bounds waits for the pair its caller gave,
///  and for no figure a rule of the program's would have made of one of them.
/// Why:
///   The rule that turns a ceiling into the bound a step the kernel holds is waited for belongs to the program,
///  and this wait takes both durations so that it names no rule of its own.
///  A control therefore hands it two pairs no such rule can produce:
///  one whose bound for a held step is far under the minutes a measurement answers,
///  and one whose bound for a held step is sooner than the usual ceiling,
///  which a rule that makes the bound later never answers.
///  The step is a real child that never ends by itself,
///  and the kernel's answer about it is the control's own,
///  because no run on this host can put a process into an uninterruptible disk wait.
///  That the program's own caller hands the rule's figure is a control beside
///  `commit/commit_preparation_ceiling_duty.rs`,
/// where the caller builds the pair.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // const [outcome, stop] = await wait(adopt(sh('sleep 600')), undefined, { usually, whileTheKernelHoldsIt: 700 }, toldThrough(holding)); expect(stop.waited >= 700).toBe(true); expect(stop.waited < 60_000).toBe(true)
/// // const [outcome2, stop2] = await wait(adopt(sh('sleep 600')), undefined, { usually: 1_000, whileTheKernelHoldsIt: 300 }, toldThrough(holding)); expect(stop2.waited >= 1_000).toBe(true)
/// ```
#[cfg(target_os = "linux")]
#[test]
fn the_bound_a_step_the_kernel_holds_is_waited_for_is_the_one_its_caller_gave() {
    // What: The usual ceiling of both arms, which each arm pairs with a bound for a held step of its own.
    // Why:  One figure serves both arms, so the only difference between them is the bound the caller gave.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const usually = Duration.fromMillis(100);
    // ```
    let usually: Duration = Duration::from_millis(100);
    // What: A bound this arm may not reach, which is far above the one its caller gave and far under the minutes a
    //       suspicion of the rule's figure would need.
    // Why:  The arm asserts the wait ended the step well under this figure, so a wait that asked any rule of its own
    //       instead of reading the pair it was given is red here; the control names no rule of the program's, so the
    //       library's test files name none either.
    //       A control beside `commit/commit_preparation_ceiling_duty.rs` shows the program's own caller hands the rule's
    //       figure, which is where that claim belongs.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const noFigureOfAnyRule = Duration.fromSeconds(60);
    // ```
    let no_figure_of_any_rule: Duration = Duration::from_secs(60);
    {
        // What: The bound for a held step this arm's caller gives, which is far sooner than the rule's.
        // Why:  The rule answers the measurement this package made, so a figure this small can only come from a caller.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const given = Duration.fromMillis(700);
        // ```
        let given: Duration = Duration::from_millis(700);
        let ceilings: Ceilings = Ceilings {
            usually,
            while_the_kernel_holds_it: given,
        };
        let step: Child = a_step_that_never_answers();
        let number: i32 = i32::try_from(step.id()).expect("a process number");
        let held: ALookAControlStates = ALookAControlStates::holding(number, "git");
        let began: Instant = Instant::now();
        let (outcome, a_stop): (ChildOutcome, Option<CeilingStop>) =
            monochromatic_parallel_work_within_a_budget::running_independent_jobs_side_by_side::lazy_runtime::run_on_runtime(
                wait_until_it_exits_the_stop_or_the_ceiling(
                    adopt(step),
                    None,
                    ceilings,
                    "a step",
                    told_through(&held, &ADecisionNothingIsDecidedAbout),
                    NOTHING_AFTER_THE_STOP,
                ),
            )
            .expect("the runtime")
            .expect("the wait answers");
        let lasted: Duration = began.elapsed();
        let stop: CeilingStop = a_stop.expect("the bound this arm gave came");
        assert_eq!(
            outcome,
            ChildOutcome::Signaled(libc::SIGKILL),
            "the bound this arm gave ended the step"
        );
        assert!(
            stop.waited >= given,
            "the wait did not wait the bound its caller gave: {:?} of {given:?}",
            stop.waited
        );
        assert!(
            stop.waited < no_figure_of_any_rule && lasted < no_figure_of_any_rule,
            "the wait waited a figure of its own and not the one its caller gave: {:?} against {no_figure_of_any_rule:?}",
            stop.waited
        );
    }
    {
        // What: A bound for a held step that is sooner than the usual ceiling, which this package's rule never answers.
        // Why:  The rule always makes the bound for a held step later than the ceiling it is given, so a wait that read
        //       this pair as given ends the step at the usual ceiling and one that asked a rule could not.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const sooner = Duration.fromMillis(30);
        // ```
        let sooner: Duration = Duration::from_millis(30);
        // What: The usual ceiling of this arm, which is later than the bound the caller gave for a held step.
        // Why:  A bound for a held step sooner than the ceiling is a pair no rule answers, so only a caller can.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const standing = Duration.fromSeconds(1);
        // ```
        let standing: Duration = Duration::from_secs(1);
        let ceilings: Ceilings = Ceilings {
            usually: standing,
            while_the_kernel_holds_it: sooner,
        };
        let step: Child = a_step_that_never_answers();
        let number: i32 = i32::try_from(step.id()).expect("a process number");
        let held: ALookAControlStates = ALookAControlStates::holding(number, "git");
        let (outcome, a_stop): (ChildOutcome, Option<CeilingStop>) =
            monochromatic_parallel_work_within_a_budget::running_independent_jobs_side_by_side::lazy_runtime::run_on_runtime(
                wait_until_it_exits_the_stop_or_the_ceiling(
                    adopt(step),
                    None,
                    ceilings,
                    "a step",
                    told_through(&held, &ADecisionNothingIsDecidedAbout),
                    NOTHING_AFTER_THE_STOP,
                ),
            )
            .expect("the runtime")
            .expect("the wait answers");
        let stop: CeilingStop = a_stop.expect("the usual ceiling came");
        assert_eq!(
            outcome,
            ChildOutcome::Signaled(libc::SIGKILL),
            "a pair whose held bound is sooner ends the step at its usual ceiling"
        );
        assert!(
            stop.waited >= standing,
            "the step was ended at the bound this arm gave for a held step, which no rule answers: {:?}",
            stop.waited
        );
    }
}
