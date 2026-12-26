//! What:
//! Asks a person something short on the terminal.
//! Why:
//! The input of a command can be a pipe,
//! so the question goes to the terminal itself.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! async function yes(question: string): Promise<boolean>
//! ```

/// What:
/// Opening the terminal.
/// Why:
/// It is a file for programs.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { openSync } from 'node:fs';
/// ```
use std::fs::{
    File,
    OpenOptions,
};

/// What:
/// Reading a line and writing one.
/// Why:
/// A question is a line and so is its answer.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { createInterface } from 'node:readline/promises';
/// ```
use std::io::{
    self,
    BufRead,
    BufReader,
    Write,
};

/// What:
/// Asks again and again until an answer can be understood.
/// Nothing means that the person ended the input.
/// Why:
/// Every question here works like this.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// async function askUntil<T>(question: string, understand: (typed: string) => T | undefined): Promise<T | undefined>
/// ```
fn ask_until<T>(
    question: &str,
    understand: impl Fn(&str) -> Option<T>,
) -> Result<Option<T>, String> {
    let mut terminal: File = match OpenOptions::new().read(true).write(true).open("/dev/tty") {
        Ok(terminal) => terminal,
        Err(problem) => return Err(format!("this needs a person at a terminal: {problem}")),
    };
    loop {
        let mut typed: String = String::new();
        let asked: io::Result<usize> = write!(terminal, "{question} ")
            .and_then(|()| return BufReader::new(&terminal).read_line(&mut typed));
        match asked {
            Ok(0) => return Ok(None),
            Ok(_) => {}
            Err(problem) => return Err(format!("the terminal cannot be read: {problem}")),
        }
        if let Some(answer) = understand(typed.trim()) {
            return Ok(Some(answer));
        }
    }
}

/// Asks something that is answered with yes or no.
/// The end of the input is a no.
pub fn yes(question: &str) -> Result<bool, String> {
    let answer: Option<bool> = ask_until(&format!("{question} (y or n)"), read_yes_or_no)?;
    return Ok(answer.unwrap_or(false));
}

/// Reads such an answer.
fn read_yes_or_no(typed: &str) -> Option<bool> {
    return match typed.to_ascii_lowercase().as_str() {
        "y" | "yes" => Some(true),
        "n" | "no" => Some(false),
        _ => None,
    };
}

/// Asks for a number from 1 to `highest`.
/// Enter alone takes `usual`.
pub fn number_up_to(
    question: &str,
    highest: usize,
    usual: usize,
) -> Result<usize, String> {
    let asked: String = format!("{question} (1 to {highest}, Enter takes {usual})");
    return match ask_until(&asked, |typed| return read_a_number(typed, highest, usual))? {
        Some(number) => Ok(number),
        None => Err(String::from("nothing was chosen, so nothing was changed")),
    };
}

/// Reads such an answer.
fn read_a_number(
    typed: &str,
    highest: usize,
    usual: usize,
) -> Option<usize> {
    if typed.is_empty() {
        return Some(usual);
    }
    return match typed.parse::<usize>() {
        Ok(number) if (1..=highest).contains(&number) => Some(number),
        _ => None,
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
/// // asking_a_question.unit.test.ts
/// ```
#[cfg(test)]
#[path = "asking_a_question_tests.rs"]
mod tests;
