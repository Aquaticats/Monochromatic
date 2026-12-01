//! What:
//! Unit tests of the stop in `stopping_the_tool.rs`:
//! a tool that ends by itself is collected and keeps its status,
//! and a tool that will not end is killed at the grace.
//! Why:
//! The two branches decide what a capped run reports,
//! and the case that matters (a tool the kernel will not interrupt) cannot be produced on a working machine,
//! so the kill path is shown with a grace of zero and a stand-in that ignores `SIGTERM`.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // stopping-the-tool.unit.test.ts
//! describe('stopWithin', () => { ... });
//! ```

/// Imports the stop under test,
/// with its two timing values as parameters so a case can use a grace of zero.
use super::stop_within;

/// Imports `Command` (start a standing program),
/// `ExitStatus` (how it ended) and `Stdio` (what its standard streams attach to).
use std::process::{
    Command,
    ExitStatus,
    Stdio,
};

/// Imports `Duration`,
/// a length of time,
/// for the grace and the pause.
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
/// function start(command: string): ChildProcess { return spawnSyncShell(['-c', command], { stdio: 'ignore' }); }
/// ```
fn start(command: &str) -> std::process::Child {
    // What:     `Command::new("sh").arg("-c").arg(command)` builds the shell that runs the stand-in's own words.
    // Why:      The two stand-ins differ only in their shell words, so one helper starts both.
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
    // because it ends at once.
    // Why:      The call is the one the capped run makes.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const status = stopWithin(child, 1000, 10);
    // ```
    let status: Option<ExitStatus> = stop_within(&mut child, Duration::from_secs(1), Duration::from_millis(10));
    // What:     `status.map(...)` turns "how it ended" into "which code, if it ended", and the case pins code 7.
    // Why:      The stand-in's own status is the whole claim of this branch.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // expect(status?.code).toBe(7);
    // ```
    let code: Option<i32> = status.map(|found: ExitStatus| return found.code()).flatten();
    assert_eq!(code, Some(7));
}

/// A tool that ignores `SIGTERM` and outlives the grace is killed,
/// and no status of it is reported.
#[test]
fn a_tool_that_outlives_the_grace_is_killed_and_reports_no_status() {
    // What:     The stand-in is `trap "" TERM; sleep 30`, a program that ignores `SIGTERM` and would run for thirty
    // seconds;
    // `trap "" TERM` is the shape of a tool the kernel will not interrupt, which is the case the grace bounds.
    // Why:      The kill path must be shown to end the tool, or a cap would leave a search running with nobody
    // reading it.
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
    // const status = stopWithin(child, 0, 10);
    // ```
    let status: Option<ExitStatus> = stop_within(&mut child, Duration::ZERO, Duration::from_millis(10));
    assert!(status.is_none(), "a killed tool gives no status of its own");
    // What:     `child.try_wait()` after the stop must answer `Ok(Some(...))`: the killed tool was collected, so no
    // zombie is left behind.
    // Why:      A shadow that leaks a process per capped search would fill the machine with zombies.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // expect(child.tryWait()).toBeDefined();
    // ```
    let collected: Option<ExitStatus> = child.try_wait().expect("ask about the killed stand-in");
    assert!(collected.is_some(), "the killed stand-in must have been collected");
}
