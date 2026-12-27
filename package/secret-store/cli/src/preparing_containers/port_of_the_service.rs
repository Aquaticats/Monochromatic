//! What:
//! Asks the service for the port at which programs reach it.
//! Why:
//! A hook of Podman and a runtime of a build step have no terminal that could tell them,
//! and only the service knows where it listens.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! function portOfTheService(): number
//! ```

/// What:
/// The number of the person outside a user namespace.
/// Why:
/// Each person has a service of their own,
/// and the door of the service carries that number.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { personForPlacesOnThisComputer } from '../places_on_this_computer/the_person_outside_a_user_namespace.ts';
/// ```
use crate::places_on_this_computer::the_person_outside_a_user_namespace::person_for_places_on_this_computer;

/// What:
/// Where the service of a person is reached.
/// Why:
/// The question goes over this connection.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { doorOf } from '../places_on_this_computer/where_everything_is.ts';
/// ```
use crate::places_on_this_computer::where_everything_is::door_of;

/// What:
/// Asking the service one question.
/// Why:
/// The service answers where programs send their secure connections.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { ask } from '../speaking_with_the_service/one_message_at_a_time.ts';
/// ```
use crate::speaking_with_the_service::one_message_at_a_time::ask;

/// What:
/// What can be asked and answered.
/// Why:
/// A shell is told where the service takes connections.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import type { Answer, Question } from '../speaking_with_the_service/questions_and_answers.ts';
/// ```
use crate::speaking_with_the_service::questions_and_answers::{
    Answer,
    Question,
};

/// What:
/// The port out of the address of the service.
/// Why:
/// The service writes its address as `127.0.0.1:PORT`,
/// and the hook needs the number alone.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const portIn = (goBetween: string) => Number(goBetween.split(':').at(-1));
/// ```
fn port_in(go_between: &str) -> Result<u16, String> {
    let Some((_, port)) = go_between.rsplit_once(':') else {
        return Err(format!(
            "the service's address {go_between} does not name a port"
        ));
    };
    return match port.parse::<u16>() {
        Ok(number) => Ok(number),
        Err(problem) => Err(format!(
            "the service's address {go_between} has no port: {problem}"
        )),
    };
}

/// What:
/// The port at which the service takes secure connections.
/// Why:
/// The variables of a container and the hook that opens the door both name it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function portOfTheService(): number
/// ```
pub fn port_of_the_service() -> Result<u16, String> {
    let person: u32 = person_for_places_on_this_computer()?;
    let answer: Answer = ask(
        &door_of(person),
        &Question::ForThisShell {
            process: None,
            folder: String::from("/"),
        },
    )
    .map_err(|problem| {
        return format!("the service cannot be asked for its port: {problem}");
    })?;
    let Answer::Shell {
        go_between,
        ..
    } = answer
    else {
        return Err(format!(
            "the service did not say where it takes connections: {answer:?}"
        ));
    };
    return port_in(&go_between);
}

/// What:
/// The tests of this file,
/// which are built only for testing.
/// Why:
/// They are kept in a file of their own beside this one.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // port_of_the_service.unit.test.ts
/// ```
#[cfg(test)]
#[path = "port_of_the_service_tests.rs"]
mod tests;
