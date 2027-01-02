//! What:
//!     Records the first ending signal a person or a script sends to this program,
//!     and ends this program by that same signal when asked.
//! Why:
//!     A command that started a program must stop it and clean up before exiting,
//!     and the caller then sees the same signal that stopped the run.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // keep-cleaning-up-through-signals.ts and create-interruption.ts: the first signal is recorded.
//! ```

/// Import the atomic integer shared safely with a signal handler.
/// What:
///     `AtomicI32` stores the number of the first ending signal without a lock.
///     Its siblings are `AtomicBool`,
/// which would not name the signal,
///     and `AtomicUsize`,
/// which is wider than a signal number needs.
/// Why:
///     The handler runs in the middle of this program and may only make one safe change.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const heard = { signal: undefined as NodeJS.Signals | undefined };
/// ```
use std::sync::atomic::{
    AtomicI32,
    Ordering,
};

/// The number of the first ending signal,
/// or zero when none has arrived.
/// What:
///     `ENDING_SIGNAL` starts at zero and the handler stores the first signal's number in it.
///     Its sibling is a plain integer,
/// which a signal handler cannot safely write while other code reads it.
/// Why:
///     Every wait asks this one value which signal came,
/// and later signals leave the first answer standing.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const heard = { signal: undefined as NodeJS.Signals | undefined };
/// ```
static ENDING_SIGNAL: AtomicI32 = AtomicI32::new(0);

/// Remember the first ending signal a person or a script sent.
/// What:
///     `extern "C" fn note_ending_signal` is the handler the kernel calls for one ending signal.
///     Its sibling is a Rust closure,
/// which the kernel cannot call.
/// Why:
///     A handler may only make an async-signal-safe change,
/// and one compare-exchange that stores only while none was stored is that change.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function onSignal(signal) { if (heard.signal === undefined) heard.signal = signal; }
/// ```
extern "C" fn note_ending_signal(signal: libc::c_int) {
    // What: store the signal only when none was stored yet.
    // Why:  the first signal is the one the wait and the ending name.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // if (heard.signal === undefined) heard.signal = signal;
    // ```
    let _ = ENDING_SIGNAL.compare_exchange(0, signal, Ordering::SeqCst, Ordering::SeqCst);
}

/// Install the handler for the signals that end this program.
/// What:
///     `pub(crate) fn watch_ending_signals` installs `note_ending_signal` for the terminal's interrupt,
///     a termination request and a closed terminal,
///     and answers a sentence when the system refuses one.
///     Its siblings are today's `keepCleaningUpThroughSignals` and `watchingBeamCreateSignals`,
/// which each install their own listener set.
/// Why:
///     Without a handler the default action kills this program before it can stop what it started.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// for (const signal of ['SIGINT', 'SIGTERM', 'SIGHUP']) process.on(signal, onSignal);
/// ```
pub(crate) fn watch_ending_signals() -> Result<(), String> {
    // What: the three signals today's exec hears, one handler installed per signal.
    // Why:  an interrupt, a termination request and a closed terminal all ask the run to end.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const ENDING_SIGNALS = ['SIGINT', 'SIGTERM', 'SIGHUP'];
    // ```
    let ending_signals: [libc::c_int; 3] = [libc::SIGINT, libc::SIGTERM, libc::SIGHUP];
    for signal in ending_signals {
        // What: the installed handler's refusal, zero when the kernel took the handler.
        // Why:  a handler that could not be installed is reported instead of ignored.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // process.on(signal, onSignal);
        // ```
        let refused: libc::c_int = unsafe {
            // What: an all-zero action record, which the kernel fills no field of by itself.
            // Why:  every field below is set explicitly before it is installed.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // const action = { handler: 0, mask: [], flags: 0 };
            // ```
            let mut action: libc::sigaction = std::mem::zeroed();
            // What: the handler's address as the number the kernel takes.
            // Why:  the kernel calls this address when a named signal arrives.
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
            // Why:  the waits poll the recorded signal instead of handling interrupted calls.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // action.flags = SA_RESTART;
            // ```
            action.sa_flags = libc::SA_RESTART;
            // What: install this record and keep no copy of the previous one.
            // Why:  this program ends after the run and leaves the old disposition alone.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // return sigaction(signal, action, null);
            // ```
            libc::sigaction(signal, &action, std::ptr::null_mut())
        };
        if refused != 0 {
            // What: the operating system's reason for refusing the handler.
            // Why:  the caller reports it in one line.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // throw new Error(`... ${error.message}`);
            // ```
            let error: std::io::Error = std::io::Error::last_os_error();
            return Err(format!(
                "the handler for ending signal {signal} could not be installed: {error}"
            ));
        }
    }
    // What: the success variant wrapping nothing, the function's tail expression.
    // Why:  every named signal now records itself instead of killing this program.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return;
    // ```
    return Ok(());
}

/// Tell whether an ending signal has arrived.
/// What:
///     `pub(crate) fn asked_to_end` answers whether the recorded signal number is not zero.
///     Its sibling is `signal_that_came`,
/// which also answers which signal arrived.
/// Why:
///     Wait loops that do not end a started program ask only whether to stop.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const stop = heard.signal !== undefined;
/// ```
pub(crate) fn asked_to_end() -> bool {
    // What: the stored signal number loaded where the handler writes it.
    // Why:  zero is the one value no ending signal stores.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // heard.signal !== undefined;
    // ```
    return ENDING_SIGNAL.load(Ordering::SeqCst) != 0;
}

/// The first ending signal's number,
/// when one arrived.
/// What:
///     `pub(crate) fn signal_that_came` answers the recorded signal number or nothing.
///     Its sibling is `asked_to_end`,
/// which only tells whether one arrived.
/// Why:
///     A stopped run cleans up and then ends this process by the same signal.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const signal = heard.signal;
/// ```
pub(crate) fn signal_that_came() -> Option<i32> {
    // What: the stored signal number, zero when none arrived.
    // Why:  the handler only ever stores a positive signal number.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const value = heard.signal;
    // ```
    let value: i32 = ENDING_SIGNAL.load(Ordering::SeqCst);
    if value == 0 {
        // What: the nothing variant of `Option`, because no signal was stored.
        // Why:  the caller reads no signal and goes on.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // return undefined;
        // ```
        return Option::None;
    }
    // What: the present variant wrapping the stored number, the tail expression.
    // Why:  the caller ends this process by this signal after cleaning up.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return value;
    // ```
    return Some(value);
}

/// Name one ending signal as today's sentences spell it.
/// What:
///     `pub(crate) fn signal_name(signal: i32) -> &'static str` answers `SIGINT`,
///     `SIGHUP` or `SIGTERM` for the signal numbers the handlers install.
///     Its sibling is the signal number the handler stored.
/// Why:
///     The interruption lines name the signal a person or a script sent.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const name = signal === 'SIGINT' ? 'SIGINT' : signal === 'SIGHUP' ? 'SIGHUP' : 'SIGTERM';
/// ```
pub(crate) fn signal_name(signal: i32) -> &'static str {
    if signal == libc::SIGINT {
        return "SIGINT";
    }
    if signal == libc::SIGHUP {
        return "SIGHUP";
    }
    return "SIGTERM";
}

/// End this process with the signal that came,
/// or with exit status 130 when none was recorded.
/// What:
///     `pub(crate) fn end_this_process_with_the_signal_that_came() -> !`
///     restores the recorded signal's default action and raises it against this process,
///     so the caller sees a process ended by that signal.
///     Its sibling is today's `process.kill(process.pid, signal)` after removing its listeners.
/// Why:
///     A stopped run ends the same way today's program does after it has cleaned up,
///     and 130 is the status a shell reports for the interrupt it could not name.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// detachSignals(); process.kill(process.pid, signal);
/// ```
pub(crate) fn end_this_process_with_the_signal_that_came() -> ! {
    // What: the first ending signal's number, or nothing when none arrived.
    // Why:  this process ends by the signal that stopped the run.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const signal = heard.signal;
    // ```
    if let Some(signal) = signal_that_came() {
        // What: the default action record the kernel installs before the signal is raised.
        // Why:  today's program removed its listener first, so the signal ends it at once.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // process.removeListener(signal, onSignal);
        // ```
        let mut action: libc::sigaction = unsafe { std::mem::zeroed() };
        // What: the default handler address.
        // Why:  the raised signal must terminate the process rather than run this handler again.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // process.removeListener(signal, onSignal);
        // ```
        action.sa_sigaction = libc::SIG_DFL;
        // What: an empty signal mask for the raise.
        // Why:  the signal must not be blocked while it is raised.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // process.removeListener(signal, onSignal);
        // ```
        unsafe {
            libc::sigemptyset(&mut action.sa_mask);
        }
        // What: install the default action, then raise the signal against this process.
        // Why:  the operating system ends this process with the same status a killed process has.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // process.kill(process.pid, signal);
        // ```
        unsafe {
            libc::sigaction(signal, &action, std::ptr::null_mut());
            libc::raise(signal);
        }
        // What: a nonzero exit status if raising the signal somehow returned.
        // Why:  a stopped run must never look like a success.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // process.exit(128 + signal);
        // ```
        std::process::exit(128 + signal);
    }
    // What: exit status 130, the shell's number for an interrupt by signal two.
    // Why:  a run stopped without a recorded signal still must not look like a success.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // process.exit(130);
    // ```
    std::process::exit(130);
}
