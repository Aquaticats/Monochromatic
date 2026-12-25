//! What:
//! Waits for a program and ends the way it did.
//! Why:
//! Whoever started `secret run` should notice no difference to starting the program itself.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! child.on('exit', (code, signal) => process.exit(code ?? 128 + signal));
//! ```

/// What:
/// The standard library's part for reading and writing.
/// Why:
/// Waiting can fail.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in: Error.
/// ```
use std::io;

/// What:
/// How a program ended.
/// Why:
/// It ended by itself or was ended by a signal.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// child.on('exit', (code, signal) => {});
/// ```
use std::os::unix::process::ExitStatusExt;

/// What:
/// A program that was started.
/// Why:
/// It is the one to wait for.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import type { ChildProcess } from 'node:child_process';
/// ```
use std::process::{
    Child,
    ExitStatus,
};

/// What:
/// Sending a signal to a program.
/// Why:
/// A request to end is passed on to it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// child.kill(signal);
/// ```
use rustix::process::{
    Pid,
    Signal,
    kill_process,
};

/// What:
/// Signals that arrive here.
/// Why:
/// Some of them are meant for the program.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// process.on('SIGTERM', () => {});
/// ```
use tokio::signal::unix::{
    SignalKind,
    signal,
};

/// What:
/// Writes a line beside the answer.
/// Why:
/// A reader that has gone away must not end the program.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { remark } from '../telling_the_person/lines_for_a_person.ts';
/// ```
use crate::telling_the_person::lines_for_a_person::remark;

/// What:
/// What is added to the number of a signal to make an exit code.
/// Why:
/// Every shell does it like this.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const BY_A_SIGNAL = 128;
/// ```
const BY_A_SIGNAL: i32 = 128;

/// What:
/// Waits until the program has ended and gives back its exit code.
/// Why:
/// When a person presses Ctrl and C,
/// the terminal tells the program as well.
/// The program decides what to do,
/// and until then this one has to stay,
/// because the network of the program ends with it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// async function runToTheEnd(program: ChildProcess): Promise<number>
/// ```
pub async fn run_to_the_end(mut program: Child) -> io::Result<i32> {
    let number: Pid = Pid::from_child(&program);
    let mut interrupted = signal(SignalKind::interrupt())?;
    let mut quit = signal(SignalKind::quit())?;
    let mut asked_to_end = signal(SignalKind::terminate())?;
    let mut ended = tokio::task::spawn_blocking(move || return program.wait());
    loop {
        tokio::select! {
            result = &mut ended => return Ok(exit_code(result??)),
            _ = interrupted.recv() => {},
            _ = quit.recv() => {},
            // This one goes to a single program,
            // so it has to be passed on.
            _ = asked_to_end.recv() => pass_on(number, Signal::TERM),
        }
    }
}

/// What:
/// Passes a signal on to the program.
/// Why:
/// It can have ended in the meantime,
/// and then the waiting notices it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const passOn = (program: number, signal: Signals) => process.kill(program, signal);
/// ```
fn pass_on(
    program: Pid,
    asked: Signal,
) {
    if let Err(problem) = kill_process(program, asked) {
        remark(&format!(
            "secret: the program could not be told to end: {problem}"
        ));
    }
}

/// What:
/// The exit code that a shell would show for a program.
/// Why:
/// A script that looks at it keeps working.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const exitCode = (code: number | null, signal: number | null) => code ?? 128 + signal;
/// ```
pub fn exit_code(status: ExitStatus) -> i32 {
    if let Some(code) = status.code() {
        return code;
    }
    return match status.signal() {
        Some(number) => BY_A_SIGNAL + number,
        // Linux knows no third way to end.
        None => 1,
    };
}

/// What:
/// The tests of this file,
/// which are built only for testing.
/// Why:
/// They are kept in a file of their own beside this one.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // running_to_the_end.unit.test.ts
/// ```
#[cfg(test)]
#[path = "running_to_the_end_tests.rs"]
mod tests;
