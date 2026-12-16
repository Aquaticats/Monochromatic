//! What:
//! Unit tests of the stop in `stopping_the_tool.rs`:
//! a tool that ends by itself is collected and keeps its status,
//! a tool that will not end is killed at the grace,
//! and a tool the system does not report gone inside the bound is answered as still there,
//! with its process number,
//! instead of being waited for.
//! Why:
//! The three branches decide what a capped run reports,
//! and the third is the one this round added:
//! its state cannot be produced from outside the kernel on this machine
//! (a real tool in an uninterruptible call needs a stalled disk,
//! a dead network file system or a stopped file-system server,
//! and the synthetic load that would stall one is banned,
//! `AGENTS.md` rule `NLG`),
//! so the bound is handed a clock the control moves,
//! and the tool behind the child handle is a real program the control ends itself.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // stopping-the-tool.unit.test.ts
//! describe('stopWithin', () => { ... });
//! ```

/// Imports the stop under test,
/// with its timing values and its clock as parameters so a case can use a grace of zero and a clock that moves itself.
use super::{
    HowTheToolEnded,
    STOP_KILL_BOUND,
    stop_within,
};

/// Imports `Command` (start a standing program),
/// `ExitStatus` (how it ended) and `Stdio` (what its standard streams attach to).
use std::process::{
    Command,
    ExitStatus,
    Stdio,
};

/// Imports `Duration`,
/// a length of time,
/// for the grace,
/// the pause and the bound.
use std::time::Duration;

/// What:
/// `fn start(command: &str) -> std::process::Child` starts a stand-in program through `sh -c` with no standard streams.
/// Why:
/// A case must signal and collect a process it started itself,
/// named by the process number the start gave back.
/// The programs below are stand-ins:
/// they print nothing the tests read,
/// and they stand for a real tool only in how they end.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function start(command: string): ChildProcess { return spawn('sh', ['-c', command], { stdio: 'ignore' }); }
/// ```
fn start(command: &str) -> std::process::Child {
    // What:     `Command::new("sh").arg("-c").arg(command)` builds the shell that runs the stand-in's own words.
    // Why:      The stand-ins differ only in their shell words, so one helper starts all of them.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const child = spawn('sh', ['-c', command], { stdio: 'ignore' });
    // ```
    let mut command_builder: Command = Command::new("sh");
    command_builder.arg("-c").arg(command);
    // What:     `Stdio::null()` attaches all three streams to the null device, so nothing the stand-in prints can
    // reach the test's own output.
    // Why:      A case about ending must not depend on what a program prints.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // { stdio: 'ignore' }
    // ```
    command_builder
        .stdin(Stdio::null())
        .stdout(Stdio::null())
        .stderr(Stdio::null());
    // What:     `expect("start the stand-in")` unwraps the start's `Result` and stops the test with that message when
    // the shell could not be started.
    // Why:      The case cannot go on without a process to stop.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return child;
    // ```
    return command_builder.spawn().expect("start the stand-in");
}

/// What:
/// `fn a_clock_that_jumps_by(by: Duration) -> impl Fn() -> Instant` answers a clock that moves itself forward by `by`
/// on every reading,
/// starting from the moment the control asked for it.
/// Why:
/// The stop reads the clock once at the start of the grace and again whenever it looks,
/// so a clock that advances per reading is what makes the bound run out while the process itself is instant.
/// The shipped bound is a third of a second and the shipped grace five seconds,
/// so a control that waited them out would cost the suite five seconds a case.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function aClockThatJumpsBy(by: Duration): () => Instant { let moved = ZERO; const base = Instant.now(); return () => { moved += by; return base + moved; }; }
/// ```
fn a_clock_that_jumps_by(by: Duration) -> impl Fn() -> std::time::Instant {
    // What:     `Instant::now()` is the moment this clock began,
    // and `std::cell::Cell::new(Duration::ZERO)` holds how far it has moved since.
    // Why:      Every reading has to be later than the one before it, and `Instant` cannot be built from a number on this
    // machine's standard library; a `Cell` is the inner mutability a closure needs to keep the count.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const base = Instant.now(); const moved = { value: ZERO };
    // ```
    let base: std::time::Instant = std::time::Instant::now();
    let moved: std::cell::Cell<Duration> = std::cell::Cell::new(Duration::ZERO);
    // What:     The closure adds `by` to `moved` on each call and answers `base + moved`.
    // Why:      A clock that stands still would make the bound unreachable; one that jumps per reading reaches it at once.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return () => { moved.value += by; return base + moved.value; };
    // ```
    return move || {
        let next: Duration = moved.get() + by;
        moved.set(next);
        return base + next;
    };
}

/// A tool that ends by itself is collected with its own status,
/// so the run keeps the status a shell would have reported.
#[test]
fn a_tool_that_ends_by_itself_keeps_its_own_status() {
    // What:     The stand-in is `exit 7`, a program that ends at once with code 7.
    // Why:      This is the branch a capped run takes when closing the pipe is enough, which is the ordinary case, and
    // the status must be the tool's own.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const child = start('exit 7');
    // ```
    let mut child: std::process::Child = start("exit 7");
    // What:     `stop_within(&mut child, ...)` is called with a grace of one second, which the stand-in never uses
    // because it ends at once, and with the machine's own clock.
    // Why:      The call is the one the capped run makes.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const ended = stopWithin(child, 1000, 10, STOP_KILL_BOUND, () => Instant.now());
    // ```
    let ended: HowTheToolEnded = stop_within(
        &mut child,
        Duration::from_secs(1),
        Duration::from_millis(10),
        STOP_KILL_BOUND,
        &std::time::Instant::now,
    );
    // What:     `HowTheToolEnded::ByItself(status)` is the state that carries the tool's own status, and the `match`
    // takes it out.
    // Why:      The stand-in's own status is the whole claim of this branch.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // expect(status?.code).toBe(7);
    // ```
    let status: ExitStatus = match ended {
        HowTheToolEnded::ByItself(given) => given,
        HowTheToolEnded::Killed
        | HowTheToolEnded::DidNotGo {
            ..
        } => panic!("the stand-in ended by itself"),
    };
    assert_eq!(status.code(), Some(7));
}

/// A tool that ignores the stop signals and outlives the grace is killed,
/// and no status of it is reported.
#[test]
fn a_tool_that_outlives_the_grace_is_killed_and_reports_no_status() {
    // What:     The stand-in is `trap "" TERM; sleep 30`, a program that ignores `SIGTERM` and would run for thirty
    // seconds.
    // Why:      The grace must end in the kill, or a cap would leave a search running with nobody reading it.
    // What it is not:
    // a tool the kernel will not interrupt.
    // `SIGKILL` ends this stand-in at once,
    // which is what the round of 2026-12-01 found and what the case below states instead (finding H1 of
    // `doc/second-pass-read-of-0.2.3-alpha.4-of-2026-12-01.md`).
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const child = start('trap "" TERM; sleep 30');
    // ```
    let mut child: std::process::Child = start("trap \"\" TERM; sleep 30");
    // What:     A grace of zero makes the first look the last, so the stop goes straight to the kill.
    // Why:      The shipped grace of five seconds would make this case five seconds long, and the grace is the only
    // thing that changes.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const ended = stopWithin(child, 0, 10, STOP_KILL_BOUND, () => Instant.now());
    // ```
    let ended: HowTheToolEnded = stop_within(
        &mut child,
        Duration::ZERO,
        Duration::from_millis(10),
        STOP_KILL_BOUND,
        &std::time::Instant::now,
    );
    // What:     `HowTheToolEnded::Killed` is the state of a tool the kill ended inside the bound, which is this one.
    // Why:      A killed tool gives no status of its own, and reporting one would claim the tool said something.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // expect(ended.kind).toBe('killed');
    // ```
    assert!(
        matches!(ended, HowTheToolEnded::Killed),
        "a killed tool gives no status of its own: {ended:?}"
    );
    // What:     `child.try_wait()` after the stop must answer `Ok(Some(...))`: the killed tool was collected, so no
    // zombie is left behind.
    // Why:      A shadow that leaks a process per capped search would fill the machine with zombies.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // expect(child.tryWait()).toBeDefined();
    // ```
    let collected: Option<ExitStatus> = child.try_wait().expect("ask about the killed stand-in");
    assert!(
        collected.is_some(),
        "the killed stand-in must have been collected"
    );
}

/// A tool the system does not report gone inside the bound is answered as still there,
/// with the process number the signal was sent to,
/// and the stop returns instead of waiting for it.
#[test]
fn a_tool_the_bound_does_not_report_gone_is_answered_as_still_there_with_its_process_number() {
    // What:     The stand-in is `exec sleep 300`, a real program behind the child handle, and the clock jumps by the
    // shipped bound on every reading.
    // Why:      This is finding H1's state stated by the clock:
    // `SIGKILL` to a tool the kernel is holding is pending until the call it is inside returns,
    // so the old `child.wait()` waited for as long as that hold lasted and printed nothing.
    // The bound is read before the ask about the tool,
    // so a clock that has already spent it answers "still there" whatever the kernel has done with the program in the
    // meantime, which is what makes the case deterministic on a loaded machine.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const child = start('exec sleep 300'); const clock = aClockThatJumpsBy(STOP_KILL_BOUND);
    // ```
    let mut child: std::process::Child = start("exec sleep 300");
    let clock = a_clock_that_jumps_by(STOP_KILL_BOUND);
    // What:     `child.id()` is the process number this start gave back, kept before the stop because the handle no longer
    // answers it once the child is collected.
    // Why:      The line a person reads must name the process the signal was sent to, so the case holds that number.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const process = child.id();
    // ```
    let process: u32 = child.id();
    // What:     `stop_within` is called with the shipped bound and pause, and with the control's clock in place of the
    // machine's.
    // Why:      The clock is the only thing that stands between this control and a real held tool,
    // so every other figure is the shipped one.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const ended = stopWithin(child, STOP_GRACE, STOP_POLL, STOP_KILL_BOUND, clock);
    // ```
    let ended: HowTheToolEnded = stop_within(
        &mut child,
        super::STOP_GRACE,
        Duration::from_millis(10),
        STOP_KILL_BOUND,
        &clock,
    );
    // What:     `child.kill()` and `child.wait()` end and collect the stand-in the control started, so the test leaves no
    // process behind.
    // Why:      The bound only stopped the asking; the program is still this test's to end, and a
    // `sleep 300` left running for five minutes is exactly the leak the stop exists to report.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // child.kill(); child.wait();
    // ```
    let _ = child.kill();
    let _: ExitStatus = child
        .wait()
        .expect("collect the stand-in the control started");
    // What:     The `match` takes the process number out of the state that says the tool did not go.
    // Why:      The state without its number could not be looked up, which is the whole of what the line gives a reader.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // expect(ended).toEqual({ kind: 'did-not-go', process });
    // ```
    let reported: u32 = match ended {
        HowTheToolEnded::DidNotGo {
            process: named,
        } => named,
        HowTheToolEnded::ByItself(_) | HowTheToolEnded::Killed => {
            panic!("a tool the clock says was never reported gone is still there")
        }
    };
    assert_eq!(
        reported, process,
        "the state names the process number the signal was sent to"
    );
}
