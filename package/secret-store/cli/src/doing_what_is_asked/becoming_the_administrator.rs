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
use std::process::Command;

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
/// and `arguments` is what was typed after it.
/// Why:
/// For the administrator it returns at once.
/// For everyone else this program becomes `sudo`,
/// which starts it again,
/// so it returns only when that failed.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function continueAsTheAdministrator(program: string, args: string[]): void
/// ```
pub fn continue_as_the_administrator(
    program: &Path,
    arguments: &[OsString],
) -> Result<(), String> {
    if is_the_administrator() {
        return Ok(());
    }
    if !program.exists() {
        return Err(String::from(
            "it is not installed yet; in the folder with this program, type: ./secret install",
        ));
    }
    let problem: std::io::Error = Command::new("sudo")
        .arg("--")
        .arg(program)
        .args(arguments)
        .exec();
    return Err(format!(
        "this needs the administrator, and sudo cannot be started: {problem}"
    ));
}
