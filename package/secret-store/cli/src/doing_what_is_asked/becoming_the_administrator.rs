//! What:
//! Starts this command again as the administrator.
//! Why:
//! Looking at a secret and changing something need a confirmation.
//! The person types the short form,
//! and `sudo` asks for the password.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! execFileSync('sudo', ['--', '/usr/local/bin/secret', ...args], { stdio: 'inherit' });
//! ```

/// What:
/// Text of the system.
/// Why:
/// What was typed is passed on unchanged.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in: strings.
/// ```
use std::ffi::OsString;

/// What:
/// The standard library's part for reading and writing.
/// Why:
/// A new value is handed over as input.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import type { Writable } from 'node:stream';
/// ```
use std::io::{
    self,
    Write,
};

/// What:
/// Turning this program into another one.
/// Why:
/// Nothing is left to do here afterwards.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Nothing alike: Node.js can only start a second program.
/// ```
use std::os::unix::process::CommandExt;

/// What:
/// The type for a borrowed path.
/// Why:
/// It says which file is started again.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in: a path is a string.
/// ```
use std::path::Path;

/// What:
/// Another program.
/// Why:
/// It is `sudo`.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { spawn } from 'node:child_process';
/// ```
use std::process::{
    Child,
    Command,
    ExitStatus,
    Stdio,
};

/// What:
/// The number of the person this program runs for.
/// Why:
/// 0 is the administrator.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in: `process.getuid()`.
/// ```
use rustix::process::getuid;

/// What:
/// The number of the administrator.
/// Why:
/// It is compared with that of the caller.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { ADMINISTRATOR } from '../places_on_this_computer/the_folder_of_a_person.ts';
/// ```
use crate::places_on_this_computer::the_folder_of_a_person::ADMINISTRATOR;

/// What:
/// Writes a line beside the answer.
/// Why:
/// It says what `sudo` is about to ask for.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { remark } from '../telling_the_person/lines_for_a_person.ts';
/// ```
use crate::telling_the_person::lines_for_a_person::remark;

/// What:
/// Where `sudo` is.
/// Why:
/// Another program with this name must not take its place.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { placeOfSudo } from '../places_on_this_computer/where_everything_is.ts';
/// ```
use crate::places_on_this_computer::where_everything_is::place_of_sudo;

/// What:
/// Whether this is the administrator.
/// Why:
/// Some commands work for both and look at different things.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const isTheAdministrator = () => process.getuid() === 0;
/// ```
pub fn is_the_administrator() -> bool {
    return getuid().as_raw() == ADMINISTRATOR;
}

/// What:
/// Makes sure that the administrator does the rest.
/// `program` is this command,
/// `arguments` is what was typed after it,
/// and `allows` says what the person allows with it.
/// Why:
/// For the administrator it returns at once.
/// For everyone else this program becomes `sudo`,
/// which starts it again,
/// so it returns only when that failed.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function continueAsTheAdministrator(program: string, args: string[], allows: string): void
/// ```
pub fn continue_as_the_administrator(
    program: &Path,
    arguments: &[OsString],
    allows: &str,
) -> Result<(), String> {
    if is_the_administrator() {
        return Ok(());
    }
    let mut sudo: ThroughSudo = ThroughSudo::prepare(program, arguments)?;
    sudo.explain(allows);
    let problem: io::Error = sudo.command.exec();
    return Err(no_sudo(&problem));
}

/// What:
/// This command,
/// ready to be started again through `sudo`.
/// Why:
/// `sudo` asks for a password or a touch,
/// and does not say what for.
/// Every way to start it from here needs those words,
/// so none can be forgotten.
/// A question of `sudo` without them comes from something else.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// class ThroughSudo { static prepare(program: string, args: string[]): ThroughSudo; wait(allows: string): number }
/// ```
#[derive(Debug)]
pub struct ThroughSudo {
    /// `sudo` with everything behind it.
    command: Command,
}

/// What:
/// Preparing it and starting it.
/// Why:
/// The words come right before the question,
/// and preparing can be much earlier.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// class ThroughSudo { /* ... */ }
/// ```
impl ThroughSudo {
    /// What:
    /// Prepares the start without starting anything.
    /// Why:
    /// Before the installation there is nothing to start,
    /// and a person should hear that before they type a value.
    /// `sudo` normally remembers an answer for a while,
    /// and any program in this terminal could use that.
    /// With `--reset-timestamp` it neither uses such an answer nor remembers this one.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// static prepare(program: string, args: string[]): ThroughSudo
    /// ```
    pub fn prepare(
        program: &Path,
        arguments: &[OsString],
    ) -> Result<ThroughSudo, String> {
        if !program.exists() {
            return Err(String::from(
                "it is not installed yet; in the folder with this program, type: ./secret install",
            ));
        }
        let mut command: Command = Command::new(place_of_sudo());
        command
            .args(["--reset-timestamp", "--"])
            .arg(program)
            .args(arguments);
        return Ok(ThroughSudo {
            command,
        });
    }

    /// What:
    /// Says what the person allows,
    /// starts it and waits for its end.
    /// The answer is its exit code.
    /// Why:
    /// Something is left to do for the person afterwards,
    /// which the administrator should not do.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// wait(allows: string): number
    /// ```
    pub fn wait(
        mut self,
        allows: &str,
    ) -> Result<i32, String> {
        self.explain(allows);
        return match self.command.status() {
            Ok(ended) => Ok(ended.code().unwrap_or(1)),
            Err(problem) => Err(no_sudo(&problem)),
        };
    }

    /// What:
    /// The same,
    /// and hands it `input`.
    /// Why:
    /// Input is seen by nobody else,
    /// while everyone can see the arguments of a program.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// waitWithInput(allows: string, input: Uint8Array): number
    /// ```
    pub fn wait_with_input(
        mut self,
        allows: &str,
        input: &[u8],
    ) -> Result<i32, String> {
        self.explain(allows);
        return start_with_input(&mut self.command, input);
    }

    /// What:
    /// Writes the words.
    /// Why:
    /// They fit a password and a touch alike.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// #explain(allows: string): void
    /// ```
    fn explain(
        &self,
        allows: &str,
    ) {
        remark(&format!(
            "Next, sudo asks whether it is you. With that you allow: {allows}."
        ));
    }
}

/// What:
/// Starts a prepared program,
/// hands it `input` and waits for its end.
/// The answer is its exit code.
/// Why:
/// Input is seen by nobody else,
/// while everyone can see the arguments of a program.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const startWithInput = (command: string[], input: Uint8Array) => spawnSync(command[0], command.slice(1), { input }).status ?? 1;
/// ```
fn start_with_input(
    command: &mut Command,
    input: &[u8],
) -> Result<i32, String> {
    let mut program: Child = match command.stdin(Stdio::piped()).spawn() {
        Ok(program) => program,
        Err(problem) => return Err(no_sudo(&problem)),
    };
    let mut written: io::Result<()> = Ok(());
    // The pipe is closed at the end of this block, which tells the program that this was all.
    if let Some(mut pipe) = program.stdin.take() {
        written = pipe.write_all(input);
    }
    let ended: ExitStatus = match program.wait() {
        Ok(ended) => ended,
        Err(problem) => return Err(no_sudo(&problem)),
    };
    // Without a confirmation the program ends and reads nothing. It has said why itself.
    return match written {
        Err(problem) if ended.success() => {
            Err(format!("the value could not be handed over: {problem}"))
        }
        _ => Ok(ended.code().unwrap_or(1)),
    };
}

/// What:
/// Says that `sudo` did not start.
/// Why:
/// Several functions here need the same words.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const noSudo = (problem: Error) => `this needs the administrator, and sudo cannot be started: ${problem.message}`;
/// ```
fn no_sudo(problem: &io::Error) -> String {
    return format!("this needs the administrator, and sudo cannot be started: {problem}");
}

/// What:
/// The tests of this file,
/// which are built only for testing.
/// Why:
/// They are kept in a file of their own beside this one.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // becoming_the_administrator.unit.test.ts
/// ```
#[cfg(test)]
#[path = "becoming_the_administrator_tests.rs"]
mod tests;
