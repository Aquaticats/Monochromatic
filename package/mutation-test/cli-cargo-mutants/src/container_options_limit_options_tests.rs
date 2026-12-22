//! What:
//!  Unit controls for the container limit option parser.
//! Why:
//!  The TypeScript suite checks flags,
//!  value forms,
//!  rest order and every rejection sentence.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // parseContainerLimitOptions({ options, acceptPidsLimit });
//! ```

/// Import the parent parser and its types.
use super::{
    ParseContainerLimitOptionsInput,
    ParsedContainerLimitOptions,
    apply_limit,
    parse_container_limit_options,
};
/// Import the typed tooling failure for exact message checks.
use crate::container_options_errors::CargoMutantsToolingError;
/// Import the limit records and flag variants.
use crate::container_options_limits::{
    ContainerLimitFlag,
    ContainerLimits,
    default_container_limits,
};

/// Runs the parser over text options and returns its result.
fn parse(
    options: &[&str],
    accept_pids_limit: bool,
    valueless_flags: &[&str],
) -> Result<ParsedContainerLimitOptions, CargoMutantsToolingError> {
    let owned_options: Vec<String> = options.iter().map(|item| return item.to_string()).collect();
    let owned_valueless: Vec<String> = valueless_flags
        .iter()
        .map(|item| return item.to_string())
        .collect();
    let input: ParseContainerLimitOptionsInput<'_> = ParseContainerLimitOptionsInput {
        options: owned_options.as_slice(),
        accept_pids_limit,
        valueless_flags: owned_valueless.as_slice(),
    };
    return parse_container_limit_options(&input);
}

/// Valueless task flags stay alone and a following limit option is still found.
#[test]
fn keeps_valueless_flags_alone() {
    let parsed: ParsedContainerLimitOptions = parse(
        &["--list", "--core", "--memory", "4g", "--shard", "1/3"],
        true,
        &["--list", "--core"],
    )
    .expect("valueless flags parse");
    assert_eq!(parsed.limits.memory, "4g");
    assert_eq!(parsed.limits.cpus, 2.0);
    assert_eq!(
        parsed.rest,
        vec![
            "--list".to_string(),
            "--core".to_string(),
            "--shard".to_string(),
            "1/3".to_string()
        ]
    );
    assert_eq!(parsed.given_flags, vec![ContainerLimitFlag::Memory]);
}

/// Without a valueless flag name,
/// an odd flag consumes the following option as its value.
#[test]
fn misses_limit_option_after_unnamed_valueless_flag() {
    let parsed: ParsedContainerLimitOptions =
        parse(&["--core", "--memory", "4g"], true, &[]).expect("options parse as rest");
    let defaults: ContainerLimits = default_container_limits();
    assert_eq!(parsed.limits, defaults);
    assert_eq!(
        parsed.rest,
        vec![
            "--core".to_string(),
            "--memory".to_string(),
            "4g".to_string()
        ]
    );
    assert!(parsed.given_flags.is_empty());
}

/// All three options parse while other arguments stay in order.
#[test]
fn reads_all_three_options_and_keeps_rest_order() {
    let parsed: ParsedContainerLimitOptions = parse(
        &[
            "--timeout",
            "60",
            "--memory",
            "512m",
            "--cpus",
            "1.5",
            "--file",
            "src/native/lock.rs",
            "--pids-limit",
            "64",
        ],
        true,
        &[],
    )
    .expect("all options parse");
    assert_eq!(parsed.limits.memory, "512m");
    assert_eq!(parsed.limits.cpus, 1.5);
    assert_eq!(parsed.limits.pids_limit, 64);
    assert_eq!(
        parsed.rest,
        vec![
            "--timeout".to_string(),
            "60".to_string(),
            "--file".to_string(),
            "src/native/lock.rs".to_string(),
        ]
    );
    assert_eq!(
        parsed.given_flags,
        vec![
            ContainerLimitFlag::Memory,
            ContainerLimitFlag::Cpus,
            ContainerLimitFlag::PidsLimit,
        ]
    );
}

/// Given flags keep command-line order with one entry per repeat,
/// and the last repeat wins.
#[test]
fn reports_repeats_and_last_wins() {
    let parsed: ParsedContainerLimitOptions = parse(
        &["--cpus", "4", "--memory", "3g", "--cpus", "3"],
        false,
        &[],
    )
    .expect("repeats parse");
    assert_eq!(
        parsed.given_flags,
        vec![
            ContainerLimitFlag::Cpus,
            ContainerLimitFlag::Memory,
            ContainerLimitFlag::Cpus
        ]
    );
    assert_eq!(parsed.limits.cpus, 3.0);
    assert_eq!(parsed.limits.memory, "3g");
}

/// Every memory unit and CPU count shape in the TypeScript cases is accepted.
#[test]
fn accepts_documented_memory_and_cpu_forms() {
    for memory in ["1048576", "64b", "512k", "512m", "2g"] {
        let parsed: ParsedContainerLimitOptions =
            parse(&["--memory", memory], false, &[]).expect("memory accepted");
        assert_eq!(parsed.limits.memory, memory);
    }
    for cpus in ["1", "0.5", "0.01", "2.25", "16"] {
        let parsed: ParsedContainerLimitOptions =
            parse(&["--cpus", cpus], false, &[]).expect("CPU count accepted");
        let expected: f64 = cpus.parse::<f64>().expect("text is a number");
        assert_eq!(parsed.limits.cpus, expected);
    }
}

/// Rejected memory and CPU values carry the exact flag sentence.
#[test]
fn rejects_malformed_memory_and_cpu_values() {
    let cases: [(&[&str], &str); 10] = [
        (
            &["--memory", "0"],
            "--memory must be a whole number of bytes with an optional unit b, k, m or g (for example 512m or 2g), got 0.",
        ),
        (
            &["--memory", "2gb"],
            "--memory must be a whole number of bytes with an optional unit b, k, m or g (for example 512m or 2g), got 2gb.",
        ),
        (
            &["--memory"],
            "--memory must be a whole number of bytes with an optional unit b, k, m or g (for example 512m or 2g), got no value.",
        ),
        (
            &["--cpus", "0"],
            "--cpus must be a number of CPUs from 0.01 with at most 2 decimals; fractions are allowed (for example 2 or 1.5), got 0.",
        ),
        (
            &["--cpus", "0.001"],
            "--cpus must be a number of CPUs from 0.01 with at most 2 decimals; fractions are allowed (for example 2 or 1.5), got 0.001.",
        ),
        (
            &["--cpus", "1.5.2"],
            "--cpus must be a number of CPUs from 0.01 with at most 2 decimals; fractions are allowed (for example 2 or 1.5), got 1.5.2.",
        ),
        (
            &["--cpus", "-2"],
            "--cpus must be a number of CPUs from 0.01 with at most 2 decimals; fractions are allowed (for example 2 or 1.5), got -2.",
        ),
        (
            &["--cpus", "two"],
            "--cpus must be a number of CPUs from 0.01 with at most 2 decimals; fractions are allowed (for example 2 or 1.5), got two.",
        ),
        (
            &["--cpus", ""],
            "--cpus must be a number of CPUs from 0.01 with at most 2 decimals; fractions are allowed (for example 2 or 1.5), got no value.",
        ),
        (
            &["--cpus", "1."],
            "--cpus must be a number of CPUs from 0.01 with at most 2 decimals; fractions are allowed (for example 2 or 1.5), got 1..",
        ),
    ];
    for (options, expected_message) in cases {
        let error: CargoMutantsToolingError =
            parse(options, true, &[]).expect_err("malformed option must fail");
        assert_eq!(error.name(), "CargoMutantsToolingError");
        assert_eq!(error.to_string(), expected_message);
    }
}

/// Rejected process limits carry the exact process sentence.
#[test]
fn rejects_malformed_process_limits() {
    for (options, expected_message) in [
        (
            &["--pids-limit", "0"][..],
            "--pids-limit must be a whole number of processes from 1 (for example 128), got 0.",
        ),
        (
            &["--pids-limit", "1.5"][..],
            "--pids-limit must be a whole number of processes from 1 (for example 128), got 1.5.",
        ),
        (
            &["--pids-limit"][..],
            "--pids-limit must be a whole number of processes from 1 (for example 128), got no value.",
        ),
        (
            &["--pids-limit", "01"][..],
            "--pids-limit must be a whole number of processes from 1 (for example 128), got 01.",
        ),
    ] {
        let error: CargoMutantsToolingError =
            parse(options, true, &[]).expect_err("bad pids-limit must fail");
        assert_eq!(error.to_string(), expected_message);
    }
}

/// A task without a process cap rejects the process option before applying any value.
#[test]
fn rejects_pids_limit_when_not_accepted() {
    let error: CargoMutantsToolingError =
        parse(&["--pids-limit", "64"], false, &[]).expect_err("pids-limit refused");
    assert_eq!(error, CargoMutantsToolingError::PidsLimitNotAccepted);
    assert_eq!(
        error.to_string(),
        "--pids-limit is not accepted by this task: its container has no process cap."
    );
}

/// Applying one value rejects it when it is malformed and returns the updated limits otherwise.
#[test]
fn applies_one_value_onto_limits() {
    let base: ContainerLimits = default_container_limits();
    let updated: ContainerLimits =
        apply_limit(&base, ContainerLimitFlag::Memory, "1024m").expect("memory applies");
    assert_eq!(updated.memory, "1024m");
    let error: CargoMutantsToolingError =
        apply_limit(&base, ContainerLimitFlag::Cpus, "bad").expect_err("bad CPU value fails");
    assert_eq!(
        error,
        CargoMutantsToolingError::CpusOption {
            got: "bad".to_string(),
        }
    );
}
