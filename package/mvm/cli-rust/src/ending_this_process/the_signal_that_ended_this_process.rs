//! What:
//!     Names an ending signal,
//!     and ends this program by the signal that asked it to end.
//! Why:
//!     The command line program answers one call in one process,
//!     so after a stopped create cleans up it dies by the caller's signal.
//!     A server answers many calls in one process and must never end itself for one;
//!     only the program's entry may use these.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // ending-this-process/the-signal-that-ended-this-process.ts: process.kill(process.pid, signal) and the signal's name.
//! ```

/// Import who asked for this command and its ending request.
/// What:
///     `WhoAsked` holds the caller's ending request and answers the signal that asked it to end.
///     Its sibling is the library's `AskedToEnd`,
/// which holds that request alone.
/// Why:
///     The program's entry reads the signal the library recorded for this caller.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // package/who-asked-for-a-command/core-rust/src/lib.rs
/// ```
use monochromatic_who_asked_for_a_command::WhoAsked;

/// Name one ending signal as today's sentences spell it.
/// What:
///     `pub(crate) fn signal_name(signal: i32) -> &'static str` answers `SIGINT`,
///     `SIGHUP` or `SIGTERM` for the signal numbers the handlers install.
///     Its sibling is the signal number the asker recorded.
/// Why:
///     The interruption lines name the signal a person or a script sent.
///     A server puts this name in the message it sends its client,
///     and never ends itself.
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
///     `pub(crate) fn end_this_process_with_the_signal_that_came(who: &WhoAsked) -> !`
///     restores the recorded signal's default action and raises it against this process,
///     so the caller sees a process ended by that signal.
///     Its sibling is today's `process.kill(process.pid, signal)` after removing its listeners.
/// Why:
///     A stopped command line ends the same way today's program does after it has cleaned up,
///     and 130 is the status a shell reports for the interrupt it could not name.
///     A server must not call this:
/// it answers many commands in one process,
///     so ending this process would end every other command too;
///     a server tells the caller of the one command instead.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// detachSignals(); process.kill(process.pid, who.endingSignal);
/// ```
pub(crate) fn end_this_process_with_the_signal_that_came(who: &WhoAsked) -> ! {
    // What: the first ending signal's number, or nothing when none arrived.
    // Why:  this process ends by the signal that stopped the run.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const signal = heard.signal;
    // ```
    if let Some(signal) = who.ending_signal() {
        // What: the default action record the kernel installs before the signal is raised.
        // Why:  today's program removed its listener first, so the signal ends it at once.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // process.removeListener(signal, onSignal);
        // ```
        let mut action: libc::sigaction = unsafe { std::mem::zeroed() };
        // What: the default handler address.
        // Why:  the raised signal must terminate the process rather than run its handler again.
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
