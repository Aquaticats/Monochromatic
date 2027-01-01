//! What:
//!  The name of one signal number,
//!  such as `SIGTERM` for 15.
//! Why:
//!  Every package that reports how a child ended needs one spelling of each signal's name;
//!  a signal missing from a shorter table came out as a number,
//!  so one segmentation fault read `SIGSEGV` and another `SIG11`.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // os.constants.signals reverse lookup: 15 -> 'SIGTERM'
//! ```

/// What:
///  `SIGNAL_NAMES` pairs each standard Unix signal's system constant with the name Node prints.
///  `&[(libc::c_int, &str)]` is a borrowed slice of constant-and-name pairs;
///  its sibling two parallel arrays would let a number and its name drift apart.
/// Why:
///  Every package that reports a signal ending reads this one table,
///  and the constants follow each platform's own signal numbers.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const names = new Map([[os.constants.signals.SIGHUP, 'SIGHUP'], ...]);
/// ```
#[cfg(unix)]
const SIGNAL_NAMES: &[(libc::c_int, &str)] = &[
    (libc::SIGHUP, "SIGHUP"),
    (libc::SIGINT, "SIGINT"),
    (libc::SIGQUIT, "SIGQUIT"),
    (libc::SIGILL, "SIGILL"),
    (libc::SIGTRAP, "SIGTRAP"),
    (libc::SIGABRT, "SIGABRT"),
    (libc::SIGBUS, "SIGBUS"),
    (libc::SIGFPE, "SIGFPE"),
    (libc::SIGKILL, "SIGKILL"),
    (libc::SIGUSR1, "SIGUSR1"),
    (libc::SIGSEGV, "SIGSEGV"),
    (libc::SIGUSR2, "SIGUSR2"),
    (libc::SIGPIPE, "SIGPIPE"),
    (libc::SIGALRM, "SIGALRM"),
    (libc::SIGTERM, "SIGTERM"),
    #[cfg(any(target_os = "linux", target_os = "android"))]
    (libc::SIGSTKFLT, "SIGSTKFLT"),
    (libc::SIGCHLD, "SIGCHLD"),
    (libc::SIGCONT, "SIGCONT"),
    (libc::SIGSTOP, "SIGSTOP"),
    (libc::SIGTSTP, "SIGTSTP"),
    (libc::SIGTTIN, "SIGTTIN"),
    (libc::SIGTTOU, "SIGTTOU"),
    (libc::SIGURG, "SIGURG"),
    (libc::SIGXCPU, "SIGXCPU"),
    (libc::SIGXFSZ, "SIGXFSZ"),
    (libc::SIGVTALRM, "SIGVTALRM"),
    (libc::SIGPROF, "SIGPROF"),
    (libc::SIGWINCH, "SIGWINCH"),
    (libc::SIGIO, "SIGIO"),
    #[cfg(any(target_os = "linux", target_os = "android"))]
    (libc::SIGPWR, "SIGPWR"),
    (libc::SIGSYS, "SIGSYS"),
];

/// What:
///  Names one signal number as Node's `signalCode` does,
///  for example `15` gives `SIGTERM`.
///  `i32` is the signed 32-bit integer a Unix exit status reports its signal in;
///  its siblings `u32` and `libc::c_int` would need conversions at callers,
///  and `Option<&'static str>` borrows the name from the binary because every name is a constant.
/// Why:
///  Callers keep their own text for a missing signal or an unknown number,
///  so this answers `None` for any number it does not name.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function signalName(signalNumber: number): string | undefined {
///   return names.get(signalNumber);
/// }
/// ```
pub fn signal_name(signal_number: i32) -> Option<&'static str> {
    #[cfg(unix)]
    {
        // What: Walk the table once to find the signal number's row.
        // Why:  The table is the one place that pairs each system constant with its name.
        for entry in SIGNAL_NAMES {
            if entry.0 == signal_number {
                // What: `Some(entry.1)` wraps the borrowed static name.
                // Why:  The caller prints the name Node reports.
                return Some(entry.1);
            }
        }
        // What: `None` is the absent option for a number the table does not name.
        // Why:  Each caller keeps its own text for an unknown signal number.
        return None;
    }
    #[cfg(not(unix))]
    {
        // What: `None` is the absent option on a system with no Unix signal numbers.
        // Why:  No signal constant exists there to match.
        let _ = signal_number;
        return None;
    }
}

/// What:
///  Names one signal number for a report,
///  and spells a number that names no signal as `SIG<number>`,
///  for example `SIG47`.
/// Why:
///  A report of how a program ended needs a word in every case,
///  and the reports of all packages spell an unknown signal alike.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const signalNameOrItsNumber = (signalNumber: number) => signalName(signalNumber) ?? `SIG${signalNumber}`;
/// ```
pub fn signal_name_or_its_number(signal_number: i32) -> String {
    return match signal_name(signal_number) {
        Some(name) => String::from(name),
        None => format!("SIG{signal_number}"),
    };
}

/// The controls of naming a signal number live beside this file.
#[cfg(test)]
#[path = "signal_name_tests.rs"]
mod tests;
