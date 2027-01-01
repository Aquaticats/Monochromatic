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

git_policy_cli_container_tests::message_only_error!(
    /// The failure of a fixture command,
    /// carrying the exact message the TypeScript class prints.
    ///
    /// What:
    ///  Captured failure cases compare the message byte for byte,
    ///  including the command text and captured streams.
    /// Why:
    ///  The boundary functions report every refused start or exit as this class.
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
    FixtureCommandError,
    "FixtureCommandError"
);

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
