//! What:
//!  Unit controls for the reusable clap limit options.
//! Why:
//!  A Rust command parses repeated flags through clap and validates the last value with shared rules.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // const parsed = command.parse(['--memory', '512m', '--memory', '1g']);
//! ```

/// Import the option flags under control.
use super::ContainerOptionOverrides;
/// Import the typed tooling failure for rejected values.
use crate::container_options_errors::CargoMutantsToolingError;
/// Import the default limits for validation checks.
use crate::container_options_limits::{
    ContainerLimits,
    default_container_limits,
};
/// Import the second clap derive macro for a test-only command.
use clap::Parser;

/// A test-only command carrying the reusable option group.
#[derive(Debug, Parser)]
struct TestCommand {
    /// The container limit options under test.
    #[command(flatten)]
    limits: ContainerOptionOverrides,
}

/// Repeated flags parse in order and the last value of each wins.
#[test]
fn parses_repeated_flags_and_uses_the_last_value() {
    let parsed: TestCommand = TestCommand::try_parse_from([
        "command",
        "--memory",
        "512m",
        "--cpus",
        "4",
        "--cpus",
        "1.5",
        "--pids-limit",
        "64",
        "--memory",
        "1g",
    ])
    .expect("clap parses repeated limit flags");
    assert_eq!(
        parsed.limits.memory,
        vec!["512m".to_string(), "1g".to_string()]
    );
    assert_eq!(parsed.limits.cpus, vec!["4".to_string(), "1.5".to_string()]);
    assert_eq!(parsed.limits.pids_limit, vec!["64".to_string()]);
    let limits: ContainerLimits = parsed
        .limits
        .to_default_limits(true)
        .expect("parsed limits validate");
    assert_eq!(limits.memory, "1g");
    assert_eq!(limits.cpus, 1.5);
    assert_eq!(limits.pids_limit, 64);
}

/// Absent flags leave the base limits untouched.
#[test]
fn absent_flags_keep_the_base_limits() {
    let parsed: TestCommand = TestCommand::try_parse_from(["command"]).expect("empty command");
    let base: ContainerLimits = default_container_limits();
    let limits: ContainerLimits = parsed
        .limits
        .to_default_limits(true)
        .expect("empty options validate");
    assert_eq!(limits, base);
}

/// Invalid values fail with the same exact tooling sentence as the pure parser.
#[test]
fn rejects_invalid_values_with_shared_messages() {
    let parsed_cpus: TestCommand =
        TestCommand::try_parse_from(["command", "--cpus", "0"]).expect("clap only parses text");
    let error: CargoMutantsToolingError = parsed_cpus
        .limits
        .to_default_limits(true)
        .expect_err("zero CPUs must fail");
    assert_eq!(
        error.to_string(),
        "--cpus must be a number of CPUs from 0.01 with at most 2 decimals; fractions are allowed (for example 2 or 1.5), got 0."
    );
    let parsed_pids: TestCommand = TestCommand::try_parse_from(["command", "--pids-limit", "64"])
        .expect("clap only parses text");
    let error_pids: CargoMutantsToolingError = parsed_pids
        .limits
        .to_default_limits(false)
        .expect_err("pids-limit must be refused without a process cap");
    assert_eq!(error_pids, CargoMutantsToolingError::PidsLimitNotAccepted);
}

/// A missing value is a clap usage error rather than a value validation error.
#[test]
fn missing_value_is_a_clap_usage_error() {
    let parsed: Result<TestCommand, clap::Error> =
        TestCommand::try_parse_from(["command", "--memory"]);
    assert!(parsed.is_err());
}
