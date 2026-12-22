//! What:
//!  The Linux signal names Node prints for a process ended by a signal.
//! Why:
//!  The podman query failure sentence names the signal as the TypeScript's
//!  child process `signal` field does,
//!  such as `SIGTERM` rather than its number.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! const signal = child.signalCode; // 'SIGTERM' | null
//! ```

/// What:
///  `SIGNAL_NAMES` maps each standard Linux signal number to its Node name.
///  `&[(i32, &str)]` is a borrowed slice of pairs;
///  its sibling two parallel arrays would let them drift apart.
/// Why:
///  A signaled query reports the same word the TypeScript reports.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const names = new Map([[1, 'SIGHUP'], [15, 'SIGTERM']]);
/// ```
const SIGNAL_NAMES: &[(i32, &str)] = &[
    (1, "SIGHUP"),
    (2, "SIGINT"),
    (3, "SIGQUIT"),
    (4, "SIGILL"),
    (5, "SIGTRAP"),
    (6, "SIGABRT"),
    (7, "SIGBUS"),
    (8, "SIGFPE"),
    (9, "SIGKILL"),
    (10, "SIGUSR1"),
    (11, "SIGSEGV"),
    (12, "SIGUSR2"),
    (13, "SIGPIPE"),
    (14, "SIGALRM"),
    (15, "SIGTERM"),
    (17, "SIGCHLD"),
    (18, "SIGCONT"),
    (19, "SIGSTOP"),
    (20, "SIGTSTP"),
    (21, "SIGTTIN"),
    (22, "SIGTTOU"),
    (23, "SIGURG"),
    (24, "SIGXCPU"),
    (25, "SIGXFSZ"),
    (26, "SIGVTALRM"),
    (27, "SIGPROF"),
    (28, "SIGWINCH"),
    (29, "SIGIO"),
    (30, "SIGPWR"),
    (31, "SIGSYS"),
];

/// What:
///  `signal_name` answers the Node signal name for one signal number.
///  `Option<&'static str>` is a borrowed static name or absent;
///  its sibling `String` would allocate for every failure sentence.
/// Why:
///  The failure message names the signal the recorded TypeScript outcome names.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function signalName(number) { return names.get(number); }
/// ```
pub fn signal_name(number: i32) -> Option<&'static str> {
    for entry in SIGNAL_NAMES {
        if entry.0 == number {
            // What: `Some` constructs the present `Option` variant with the borrowed name.
            // Why:  the caller formats the name into the failure sentence.
            return Some(entry.1);
        }
    }
    // What: `None` constructs the absent `Option` variant.
    // Why:  an unknown signal number falls back to its numeric spelling.
    return None;
}
