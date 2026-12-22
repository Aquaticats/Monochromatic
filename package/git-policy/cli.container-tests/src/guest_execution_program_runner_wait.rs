//! What:
//!  Bounded waits for a grouped child through the shared pidfd adoption and
//!  the process-group stop at its ceiling.
//! Why:
//!  A step may be bounded at minutes and its helpers share the group, so the
//!  wait ends the whole group and keeps the runner file under its line bound.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! await Promise.race([child.exited, deadline.released()]);
//! ```

use monochromatic_starting_and_watching_programs::holding_a_child_waiting_for_it_and_reading_an_open_file_through_it::child_awaited_through_a_pidfd::{
    OwnedChild,
    adopt,
};
use monochromatic_starting_and_watching_programs::starting_programs_catching_signals_and_keeping_their_output::how_a_child_program_ended::{
    ChildOutcome,
    outcome_of,
};
use rustix::process::{
    Pid,
    Signal,
    kill_process_group,
};
use std::process::{
    Child,
    ExitStatus,
};
use std::time::Duration;

/// How one bounded wait of a grouped child ended.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type StepEnd = { kind: 'ended'; outcome: ChildOutcome } | { kind: 'timed-out' };
/// ```
pub(crate) enum StepEnd {
    /// The child ended by itself, with an exit code or a signal.
    Ended(ChildOutcome),
    /// The bound stopped its group.
    TimedOut,
}

/// What one wait on the runtime returned, for the synchronous caller.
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
                // Kill the whole group and the child, then give the reap a short bound.
                // Why: A signal to the group reaches the helpers the step started.
                //
                // In TS you'd write (pseudocode):
                // ```ts
                // stopProcessGroup({ child }); await race(child.exited, stopGrace);
                // ```
                if let Ok(raw_pid) = i32::try_from(child_pid)
                    && let Some(process_id) = Pid::from_raw(raw_pid)
                {
                    let _killed_group: Result<(), rustix::io::Errno> =
                        kill_process_group(process_id, Signal::KILL);
                }
                let _killed_child: std::io::Result<()> = owned.kill();
                let _reaped = tokio::time::timeout(Duration::from_secs(5), owned.wait()).await;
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

/// Wait for a grouped child, using a helper thread when already on a runtime.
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

/// Map one bounded wait to the status the step command answers with.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// return ending.kind === 'stopped' ? -1 : ending.status;
/// ```
pub(crate) fn status_of_step_end(ending: StepEnd) -> i32 {
    // Copy an exit code, or minus one for a signal or a timeout.
    // Why: Node's close event reports null for a signaled child, as minus one here.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return outcome.exited ?? -1;
    // ```
    return match ending {
        StepEnd::Ended(ChildOutcome::Exited(code)) => code,
        StepEnd::Ended(ChildOutcome::Signaled(_signal)) => -1,
        StepEnd::TimedOut => -1,
    };
}
