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
/// function signalName(signalNumber: number): string | undefined;
/// ```
pub fn signal_name(_signal_number: i32) -> Option<&'static str> {
    // What: `None` constructs the absent `Option` variant.
    // Why:  The stub names no signal yet, so the new control sees every name missing.
    return None;
}

/// The controls of naming a signal number live beside this file.
#[cfg(test)]
#[path = "signal_name_tests.rs"]
mod tests;
