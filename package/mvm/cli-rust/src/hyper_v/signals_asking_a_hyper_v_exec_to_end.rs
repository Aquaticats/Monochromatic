//! What:
//!     Records the first ending signal a person or a script sends to a Hyper-V exec,
//!     so the command in the machine and its relay can be ended before this program exits.
//! Why:
//!     Today's program listens for the terminal's interrupt,
//!     a service manager's termination and a closed terminal,
//!     and ends the command in the machine with exit status 130.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // package/mvm/cli/src/backend/run-commit/keep-cleaning-up-through-signals.ts
//! ```

/// Import the atomic truth value shared safely with a signal handler.
/// What:
///     `AtomicBool` can be stored and loaded from a signal handler without a lock.
///     Its sibling `bool` cannot be shared across a signal safely.
/// Why:
///     The signal handler runs in the middle of whatever this program is doing.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// let askedToEnd = false;
/// ```
use std::sync::atomic::{
    AtomicI32,
    Ordering,
};

/// Whether an ending signal has arrived.
/// What:
///     `ASKED_TO_END` starts false and becomes true on the first ending signal.
///     Its sibling `AtomicI32` would record the signal number,
/// which nothing needs.
/// Why:
///     Every wait loop asks this one value whether to stop.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const heard = { any: false };
/// ```
static ENDING_SIGNAL: AtomicI32 = AtomicI32::new(0);

/// Remember that an ending signal arrived.
/// What:
///     `extern "C" fn note_ending_signal` is the handler the kernel calls for one ending signal.
///     Its sibling is a Rust closure,
/// which cannot be called by the kernel.
/// Why:
///     A handler may only make an async-signal-safe change,
/// such as an atomic store.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function onSignal() { heard.any = true; }
/// ```
extern "C" fn note_ending_signal(signal: libc::c_int) {
    // What: store true where every wait loop reads the first ending signal.
    // Why:  later signals leave the one question answered.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // heard.any = true;
    // ```
    let _ = ENDING_SIGNAL.compare_exchange(0, signal, Ordering::SeqCst, Ordering::SeqCst);
}

/// Install the handler for the signals that end a Hyper-V exec.
/// What:
///     `pub(crate) fn watch_ending_signals` installs `note_ending_signal` for the terminal's interrupt,
///     a termination and a closed terminal,
///     and answers a sentence when the system refuses one.
///     Its sibling is today's `keepCleaningUpThroughSignals` with its three ending signals.
/// Why:
///     Without a handler the default action kills this program before it can stop the guest command or relay.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// for (const signal of ['SIGINT', 'SIGTERM', 'SIGHUP']) process.on(signal, onSignal);
/// ```
pub(crate) fn watch_ending_signals() -> Result<(), String> {
    // What: the three signals today's program ends on.
    // Why:  an interrupt, a termination and a closed terminal all ask the run to end.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const ENDING_SIGNALS = ['SIGINT', 'SIGTERM', 'SIGHUP'];
    // ```
    let ending_signals: [libc::c_int; 3] = [libc::SIGINT, libc::SIGTERM, libc::SIGHUP];
    for signal in ending_signals {
        // What: `libc::sigaction` installs one handler record;
        // the block is `unsafe` because a wrong record makes the kernel jump to a bad address.
        // Why:  the platform call has no safe wrapper in this crate.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // sigaction(signal, { handler: noteEndingSignal, flags: SA_RESTART }, null);
        // ```
        let refused = unsafe {
            // What: an all-zero action record, which the kernel fills no fields of by itself.
            // Why:  every field below is set explicitly before it is installed.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // const action = { handler: 0, mask: [], flags: 0 };
            // ```
            let mut action: libc::sigaction = std::mem::zeroed();
            // What: the handler's address as the number the kernel takes.
            // Why:  the kernel calls this address when the signal arrives.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // action.handler = addressOf(noteEndingSignal);
            // ```
            action.sa_sigaction = note_ending_signal as *const () as libc::sighandler_t;
            // What: an empty mask, so the other ending signals still arrive during the handler.
            // Why:  the handler is one atomic store and needs no blocking.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // sigemptyset(action.mask);
            // ```
            libc::sigemptyset(&mut action.sa_mask);
            // What: restart interrupted system calls,
            // which keeps a blocked pipe read from turning a signal into a read error.
            // Why:  the wait loops poll the recorded flag every few milliseconds.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // action.flags = SA_RESTART;
            // ```
            action.sa_flags = libc::SA_RESTART;
            // What: install this record and keep no copy of the previous one.
            // Why:  this program ends after the command and leaves the old disposition alone.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // return sigaction(signal, action, null);
            // ```
            libc::sigaction(signal, &action, std::ptr::null_mut())
        };
        if refused != 0 {
            let error: std::io::Error = std::io::Error::last_os_error();
            return Err(format!(
                "the handler for ending signal {signal} could not be installed: {error}"
            ));
        }
    }
    return Ok(());
}

/// Tell whether an ending signal has arrived.
/// What:
///     `pub(crate) fn asked_to_end` answers the recorded ending signal.
///     Its sibling is the signal number,
/// which nothing reads.
/// Why:
///     Every wait loop asks this before waiting again,
/// then stops the guest command and relay.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const stop = abort.signal.aborted;
/// ```
pub(crate) fn asked_to_end() -> bool {
    return ENDING_SIGNAL.load(Ordering::SeqCst) != 0;
}

/// The first ending signal's number,
/// when one arrived.
/// What:
///     `pub(crate) fn ending_signal` answers the recorded signal number or nothing.
///     Its sibling is `asked_to_end`,
/// which only tells whether one arrived.
/// Why:
///     A stopped command raises the same signal again so its caller sees the same ending.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const signal = heard.signal;
/// ```
pub(crate) fn ending_signal() -> Option<i32> {
    let signal: i32 = ENDING_SIGNAL.load(Ordering::SeqCst);
    if signal == 0 {
        return Option::None;
    }
    return Some(signal);
}
