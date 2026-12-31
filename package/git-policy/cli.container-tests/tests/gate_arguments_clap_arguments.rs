//! Checks the clap arguments new gate and scope CLIs flatten.

use monochromatic_empty_home as _;

use clap::Parser;
use git_policy_cli_container_tests::gate_arguments_caps::{
    GateCaps,
    UnitCaps,
    default_gate_caps,
};
use git_policy_cli_container_tests::gate_arguments_clap::{
    GateCapsArguments,
    GateDeadlineArguments,
    UnitCapsArguments,
};
use git_policy_cli_container_tests::gate_arguments_error::NativeGateError;

/// Local parser mirroring the new gate CLI's flattened caps flags.
#[derive(Debug, Parser)]
#[command(name = "gate-probe")]
struct GateCliProbe {
    /// Shared gate caps arguments.
    #[command(flatten)]
    caps: GateCapsArguments,
}

/// Local parser mirroring the new check-scope CLI's flattened flags.
#[derive(Debug, Parser)]
#[command(name = "scope-probe")]
struct ScopeCliProbe {
    /// Shared scope caps arguments.
    #[command(flatten)]
    caps: UnitCapsArguments,
    /// Shared deadline argument.
    #[command(flatten)]
    deadline: GateDeadlineArguments,
}

/// Parse a gate probe command line.
fn parse_gate(words: &[&str]) -> Result<GateCliProbe, clap::Error> {
    return GateCliProbe::try_parse_from(words.iter());
}

/// Parse a scope probe command line.
fn parse_scope(words: &[&str]) -> Result<ScopeCliProbe, clap::Error> {
    return ScopeCliProbe::try_parse_from(words.iter());
}

/// Answer the refusal message of a caps conversion.
fn caps_refusal(result: Result<GateCaps, NativeGateError>) -> String {
    return match result {
        Ok(caps) => panic!("expected a refusal, got {caps:?}"),
        Err(error) => error.message().to_string(),
    };
}

/// Answer the refusal message of a unit caps conversion.
fn unit_caps_refusal(result: Result<UnitCaps, NativeGateError>) -> String {
    return match result {
        Ok(caps) => panic!("expected a refusal, got {caps:?}"),
        Err(error) => error.message().to_string(),
    };
}

/// Answer the refusal message of a deadline conversion.
fn deadline_refusal(result: Result<u64, NativeGateError>) -> String {
    return match result {
        Ok(value) => panic!("expected a refusal, got {value}"),
        Err(error) => error.message().to_string(),
    };
}

/// The scope defaults one caller hands the flattened scope arguments.
fn scope_defaults() -> UnitCaps {
    return UnitCaps {
        unit_cpu_quota: String::from("800%"),
        unit_memory_max: String::from("5G"),
        unit_tasks_max: 1_024.0,
        unit_io_weight: 1.0,
    };
}

/// Every gate cap option parses in both spellings and reaches the caps record.
#[test]
fn gate_arguments_gate_clap_reads_every_option_and_effective_flags() {
    let words: Vec<&str> = vec![
        "gate-probe",
        "--unit-cpu-quota",
        "400%",
        "--unit-memory-max=8G",
        "--unit-tasks-max",
        "900",
        "--unit-io-weight",
        "5",
        "--container-pids-limit",
        "256",
        "--container-memory=3g",
    ];
    let parsed: GateCliProbe = match parse_gate(words.as_slice()) {
        Ok(found) => found,
        Err(error) => panic!("valid gate line refused: {error}"),
    };
    let caps: GateCaps = match parsed.caps.gate_caps() {
        Ok(found) => found,
        Err(error) => panic!("valid gate caps refused: {}", error.message()),
    };
    assert_eq!(caps.unit_cpu_quota, "400%");
    assert_eq!(caps.unit_memory_max, "8G");
    assert_eq!(caps.unit_tasks_max, 900.0);
    assert_eq!(caps.unit_io_weight, 5.0);
    assert_eq!(caps.container_pids_limit, 256.0);
    assert_eq!(caps.container_memory.as_deref(), Some("3g"));
}

/// Absent gate flags keep the recorded defaults.
#[test]
fn gate_arguments_gate_clap_keeps_defaults_when_silent() {
    let parsed: GateCliProbe = match parse_gate(&["gate-probe"]) {
        Ok(found) => found,
        Err(error) => panic!("empty gate line refused: {error}"),
    };
    let caps: GateCaps = match parsed.caps.gate_caps() {
        Ok(found) => found,
        Err(error) => panic!("empty gate caps refused: {}", error.message()),
    };
    assert_eq!(caps, default_gate_caps());
}

/// Clap rejects duplicates,
/// unknown options and a missing value.
#[test]
fn gate_arguments_gate_clap_rejects_duplicates_unknown_and_missing_value() {
    assert!(
        parse_gate(&[
            "gate-probe",
            "--unit-tasks-max",
            "900",
            "--unit-tasks-max",
            "800"
        ])
        .is_err()
    );
    assert!(parse_gate(&["gate-probe", "--unknown", "1"]).is_err());
    assert!(parse_gate(&["gate-probe", "--unit-tasks-max"]).is_err());
}

/// Malformed and invalid cap values are refused by the shared checks.
#[test]
fn gate_arguments_gate_clap_reports_malformed_and_refused_caps() {
    let malformed: GateCliProbe =
        parse_gate(&["gate-probe", "--unit-tasks-max=many"]).expect("clap accepts the text");
    let message: String = caps_refusal(malformed.caps.gate_caps());
    assert!(message.contains("--unit-tasks-max \"many\""));
    let fraction: GateCliProbe =
        parse_gate(&["gate-probe", "--unit-tasks-max=1.5"]).expect("clap accepts the text");
    assert!(caps_refusal(fraction.caps.gate_caps()).contains("--unit-tasks-max \"1.5\""));
    let bad_text: GateCliProbe = parse_gate(&["gate-probe", "--unit-cpu-quota", "10 threads"])
        .expect("clap accepts the text");
    assert!(caps_refusal(bad_text.caps.gate_caps()).contains("--unit-cpu-quota"));
    let bad_weight: GateCliProbe =
        parse_gate(&["gate-probe", "--unit-io-weight", "11"]).expect("clap accepts the text");
    assert!(caps_refusal(bad_weight.caps.gate_caps()).contains("rule RXI"));
    let bad_memory: GateCliProbe = parse_gate(&["gate-probe", "--container-memory", "eight gigs"])
        .expect("clap accepts the text");
    assert!(caps_refusal(bad_memory.caps.gate_caps()).contains("--container-memory"));
}

/// The scope CLI parses its caps and deadline and keeps caller defaults.
#[test]
fn gate_arguments_scope_clap_reads_caps_and_deadline() {
    let words: Vec<&str> = vec![
        "scope-probe",
        "--unit-cpu-quota",
        "400%",
        "--unit-memory-max=8G",
        "--unit-tasks-max",
        "2048",
        "--unit-io-weight",
        "10",
        "--deadline-seconds",
        "30",
    ];
    let parsed: ScopeCliProbe = match parse_scope(words.as_slice()) {
        Ok(found) => found,
        Err(error) => panic!("valid scope line refused: {error}"),
    };
    let caps: UnitCaps = match parsed.caps.unit_caps(&scope_defaults()) {
        Ok(found) => found,
        Err(error) => panic!("valid scope caps refused: {}", error.message()),
    };
    assert_eq!(caps.unit_cpu_quota, "400%");
    assert_eq!(caps.unit_memory_max, "8G");
    assert_eq!(caps.unit_tasks_max, 2_048.0);
    assert_eq!(caps.unit_io_weight, 10.0);
    match parsed.deadline.deadline_milliseconds(900) {
        Ok(value) => assert_eq!(value, 30_000),
        Err(error) => panic!("valid deadline refused: {}", error.message()),
    }
    let silent: ScopeCliProbe = match parse_scope(&["scope-probe"]) {
        Ok(found) => found,
        Err(error) => panic!("empty scope line refused: {error}"),
    };
    match silent.caps.unit_caps(&scope_defaults()) {
        Ok(default_caps) => assert_eq!(default_caps, scope_defaults()),
        Err(error) => panic!("default scope caps refused: {}", error.message()),
    }
    match silent.deadline.deadline_milliseconds(900) {
        Ok(value) => assert_eq!(value, 900_000),
        Err(error) => panic!("fallback deadline refused: {}", error.message()),
    }
}

/// The scope CLI refuses malformed caps,
/// deadlines,
/// duplicates and unknown options.
#[test]
fn gate_arguments_scope_clap_reports_refusals() {
    let bad_caps: ScopeCliProbe =
        parse_scope(&["scope-probe", "--unit-cpu-quota="]).expect("clap accepts empty text");
    assert!(
        unit_caps_refusal(bad_caps.caps.unit_caps(&scope_defaults()))
            .starts_with("the check scope's caps cannot be used:")
    );
    let bad_both: ScopeCliProbe = parse_scope(&[
        "scope-probe",
        "--unit-memory-max=20 G",
        "--unit-io-weight=11",
    ])
    .expect("clap accepts the text");
    let message: String = unit_caps_refusal(bad_both.caps.unit_caps(&scope_defaults()));
    assert!(message.contains("--unit-memory-max"));
    assert!(message.contains("--unit-io-weight"));
    let zero_deadline: ScopeCliProbe =
        parse_scope(&["scope-probe", "--deadline-seconds=0"]).expect("clap accepts zero");
    assert!(
        deadline_refusal(zero_deadline.deadline.deadline_milliseconds(900))
            .contains("no deadline at all")
    );
    let long_deadline: ScopeCliProbe = parse_scope(&["scope-probe", "--deadline-seconds=2147484"])
        .expect("clap accepts the count");
    assert!(
        deadline_refusal(long_deadline.deadline.deadline_milliseconds(900))
            .contains("2147483 seconds")
    );
    let text_deadline: ScopeCliProbe =
        parse_scope(&["scope-probe", "--deadline-seconds=soon"]).expect("clap accepts the text");
    assert!(
        deadline_refusal(text_deadline.deadline.deadline_milliseconds(900))
            .contains("is not a whole number from zero")
    );
    assert!(
        parse_scope(&[
            "scope-probe",
            "--deadline-seconds",
            "1",
            "--deadline-seconds",
            "2"
        ])
        .is_err()
    );
    assert!(parse_scope(&["scope-probe", "--unknown"]).is_err());
}
