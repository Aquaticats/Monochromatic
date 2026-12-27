//! What:
//! The command-line tool of this package under its own name,
//! not built yet.
//! Why:
//! The package and its tests are committed before the command-line answers help and version,
//! so the test of the own name fails until it is built.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! export function runCli(args: string[]): number { return 1; }
//! ```

/// What:
/// `pub fn run_cli(arguments: Vec<String>) -> i32` is the stub answer of the command-line tool.
/// Why:
/// It returns `1` without printing help or version,
/// so the test of the own name fails until it is built.
pub fn run_cli(_arguments: Vec<String>) -> i32 {
    return 1;
}
