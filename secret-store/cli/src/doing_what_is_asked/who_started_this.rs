//! What:
//! Which program started this command.
//! Why:
//! An app password is good only for certain programs.
//! The service has no right to look at them,
//! but this command runs for the same person and may.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! const program = readlinkSync(`/proc/${process.ppid}/exe`);
//! ```

/// What:
/// Files and links.
/// Why:
/// Linux shows every running program under `/proc`.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { readFileSync, readlinkSync } from 'node:fs';
/// ```
use std::fs;

/// What:
/// The type for a path that owns its text.
/// Why:
/// The file of a program is one.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in: a path is a string.
/// ```
use std::path::PathBuf;

/// What:
/// The number of the program that started this one.
/// Why:
/// It is looked up twice.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in: `process.ppid`.
/// ```
use rustix::process::{
    Pid,
    getppid,
};

/// What:
/// What is known about that program.
/// Why:
/// Both parts come from Linux and not from the program.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type Starter = { program: string; label?: string };
/// ```
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct Starter {
    /// The full path of its file.
    pub program: String,
    /// The label that AppArmor or SELinux gave it.
    pub label: Option<String>,
}

/// What:
/// Looks at the program that started this one.
/// Why:
/// If it ended in between,
/// Linux may have given its number to another program,
/// so it has to be the same one before and after.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function whoStartedThis(): Starter
/// ```
pub fn who_started_this() -> Result<Starter, String> {
    let before: Option<Pid> = getppid();
    let Some(number) = before else {
        return Err(String::from(
            "the program that asks is outside of this container and cannot be seen",
        ));
    };
    let folder: PathBuf = PathBuf::from(format!("/proc/{}", number.as_raw_nonzero()));
    let program: PathBuf = match fs::read_link(folder.join("exe")) {
        Ok(program) => program,
        Err(problem) => return Err(format!("the program that asks cannot be seen: {problem}")),
    };
    let label: Option<String> = match fs::read_to_string(folder.join("attr/current")) {
        Ok(text) => as_label(&text),
        // Neither of the two systems for labels is switched on.
        Err(_) => None,
    };
    if getppid() != before {
        return Err(String::from("the program that asks has ended"));
    }
    let Some(path) = program.to_str() else {
        return Err(String::from(
            "the program that asks has a path that is no text",
        ));
    };
    return Ok(Starter {
        program: path.to_owned(),
        label,
    });
}

/// What:
/// The label out of the text that Linux gives.
/// AppArmor adds in brackets how strict it is with the program.
/// Why:
/// A program that AppArmor only watches is free to do anything,
/// so its label proves nothing.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function asLabel(text: string): string | undefined
/// ```
fn as_label(text: &str) -> Option<String> {
    let trimmed: &str = text.trim_end_matches(['\0', '\n']);
    if trimmed.is_empty() || trimmed == "unconfined" {
        return None;
    }
    let Some((label, strictness)) = trimmed.rsplit_once(" (") else {
        return Some(trimmed.to_owned());
    };
    if strictness == "enforce)" || strictness == "kill)" {
        return Some(label.to_owned());
    }
    return None;
}

/// What:
/// The tests of this file,
/// which are built only for testing.
/// Why:
/// They are kept in a file of their own beside this one.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // who_started_this.unit.test.ts
/// ```
#[cfg(test)]
#[path = "who_started_this_tests.rs"]
mod tests;
