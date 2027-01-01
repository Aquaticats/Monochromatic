//! What:
//! `chromapm use <tool> --program <file>` and `chromapm use <tool> --released`:
//! the two forms switch a tool's program link between a build of the checkout and the released program.
//! Why:
//! The decision `doc/decision/our-own-programs-are-installed-from-main-on-the-owners-computer.md`
//! wants one command of chromapm for the steps a person did by hand,
//! and both answers are one line on standard output while a refusal is one line on standard error.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! export function useVerb(matches: ParsedArgs, scope: Scope, env: EnvMap): number
//! ```

/// Imports the `clap` type for reading a parsed command line.
use clap::ArgMatches;

/// Imports the borrowed path type the given program arrives as.
use std::path::Path;

/// Imports the toolchain error type.
use super::super::error::ToolchainError;
/// Imports the real runner that asks the copied build `--version`.
use super::super::runner::ProcessRunner;
/// Imports what this module uses from `super::super::scope`.
use super::super::scope::{
    EnvMap,
    Scope,
};
/// Imports the two switch verbs.
use super::super::use_program::{
    use_a_build_program,
    use_the_released_program,
};
/// Imports the line and error printers every verb shares.
use super::what_every_verb_prints::{
    print_line,
    report,
};

/// What:
/// Runs `use` with the arguments `matches` in `scope` and returns the exit code.
/// Why:
/// Clap has already refused a command line with neither `--program` nor `--released` and one with both,
/// so this function only chooses the form and prints the one line it answered.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export function useVerb(matches: ParsedArgs, scope: Scope, env: EnvMap): number
/// ```
pub(super) fn use_verb(
    matches: &ArgMatches,
    scope: &Scope,
    _env: &EnvMap,
) -> i32 {
    let tool: &str = matches
        .get_one::<String>("tool")
        .map(String::as_str)
        .unwrap_or("");
    let outcome: Result<String, ToolchainError> = if matches.get_flag("released") {
        use_the_released_program(scope, tool)
    } else {
        let program: &str = matches
            .get_one::<String>("program")
            .map(String::as_str)
            .unwrap_or("");
        use_a_build_program(scope, &ProcessRunner, tool, Path::new(program))
    };
    return match outcome {
        Ok(line) => {
            print_line(&line);
            0
        }
        Err(error) => report(&error),
    };
}
