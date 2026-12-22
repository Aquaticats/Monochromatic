//! What:
//!  Replays every committed TypeScript case of `fixtures/rented-gate-options` against the Rust port.
//! Why:
//!  The corpus is the durable oracle for the pure rented gate option,
//!  sizing,
//!  log and summary behavior.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // for (const testCase of cases) assert.deepEqual(run(testCase), testCase.expected);
//! ```

/// What:
///  the configuration and gate option case replay module.
/// Why:
///  these operations validate command lines and check exported configuration constants.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // import * as gateOptions from './rented_options_reference_cases/gate_options.rs';
/// ```
#[path = "rented_options_reference_cases/rented_options_gate_options.rs"]
mod gate_options;
/// What:
///  the log,
///  timeline and summary case replay module.
/// Why:
///  these operations read timestamped text and print report lines.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // import * as logTimelineSummary from './rented_options_reference_cases/log_timeline_summary.rs';
/// ```
#[path = "rented_options_reference_cases/rented_options_log_timeline_summary.rs"]
mod log_timeline_summary;
/// What:
///  the machine sizing,
///  flavor and machine image case replay module.
/// Why:
///  these operations compute configuration words and lines for each backend kind.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // import * as machineConfiguration from './rented_options_reference_cases/machine_configuration.rs';
/// ```
#[path = "rented_options_reference_cases/rented_options_machine_configuration.rs"]
mod machine_configuration;
/// What:
///  the shared fixture JSON readers and assertion helpers.
/// Why:
///  all replay modules compare values with the same rules.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // import * as support from './rented_options_reference_cases/support.rs';
/// ```
#[path = "rented_options_reference_cases/rented_options_support.rs"]
mod support;

/// What:
///  `Value` holds the parsed fixture document and its cases.
/// Why:
///  the committed corpus is JSON and each case selects its operation and expected record.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // import type { Value } from 'serde_json';
/// ```
use serde_json::Value;

/// What:
///  `load_corpus` parses the committed TypeScript reference corpus.
/// Why:
///  every test replays its cases from this one durable fixture.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // JSON.parse(readFileSync('fixtures/rented-gate-options/cases.json'));
/// ```
fn load_corpus() -> Value {
    let text: &str = include_str!("../fixtures/rented-gate-options/cases.json");
    return serde_json::from_str(text).expect("rented gate reference corpus is JSON");
}

/// What:
///  `replay_group` runs every fixture case of one group and counts them.
/// Why:
///  tests can prove each group is present and every case was handled by exactly one replay module.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // const groupCases = cases.filter((c) => c.group === group); for (const c of groupCases) replay(c);
/// ```
fn replay_group(group: &str) -> usize {
    let corpus: Value = load_corpus();
    assert_eq!(
        corpus["schemaVersion"].as_u64(),
        Some(1),
        "schema version"
    );
    assert_eq!(
        corpus["captureCommit"].as_str(),
        Some("4f99689a7756fec443314b6917628f6f9f565143"),
        "capture commit"
    );
    assert_eq!(
        corpus["normalizedFields"]
            .as_array()
            .expect("normalized fields list")
            .len(),
        0,
        "the corpus records no normalized field"
    );
    let cases = corpus["cases"].as_array().expect("cases list");
    let mut replayed: usize = 0;
    for case in cases {
        let case_group: &str = case["group"].as_str().expect("case group");
        if case_group != group {
            continue;
        }
        let operation: &str = case["operation"].as_str().expect("case operation");
        let id: &str = case["id"].as_str().expect("case id");
        let input: &Value = &case["input"];
        let expected: &Value = &case["expected"];
        let handled_options: bool = gate_options::replay(operation, input, expected, id);
        let handled_machine: bool =
            machine_configuration::replay(operation, input, expected, id);
        let handled_logs: bool =
            log_timeline_summary::replay(operation, input, expected, id);
        let handled_count: usize = [handled_options, handled_machine, handled_logs]
            .into_iter()
            .filter(|handled| return *handled)
            .count();
        assert_eq!(
            handled_count, 1,
            "case {id}: exactly one replay module must handle {operation}"
        );
        replayed += 1;
    }
    assert!(replayed > 0, "group {group} holds cases");
    return replayed;
}

/// What:
///  `replays_option_and_machine_configuration_cases` covers constants,
///  option lines,
///  size,
///  flavor and image cases.
/// Why:
///  accepted and rejected command lines and sizing lines must match TypeScript exactly.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // native-rented-gate-options.unit.test.ts and pure sizing/image terms;
/// ```
#[test]
fn replays_option_and_machine_configuration_cases() {
    assert_eq!(replay_group("configuration"), 1);
    assert_eq!(replay_group("gate-options"), 58);
    assert_eq!(replay_group("machine-size"), 29);
    assert_eq!(replay_group("machine-image"), 14);
}

/// What:
///  `replays_log_timeline_step_and_summary_cases` covers timestamp readers,
///  stages,
///  rounding and report lines.
/// Why:
///  every captured stage,
///  peak,
///  status,
///  not-run and tail output must match TypeScript exactly.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // native-rented-gate-timeline.unit.test.ts and summary terms of verdict/control tests;
/// ```
#[test]
fn replays_log_timeline_step_and_summary_cases() {
    assert_eq!(replay_group("log-lines"), 29);
    assert_eq!(replay_group("timeline"), 14);
    assert_eq!(replay_group("step-time"), 13);
    assert_eq!(replay_group("summary"), 61);
}
