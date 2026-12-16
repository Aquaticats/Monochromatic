//! What:
//! Unit tests of the shell exit code in `child_exit.rs`.
//! Why:
//! Both features that run the real tool as a child report through it,
//! so a change here changes what every shadowed tool's `$?` means.
//! `ExitStatus::from_raw` builds the two shapes a real child produces without starting one,
//! so no test here starts a process.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // child-exit.unit.test.ts
//! describe('shellExitCode', () => { ... });
//! ```

/// Imports the function under test,
/// which the cases call directly.
use crate::child_exit::shell_exit_code;

/// Imports `ExitStatus`,
/// the value a finished child produces,
/// so a case can hold one.
use std::process::ExitStatus;

/// Imports the Unix-only trait that builds an exit status from the raw word a wait returns.
/// Why:
/// A test must not start a process to have a status to convert.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // No equivalent: Node has no exit-status constructor.
/// ```
use std::os::unix::process::ExitStatusExt;

/// What:
/// `const EXITED_WITH_CODE_3: i32 = 3 << 8;` is the raw wait word of a child that exited with code 3.
/// Why:
/// The kernel packs the code into the high byte,
/// which is the value `from_raw` reads.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const EXITED_WITH_CODE_3 = 3 << 8;
/// ```
const EXITED_WITH_CODE_3: i32 = 3 << 8;

/// A child that exited itself keeps its own code,
/// including a failure code a script branches on.
#[test]
fn an_exit_code_is_reported_as_it_is() {
    // What:     `ExitStatus::from_raw(...)` wraps a raw wait word into the status type a finished child gives,
    // and `assert_eq!` stops the test when the two sides differ.
    // Why:      The three codes below are the ones `rg` itself uses: 0 for matches, 1 for none and 2 for a failure.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // expect(shellExitCode(fromRaw(3 << 8))).toBe(3);
    // ```
    assert_eq!(shell_exit_code(ExitStatus::from_raw(EXITED_WITH_CODE_3)), 3);
    assert_eq!(shell_exit_code(ExitStatus::from_raw(0)), 0);
    assert_eq!(shell_exit_code(ExitStatus::from_raw(2 << 8)), 2);
}

/// A child a signal ended gets the shell's `128 + signal`,
/// which is what a shell prints for the same process.
#[test]
fn a_signal_is_reported_as_128_plus_the_signal() {
    // What:     A raw word under 0x80 is a signal and not a code, as `wait(2)` packs it; 15 is `SIGTERM`, 9 is
    // `SIGKILL` and 13 is `SIGPIPE`.
    // Why:      These three are the ways a search actually ends when something stops it, and a script that reads
    // `$?` sees 143, 137 and 141 for them.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // expect(shellExitCode(fromRaw(15))).toBe(143);
    // ```
    assert_eq!(shell_exit_code(ExitStatus::from_raw(15)), 143);
    assert_eq!(shell_exit_code(ExitStatus::from_raw(9)), 137);
    assert_eq!(shell_exit_code(ExitStatus::from_raw(13)), 141);
}
