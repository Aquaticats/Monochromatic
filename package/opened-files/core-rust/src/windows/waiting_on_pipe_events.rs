//! What:
//!     Waiting for the pipe events a read,
//!     a write or the listener's connect observes.
//! Why:
//!     Each wait turns the handles that signalled,
//!     or the timeout,
//!     into a named outcome,
//!     and the listener waits for the gather wake beside the connect and the stop.

/// Imports the Win32 handle and wait result types.
/// What:
///     `HANDLE` is Win32's opaque kernel-handle value;
///     `WAIT_EVENT` is the integer a wait answers with;
///     `WAIT_OBJECT_0` and `WAIT_TIMEOUT` name the values this module reads.
/// Why:
///     Every wait below is built on the same handle and wait result.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const WAIT_OBJECT_0 = 0;
/// const WAIT_TIMEOUT = 258;
/// ```
use windows::Win32::Foundation::{
    HANDLE,
    WAIT_EVENT,
    WAIT_OBJECT_0,
    WAIT_TIMEOUT,
};
/// Imports the Win32 wait call.
/// What:
///     `WaitForMultipleObjects` waits for the first of one or more handles or a timeout.
/// Why:
///     The reads,
///     the writes and the listener waits all end on a handle signal or on time passing.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Native Win32 wait call.
/// ```
use windows::Win32::System::Threading::WaitForMultipleObjects;

/// What:
///     `WaitResult` names which of the handles a wait observed ended it.
/// Why:
///     The caller distinguishes a signalled operation event from the stop event and from a timeout.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type WaitResult = 'event' | 'stop' | 'timeout';
/// ```
pub(crate) enum WaitResult {
    /// The operation's own event signalled.
    Event,
    /// The owner's stop event signalled.
    Stop,
    /// The timeout passed before either event signalled.
    Timeout,
}

/// What:
///     `ConnectWait` names which signal ended the listener's wait for the next later start.
/// Why:
///     The listener waits for a connection,
///     the owner's quit and a worker's gather wake,
///     which is one more outcome than a read or write wait has.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type ConnectWait = 'connected' | 'stopped' | 'gatherWake' | 'timeout';
/// ```
pub(crate) enum ConnectWait {
    /// A later start connected to the waiting pipe instance.
    Connected,
    /// The owner's stop event signalled.
    Stopped,
    /// A worker added paths to the gather and signalled the listener's wake.
    GatherWoke,
    /// The timeout passed with none of them.
    Timeout,
}

/// What:
///     `wait_on_handles` waits until one of `handles` signals or `timeout_ms` passes,
///     and answers the index of the handle that signalled,
///     or nothing for the timeout.
/// Why:
///     The read,
///     write and connect waits share one Win32 wait and its result reading.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function waitOnHandles(handles: HANDLE[], timeoutMs: number): number | undefined
/// ```
fn wait_on_handles(
    handles: &[HANDLE],
    timeout_ms: u32,
) -> Result<Option<usize>, String> {
    // What:     `waited` is the wait's answer as a Win32 wait code.
    // Why:      The checks below read which handle or timeout won.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const waited = waitForMultipleObjects(handles, false, timeoutMs);
    // ```
    // SAFETY: every handle in the slice is live for this call.
    let waited: WAIT_EVENT = unsafe { WaitForMultipleObjects(handles, false, timeout_ms) };
    // What:     `if waited == WAIT_TIMEOUT` answers no signalled handle.
    // Why:      A timeout is not an error; the caller decides whether to retry or give up.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // if (waited === WAIT_TIMEOUT) return undefined;
    // ```
    if waited == WAIT_TIMEOUT {
        // What:     Returns no signalled handle.
        // Why:      The caller reports a bounded wait ending.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // return undefined;
        // ```
        return Ok(None);
    }
    // What:     `index` is the signalled handle's place counted from `WAIT_OBJECT_0`.
    // Why:      Wait results name a handle by `WAIT_OBJECT_0` plus its index.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const index = waited - WAIT_OBJECT_0;
    // ```
    let index: usize = (waited.0).wrapping_sub(WAIT_OBJECT_0.0) as usize;
    // What:     `if index < handles.len()` checks the result names one of our handles.
    // Why:      Any other wait code is a wait failure.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // if (index < handles.length) return index;
    // ```
    if index < handles.len() {
        // What:     Returns the signalled handle's index.
        // Why:      The caller maps it back to its own wait outcome.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // return index;
        // ```
        return Ok(Some(index));
    }
    // What:     Returns the failed wait code.
    // Why:      The caller must not treat it as a completed operation.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // throw new Error(`the pipe wait failed with code ${waited}`);
    // ```
    return Err(format!("the pipe wait failed with code {}", waited.0));
}

/// What:
///     `wait_on_event_or_stop` waits until `event` signals,
///     the optional `stop_event` signals,
///     or `timeout_ms` passes.
/// Why:
///     A read on the owner's pipe must also stop promptly when the player quits.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function waitOnEventOrStop(event: HANDLE, stopEvent: HANDLE | null, timeoutMs: number): WaitResult
/// ```
pub(crate) fn wait_on_event_or_stop(
    event: HANDLE,
    stop_event: Option<HANDLE>,
    timeout_ms: u32,
) -> Result<WaitResult, String> {
    // What:     `handles` holds the operation event and, when given, the stop event.
    // Why:      `WaitForMultipleObjects` array order maps each result to a handle.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const handles = stopEvent ? [event, stopEvent] : [event];
    // ```
    let handles: Vec<HANDLE> = match stop_event {
        Some(stop) => vec![event, stop],
        None => vec![event],
    };
    // What:     `signalled` is the index of the handle that ended the wait, or nothing for the timeout.
    // Why:      The match below names the outcome the server reads.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const signalled = waitOnHandles(handles, timeoutMs);
    // ```
    let signalled: Option<usize> = wait_on_handles(handles.as_slice(), timeout_ms)?;
    // What:     `match signalled` turns the index into the wait's outcome.
    // Why:      Callers name the event, the stop or the timeout.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // if (signalled === undefined) return 'timeout';
    // return signalled === 0 ? 'event' : 'stop';
    // ```
    return match signalled {
        None => Ok(WaitResult::Timeout),
        Some(0) => Ok(WaitResult::Event),
        Some(_) => Ok(WaitResult::Stop),
    };
}

/// What:
///     `wait_on_connect_or_gather` waits until the next later start connects,
///     the owner stops,
///     a worker adds paths to the gather,
///     or `timeout_ms` passes.
/// Why:
///     The listener waits for the next start,
///     the quit and a worker's push together so paths added after it looked are still delivered.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function waitOnConnectOrGather(connectEvent: HANDLE, stopEvent: HANDLE, gatherWake: HANDLE, timeoutMs: number): ConnectWait
/// ```
pub(crate) fn wait_on_connect_or_gather(
    connect_event: HANDLE,
    stop_event: HANDLE,
    gather_wake: HANDLE,
    timeout_ms: u32,
) -> Result<ConnectWait, String> {
    // What:     `handles` holds the connect event, the stop event and the gather wake in that order.
    // Why:      The index of the signalled handle names which of the three ended the wait.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const handles = [connectEvent, stopEvent, gatherWake];
    // ```
    let handles: [HANDLE; 3] = [connect_event, stop_event, gather_wake];
    // What:     `signalled` is the index of the handle that ended the wait, or nothing for the timeout.
    // Why:      The match below names the outcome the listener reads.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const signalled = waitOnHandles(handles, timeoutMs);
    // ```
    let signalled: Option<usize> = wait_on_handles(&handles, timeout_ms)?;
    // What:     `match signalled` turns the index into the wait's outcome.
    // Why:      Callers name the connection, the stop, the gather wake or the timeout.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // if (signalled === undefined) return 'timeout';
    // return ['event', 'stop', 'wake'][signalled];
    // ```
    return match signalled {
        None => Ok(ConnectWait::Timeout),
        Some(0) => Ok(ConnectWait::Connected),
        Some(1) => Ok(ConnectWait::Stopped),
        Some(_) => Ok(ConnectWait::GatherWoke),
    };
}
