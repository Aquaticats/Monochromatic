//! What:
//! One person who uses this computer.
//! Why:
//! Each has secrets of their own.
//! The administrator acts for one of them.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! type Person = { name: string; number: number; group: number; home: string; shell: string };
//! ```

/// What:
/// The environment.
/// Why:
/// It says who asked the administrator.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in: process.env.
/// ```
use std::env;

/// What:
/// The type for a path that owns its text.
/// Why:
/// The home folder is one.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in: a path is a string.
/// ```
use std::path::PathBuf;

/// What:
/// Starting another program.
/// Why:
/// The list of persons can be on another computer,
/// and `getent` knows how to ask there.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { execFileSync } from 'node:child_process';
/// ```
use std::process::{
    Command,
    Output,
};

/// What:
/// What the computer knows about a person.
/// Why:
/// All of it is in one line of the list of persons.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type Person = { name: string; number: number; group: number; home: string; shell: string };
/// ```
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct Person {
    /// The name for signing in.
    pub name: String,
    /// The number that Linux uses for the person.
    pub number: u32,
    /// The number of the person's own group.
    pub group: u32,
    /// The home folder.
    pub home: PathBuf,
    /// The shell that the person uses.
    pub shell: PathBuf,
}

/// What:
/// Finding a person.
/// Why:
/// Only the number is known at first.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const Person = { withNumber, whoAskedTheAdministrator };
/// ```
impl Person {
    /// What:
    /// Looks a person up by their number.
    /// Why:
    /// Two names can have the same number,
    /// but files belong to numbers.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// function withNumber(number: number): Person
    /// ```
    pub fn with_number(number: u32) -> Result<Person, String> {
        let output: Output = match Command::new("getent")
            .args(["passwd", &number.to_string()])
            .output()
        {
            Ok(output) => output,
            Err(problem) => return Err(format!("getent cannot be started: {problem}")),
        };
        let line: String = String::from_utf8_lossy(&output.stdout).into_owned();
        return match Person::from_line(line.trim_end()) {
            Some(person) => Ok(person),
            None => Err(format!(
                "this computer knows no person with the number {number}"
            )),
        };
    }

    /// What:
    /// The person who asked the administrator to do something.
    /// `sudo` leaves their number in a variable.
    /// Why:
    /// The administrator has to know whose secrets are meant.
    /// The variable can only be wrong when the administrator set it so.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// function whoAskedTheAdministrator(): Person
    /// ```
    pub fn who_asked_the_administrator() -> Result<Person, String> {
        let number: Option<u32> = match env::var("SUDO_UID") {
            Ok(text) => text.parse::<u32>().ok(),
            Err(_) => None,
        };
        return match number {
            Some(0) | None => Err(String::from(
                "it is not clear whose secrets are meant; sign in as that person and type the same with: sudo secret",
            )),
            Some(found) => Person::with_number(found),
        };
    }

    /// What:
    /// Reads one line of the list of persons.
    /// Its parts are separated by colons.
    /// Why:
    /// A line in another form is treated as no person.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// const [name, , number, group, , home, shell] = line.split(':');
    /// ```
    fn from_line(line: &str) -> Option<Person> {
        let parts: Vec<&str> = line.split(':').collect();
        let [name, _, number, group, _, home, shell] = parts.as_slice() else {
            return None;
        };
        return Some(Person {
            name: (*name).to_owned(),
            number: number.parse::<u32>().ok()?,
            group: group.parse::<u32>().ok()?,
            home: PathBuf::from(home),
            shell: PathBuf::from(shell),
        });
    }
}

/// What:
/// The tests of this file,
/// which are built only for testing.
/// Why:
/// They are kept in a file of their own beside this one.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // a_person.unit.test.ts
/// ```
#[cfg(test)]
#[path = "a_person_tests.rs"]
mod tests;
