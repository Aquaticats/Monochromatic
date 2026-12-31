//! Controls for naming a signal from its number.
//! Why:
//!  Every package that reports a signal ending reads this one table,
//!  so every Linux signal must have its Node name and a number naming no signal must have none.

#![cfg(target_os = "linux")]

/// Import the functions under test.
use super::{
    signal_name,
    signal_name_or_its_number,
};

/// What:
///  Names every Linux signal from 1 to 31 against the operating system's constants,
///  and a number that names no signal.
/// Why:
///  One table serves every package that reports a signal ending,
///  so none may spell one of these signals as its number.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// expect(signalName(os.constants.signals.SIGSEGV)).toBe('SIGSEGV');
/// expect(signalName(999)).toBeUndefined();
/// ```
#[test]
fn every_linux_signal_from_one_to_thirty_one_has_its_name_and_another_number_has_none() {
    // What: Every standard Linux signal's constant beside the name Node prints for it.
    // Why:  The constants are the system's own numbers, not a private copy of the table.
    let named: [(libc::c_int, &str); 31] = [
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
        (libc::SIGPWR, "SIGPWR"),
        (libc::SIGSYS, "SIGSYS"),
    ];
    for (number, expected) in named {
        // What: `Some(expected)` is the present option wrapping the static name.
        // Why:  Each system constant must come back with its Node spelling.
        assert_eq!(signal_name(number), Some(expected), "signal {number}");
    }
    // What: `None` is the absent option a number naming no signal answers.
    // Why:  Callers keep their own text for a number this table does not name.
    assert_eq!(
        signal_name(999),
        None,
        "a number that names no signal has no name"
    );
    assert_eq!(signal_name(0), None, "zero names no signal");
}

/// A number that names a signal gives the name,
/// and any other number is spelled behind `SIG`.
#[test]
fn a_report_has_a_word_for_every_signal_number() {
    assert_eq!(signal_name_or_its_number(libc::SIGSEGV), "SIGSEGV");
    assert_eq!(signal_name_or_its_number(0), "SIG0");
}
