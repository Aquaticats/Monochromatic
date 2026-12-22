//! What:
//!  The production termination signal adapter for `startAttached`.
//! Why:
//!  A stopped campaign must stop its container instead of dying silently,
//!  while Rust's available tokio features have no signal stream.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! process.once('SIGTERM', handle);
//! process.once('SIGINT', handle);
//! process.once('SIGHUP', handle);
//! ```

/// Import the shared adapter traits and signal enum.
use crate::campaign_runtime_environment::{
    TerminationSignal,
    TerminationSignalListener,
    TerminationSignals,
};
/// Import the runtime failure wrapper.
use crate::campaign_runtime_error::CampaignRuntimeError;
/// Import the signal constants.
use rustix::process::Signal;
/// Import the boxed future type of the listener.
use std::future::Future;
/// Import the pinned box for the object-safe future.
use std::pin::Pin;
/// Import atomics for the async-signal-safe signal flags.
use std::sync::atomic::{
    AtomicBool,
    Ordering,
};
/// Import the sleep used while polling the signal flags.
use std::time::Duration;

/// What:
///  `POLL_INTERVAL_MILLISECONDS` is how often the listener checks the signal flags.
/// Why:
///  The signal handler sets atomics safely and the listener wakes promptly without a signal stream.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const pollInterval = 5;
/// ```
const POLL_INTERVAL_MILLISECONDS: u64 = 5;

/// What:
///  `PENDING` holds one flag for each termination signal in fixed order.
/// Why:
///  A C signal handler may only touch atomics and the listener reads them on the runtime.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const pending = [false, false, false];
/// ```
static PENDING: [AtomicBool; 3] = [
    AtomicBool::new(false),
    AtomicBool::new(false),
    AtomicBool::new(false),
];

// What: The C library's `signal` function installs one simple handler.
// Why:  The standard library exposes no signal disposition call and the crate has no signal dependency.
//
// In TS you'd write (pseudocode):
// ```ts
// process.on('SIGTERM', handler)
// ```
unsafe extern "C" {
    /// What:
    ///  Installs one C signal handler and returns the previous handler value.
    /// Why:
    ///  The runtime needs a simple disposition without another signal crate.
    fn signal(
        signal_number: i32,
        handler: usize,
    ) -> usize;
}

/// What:
///  `signal_kinds` lists the three handled signals in the same order as `PENDING`.
/// Why:
///  Installation,
///  the handler and the listener map indices to signals with one table.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// [['SIGTERM', 'SIGTERM'], ...]
/// ```
fn signal_kinds() -> [(i32, TerminationSignal); 3] {
    // What: Pair each kernel signal number with its runtime signal value.
    // Why:  One fixed order keeps the atomic slot and returned signal aligned.
    return [
        (Signal::TERM.as_raw(), TerminationSignal::Term),
        (Signal::INT.as_raw(), TerminationSignal::Int),
        (Signal::HUP.as_raw(), TerminationSignal::Hup),
    ];
}

/// What:
///  `handle_signal` stores that one of the termination signals arrived.
/// Why:
///  The handler runs asynchronously and touches only async-signal-safe atomics.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// pending[index] = true;
/// ```
extern "C" fn handle_signal(signal_number: i32) {
    // What: Walk the three handled signals to find the received number.
    // Why:  The handler must not allocate or lock.
    for (index, (number, _kind)) in signal_kinds().iter().enumerate() {
        if *number == signal_number {
            // What: Record the signal in its atomic slot.
            // Why:  The listener consumes it on the runtime.
            PENDING[index].store(true, Ordering::SeqCst);
        }
    }
}

/// What:
///  `SystemTerminationSignals` installs process signal handlers for a campaign start.
/// Why:
///  Production `startAttached` catches `SIGTERM`,
///  `SIGINT` and `SIGHUP`.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// stopContainerOnTermination(containerId)
/// ```
#[derive(Debug, Clone, Copy, Default)]
pub struct SystemTerminationSignals;

/// What:
///  `SystemSignalListener` owns the saved dispositions and yields pending signals.
/// Why:
///  Dropping it restores the previous handlers exactly as `using` in TypeScript does.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// { [Symbol.dispose]() { for (const [signal, handler] of handlers) process.off(signal, handler); } }
/// ```
pub struct SystemSignalListener {
    /// Previous C handler values and signal numbers to restore on drop.
    saved: Vec<(i32, usize)>,
}

/// What:
///  `impl TerminationSignals for SystemTerminationSignals` installs the three handlers.
/// Why:
///  The listener guard exists for the lifetime of one attached start.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// process.once(signal, handler)
/// ```
impl TerminationSignals for SystemTerminationSignals {
    /// What:
    ///  Installs one handler for each termination signal and records the old values.
    /// Why:
    ///  A failure partway rolls back the handlers already installed.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// for (const signal of signals) process.once(signal, handler);
    /// ```
    fn listen(&self) -> Result<Box<dyn TerminationSignalListener>, CampaignRuntimeError> {
        // What: Collect the previous dispositions as handlers are replaced.
        // Why:  Drop restores them in the same list.
        let mut saved: Vec<(i32, usize)> = Vec::new();
        // What: Install the simple C handler for each signal.
        // Why:  The handler only stores an atomic flag.
        for (number, _kind) in signal_kinds() {
            // What: Ask the C library to replace the disposition and return the previous one.
            // Why:  The old value is restored when the listener drops.
            let previous: usize = unsafe { signal(number, handle_signal as *const () as usize) };
            // What: Check the C error sentinel `SIG_ERR`.
            // Why:  A refused disposition must not pretend the handler is installed.
            if previous == usize::MAX {
                // What: Put back the handlers already replaced.
                // Why:  A failed install leaves no partial handler behind.
                for (prior_number, prior_handler) in saved.iter().rev() {
                    let _restored: usize = unsafe { signal(*prior_number, *prior_handler) };
                }
                return Err(CampaignRuntimeError::from(std::io::Error::last_os_error()));
            }
            saved.push((number, previous));
        }
        return Ok(Box::new(SystemSignalListener {
            saved,
        }));
    }
}

/// What:
///  `impl TerminationSignalListener for SystemSignalListener` polls the pending flags.
/// Why:
///  The runtime waits for a signal while the attached start call runs concurrently.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// await nextSignal();
/// ```
impl TerminationSignalListener for SystemSignalListener {
    /// What:
    ///  Waits until one pending signal flag is set and returns its signal.
    /// Why:
    ///  A handler only records a flag because it may not wake an async task.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// return await new Promise((resolve) => process.once(signal, resolve));
    /// ```
    fn next<'future>(
        &'future mut self
    ) -> Pin<Box<dyn Future<Output = Option<TerminationSignal>> + Send + 'future>> {
        // What: Build a future that owns no borrow beyond the listener lifetime.
        // Why:  The trait returns a boxed future borrowing the listener.
        return Box::pin(async move {
            loop {
                // What: Check each handled signal's atomic flag in fixed order.
                // Why:  Consuming a set flag reports the signal exactly once.
                for (index, (_number, kind)) in signal_kinds().iter().enumerate() {
                    if PENDING[index].swap(false, Ordering::SeqCst) {
                        return Some(*kind);
                    }
                }
                // What: Let the runtime run other tasks before checking again.
                // Why:  The handler cannot wake the task directly.
                tokio::time::sleep(Duration::from_millis(POLL_INTERVAL_MILLISECONDS)).await;
            }
        });
    }
}

/// What:
///  `Drop for SystemSignalListener` restores the saved process handlers.
/// Why:
///  After the attached start ends the caller's original signal behavior returns.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// using handlers = ...; // disposal removes listeners
/// ```
impl Drop for SystemSignalListener {
    /// What:
    ///  Puts back every previous handler in reverse installation order.
    /// Why:
    ///  A successful start leaves the process as it found it.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// process.off(signal, handler);
    /// ```
    fn drop(&mut self) {
        // What: Walk saved dispositions backwards.
        // Why:  The most recently replaced handler is restored first.
        for (number, previous) in self.saved.iter().rev() {
            let _restored: usize = unsafe { signal(*number, *previous) };
        }
    }
}
