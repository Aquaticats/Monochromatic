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
/// Where the service of a person is reached.
/// Why:
/// It is a place like a file.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { doorOf } from '../places_on_this_computer/where_everything_is.ts';
/// ```
use crate::places_on_this_computer::where_everything_is::door_of;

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
    one_message_at_a_time::ask,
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
    return match ask(&door_of(getuid().as_raw()), question) {
        Ok(Answer::Refused {
            why,
        }) => Err(why),
        Ok(answer) => Ok(answer),
        Err(problem) if problem.kind() == io::ErrorKind::NotFound => Err(String::from(
            "it is not installed for you yet; type: sudo secret install",
        )),
        Err(problem) => Err(format!(
            "the service does not answer ({problem}); to see why, type: journalctl --unit {}",
            crate::places_on_this_computer::where_everything_is::unit_of(getuid().as_raw())
        )),
    };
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
