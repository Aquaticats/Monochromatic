//! What:
//!  Stops one started program's process group and reaps its leader within the grace.
//! Why:
//!  A deadline or an output overflow must end the helpers the client started too,
//!  so no child keeps a container alive or holds an output pipe after the run is stopped.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! stopProcessGroup(processGroupId, { child }); await waitForStop(...);
//! ```

/// Import the shared stop grace constant.
use monochromatic_starting_and_watching_programs::watching_a_started_program_until_it_stops_making_progress::watch_clock_marks_and_stopping::STOP_GRACE;
/// Import the adopted child that owns the unreaped process.
use monochromatic_starting_and_watching_programs::holding_a_child_waiting_for_it_and_reading_an_open_file_through_it::child_awaited_through_a_pidfd::OwnedChild;
/// Import rustix's negative-pid group signal call,
/// its no-signal group check and its signal names.
use rustix::process::{
    Pid,
    Signal,
    kill_process_group,
    test_kill_process_group,
};

/// Send one signal to one process group.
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

/// Whether any process still belongs to one process group.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// process.kill(-pid, 0) succeeds while the group has a member.
/// ```
fn process_group_exists(pid: u32) -> bool {
    // What:     `raw` is the process-group number narrowed to the signed 32-bit integer `kill` takes.
    // Why:      `u32` is the group id type here, and `i32` is its signed sibling for the system call.
    // Gotcha:   `try_from` returns `Err` for a value too large for `i32`; `let Ok` refuses it safely.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const raw = pid <= 2 ** 31 - 1 ? pid : undefined;
    // if (raw === undefined) return false;
    // ```
    let Ok(raw) = i32::try_from(pid) else {
        return false;
    };
    // What:     `Some(group)` is rustix's validated non-zero process-group number.
    // Why:      `test_kill_process_group` accepts only a `Pid` value, not a plain integer.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const group = raw === 0 ? undefined : raw;
    // if (group === undefined) return false;
    // ```
    let Some(group) = Pid::from_raw(raw) else {
        return false;
    };
    // What:     `test_kill_process_group` sends no signal and answers `Ok` while a member exists.
    // Why:      the stop must not send `SIGKILL` to an empty group number that a new group may reuse.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // try { process.kill(-group, 0); return true; } catch { return false; }
    // ```
    return test_kill_process_group(group).is_ok();
}

/// Stop a started program's process group and reap its leader within the grace.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// send(groupId, 'SIGTERM');
/// await race(leader.exited, delay(STOP_GRACE));
/// if (groupExists(groupId)) send(groupId, 'SIGKILL');
/// await leader.exited;
/// ```
pub(crate) async fn stop_process_group(
    process_group_id: u32,
    owned: &mut OwnedChild,
) -> Option<i32> {
    // What:     `process_group_id == 0` means the caller saved no group number before the leader was reaped.
    // Why:      `Pid::from_raw(0)` names the caller's own group, so a zero id must never be signalled.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // if (processGroupId === 0) return undefined;
    // ```
    if process_group_id == 0 {
        return None;
    }
    signal_process_group(process_group_id, Signal::TERM);
    let graceful: Result<
        Result<std::process::ExitStatus, std::io::Error>,
        tokio::time::error::Elapsed,
    > = tokio::time::timeout(STOP_GRACE, owned.wait()).await;
    // What:     `leader_status` keeps the exit status when the leader ended during the polite grace.
    // Why:      a reaped leader leaves `OwnedChild::id()` at zero, so the saved group id still finds its descendants.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const leaderStatus = graceful.ok?.ok;
    // ```
    let leader_status: Option<std::process::ExitStatus> = match graceful {
        Ok(Ok(status)) => Some(status),
        _ => None,
    };
    if !process_group_exists(process_group_id) {
        return leader_status.and_then(|status| return status.code());
    }
    // What:     `SIGKILL` reaches every member still in the saved group, including a leader the wait already reaped.
    // Why:      polite stop alone leaves a descendant that ignores `SIGTERM` or that outlived its exited leader.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // if (groupExists(processGroupId)) send(processGroupId, 'SIGKILL');
    // ```
    signal_process_group(process_group_id, Signal::KILL);
    if let Some(status) = leader_status {
        return status.code();
    }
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
