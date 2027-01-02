//! What:
//!     Records the first ending signal a person or a script sends to a Hyper-V exec,
//!     so the command in the machine and its relay can be ended before this program exits.
//! Why:
//!     Today's program listens for the terminal's interrupt,
//!     a service manager's termination and a closed terminal,
//!     and ends the command in the machine with exit status 130.
//!     The signal record and its handlers live in the shared who-asked library now.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // package/mvm/cli/src/backend/run-commit/keep-cleaning-up-through-signals.ts
//! ```

/// Import who asked for a command and its ending request.
/// What:
///     `WhoAsked` holds the process's ending request and installs this process's signal handlers.
///     Its sibling is a request made from parts,
/// which a server or test owns.
/// Why:
///     The Hyper-V provider keeps its process-wide reads through this process's value.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // package/who-asked-for-a-command/core-rust/src/lib.rs
/// ```
use monochromatic_who_asked_for_a_command::WhoAsked;

/// Install the handler for the signals that end a Hyper-V exec.
/// What:
///     `watch_ending_signals` installs the process ending-signal handlers and answers a sentence when the system refuses one.
///     Its sibling `asked_to_end` tells whether one arrived.
/// Why:
///     Without a handler the default action kills this program before it can stop the guest command or relay.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// for (const signal of ['SIGINT', 'SIGTERM', 'SIGHUP']) process.on(signal, onSignal);
/// ```
pub(crate) fn watch_ending_signals() -> Result<(), String> {
    return WhoAsked::of_this_process().watch_for_ending();
}

/// Tell whether an ending signal has arrived.
/// What:
///     `asked_to_end` answers whether this process recorded an ending signal.
///     Its sibling `ending_signal` answers the signal's number.
/// Why:
///     Every wait loop asks this before waiting again,
/// then stops the guest command and relay.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const stop = abort.signal.aborted;
/// ```
pub(crate) fn asked_to_end() -> bool {
    return WhoAsked::of_this_process().asked_to_end();
}
