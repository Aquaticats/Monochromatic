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
    Child,
    Command,
    Output,
    Stdio,
};

/// What:
/// Writing into a pipe and its failures.
/// Why:
/// Some programs get a key as their input.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in: `spawnSync(program, args, { input })`.
/// ```
use std::io::{
    self,
    Write,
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
    return answer_of(program, arguments, &output);
}

/// What:
/// The same,
/// and hands the program `input`.
/// Why:
/// Everyone can see the arguments of a program,
/// and nobody else sees its input.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function tellWithInput(program: string, args: string[], input: Uint8Array): string
/// ```
pub fn tell_with_input(
    program: &str,
    arguments: &[&str],
    input: &[u8],
) -> Result<String, String> {
    let started: io::Result<Child> = Command::new(program)
        .args(arguments)
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn();
    let mut running: Child = match started {
        Ok(running) => running,
        Err(problem) => return Err(format!("{program} cannot be started: {problem}")),
    };
    let mut written: io::Result<()> = Ok(());
    // The pipe is closed at the end of this block, which tells the program that this was all.
    if let Some(mut pipe) = running.stdin.take() {
        written = pipe.write_all(input);
    }
    let output: Output = match running.wait_with_output() {
        Ok(output) => output,
        Err(problem) => return Err(format!("{program} did not end well: {problem}")),
    };
    let answer: String = answer_of(program, arguments, &output)?;
    return match written {
        Ok(()) => Ok(answer),
        Err(problem) => Err(format!("{program} did not read everything: {problem}")),
    };
}

/// What:
/// What a program printed,
/// or what went wrong in its own words.
/// Why:
/// Both ways to start one need this.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function answerOf(program: string, args: string[], output: SpawnSyncReturns<string>): string
/// ```
fn answer_of(
    program: &str,
    arguments: &[&str],
    output: &Output,
) -> Result<String, String> {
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
