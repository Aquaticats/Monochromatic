//! Sidecar unit controls for the gate command-line reader.

use super::{
    CPU_QUOTA_OPTION,
    GATE_CAPS_OPTION_NAMES,
    GateOptions,
    IO_WEIGHT_OPTION,
    LARGEST_TIMER_MILLISECONDS,
    MILLISECONDS_PER_SECOND,
    TASKS_MAX_OPTION,
    deadline_milliseconds_option,
    gate_caps_from_options,
    gate_options,
    is_whole_number_text,
    number_option,
    repeated_flags,
    text_option,
    unit_caps_from_values,
    whole_number,
};
use crate::gate_arguments_caps::{
    DEFAULT_UNIT_CPU_QUOTA,
    DEFAULT_UNIT_MEMORY_MAX,
    DEFAULT_UNIT_TASKS_MAX,
    UnitCaps,
    default_gate_caps,
};

/// Own the borrowed fixture words.
fn words(input: &[&str]) -> Vec<String> {
    return input
        .iter()
        .map(|word| return (*word).to_string())
        .collect();
}

/// The option list the value tests parse.
fn known_options() -> Vec<&'static str> {
    let mut known: Vec<&'static str> =
        vec!["--repository", "--poll-milliseconds", "--deadline-seconds"];
    known.extend(GATE_CAPS_OPTION_NAMES);
    return known;
}

/// Options,
/// attached values,
/// flags and positionals split as recorded.
#[test]
fn splits_options_values_flags_and_positionals() {
    let argv: Vec<String> = words(&[
        "--repository=/repo",
        "--verbose",
        "one",
        "--",
        "--not-an-option",
    ]);
    let mut known: Vec<&str> = known_options();
    known.push("--verbose");
    let flags: [&str; 1] = ["--verbose"];
    let options: GateOptions = match gate_options(argv.as_slice(), known.as_slice(), &flags) {
        Ok(found) => found,
        Err(error) => panic!("valid line refused: {}", error.message()),
    };
    assert_eq!(text_option(&options, "--repository", "/fallback"), "/repo");
    assert_eq!(
        options
            .values
            .get("--verbose")
            .map(|value| return value.as_str()),
        Some("true")
    );
    assert_eq!(options.positionals, vec!["one", "--not-an-option"]);
}

/// Duplicate,
/// unknown,
/// missing and malformed flags are refused.
#[test]
fn refuses_duplicates_unknown_and_malformed_options() {
    let known: Vec<&'static str> = known_options();
    let duplicate: Vec<String> = words(&["--repository", "/a", "--repository=/b"]);
    assert!(
        gate_options(duplicate.as_slice(), known.as_slice(), &[])
            .expect_err("duplicate refused")
            .message()
            .contains("given twice")
    );
    let unknown: Vec<String> = words(&["--worktre", "gate-a"]);
    let unknown_error =
        gate_options(unknown.as_slice(), known.as_slice(), &[]).expect_err("unknown refused");
    assert!(
        unknown_error
            .message()
            .contains("Unknown option '--worktre'")
    );
    assert!(unknown_error.message().contains("--unit-cpu-quota"));
    let missing: Vec<String> = words(&["--repository"]);
    assert!(
        gate_options(missing.as_slice(), known.as_slice(), &[])
            .expect_err("missing refused")
            .message()
            .contains("argument missing")
    );
    let ambiguous: Vec<String> = words(&["--repository", "--poll-milliseconds", "5"]);
    assert!(
        gate_options(ambiguous.as_slice(), known.as_slice(), &[])
            .expect_err("ambiguous refused")
            .message()
            .contains("argument is ambiguous")
    );
    let empty_name: Vec<String> = words(&["--=x"]);
    assert!(
        gate_options(empty_name.as_slice(), known.as_slice(), &[])
            .expect_err("empty name refused")
            .message()
            .contains("Unknown option '--=x'")
    );
    let one_flag: Vec<String> = words(&["-xvalue"]);
    assert!(
        gate_options(one_flag.as_slice(), known.as_slice(), &[])
            .expect_err("short flag refused")
            .message()
            .contains("Unknown option '-x'")
    );
}

/// Boolean flags reject an attached value and may repeat.
#[test]
fn flags_take_no_argument_and_may_repeat() {
    let known: Vec<&'static str> = known_options();
    let flags: [&str; 1] = ["--verbose"];
    let attached: Vec<String> = words(&["--verbose=1"]);
    assert!(
        gate_options(attached.as_slice(), known.as_slice(), &flags)
            .expect_err("attached flag value refused")
            .message()
            .contains("does not take an argument")
    );
    let repeated: Vec<String> = words(&["--verbose", "--verbose"]);
    let parsed = gate_options(repeated.as_slice(), known.as_slice(), &flags)
        .expect("repeated boolean flag accepted");
    assert_eq!(
        parsed
            .values
            .get("--verbose")
            .map(|value| return value.as_str()),
        Some("true")
    );
}

/// Repeated flags are listed in known-option order and ignore tokens after `--`.
#[test]
fn repeated_flags_lists_known_order_only() {
    let known: [&str; 2] = ["--repository", "--poll-milliseconds"];
    let argv: Vec<String> = words(&[
        "--poll-milliseconds",
        "1",
        "--repository",
        "/a",
        "--poll-milliseconds",
        "2",
        "--repository=/b",
    ]);
    assert_eq!(
        repeated_flags(argv.as_slice(), &known),
        vec!["--repository", "--poll-milliseconds"]
    );
    let after_separator: Vec<String> = words(&["--", "--repository", "/a", "--repository", "/b"]);
    assert!(repeated_flags(after_separator.as_slice(), &known).is_empty());
}

/// Whole numbers and deadlines refuse malformed and unbounded values.
#[test]
fn whole_numbers_and_deadlines_are_bounded() {
    assert!(is_whole_number_text("3600"));
    assert!(is_whole_number_text("007"));
    assert!(!is_whole_number_text(""));
    assert!(!is_whole_number_text("-1"));
    assert!(!is_whole_number_text("1.5"));
    assert_eq!(
        whole_number("3600", "the deadline").expect("whole number"),
        3600
    );
    assert!(
        whole_number("many", "the deadline")
            .expect_err("letters refused")
            .message()
            .contains("is not a whole number from zero")
    );
    let known: Vec<&'static str> = known_options();
    let argv: Vec<String> = words(&["--deadline-seconds", "30"]);
    let options = gate_options(argv.as_slice(), known.as_slice(), &[]).expect("valid line");
    assert_eq!(
        deadline_milliseconds_option(&options, "--deadline-seconds", 900).expect("valid deadline"),
        30 * MILLISECONDS_PER_SECOND
    );
    let zero_argv: Vec<String> = words(&["--deadline-seconds", "0"]);
    let zero_options =
        gate_options(zero_argv.as_slice(), known.as_slice(), &[]).expect("zero line");
    assert!(
        deadline_milliseconds_option(&zero_options, "--deadline-seconds", 900)
            .expect_err("zero refused")
            .message()
            .contains("no deadline at all")
    );
    let largest_seconds: u64 = LARGEST_TIMER_MILLISECONDS / MILLISECONDS_PER_SECOND;
    let too_long_text: String = (largest_seconds + 1).to_string();
    let too_long_argv: Vec<String> = words(&["--deadline-seconds", too_long_text.as_str()]);
    let too_long_options =
        gate_options(too_long_argv.as_slice(), known.as_slice(), &[]).expect("long line");
    assert!(
        deadline_milliseconds_option(&too_long_options, "--deadline-seconds", 900)
            .expect_err("long deadline refused")
            .message()
            .contains("longest delay this runtime honours")
    );
}

/// Caps read defaults,
/// overrides,
/// container memory and every refusal.
#[test]
fn gate_caps_read_defaults_overrides_and_refusals() {
    let known: Vec<&'static str> = known_options();
    let empty_line = gate_options(&[], known.as_slice(), &[]).expect("empty line");
    assert_eq!(
        gate_caps_from_options(&empty_line).expect("defaults"),
        default_gate_caps()
    );
    let override_argv: Vec<String> = words(&[
        CPU_QUOTA_OPTION,
        "400%",
        TASKS_MAX_OPTION,
        "900",
        IO_WEIGHT_OPTION,
        "5",
    ]);
    let override_line =
        gate_options(override_argv.as_slice(), known.as_slice(), &[]).expect("override line");
    let caps = gate_caps_from_options(&override_line).expect("override caps");
    assert_eq!(caps.unit_cpu_quota, "400%");
    assert_eq!(caps.unit_tasks_max, 900.0);
    assert_eq!(caps.unit_io_weight, 5.0);
    assert_eq!(caps.unit_memory_max, DEFAULT_UNIT_MEMORY_MAX);
    let memory_argv: Vec<String> = words(&["--container-memory", "3g"]);
    let memory_line =
        gate_options(memory_argv.as_slice(), known.as_slice(), &[]).expect("memory line");
    assert_eq!(
        gate_caps_from_options(&memory_line)
            .expect("memory caps")
            .container_memory
            .as_deref(),
        Some("3g")
    );
    let bad_argv: Vec<String> = words(&["--unit-io-weight", "11"]);
    let bad_line = gate_options(bad_argv.as_slice(), known.as_slice(), &[]).expect("bad line");
    assert!(
        gate_caps_from_options(&bad_line)
            .expect_err("bad weight refused")
            .message()
            .contains("rule RXI")
    );
    let malformed_argv: Vec<String> = words(&["--poll-milliseconds=many"]);
    let malformed_line =
        gate_options(malformed_argv.as_slice(), known.as_slice(), &[]).expect("malformed line");
    assert!(
        number_option(&malformed_line, "--poll-milliseconds", 1)
            .expect_err("malformed number refused")
            .message()
            .contains("is not a whole number from zero")
    );
}

/// Scope caps read overrides and keep caller defaults.
#[test]
fn unit_caps_read_overrides_and_keep_defaults() {
    let mut values = std::collections::BTreeMap::new();
    values.insert(CPU_QUOTA_OPTION.to_string(), String::from("800%"));
    let defaults = UnitCaps {
        unit_cpu_quota: DEFAULT_UNIT_CPU_QUOTA.to_string(),
        unit_memory_max: DEFAULT_UNIT_MEMORY_MAX.to_string(),
        unit_tasks_max: DEFAULT_UNIT_TASKS_MAX as f64,
        unit_io_weight: 1.0,
    };
    let chosen = unit_caps_from_values(&values, &defaults).expect("scope caps");
    assert_eq!(chosen.unit_cpu_quota, "800%");
    assert_eq!(chosen.unit_memory_max, defaults.unit_memory_max);
    assert_eq!(chosen.unit_io_weight, defaults.unit_io_weight);
    let mut bad_values = std::collections::BTreeMap::new();
    bad_values.insert(TASKS_MAX_OPTION.to_string(), String::from("0"));
    assert!(
        unit_caps_from_values(&bad_values, &defaults)
            .expect_err("zero tasks refused")
            .message()
            .starts_with("the check scope's caps cannot be used:")
    );
}
