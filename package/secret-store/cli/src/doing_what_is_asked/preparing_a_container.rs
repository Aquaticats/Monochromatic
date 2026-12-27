//! What:
//! The hidden command that Podman runs before it creates a container.
//! Why:
//! Podman hands the settings over on standard input and reads the changed ones from standard output.
//! Without a stand-in the output is the input byte for byte.
//! Whatever fails,
//! also a panic,
//! the settings go back byte for byte and the exit status is 0,
//! because Podman does not start a container whose hook failed.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! function precreateFromTheCommandLine(): number
//! ```

/// What:
/// The standard library's part for reading and writing.
/// Why:
/// The settings come in and go out on the standard streams.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in: process.stdin and process.stdout.
/// ```
use std::io::{
    self,
    Read,
    Write,
};

/// What:
/// Writing a line into the journal.
/// Why:
/// Podman throws away what a hook writes to standard error.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { journal } from '../telling_the_person/lines_in_the_journal.ts';
/// ```
use crate::telling_the_person::lines_in_the_journal::journal;

/// What:
/// Changing the settings of one container.
/// Why:
/// The work is done in a place that tests can call without a process.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { Around, keptInsideAPanic, outputForOneContainer } from '../preparing_containers/settings_for_a_container.ts';
/// ```
use crate::preparing_containers::{
    port_of_the_service::port_of_the_service,
    settings_for_a_container::{
        Around,
        kept_inside_a_panic,
        output_for_one_container,
    },
};

/// What:
/// Reads the settings,
/// changes them when a stand-in is there,
/// and writes them out.
/// Why:
/// Podman reads the answer of this hook as the settings of the container.
/// A failure writes the input out again and puts why into the journal.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function precreateFromTheCommandLine(): number
/// ```
pub fn precreate_from_the_command_line() -> Result<i32, String> {
    let mut input: Vec<u8> = Vec::new();
    if let Err(problem) = io::stdin().read_to_end(&mut input) {
        journal(&format!(
            "secret: the container settings cannot be read: {problem}"
        ));
        return Ok(0);
    }
    let work = || {
        let bundle: std::path::PathBuf = match std::env::current_dir() {
            Ok(folder) => folder,
            Err(problem) => {
                journal(&format!(
                    "secret: the folder of the container cannot be found: {problem}"
                ));
                return None;
            }
        };
        let around: Around = match Around::for_this_person(false) {
            Ok(around) => around,
            Err(problem) => {
                journal(&format!("secret: {problem}"));
                return None;
            }
        };
        let mut service_port = || return port_of_the_service();
        let mut log = |line: &str| return journal(line);
        return output_for_one_container(
            &input,
            &bundle,
            &around,
            &mut service_port,
            &mut log,
        );
    };
    let mut log = |line: &str| return journal(line);
    let output: Vec<u8> = match kept_inside_a_panic(work, None, &mut log) {
        Some(changed) => changed,
        None => input,
    };
    if let Err(problem) = io::stdout().write_all(&output) {
        journal(&format!(
            "secret: the container settings cannot be written: {problem}"
        ));
    }
    return Ok(0);
}

/// What:
/// The tests of this file,
/// which are built only for testing.
/// Why:
/// They are kept in a file of their own beside this one.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // preparing_a_container.unit.test.ts
/// ```
#[cfg(test)]
#[path = "preparing_a_container_tests.rs"]
mod tests;
