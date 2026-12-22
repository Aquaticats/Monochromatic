//! What:
//!  Stops the process group led by one unreaped child and reaps its child within the grace.
//! Why:
//!  A deadline or an output overflow must end the helpers the client started too,
//!  so no child keeps a container alive or holds an output pipe after the run is stopped.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! stopProcessGroup({ child }); await waitForStop(...);
//! ```

/// Import the shared stop grace constant.
use monochromatic_starting_and_watching_programs::watching_a_started_program_until_it_stops_making_progress::watch_clock_marks_and_stopping::STOP_GRACE;
/// Import the adopted child that owns the unreaped process.
use monochromatic_starting_and_watching_programs::holding_a_child_waiting_for_it_and_reading_an_open_file_through_it::child_awaited_through_a_pidfd::OwnedChild;
/// Import rustix's negative-pid group signal call and its signal names.
use rustix::process::{
    Pid,
    Signal,
    kill_process_group,
};

/// Send one signal to the process group led by one unreaped child.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// process.kill(-pid, signal);
/// ```
pub(crate) fn signal_process_group(
    pid: u32,
    signal: Signal,
) {
    let Ok(raw) = i32::try_from(pid) else {
        return;
    };
    let Some(group) = Pid::from_raw(raw) else {
        return;
    };
    let _delivered: Result<(), rustix::io::Errno> = kill_process_group(group, signal);
}

/// Stop a bounded program's process group and reap its child within the grace.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// send(pid, 'SIGTERM'); if (!(await race(child.exited, delay(STOP_GRACE)))) { send(pid, 'SIGKILL'); await child.exited; }
/// ```
pub(crate) async fn stop_process_group(owned: &mut OwnedChild) -> Option<i32> {
    let pid: u32 = owned.id();
    if pid == 0 {
        return None;
    }
    signal_process_group(pid, Signal::TERM);
    let graceful: Result<
        Result<std::process::ExitStatus, std::io::Error>,
        tokio::time::error::Elapsed,
    > = tokio::time::timeout(STOP_GRACE, owned.wait()).await;
    if let Ok(Ok(status)) = graceful {
        return status.code();
    }
    signal_process_group(pid, Signal::KILL);
    let killed: Result<
        Result<std::process::ExitStatus, std::io::Error>,
        tokio::time::error::Elapsed,
    > = tokio::time::timeout(STOP_GRACE, owned.wait()).await;
    if let Ok(Ok(status)) = killed {
        return status.code();
    }
    let _left_running: bool = owned.end_and_reap();
    return None;
}
