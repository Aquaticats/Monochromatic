//! What:
//! Tells whether a certain program still runs.
//! Why:
//! A stand-in counts only while the shell it was made for is open.
//! One that was copied somewhere is worthless afterwards.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! const isRunning = (program: RunningProgram) => lookUp(program.process)?.started === program.started;
//! ```

/// What:
/// Import the function that reads a whole file.
/// Why:
/// Linux shows every running program as a folder of files under `/proc`.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { readFile } from 'node:fs/promises';
/// ```
use std::fs;

/// What:
/// Import the standard library's part for reading and writing.
/// Why:
/// A program that has ended is no failure,
/// and its error tells the two apart.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in: `error.code === 'ENOENT'`.
/// ```
use std::io;

/// What:
/// Import the error numbers of Linux.
/// `rustix` is a library that calls the system directly,
/// and `Errno` is its list of these numbers.
/// Why:
/// A program can end between finding its file and reading it,
/// and that has a number which the standard library has no name for.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in: `error.code === 'ESRCH'`.
/// ```
use rustix::io::Errno;

/// What:
/// Which of the fields behind the program's name says when it started,
/// counted from 0.
/// Why:
/// The manual page `proc_pid_stat(5)` calls it field 22,
/// and the first one behind the name is field 3.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const STARTED = 22 - 3;
/// ```
const STARTED: usize = 22 - 3;

/// What:
/// One program that runs or ran.
/// Why:
/// Linux gives the number of an ended program to a new one after a while.
/// The number together with the start is never given twice.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type RunningProgram = { process: number; started: bigint };
/// ```
#[derive(Clone, Copy, Debug, Eq, Hash, PartialEq)]
pub struct RunningProgram {
    /// The number of its process.
    /// It is a `u32`,
    /// which cannot be negative,
    /// and not the `i32` that C uses.
    pub process: u32,
    /// When it started,
    /// counted from the start of the computer.
    /// It is a `u64`,
    /// because a `u32` is too small for a computer that runs for years.
    pub started: u64,
}

/// What:
/// Looking a program up and checking on it later.
/// Why:
/// These are all that is needed to know whose shell it is and whether it is still open.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const RunningProgram = { belongsTo, lookUp, stillRuns };
/// ```
impl RunningProgram {
    /// What:
    /// Finds out when the program with this number started.
    /// `None` means that there is none.
    /// Why:
    /// The service knows the number of whoever asks it,
    /// and needs the start as well.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// async function lookUp(process: number): Promise<RunningProgram | undefined>
    /// ```
    pub fn look_up(process: u32) -> io::Result<Option<RunningProgram>> {
        let contents: Vec<u8> = match fs::read(format!("/proc/{process}/stat")) {
            Ok(contents) => contents,
            Err(problem) if problem.kind() == io::ErrorKind::NotFound => return Ok(None),
            Err(problem) if Errno::from_io_error(&problem) == Some(Errno::SRCH) => return Ok(None),
            Err(problem) => return Err(problem),
        };
        return RunningProgram::from_stat(process, &String::from_utf8_lossy(&contents));
    }

    /// What:
    /// Whether this very program is still there.
    /// Why:
    /// Another one with the same number does not count.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// async stillRuns(): Promise<boolean>
    /// ```
    pub fn still_runs(&self) -> io::Result<bool> {
        return Ok(RunningProgram::look_up(self.process)? == Some(*self));
    }

    /// What:
    /// Whether this person started it.
    /// Why:
    /// The owner of the folder under `/proc` does not say it.
    /// That is the administrator for a program with a group of its own,
    /// such as this command.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// async belongsTo(person: number): Promise<boolean>
    /// ```
    pub fn belongs_to(
        &self,
        person: u32,
    ) -> io::Result<bool> {
        let text: String = fs::read_to_string(format!("/proc/{}/status", self.process))?;
        for line in text.lines() {
            if let Some(numbers) = line.strip_prefix("Uid:") {
                let first: Option<&str> = numbers.split_ascii_whitespace().next();
                return Ok(first == Some(person.to_string().as_str()));
            }
        }
        return Err(unexpected_form(self.process));
    }

    /// What:
    /// Reads the start out of the text that Linux gives for a program.
    /// Why:
    /// The name of the program is in there too,
    /// in brackets and unchanged,
    /// and a program can call itself `x) S 1`.
    /// So reading starts behind the last bracket.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// function fromStat(process: number, text: string): RunningProgram | undefined
    /// ```
    fn from_stat(
        process: u32,
        text: &str,
    ) -> io::Result<Option<RunningProgram>> {
        let Some((_, behind_the_name)) = text.rsplit_once(") ") else {
            return Err(unexpected_form(process));
        };
        let fields: Vec<&str> = behind_the_name.split_ascii_whitespace().collect();
        // `Z` is a program that has ended and was not collected by its parent yet,
        // and `X` is one that is just going away.
        if let Some(&("Z" | "X")) = fields.first() {
            return Ok(None);
        }
        let Some(digits) = fields.get(STARTED) else {
            return Err(unexpected_form(process));
        };
        return match digits.parse::<u64>() {
            Ok(started) => Ok(Some(RunningProgram {
                process,
                started,
            })),
            Err(_) => Err(unexpected_form(process)),
        };
    }
}

/// What:
/// The error for a text that cannot be taken apart.
/// Why:
/// Treating it as "has ended" would hide that Linux changed something.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const unexpectedForm = (process: number) => new Error(`/proc/${process}/stat ...`);
/// ```
fn unexpected_form(process: u32) -> io::Error {
    return io::Error::new(
        io::ErrorKind::InvalidData,
        format!("/proc/{process}/stat is not in the expected form"),
    );
}

/// What:
/// The tests of this file,
/// which are built only for testing.
/// Why:
/// They are kept in a file of their own beside this one.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // programs_that_are_running.unit.test.ts
/// ```
#[cfg(test)]
#[path = "programs_that_are_running_tests.rs"]
mod tests;
