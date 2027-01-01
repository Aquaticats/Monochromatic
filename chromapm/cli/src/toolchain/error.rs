//! What:
//! The one error type every toolchain command returns,
//! the exit code each kind maps to,
//! and the way one of them reaches a person's terminal.
//! Why:
//! Commands report three different things (a bad plan or command line,
//! a plan and lock that disagree,
//! and a failure while doing the work),
//! and `main` needs one exit code per kind without parsing messages.
//! A refusal is carried as its parts,
//! one per line,
//! because only the builder of a refusal knows which of its line breaks are the refusal's own
//! and which are a character of a path:
//! a text whose line breaks mean two different things is a fact a list of lines carries and a string cannot
//! (issue 6882,
//! and the mending round of `0.2.7-alpha.37`).
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // error.ts
//! export class ToolchainError extends Error { constructor(readonly kind: 'config' | 'drift' | 'failure', lines: string[]) { super(lines.join('\n')); } }
//! ```

/// Imports the text-formatting trait so the error can print itself.
use std::fmt;

/// Imports `USAGE_EXIT_CODE` from `crate::constants`.
use crate::constants::USAGE_EXIT_CODE;
/// Imports the notice writer that says one line per part on standard error.
use crate::notices::say_lines;

/// What:
/// `pub enum ErrorKind` declares a closed set of three named cases.
/// Rust enums are tagged unions like a TS string-literal union (siblings:
/// a struct holds all its fields at once,
/// an enum holds one case).
/// Why:
/// The kind decides the exit code and nothing else.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type ErrorKind = 'config' | 'drift' | 'failure';
/// ```
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum ErrorKind {
    /// The command line,
    /// the plan file or the lock file cannot be read as what it should be (exit code 2).
    Config,
    /// The plan and the lock disagree,
    /// or the lock was edited by hand,
    /// or installed tools drifted (exit code 1).
    Drift,
    /// An install,
    /// a download or a lookup failed (exit code 1).
    Failure,
    /// The tool could only be installed by building it on this computer,
    /// which this run was not asked to do.
    /// The sync leaves the installed version where it is and goes on.
    WouldCompile,
}

/// One failure with its kind and the parts of the sentence that names the affected input and what to do next.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct ToolchainError {
    /// Which exit code this error maps to.
    pub kind: ErrorKind,
    /// The parts a person reads,
    /// one per line,
    /// already naming the file,
    /// tool or URL involved.
    /// A refusal of one line is a list of one part.
    pub lines: Vec<String>,
}

/// The methods of `ToolchainError`.
impl ToolchainError {
    /// What:
    /// `pub fn config(message: impl Into<String>) -> ToolchainError` builds a `Config` error of one line.
    /// `impl Into<String>` accepts anything convertible to an owned `String` (a `&str` literal or a `String`).
    /// Why:
    /// Call sites pass literals and formatted text alike,
    /// and most refusals are one sentence with no part of its own.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// const config = (message: string) => new ToolchainError('config', [message]);
    /// ```
    pub fn config(message: impl Into<String>) -> ToolchainError {
        return ToolchainError::of_one_line(ErrorKind::Config, message);
    }

    /// What:
    /// `pub fn config_lines(lines: Vec<String>) -> ToolchainError` builds a `Config` error of the parts it is given.
    /// Why:
    /// A refusal whose parts are meant to be read apart reaches a person one part to a line,
    /// and only the builder knows which breaks are the refusal's own.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// const configLines = (lines: string[]) => new ToolchainError('config', lines);
    /// ```
    pub fn config_lines(lines: Vec<String>) -> ToolchainError {
        return ToolchainError {
            kind: ErrorKind::Config,
            lines,
        };
    }

    /// Builds a `Drift` error of one line (plan and lock disagree,
    /// or installed tools drifted).
    pub fn drift(message: impl Into<String>) -> ToolchainError {
        return ToolchainError::of_one_line(ErrorKind::Drift, message);
    }

    /// Builds a `Drift` error of the parts it is given.
    pub fn drift_lines(lines: Vec<String>) -> ToolchainError {
        return ToolchainError {
            kind: ErrorKind::Drift,
            lines,
        };
    }

    /// Builds a `Failure` error of one line (an install,
    /// download or lookup failed).
    pub fn failure(message: impl Into<String>) -> ToolchainError {
        return ToolchainError::of_one_line(ErrorKind::Failure, message);
    }

    /// Builds a `Failure` error of the parts it is given.
    pub fn failure_lines(lines: Vec<String>) -> ToolchainError {
        return ToolchainError {
            kind: ErrorKind::Failure,
            lines,
        };
    }

    /// What:
    /// `fn of_one_line(kind: ErrorKind, message: impl Into<String>) -> ToolchainError` is the one place
    /// the three one-line constructors build their error.
    /// Why:
    /// One text becomes a list of one part,
    /// so the three constructors cannot drift apart in how they spell it.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// const ofOneLine = (kind: ErrorKind, message: string) => new ToolchainError(kind, [message]);
    /// ```
    fn of_one_line(
        kind: ErrorKind,
        message: impl Into<String>,
    ) -> ToolchainError {
        return ToolchainError {
            kind,
            // What: the one text, as the one part a person reads.
            // Why: the field is a list, and a refusal of one line is the list of its one sentence.
            lines: vec![message.into()],
        };
    }

    /// What:
    /// `pub fn text(&self) -> String` is the refusal as one text:
    /// its parts joined by line ends.
    /// Why:
    /// A caller that has to hold the refusal inside one sentence of its own,
    /// or print it where only a string fits,
    /// needs the text form;
    /// the terminal's form is the parts,
    /// which `the_lines_a_reader_reads` gives.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// text(): string { return this.lines.join('\n'); }
    /// ```
    pub fn text(&self) -> String {
        return self.lines.join("\n");
    }

    /// What:
    /// The process exit code for this error:
    /// 2 for `Config` (the same code a bad command line uses),
    /// 1 for the other two.
    /// Why:
    /// `main` maps errors to exit codes in one place.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// exitCode(): number { return this.kind === 'config' ? 2 : 1; }
    /// ```
    pub fn exit_code(&self) -> i32 {
        if self.kind == ErrorKind::Config {
            return USAGE_EXIT_CODE;
        }
        return 1;
    }
}

/// Implements `fmt::Display` for `ToolchainError`.
impl fmt::Display for ToolchainError {
    /// What:
    /// Prints the text form alone,
    /// so a sentence that holds a refusal reads as one,
    /// and so does a test's failure message.
    /// Why:
    /// The kind is for the exit code,
    /// not for the reader.
    /// Gotcha:
    /// This is not the form a terminal gets:
    /// `say_the_refusal` writes the parts,
    /// one per line,
    /// and a sentence that prints `{error}` shows the refusal's own breaks as characters.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// toString(): string { return this.text(); }
    /// ```
    fn fmt(
        &self,
        formatter: &mut fmt::Formatter<'_>,
    ) -> fmt::Result {
        return write!(formatter, "{}", self.text());
    }
}

/// What:
/// `pub fn the_lines_a_reader_reads(error: &ToolchainError) -> Vec<String>` is what standard error gets:
/// the refusal's parts,
/// with the program's name in front of the first one.
/// Why:
/// The name belongs to the sentence's opening and not to its later lines,
/// which are indented parts of their own,
/// and the writer takes lines rather than one text so that a break inside a part stays a character.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function theLinesAReaderReads(error: ToolchainError): string[] {
///   const parts = [...error.lines];
///   if (parts.length > 0) parts[0] = `chromapm: ${parts[0]}`;
///   return parts;
/// }
/// ```
pub fn the_lines_a_reader_reads(error: &ToolchainError) -> Vec<String> {
    // What: a copy of the parts, because the first one gains the program's name and the error is shared.
    // Why: the name is the terminal's, not the error's, so the refusal itself stays as its builder made it.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const parts = [...error.lines];
    // ```
    let mut parts: Vec<String> = error.lines.clone();
    // What: the first part, when the refusal has one.
    // Why: an empty refusal would have no line to put the name in front of, and no line to print either.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const first = parts[0]; if (first === undefined) return parts;
    // ```
    let Some(first) = parts.first_mut() else {
        return parts;
    };
    // What: the name and a space in front of the opening sentence.
    // Why: every word this crate says on standard error begins with it, so a log line says who spoke.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // *first = `chromapm: ${*first}`;
    // ```
    *first = format!("chromapm: {first}");
    return parts;
}

/// What:
/// `pub fn say_the_refusal(error: &ToolchainError)` writes the refusal on standard error,
/// each part as a line of its own,
/// through the one notice writer this crate has.
/// Why:
/// Every toolchain verb prints its failures through this function,
/// so a refusal looks the same whichever verb met it,
/// and a part's own line break is shown by the sentence rule rather than ending the line;
/// the writer drops a write the stream refuses,
/// because a stream cannot decide what the command did.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function sayTheRefusal(error: ToolchainError): void { sayLines(theLinesAReaderReads(error)); }
/// ```
pub fn say_the_refusal(error: &ToolchainError) {
    // What: the parts, with the program's name in front of the first, handed to the notice writer.
    // Why: that writer is where a line becomes bytes, so a refusal and a notice of the shim leave by one path.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // sayLines(theLinesAReaderReads(error));
    // ```
    say_lines(&the_lines_a_reader_reads(error));
}

/// What:
/// `impl std::error::Error for ToolchainError {}` marks the type as a standard error value.
/// Why:
/// Lets callers box it or use `?` in functions returning `Box<dyn Error>`.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // class ToolchainError extends Error
/// ```
impl std::error::Error for ToolchainError {}

/// The unit tests of the parts a refusal is carried as and of the lines a person reads of it.
#[cfg(test)]
#[path = "error_tests.rs"]
mod tests;
