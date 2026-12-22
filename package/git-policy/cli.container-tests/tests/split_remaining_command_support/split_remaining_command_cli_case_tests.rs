//! What:
//!  Captured command-line cases replayed through the built Rust executable.
//! Why:
//!  Live help,
//!  invalid options and fixture paths must match the captured TypeScript
//!  command output without Node or a host linter.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // runCommand({ command: process.execPath, args: [commandProgram, ...argv] });
//! ```

use super::cli_runner::check_cli_case;

/// Captured TypeScript case:
/// live help `--help` is an unknown option.
#[test]
fn split_remaining_command_cli_help_refusal() {
    check_cli_case("help-refusal");
}

/// Captured TypeScript case:
/// live help `-h` is an unknown option.
#[test]
fn split_remaining_command_cli_short_help_refusal() {
    check_cli_case("short-help-refusal");
}

/// Captured TypeScript case:
/// invalid option `--bad`.
#[test]
fn split_remaining_command_cli_unknown_option_refusal() {
    check_cli_case("unknown-option-refusal");
}

/// Captured TypeScript case:
/// a positional word is refused with usage.
#[test]
fn split_remaining_command_cli_positional_refusal() {
    check_cli_case("positional-refusal");
}

/// Captured TypeScript case:
/// missing `--repository` value.
#[test]
fn split_remaining_command_cli_missing_value_refusal() {
    check_cli_case("missing-value-refusal");
}

/// Captured TypeScript case:
/// ambiguous `--repository` value.
#[test]
fn split_remaining_command_cli_ambiguous_value_refusal() {
    check_cli_case("ambiguous-value-refusal");
}

/// Captured TypeScript case:
/// repeated `--repository` value.
#[test]
fn split_remaining_command_cli_repeated_option_refusal() {
    check_cli_case("repeated-option-refusal");
}

/// Captured TypeScript case:
/// repeated attached `--repository` value.
#[test]
fn split_remaining_command_cli_repeated_attached_option_refusal() {
    check_cli_case("repeated-attached-option-refusal");
}

/// Captured TypeScript case:
/// a positional after `--` is refused.
#[test]
fn split_remaining_command_cli_separator_positional_refusal() {
    check_cli_case("separator-positional-refusal");
}

/// Captured TypeScript case:
/// fixture path:
/// the command reads a `--repository` tree and prints all thirteen lines.
#[test]
fn split_remaining_command_cli_fixture_path_with_missing_linter() {
    check_cli_case("fixture-missing-linter");
}

/// Captured TypeScript case:
/// fixture path:
/// the command prints all thirteen lines and exits nonzero when the list of
/// lifted libraries is not JSON.
#[test]
fn split_remaining_command_cli_broken_list_fixture_path() {
    check_cli_case("fixture-broken-list-missing-linter");
}

/// Captured TypeScript case:
/// fixture path:
/// a relative `--repository` path resolves from the working directory.
#[test]
fn split_remaining_command_cli_relative_repository_path() {
    check_cli_case("fixture-relative-repository-path");
}
