//! What:
//!  Bounded waits for a grouped child through the shared pidfd adoption,
//!  the process-group stop at its ceiling and the shared whole-tree reap.
//! Why:
//!  A step may be bounded at minutes and its helpers share the group,
//!  so the wait ends the whole group,
//!  reports expiry apart from a signal,
//!  and keeps the runner file under its line bound.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! await Promise.race([child.exited, deadline.released()]);
//! ```

/// Import the pidfd adoption helpers:
/// the child is handed over as an owned handle so the wait reads its exit without leaving a zombie.
use monochromatic_starting_and_watching_programs::holding_a_child_waiting_for_it_and_reading_an_open_file_through_it::child_awaited_through_a_pidfd::{
    OwnedChild,
    adopt,
};
/// Import the child-outcome record and its reader that turn a waited exit status into the exit code or signal.
use monochromatic_starting_and_watching_programs::starting_programs_catching_signals_and_keeping_their_output::how_a_child_program_ended::{
    ChildOutcome,
    outcome_of,
};
/// Import the process calls from `rustix` that stop the child's whole process group when the deadline expires.
use rustix::process::{
    Pid,
    Signal,
    kill_process_group,
};
/// Import the standard child handle and exit-status types the wait adopts and reads.
use std::process::{
    Child,
    ExitStatus,
};
/// Import the duration type:
/// the caller's wait bound is held as a millisecond count converted to one.
use std::time::Duration;

/// How one bounded wait of a grouped child ended.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type StepEnd = { kind: 'ended'; outcome: ChildOutcome } | { kind: 'timed-out' };
/// ```
pub(crate) enum StepEnd {
    /// The child ended by itself,
    /// with an exit code or a signal.
    Ended(
        /// The exit code or signal the child ended with once the wait saw it exit on its own.
        ChildOutcome,
    ),
    /// The bound stopped its group.
    TimedOut,
}

/// What one wait on the runtime returned,
/// for the synchronous caller.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const result = await Promise.race([child.exited, deadline.released()]);
/// ```
type RuntimeWait = Result<Option<ExitStatus>, std::io::Error>;

/// Wait for an owned child on a fresh current-thread runtime.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// await Promise.race([child.exited, timeout(timeoutMilliseconds)]);
/// ```
fn wait_on_a_runtime(
    child: Child,
    timeout_milliseconds: i64,
) -> Result<StepEnd, std::io::Error> {
    // Build a small runtime and race the child's end with its ceiling.
    // Why: The owned child's pidfd wait is asynchronous, and a fresh runtime
    // works whether or not the caller is inside another one.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const runtime = await startRuntime(); return await runtime.blockOn(wait(child));
    // ```
    let runtime: tokio::runtime::Runtime = tokio::runtime::Builder::new_current_thread()
        .enable_all()
        .build()?;
    let child_pid: u32 = child.id();
    let waited: RuntimeWait = runtime.block_on(async move {
        // Own the child, bound its wait, and kill its group at the ceiling.
        // Why: A step that never ends must not hold the driver past its bound.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const owned = adopt(child);
        // try { return await timeout(ms, owned.wait()); } catch { killGroup(pid); owned.end(); return undefined; }
        // ```
        let mut owned: OwnedChild = adopt(child);
        let limit: Duration =
            Duration::from_millis(u64::try_from(timeout_milliseconds).unwrap_or(0));
        let finished = tokio::time::timeout(limit, owned.wait()).await;
        return match finished {
            Ok(Ok(status)) => Ok(Some(status)),
            Ok(Err(error)) => Err(error),
            Err(_elapsed) => {
                // Kill the whole group, then let the shared supervisor stop the
                // process tree and reap the child within its own grace.
                // Why: A signal to the group reaches helpers the step started,
                // and the shared whole-tree stop also handles an escaped helper
                // without waiting forever for a child the kernel still holds.
                //
                // In TS you'd write (pseudocode):
                // ```ts
                // stopProcessGroup({ child }); owned.endWithTheProcessesItStarted();
                // ```
                if let Ok(raw_pid) = i32::try_from(child_pid)
                    && let Some(process_id) = Pid::from_raw(raw_pid)
                {
                    let _killed_group: Result<(), rustix::io::Errno> =
                        kill_process_group(process_id, Signal::KILL);
                }
                let _left_running: bool = owned.end_with_the_processes_it_started();
                return Ok(None);
            }
        };
    });
    return match waited {
        Ok(Some(status)) => Ok(StepEnd::Ended(outcome_of(status))),
        Ok(None) => Ok(StepEnd::TimedOut),
        Err(error) => Err(error),
    };
}

/// Wait for a grouped child,
/// using a helper thread when already on a runtime.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// await waitForChildOrDeadline(child, timeoutMilliseconds);
/// ```
pub(crate) fn wait_for_a_grouped_child(
    child: Child,
    timeout_milliseconds: i64,
) -> Result<StepEnd, std::io::Error> {
    // Run the wait directly, or on a helper thread inside a runtime.
    // Why: Entering a nested runtime panics, so a runtime caller gets a thread.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // if (insideRuntime) return await runOnThread(() => waitOnRuntime(child));
    // return await waitOnRuntime(child);
    // ```
    if tokio::runtime::Handle::try_current().is_ok() {
        let waiting = std::thread::Builder::new()
            .name(String::from("guest-step-wait"))
            .spawn(move || return wait_on_a_runtime(child, timeout_milliseconds));
        let handle = waiting?;
        let joined = handle.join();
        return match joined {
            Ok(result) => result,
            Err(_panicked) => Err(std::io::Error::other(
                "the helper thread waiting for a guest step panicked",
            )),
        };
    }
    return wait_on_a_runtime(child, timeout_milliseconds);
}
