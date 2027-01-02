//! What:
//! Records the process number of a test binary under the variable a test-only rule reads.
//! Why:
//! A test binary sets its own number before main,
//! while a program a test starts inherits its parent's number and so is told apart from it.

/// Imports the live environment the variable is written in.
/// What:
///  `std::env` reads and writes environment variables.
///  Its siblings are the process's arguments and its exit status,
/// which say nothing about who this process is.
/// Why:
///  The process number travels to the rule that runs only in a test binary through the environment.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// process.env.MONOCHROMATIC_EMPTY_HOME_PROCESS = String(process.pid);
/// ```
use std::env;

/// What:
///  `const TEST_PROCESS_VARIABLE: &str` is the name of the variable that carries this test process's number.
///  Its sibling is `GUARD_VARIABLE`,
///  which is inherited unchanged and marks a child process rather than this one.
/// Why:
///  `record` writes it and a rule that must run only inside a test binary reads it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const TEST_PROCESS_VARIABLE = 'MONOCHROMATIC_EMPTY_HOME_PROCESS';
/// ```
pub(crate) const TEST_PROCESS_VARIABLE: &str = "MONOCHROMATIC_EMPTY_HOME_PROCESS";

/// What:
///  `pub(crate) fn record(process_id: u32) -> u32` writes this test process's number in `TEST_PROCESS_VARIABLE`
///  and answers that same number.
///  Its siblings are a function that only writes and one that only reads,
///  which would make the caller keep the number twice.
/// Why:
///  The caller uses the same number for the fresh folder's name and for the variable.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function record(processId: number): number { process.env[TEST_PROCESS_VARIABLE] = String(processId); return processId; }
/// ```
pub(crate) fn record(process_id: u32) -> u32 {
    // SAFETY: the loader calls this constructor on the process's one thread before main.
    // Another thread cannot read or write the environment concurrently.
    unsafe {
        // What: `env::set_var(TEST_PROCESS_VARIABLE, process_id.to_string())` writes this process's number as text.
        // Why:  a test binary sets its own number, while a program started by a test inherits its parent's number.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // process.env.MONOCHROMATIC_EMPTY_HOME_PROCESS = String(processId);
        // ```
        env::set_var(TEST_PROCESS_VARIABLE, process_id.to_string());
    }
    // What: `return process_id` hands the number back unchanged.
    // Why:  the caller names the fresh folder with the same number it recorded.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return processId;
    // ```
    return process_id;
}
