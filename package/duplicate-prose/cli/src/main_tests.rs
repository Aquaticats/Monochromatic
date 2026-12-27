//! What:
//!     Unit controls for the binary's command-line shape.
//! Why:
//!     The binary needs `places` and `embed` as subcommands and must refuse an unknown one through clap's error.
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
///     Checks that `places` parses to the one subcommand.
/// Why:
///     This is the command step 1 ships.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// test('the command parses its places subcommand', () => { ... });
/// ```
#[test]
fn the_command_parses_its_places_subcommand() {
    let cli: command_line::Cli = command_line::Cli::parse_from(["duplicate-prose", "places"]);
    assert!(matches!(cli.command, command_line::Command::Places));
    assert!(command_line::Cli::try_parse_from(["duplicate-prose", "passages"]).is_err());
}

/// What:
///     Checks that `embed` parses with and without `--estimate`.
/// Why:
///     The estimate flag is the one option of the new subcommand.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// test('the command parses its embed subcommand and estimate flag', () => { ... });
/// ```
#[test]
fn the_command_parses_its_embed_subcommand_and_estimate_flag() {
    let plain: command_line::Cli = command_line::Cli::parse_from(["duplicate-prose", "embed"]);
    assert!(matches!(
        plain.command,
        command_line::Command::Embed {
            estimate: false
        }
    ));
    let estimate: command_line::Cli =
        command_line::Cli::parse_from(["duplicate-prose", "embed", "--estimate"]);
    assert!(matches!(
        estimate.command,
        command_line::Command::Embed {
            estimate: true
        }
    ));
}

/// What:
///     Checks that `score` parses its defaults and its options.
/// Why:
///     The score subcommand takes `--threads` and `--requests-at-once` with the plan's defaults and `--estimate`.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// test('the command parses its score subcommand and options', () => { ... });
/// ```
#[test]
fn the_command_parses_its_score_subcommand_and_options() {
    let plain: command_line::Cli = command_line::Cli::parse_from(["duplicate-prose", "score"]);
    assert!(matches!(
        plain.command,
        command_line::Command::Score {
            estimate: false,
            threads: monochromatic_duplicate_prose::DEFAULT_SEARCH_THREADS,
            requests_at_once: monochromatic_duplicate_prose::DEFAULT_REQUESTS_AT_ONCE,
        }
    ));
    let chosen: command_line::Cli = command_line::Cli::parse_from([
        "duplicate-prose",
        "score",
        "--estimate",
        "--threads",
        "2",
        "--requests-at-once",
        "3",
    ]);
    assert!(matches!(
        chosen.command,
        command_line::Command::Score {
            estimate: true,
            threads: 2,
            requests_at_once: 3,
        }
    ));
}

/// What:
///     Checks that `check` parses its defaults and its options.
/// Why:
///     The check subcommand takes `--base` with the plan's default,
///     `--json` and `--estimate`.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// test('the command parses its check subcommand and options', () => { ... });
/// ```
#[test]
fn the_command_parses_its_check_subcommand_and_options() {
    let plain: command_line::Cli = command_line::Cli::parse_from(["duplicate-prose", "check"]);
    assert!(matches!(
        plain.command,
        command_line::Command::Check {
            ref base,
            json: false,
            estimate: false,
            threads: monochromatic_duplicate_prose::DEFAULT_SEARCH_THREADS,
            requests_at_once: monochromatic_duplicate_prose::DEFAULT_REQUESTS_AT_ONCE,
        } if base == monochromatic_duplicate_prose::CHECK_DEFAULT_BASE
    ));
    let chosen: command_line::Cli = command_line::Cli::parse_from([
        "duplicate-prose",
        "check",
        "--base",
        "release",
        "--json",
        "--estimate",
        "--threads",
        "2",
        "--requests-at-once",
        "3",
    ]);
    assert!(matches!(
        chosen.command,
        command_line::Command::Check {
            ref base,
            json: true,
            estimate: true,
            threads: 2,
            requests_at_once: 3,
        } if base == "release"
    ));
}

/// What:
///     Checks that `report` parses its defaults and its options.
/// Why:
///     The report subcommand takes `--from` with the plan's threshold and `--json`.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// test('the command parses its report subcommand and options', () => { ... });
/// ```
#[test]
fn the_command_parses_its_report_subcommand_and_options() {
    let plain: command_line::Cli = command_line::Cli::parse_from(["duplicate-prose", "report"]);
    assert!(matches!(
        plain.command,
        command_line::Command::Report {
            json: false,
            from: monochromatic_duplicate_prose::DEFAULT_REPORT_FROM,
            all: false,
            limit: None,
            ref paths,
        } if paths.is_empty()
    ));
    let chosen: command_line::Cli = command_line::Cli::parse_from([
        "duplicate-prose",
        "report",
        "--json",
        "--from",
        "0.6",
        "--limit",
        "5",
        "package/a",
        "doc/one.md",
    ]);
    assert!(matches!(
        chosen.command,
        command_line::Command::Report {
            json: true,
            from,
            all: false,
            limit: Some(5),
            ref paths,
        } if from == 0.6 && paths.len() == 2
    ));
    let all: command_line::Cli =
        command_line::Cli::parse_from(["duplicate-prose", "report", "--all"]);
    assert!(matches!(
        all.command,
        command_line::Command::Report {
            all: true,
            limit: None,
            ..
        }
    ));
    assert!(
        command_line::Cli::try_parse_from(["duplicate-prose", "report", "--all", "--limit", "5"])
            .is_err()
    );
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
