//! What:
//! Starts programs such as `systemctl` and says what went wrong.
//! Why:
//! The installation is a row of such steps,
//! and it has to stop at the first that fails.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! function tell(program: string, args: string[]): string // throws Error
//! ```

/// What:
/// Another program and what it printed.
/// Why:
/// Its words explain a failure best.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { spawnSync } from 'node:child_process';
/// ```
use std::process::{
    Command,
    Output,
};

/// What:
/// Starts a program,
/// waits for its end and gives back what it printed.
/// Why:
/// A failure names the whole command,
/// so the person can type it again to see more.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function tell(program: string, args: string[]): string
/// ```
pub fn tell(
    program: &str,
    arguments: &[&str],
) -> Result<String, String> {
    let output: Output = match Command::new(program).args(arguments).output() {
        Ok(output) => output,
        Err(problem) => return Err(format!("{program} cannot be started: {problem}")),
    };
    if output.status.success() {
        return Ok(String::from_utf8_lossy(&output.stdout).into_owned());
    }
    return Err(format!(
        "this failed: {program} {}: {}",
        arguments.join(" "),
        String::from_utf8_lossy(&output.stderr).trim()
    ));
}

/// What:
/// The tests of this file,
/// which are built only for testing.
/// Why:
/// They are kept in a file of their own beside this one.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // telling_other_programs.unit.test.ts
/// ```
#[cfg(test)]
#[path = "telling_other_programs_tests.rs"]
mod tests;
