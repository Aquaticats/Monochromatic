//! What:
//!  The command description and command failure shared by the concurrent suite's process runner.
//! Why:
//!  Scenario code hands the runner one complete command record,
//!  and every boundary failure reports the same `FixtureCommandError` words as the TypeScript harness.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! import type { CommandSpec } from './process-fixture.ts';
//! import { FixtureCommandError } from './process-fixture.ts';
//! ```

/// Import the ordered environment map type used for a child's complete environment.
/// What:
///     `BTreeMap<String, String>` stores environment names in sorted order.
/// Why:
///     A complete environment is passed to the child and the TypeScript record is a plain object.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const env: NodeJS.ProcessEnv = { PATH: '/usr/bin:/bin' };
/// ```
use std::collections::BTreeMap;

/// Import the standard formatting traits used to render the command error.
/// What:
///     `Display` writes the message and `Error` marks the type as a thrown error.
/// Why:
///     The TypeScript class extends `Error` and prints its message through `String(error)`.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// class FixtureCommandError extends Error {}
/// ```
use std::fmt;

/// Import the path types used for the program and working directory.
/// What:
///     `Path` borrows a filesystem path and `PathBuf` owns one.
/// Why:
///     A command record owns its paths while the error helper only borrows a program path.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type CommandPath = string;
/// ```
use std::path::{
    Path,
    PathBuf,
};

/// What:
///  The complete command a caller starts.
/// Why:
///  The runner needs the program,
///  its argument vector,
///  working directory,
///  complete environment and optional standard input text in one record.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type CommandSpec = Readonly<{
///   command: string;
///   args: readonly string[];
///   cwd: string;
///   env: NodeJS.ProcessEnv;
///   input?: string;
/// }>;
/// ```
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct CommandSpec {
    /// Executable path or name searched on the caller's `PATH`.
    pub command: PathBuf,
    /// Argument vector passed whole to the program.
    pub args: Vec<String>,
    /// Working directory the child runs in.
    pub cwd: PathBuf,
    /// Complete environment of the child.
    pub env: BTreeMap<String, String>,
    /// Standard input text when the child receives input.
    pub input: Option<String>,
}

/// What:
///  The failure of a fixture command,
///  carrying the exact message the TypeScript class prints.
/// Why:
///  Captured failure cases compare the message byte for byte,
///  including the command text and captured streams.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export class FixtureCommandError extends Error {
///   constructor(message: string) {
///     super(message);
///     this.name = 'FixtureCommandError';
///   }
/// }
/// ```
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct FixtureCommandError {
    /// The message text the TypeScript error carries.
    message: String,
}

/// Methods for building and reading a fixture command error.
impl FixtureCommandError {
    /// What:
    ///  Create a fixture command error with one message.
    /// Why:
    ///  The boundary functions build the captured message and then return it as text.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// new FixtureCommandError(message);
    /// ```
    pub fn new(message: String) -> FixtureCommandError {
        return FixtureCommandError {
            message,
        };
    }

    /// What:
    ///  Return the TypeScript error class name.
    /// Why:
    ///  Captured rejected cases name `FixtureCommandError` beside the message.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// error.name // 'FixtureCommandError'
    /// ```
    pub fn name(&self) -> &'static str {
        return "FixtureCommandError";
    }

    /// What:
    ///  Borrow the error message.
    /// Why:
    ///  Tests and callers compare the text without copying it first.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// error.message
    /// ```
    pub fn message(&self) -> &str {
        return self.message.as_str();
    }
}

/// Render a fixture command error as its message.
/// What:
///  Write only the stored message,
///  as `Error` display does.
/// Why:
///  The boundary error type is `String`,
/// so conversion through `to_string()` yields the captured text.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// String(error);
/// ```
impl fmt::Display for FixtureCommandError {
    /// What:
    ///  Write the stored message into the formatter.
    /// Why:
    ///   `Display` is what `toString()` and `String(error)` use.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// formatter.write(this.message);
    /// ```
    fn fmt(
        &self,
        formatter: &mut fmt::Formatter<'_>,
    ) -> fmt::Result {
        return formatter.write_str(self.message.as_str());
    }
}

/// Mark the fixture command error as a standard error value.
/// What:
///  Implement `std::error::Error` for the message holder.
/// Why:
///  Rust callers can carry the error through error traits while the boundary still returns `String`.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// error instanceof Error
/// ```
impl std::error::Error for FixtureCommandError {}

/// What:
///  Build the error text for a child that could not be started.
/// Why:
///  The TypeScript runner throws `could not start <command>` for every refused start.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// throw new FixtureCommandError(`could not start ${spec.command}`);
/// ```
pub(crate) fn could_not_start(command: &Path) -> String {
    return FixtureCommandError::new(format!("could not start {}", command.display())).to_string();
}
