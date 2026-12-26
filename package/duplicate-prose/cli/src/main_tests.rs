//! What:
//!     Unit controls for the binary's command-line shape.
//! Why:
//!     The binary needs `passages` as a subcommand and must refuse an unknown one through clap's error.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // main.test.ts
//! ```

/// Import the command-line types from the parent binary crate.
/// What:
///     `super::*` brings `Cli`,
/// `Command` and the `Parser` trait into the test module.
/// Why:
///     These tests parse argument arrays without running the scan.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { Cli } from './command_line.ts';
/// ```
use super::*;

/// What:
///     Checks that `passages` parses to the one subcommand.
/// Why:
///     This is the command step 1 ships.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// test('the command parses its passages subcommand', () => { ... });
/// ```
#[test]
fn the_command_parses_its_passages_subcommand() {
    let cli: command_line::Cli = command_line::Cli::parse_from(["duplicate-prose", "passages"]);
    assert!(matches!(cli.command, command_line::Command::Passages));
}

/// What:
///     Checks that an unknown subcommand or a missing subcommand is refused.
/// Why:
///     A wrong command must exit with clap's usage error instead of running the scan by accident.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// test('an unknown or missing subcommand is refused', () => { ... });
/// ```
#[test]
fn an_unknown_or_missing_subcommand_is_refused() {
    assert!(command_line::Cli::try_parse_from(["duplicate-prose", "unknown"]).is_err());
    assert!(command_line::Cli::try_parse_from(["duplicate-prose"]).is_err());
}
