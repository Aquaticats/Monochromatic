//! What:
//! Unit tests of the wait for a program's answer:
//! a wait inside its bound says nothing,
//! a wait past it is named once and then answered,
//! the whole output is read even when it is larger than a pipe,
//! a question is ended at its deadline and reaped,
//! and the figures a stop's sentence gives come from the clock the caller passed.
//! Why:
//! The wait is the one place a run can go silent,
//! so its controls hold the states that would look the same to a person:
//! a slow program and a stuck one,
//! an answered question and an ended one.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // waiting-for-a-program-tests.ts
//! test('a wait that ends within the bound is silent', () => { ... });
//! ```

/// Imports `Duration` from `std::time`,
/// the bound and the deadline each control passes.
use std::time::Duration;

/// Imports what these controls use from `super::the_stand_ins_the_controls_of_a_wait_share_tests`:
/// the sink,
/// the shell,
/// the clock,
/// and the wait that reads a shell's answer.
use super::the_stand_ins_the_controls_of_a_wait_share_tests::{
    a_clock_that_counts_its_readings,
    a_clock_that_jumps_by,
    start_a_shell,
    the_lines_said,
    wait_for_a_shell,
};
/// Imports the wait itself,
/// which the file that declares it holds.
use super::waiting_for_a_program::wait_for_the_program;
/// Imports what these controls use from `super`:
/// the request,
/// the state a program ends in,
/// the bound on ending one,
/// and the bound on a wait's silence.
use super::{
    A_WAIT_LONGER_THAN_ORDINARY,
    RunRequest,
    THE_BOUND_ON_ENDING_A_PROGRAM,
    TheEndOfAProgram,
};

/// A wait that ends within the bound says nothing:
/// the line is for a wait that has outlasted an ordinary answer,
/// not for every start.
#[test]
fn a_wait_that_ends_within_the_bound_is_silent() {
    let (said, say) = the_lines_said();
    let (output, _) = wait_for_a_shell("echo answered", Duration::from_secs(30), &say);
    assert_eq!(String::from_utf8_lossy(&output.stdout), "answered\n");
    assert!(
        said.borrow().is_empty(),
        "an ordinary answer prints no line about waiting: {:?}",
        said.borrow()
    );
}

/// What:
/// The one line a wait prints once it has passed the bound,
/// which names the program and every argument it was started with.
/// Why:
/// A run whose `rustup` never answers prints nothing else,
/// so this line is the only thing that tells a person what is outstanding;
/// the command it names has to be the one the run is waiting on.
#[test]
fn a_wait_that_passes_the_bound_says_what_is_being_waited_for() {
    let (said, say) = the_lines_said();
    let bound = Duration::from_millis(50);
    let (output, request) = wait_for_a_shell("sleep 0.4; echo answered", bound, &say);
    assert_eq!(
        String::from_utf8_lossy(&output.stdout),
        "answered\n",
        "the answer is still read whole"
    );
    let lines: Vec<String> = said.borrow().clone();
    assert_eq!(lines.len(), 1, "the wait is named once: {lines:?}");
    assert!(
        lines[0].contains(&format!("still waiting for `{}` to answer", request.line())),
        "the line names the command the run waits on: {lines:?}"
    );
    assert!(
        lines[0].contains(&format!(
            "{:.1} s after this command started it",
            bound.as_secs_f64()
        )),
        "the line says how long the bound is, so a reader can judge the wait: {lines:?}"
    );
    assert!(
        lines[0].contains("no deadline ends that wait"),
        "the line says no cut-off follows, which is what the run does: {lines:?}"
    );
}

/// A wait that outlasts the bound several times over is named once,
/// not once per bound:
/// a program that runs for a minute prints one line.
#[test]
fn a_wait_that_outlasts_the_bound_twice_is_still_named_once() {
    let (said, say) = the_lines_said();
    let (output, _) = wait_for_a_shell("sleep 0.6; echo answered", Duration::from_millis(50), &say);
    assert_eq!(String::from_utf8_lossy(&output.stdout), "answered\n");
    assert_eq!(
        said.borrow().len(),
        1,
        "one line however long the wait lasts: {:?}",
        said.borrow()
    );
}

/// The output of a program that prints more than a pipe holds is read while it runs,
/// which is what the wait's own reading thread is for:
/// a child blocked on a full pipe would otherwise never end,
/// and no wait would end with it.
#[test]
fn a_programs_whole_output_is_read_even_when_it_is_larger_than_a_pipe() {
    let (said, say) = the_lines_said();
    let (output, _) = wait_for_a_shell(
        "i=0; while [ $i -lt 4000 ]; do echo 0123456789012345678901234567890123456789; i=$((i+1)); done",
        Duration::from_secs(30),
        &say,
    );
    assert_eq!(
        String::from_utf8_lossy(&output.stdout).lines().count(),
        4000,
        "every line the program printed is in the answer"
    );
    assert!(
        said.borrow().is_empty(),
        "reading a large answer needs no line about waiting: {:?}",
        said.borrow()
    );
}

/// What:
/// A program that never answers is ended at the deadline,
/// and the wait leaves no zombie behind.
/// Why:
/// The point of the deadline is that an unattended run cannot hang on the question,
/// and a killed program this command started has to be reaped.
#[test]
fn a_program_that_never_answers_is_ended_at_the_deadline_and_reaped() {
    let request: RunRequest =
        RunRequest::new("sh", &["-c", "exec sleep 300"]).with_deadline(Duration::from_millis(20));
    let child: std::process::Child = start_a_shell("exec sleep 300");
    // What:
    // the program's own number,
    // taken before the handle is given to the wait.
    // Why:
    // The control has to ask about that one process afterwards,
    // and the handle does not outlive the wait.
    // In TS you'd write (pseudocode):
    // ```ts
    // const pid = child.pid;
    // ```
    let pid: u32 = child.id();
    let (said, say) = the_lines_said();
    let answer = wait_for_the_program(
        child,
        &request,
        Duration::from_secs(30),
        &say,
        &std::time::Instant::now,
    )
    .expect("the wait answers even when the program does not");
    assert!(
        answer.end.the_deadline_ended_it(),
        "the program never answered, so the deadline ended it"
    );
    assert!(
        said.borrow().is_empty(),
        "the deadline came before the notice's bound: {:?}",
        said.borrow().join(" ")
    );
    // What:
    // the entry the kernel keeps for a process number,
    // which is there for a living process and for an unreaped one,
    // and gone once it is reaped.
    // Why:
    // The entry is what tells "ended and reaped" from "ended and left standing",
    // and the wait's own promise is the first.
    // In TS you'd write (pseudocode):
    // ```ts
    // expect(existsSync(`/proc/${pid}`)).toBe(false);
    // ```
    let kept: std::path::PathBuf = std::path::Path::new("/proc").join(pid.to_string());
    assert!(
        !kept.exists(),
        "the program was reaped, so the kernel keeps no entry for it: {}",
        kept.display()
    );
}

/// What:
/// The deadline ends the program it was given and nothing else:
/// a second program this command started keeps running.
/// Why:
/// The owner's answer gives a deadline to the two questions,
/// and a command that ended whatever it could reach would end other work of the same run;
/// this is the state that would show it.
#[test]
fn the_deadline_ends_the_program_it_was_given_and_no_other() {
    // What:
    // a program this command started for its own reasons,
    // held by its own handle,
    // which nothing should end.
    // Why:
    // The control needs a live child of the same process that the wait does not own.
    // In TS you'd write (pseudocode):
    // ```ts
    // let bystander = spawn('sh', ['-c', 'exec sleep 300']);
    // ```
    let mut bystander: std::process::Child = std::process::Command::new("sh")
        .arg("-c")
        .arg("exec sleep 300")
        .stdin(std::process::Stdio::null())
        .stdout(std::process::Stdio::null())
        .stderr(std::process::Stdio::null())
        .spawn()
        .expect("start the program that must keep running");
    let request: RunRequest =
        RunRequest::new("sh", &["-c", "exec sleep 300"]).with_deadline(Duration::from_millis(20));
    let (said, say) = the_lines_said();
    let answer = wait_for_the_program(
        start_a_shell("exec sleep 300"),
        &request,
        Duration::from_secs(30),
        &say,
        &std::time::Instant::now,
    )
    .expect("the wait answers");
    assert!(
        answer.end.the_deadline_ended_it(),
        "the deadline ended the program it was given"
    );
    let still_running: bool = bystander
        .try_wait()
        .expect("ask whether the other program ended")
        .is_none();
    assert!(
        still_running,
        "the deadline ended only the program it was given, not this one"
    );
    bystander
        .kill()
        .expect("end the program the control started");
    bystander
        .wait()
        .expect("reap the program the control started");
    assert!(said.borrow().is_empty(), "{:?}", said.borrow().join(" "));
}

/// What:
/// The wait a question lasted is read from the clock the caller handed in.
/// Why:
/// A control must not sleep for the shipped bound,
/// and the sentence a person reads gives that figure,
/// so the number has to come from the clock rather than from a stopwatch the control cannot move.
#[test]
fn the_wait_a_question_ended_is_the_clock_it_was_given() {
    let request: RunRequest =
        RunRequest::new("sh", &["-c", "exec sleep 300"]).with_deadline(Duration::from_millis(20));
    let child: std::process::Child = start_a_shell("exec sleep 300");
    let (said, say) = the_lines_said();
    let jumps_by: Duration = Duration::from_secs(1);
    let clock = a_clock_that_jumps_by(jumps_by);
    let answer = wait_for_the_program(child, &request, Duration::from_secs(30), &say, &clock)
        .expect("the wait answers even when the program does not");
    // What:
    // the wait the answer names,
    // which is a whole number of the clock's own movements.
    // Why:
    // The wait reads the clock once at the start and again at each moment it has a figure to give,
    // so a wait taken from that clock is a multiple of one movement;
    // the count itself is the code's business and the control holds only that the figure is the clock's.
    // In TS you'd write (pseudocode):
    // ```ts
    // const waited = answer.endedAtTheDeadlineAfter; expect(waited % jumpsBy).toBe(0); expect(waited).toBeGreaterThanOrEqual(jumpsBy);
    // ```
    let waited: Duration = answer.end.waited().expect("the deadline ended the program");
    assert!(
        waited >= jumps_by,
        "the figure is at least one movement of the clock, not the 20 ms the wait really took: {waited:?}"
    );
    assert_eq!(
        waited.as_millis() % jumps_by.as_millis(),
        0,
        "the figure is a whole number of the clock's movements: {waited:?}"
    );
    assert!(said.borrow().is_empty(), "{:?}", said.borrow().join(" "));
}

/// What:
/// A program whose answer comes after this command's notice bound but inside its deadline is named once by the wait line,
/// and is not ended.
/// Why:
/// A deadline longer than the notice keeps the line's own purpose:
/// the person learns what is outstanding while the command still waits,
/// and the line then says the deadline that ends it rather than that nothing does.
#[test]
fn a_wait_past_the_notice_inside_the_deadline_is_named_and_then_answered() {
    let deadline = super::THE_DEADLINE_OF_THE_TWO_RUSTUP_QUESTIONS;
    let request: RunRequest = RunRequest::new("sh", &["-c", "sleep 0.25; echo answered"])
        .with_deadline(deadline);
    let child: std::process::Child = start_a_shell("sleep 0.25; echo answered");
    let (said, say) = the_lines_said();
    let answer = wait_for_the_program(
        child,
        &request,
        Duration::from_millis(50),
        &say,
        &std::time::Instant::now,
    )
    .expect("the wait answers even when the program does not");
    assert_eq!(
        answer.end,
        TheEndOfAProgram::EndedOnItsOwn,
        "the deadline is far away, so the answer is the answer"
    );
    assert_eq!(String::from_utf8_lossy(&answer.output.stdout), "answered\n");
    let lines: Vec<String> = said.borrow().clone();
    assert_eq!(lines.len(), 1, "the wait is named once: {lines:?}");
    assert!(
        lines[0].contains(&format!(
            "this command ends that wait {:.1} s after it started it",
            deadline.as_secs_f64()
        )),
        "the line says what ends the wait it names: {lines:?}"
    );
}

// endregion

/// What:
/// A program that ends as soon as it is stopped is answered as stopped,
/// within the bound,
/// and the answer says so.
/// Why:
/// This is the ordinary state of the deadline,
/// and it is what the new bound must leave exactly as it was:
/// a control that only proved an unanswered stop would also pass with every stop reported as unanswered.
#[test]
fn a_program_the_stop_ends_is_reported_stopped_within_the_bound() {
    let request: RunRequest =
        RunRequest::new("sh", &["-c", "exec sleep 300"]).with_deadline(Duration::from_millis(20));
    let child: std::process::Child = start_a_shell("exec sleep 300");
    let (said, say) = the_lines_said();
    let started: std::time::Instant = std::time::Instant::now();
    let answer = wait_for_the_program(
        child,
        &request,
        Duration::from_secs(30),
        &say,
        &std::time::Instant::now,
    )
    .expect("the wait answers even when the program does not");
    let took: Duration = started.elapsed();
    // What:
    // the state the answer reports,
    // which has to be the stopped one and not the one about a program that is still there.
    // Why:
    // The two differ only in whether the system gave a status inside the bound,
    // so a control that did not name the state would pass on either.
    // In TS you'd write (pseudocode):
    // ```ts
    // expect(answer.end.kind).toBe('stopped-at-the-deadline');
    // ```
    assert!(
        matches!(answer.end, TheEndOfAProgram::StoppedAtTheDeadline(_)),
        "a program a stop ends is answered as stopped: {:?}",
        answer.end
    );
    assert!(
        !answer.end.still_running_after_the_stop(),
        "the program was gone, so the clause about it still running must not be said: {:?}",
        answer.end
    );
    // What:
    // how long the whole wait took,
    // which is the deadline plus however long the stop took to be answered.
    // Why:
    // The bound is what keeps that second part small;
    // a control only on the reported figure would pass a wait that never returned.
    // In TS you'd write (pseudocode):
    // ```ts
    // expect(took).toBeLessThan(20 + THE_BOUND_ON_ENDING_A_PROGRAM + slack);
    // ```
    assert!(
        took < Duration::from_millis(20)
            + THE_BOUND_ON_ENDING_A_PROGRAM
            + Duration::from_millis(200),
        "the whole wait is the deadline plus one stop within its bound: {took:?}"
    );
    assert!(said.borrow().is_empty(), "{:?}", said.borrow().join(" "));
}

/// What:
/// A request with no deadline never reaches the asking loop:
/// the blocking wait answers it,
/// and the clock the loop reads on every pass is read at most a handful of times.
/// Why:
/// This is the other half of the earlier read's L-8:
/// the release asked about a program that closed its pipes every millisecond for as long as it ran,
/// and a request with no deadline is most of the programs this tool starts.
/// The count of the clock's readings is the one thing that tells the two paths apart from outside:
/// the blocking wait reads the clock at the start and once when it asks whether a deadline has passed,
/// and the asking loop reads it once on every pass,
/// so half a second of asking is hundreds of readings and the blocking wait is two.
/// The earlier control asserted only that the program ended on its own within its own half second,
/// which the asking loop answers exactly as the blocking wait does,
/// so putting the loop back left it green (L-11 of the second pass of `0.2.7-alpha.31`).
#[test]
fn a_request_with_no_deadline_is_waited_for_without_asking() {
    // What:
    // a program that closes both pipes at once and then runs for a measured half second,
    // with no deadline on the request,
    // and a clock that counts its own readings.
    // Why:
    // The state the asking loop was written for is exactly this one,
    // and the count is what says whether that loop ran.
    // In TS you'd write (pseudocode):
    // ```ts
    // const request = RunRequest::new('sh', ['-c', 'exec 1>&- 2>&-; exec sleep 0.5']);
    // const [readings, clock] = aClockThatCountsItsReadings();
    // ```
    let request: RunRequest = RunRequest::new("sh", &["-c", "exec 1>&- 2>&-; exec sleep 0.5"]);
    let child: std::process::Child = start_a_shell("exec 1>&- 2>&-; exec sleep 0.5");
    let (said, say) = the_lines_said();
    let (readings, clock) = a_clock_that_counts_its_readings();
    let started: std::time::Instant = std::time::Instant::now();
    let answer = wait_for_the_program(child, &request, A_WAIT_LONGER_THAN_ORDINARY, &say, &clock)
        .expect("the wait answers");
    let took: Duration = started.elapsed();
    assert_eq!(
        answer.end,
        TheEndOfAProgram::EndedOnItsOwn,
        "a request with no deadline is never ended by one: {:?}",
        answer.end
    );
    assert!(
        took >= Duration::from_millis(500),
        "the wait is as long as the program ran and no shorter: {took:?}"
    );
    assert!(
        said.borrow().is_empty(),
        "half a second is inside the notice's bound: {:?}",
        said.borrow()
    );
    // What:
    // how many times the wait read the clock it was given,
    // which is two on the blocking wait and one per pass on the asking loop.
    // Why:
    // A loop that asks every millisecond for half a second reads the clock hundreds of times,
    // so a handful is what "without asking" means in a figure a control can hold.
    // In TS you'd write (pseudocode):
    // ```ts
    // expect(readings.value).toBeLessThan(10);
    // ```
    assert!(
        readings.get() < 10,
        "the blocking wait read the clock {} times in {:?}; the asking loop reads it once a millisecond, which is hundreds",
        readings.get(),
        took
    );
}

// endregion
