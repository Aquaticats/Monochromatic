//! What:
//! Asks the service and explains when that does not work.
//! Why:
//! The usual reason is that nothing is installed yet.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! async function askTheService(question: Question): Promise<Answer>
//! ```

/// What:
/// The standard library's part for reading and writing.
/// Why:
/// The kind of a failure says what to do.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in: `error.code`.
/// ```
use std::io;

/// What:
/// A connection within this computer.
/// Why:
/// The service is at the other end.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import type { Socket } from 'node:net';
/// ```
use std::os::unix::net::UnixStream;

/// What:
/// The type for a path.
/// Why:
/// A file of systemd says whether the service is installed.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { join } from 'node:path';
/// ```
use std::path::Path;

/// What:
/// The number of the person this program runs for.
/// Why:
/// Each has a service of their own.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in: `process.getuid()`.
/// ```
use rustix::process::getuid;

/// What:
/// Where the service of a person is reached,
/// and what systemd knows about it.
/// Why:
/// Both are places like files.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { doorOf, unitOf, UNITS } from '../places_on_this_computer/where_everything_is.ts';
/// ```
use crate::places_on_this_computer::where_everything_is::{
    UNITS,
    door_of,
    unit_of,
};

/// What:
/// Asking a question and what can be asked.
/// Why:
/// Every command that needs the service uses them.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { ask } from '../speaking_with_the_service/one_message_at_a_time.ts';
/// ```
use crate::speaking_with_the_service::{
    one_message_at_a_time,
    questions_and_answers::{
        Answer,
        Question,
    },
};

/// What:
/// Asks the service of this person.
/// A refusal comes back as a failure with its reason.
/// Why:
/// The caller then only has to deal with the answers it wants.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// async function askTheService(question: Question): Promise<Answer>
/// ```
pub fn ask_the_service(question: &Question) -> Result<Answer, String> {
    return ask_on(connect()?, question);
}

/// What:
/// Opens a connection to the service of this person.
/// Why:
/// Linux tells the service who opened it,
/// so it can be opened before the special group is given up and used afterwards.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// async function connect(): Promise<Socket>
/// ```
pub fn connect() -> Result<UnixStream, String> {
    return match UnixStream::connect(door_of(getuid().as_raw())) {
        Ok(connection) => Ok(connection),
        Err(problem) if problem.kind() == io::ErrorKind::NotFound => {
            Err(nobody_there(Path::new(UNITS), getuid().as_raw()))
        }
        Err(problem) => Err(no_answer(&problem)),
    };
}

/// What:
/// The words for a service that has no place where it can be reached.
/// `units` is the folder with the settings of systemd.
/// Why:
/// Somebody who switched it off should not be told to install it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const nobodyThere = (units: string, person: number) => existsSync(join(units, socketOf(person))) ? '...switched off...' : '...not installed...';
/// ```
fn nobody_there(
    units: &Path,
    person: u32,
) -> String {
    let socket: String = format!("{}.socket", unit_of(person));
    if units.join(&socket).exists() {
        return format!(
            "its service is switched off; to switch it on, type: sudo systemctl start {socket}"
        );
    }
    return String::from(
        "it is not installed for you yet; in the folder with this program, type: ./secret install",
    );
}

/// What:
/// Asks on a connection that is open already.
/// A refusal comes back as a failure with its reason.
/// Why:
/// The caller then only has to deal with the answers it wants.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// async function askOn(connection: Socket, question: Question): Promise<Answer>
/// ```
pub fn ask_on(
    connection: UnixStream,
    question: &Question,
) -> Result<Answer, String> {
    return match one_message_at_a_time::ask_on(connection, question) {
        Ok(Answer::Refused {
            why,
        }) => Err(why),
        Ok(answer) => Ok(answer),
        Err(problem) => Err(no_answer(&problem)),
    };
}

/// What:
/// The words for a service that does not answer.
/// Why:
/// Its log says more than this command can know.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const noAnswer = (problem: Error) => `the service does not answer (${problem}) /* ... */`;
/// ```
fn no_answer(problem: &io::Error) -> String {
    return format!(
        "the service does not answer ({problem}); to see why, type: journalctl --unit {}",
        unit_of(getuid().as_raw())
    );
}

/// What:
/// The words for an answer that does not belong to the question.
/// Why:
/// It would be a defect of this program,
/// and saying so is better than guessing.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const unexpected = () => new Error('the service gave an answer to another question');
/// ```
pub fn unexpected(answer: &Answer) -> String {
    return format!("the service gave an answer to another question: {answer:?}");
}

/// What:
/// The tests of this file,
/// which are built only for testing.
/// Why:
/// They are kept in a file of their own beside this one.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // asking_the_service.unit.test.ts
/// ```
#[cfg(test)]
#[path = "asking_the_service_tests.rs"]
mod tests;
