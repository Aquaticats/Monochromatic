//! What:
//!  Replays the log-line,
//!  sample,
//!  timeline,
//!  step-rounding and summary fixture cases.
//! Why:
//!  These cover timestamp parsing,
//!  stage spans,
//!  memory peaks and every printed summary line.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // native-rented-gate-timeline.unit.test.ts plus summary terms of verdict and control tests;
//! ```

/// What:
///  `Value` holds parsed fixture inputs and expected outcomes.
/// Why:
///  the corpus is JSON and comparisons read named fields.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // import type { Value } from 'serde_json';
/// ```
use serde_json::Value;

/// What:
///  the shared fixture readers and assertion helpers.
/// Why:
///  lines,
///  lists,
///  numbers and optional clocks compare through one set of rules.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // import { assert_number, assert_optional_number, assert_strings, assert_text, input_number, input_string_list, input_text } from './support.rs';
/// ```
use super::support::{
    assert_number,
    assert_optional_number,
    assert_strings,
    assert_strings_direct,
    assert_text,
    input_number,
    input_string_list,
    input_text,
};

/// What:
///  the timestamped log and sample readers.
/// Why:
///  the log-lines and timeline groups start from these readers.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // import { machine_samples_of, timed_lines_of } from 'git_policy_cli_container_tests';
/// ```
use git_policy_cli_container_tests::rented_options_log_lines::{
    machine_samples_of,
    timed_lines_of,
};

/// What:
///  the stage and memory-peak readers.
/// Why:
///  timeline cases compare these records and the summary reads them.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // import { gate_stages_of, highest_memory_mib_of } from 'git_policy_cli_container_tests';
/// ```
use git_policy_cli_container_tests::rented_options_timeline::{
    MemoryPeak,
    StageSpan,
    gate_stages_of,
    highest_memory_mib_of,
};

/// What:
///  the step rounding helper.
/// Why:
///  the step-time group compares rounded seconds.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // import { seconds_rounded } from 'git_policy_cli_container_tests';
/// ```
use git_policy_cli_container_tests::rented_options_step_seconds::seconds_rounded;

/// What:
///  the summary functions and control count type.
/// Why:
///  the summary group compares status,
///  stages,
///  controls and tail lines.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // import { gate_status_line_of, ... } from 'git_policy_cli_container_tests';
/// ```
use git_policy_cli_container_tests::rented_options_summary::{
    StatedControlCount,
    controls_ran_count_of,
    gate_status_line_of,
    gate_tail_of,
    not_run_control_lines_from_lines_of,
    not_run_control_lines_of,
    pid_namespace_control_lines_of,
    pid_namespace_controls_ran,
    stage_lines_of,
};

/// What:
///  `assert_span` compares one optional stage span with the fixture's optional object.
/// Why:
///  a stage absent from the fixture must stay absent from the Rust record.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// expect(actual).toEqual(expected);
/// ```
fn assert_span(
    actual: Option<&StageSpan>,
    expected: &Value,
    key: &str,
    id: &str,
) {
    match (actual, expected.get(key)) {
        (Some(span), Some(wanted)) => {
            assert_number(
                span.start_milliseconds,
                &wanted["startMilliseconds"],
                id,
            );
            assert_number(span.end_milliseconds, &wanted["endMilliseconds"], id);
            assert_number(span.seconds, &wanted["seconds"], id);
        }
        (None, None) => {}
        (found, wanted) => {
            panic!("case {id}: span {key} was {found:?}, expected {wanted:?}");
        }
    }
}

/// What:
///  `replay_timed_lines` compares parsed log lines field by field.
/// Why:
///  each line has an exact binary64 clock and text.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// expect(timedLinesOf(...)).toEqual(expected.value);
/// ```
fn replay_timed_lines(
    input: &Value,
    expected: &Value,
    id: &str,
) {
    let actual = timed_lines_of(input_text(input, "text"));
    let wanted = expected["value"].as_array().expect("line list");
    assert_eq!(actual.len(), wanted.len(), "case {id}");
    for (index, line) in actual.iter().enumerate() {
        assert_number(line.at_milliseconds, &wanted[index]["atMilliseconds"], id);
        assert_eq!(
            line.text,
            wanted[index]["text"].as_str().expect("line text"),
            "case {id} line {index}"
        );
    }
}

/// What:
///  `replay_samples` compares parsed machine samples field by field.
/// Why:
///  a sample's optional memory reading and container list must match the fixture.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// expect(machineSamplesOf(...)).toEqual(expected.value);
/// ```
fn replay_samples(
    input: &Value,
    expected: &Value,
    id: &str,
) {
    let actual = machine_samples_of(input_text(input, "text"));
    let wanted = expected["value"].as_array().expect("sample list");
    assert_eq!(actual.len(), wanted.len(), "case {id}");
    for (index, sample) in actual.iter().enumerate() {
        assert_number(
            sample.at_milliseconds,
            &wanted[index]["atMilliseconds"],
            id,
        );
        match (&sample.used_mib, wanted[index].get("usedMib")) {
            (Some(reading), Some(wanted_reading)) => {
                assert_number(*reading, wanted_reading, id);
            }
            (None, None) => {}
            (found, wanted_reading) => {
                panic!(
                    "case {id} sample {index}: usedMib was {found:?}, expected {wanted_reading:?}"
                );
            }
        }
        assert_eq!(
            sample.containers,
            super::support::value_strings(&wanted[index]["containers"]),
            "case {id} sample {index}"
        );
    }
}

/// What:
///  `replay_stages` compares the gate stages record with the fixture object.
/// Why:
///  every optional clock and stage must match in presence and value.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// expect(gateStagesOf(...)).toEqual(expected.value);
/// ```
fn replay_stages(
    input: &Value,
    expected: &Value,
    id: &str,
) {
    let lines = timed_lines_of(input_text(input, "gateText"));
    let samples = machine_samples_of(input_text(input, "samplesText"));
    let stages = gate_stages_of(&lines, &samples);
    let wanted: &Value = &expected["value"];
    assert_optional_number(
        stages.start_milliseconds,
        wanted,
        "startMilliseconds",
        id,
    );
    assert_optional_number(
        stages.end_milliseconds,
        wanted,
        "endMilliseconds",
        id,
    );
    assert_span(stages.image_build.as_ref(), wanted, "imageBuild", id);
    assert_span(stages.compile.as_ref(), wanted, "compile", id);
    assert_span(stages.suite.as_ref(), wanted, "suite", id);
    assert_span(stages.clippy.as_ref(), wanted, "clippy", id);
}

/// What:
///  `replay_peak` compares the memory peak result with its fixture record.
/// Why:
///  a missing reading must not become a zero peak.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// expect(highestMemoryMibOf(...)).toEqual(expected.value);
/// ```
fn replay_peak(
    input: &Value,
    expected: &Value,
    id: &str,
) {
    let samples = machine_samples_of(input_text(input, "samplesText"));
    let peak = highest_memory_mib_of(&samples);
    let wanted: &Value = &expected["value"];
    let found: bool = wanted["found"].as_bool().expect("found boolean");
    match (peak, found) {
        (MemoryPeak::Found {
            peak_mib,
        }, true) => {
            assert_number(peak_mib, &wanted["peakMib"], id);
        }
        (MemoryPeak::NotFound, false) => {}
        (actual, wanted_found) => {
            panic!("case {id}: peak was {actual:?}, expected found {wanted_found}");
        }
    }
}

/// What:
///  `replay_count` compares the stated control count with its fixture record.
/// Why:
///  absence and a stated whole count are different answer shapes.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// expect(controlsRanCountOf(...)).toEqual(expected.value);
/// ```
fn replay_count(
    input: &Value,
    expected: &Value,
    id: &str,
) {
    let actual = controls_ran_count_of(input_text(input, "text"));
    let wanted: &Value = &expected["value"];
    match actual {
        StatedControlCount::Stated {
            count,
        } => {
            assert_eq!(
                wanted["kind"].as_str(),
                Some("stated"),
                "case {id}"
            );
            assert_number(count as f64, &wanted["count"], id);
        }
        StatedControlCount::Absent => {
            assert_eq!(
                wanted["kind"].as_str(),
                Some("absent"),
                "case {id}"
            );
        }
    }
}

/// What:
///  `replay_log_timeline_summary` handles one case from the log,
///  timeline and summary groups.
/// Why:
///  the main replay loop delegates by operation name and learns whether this module handled it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// if (operation === 'timedLinesOf') { replayTimedLines(input, expected, id); return true; }
/// ```
pub fn replay(
    operation: &str,
    input: &Value,
    expected: &Value,
    id: &str,
) -> bool {
    match operation {
        "timedLinesOf" => {
            replay_timed_lines(input, expected, id);
            return true;
        }
        "machineSamplesOf" => {
            replay_samples(input, expected, id);
            return true;
        }
        "gateStagesOf" => {
            replay_stages(input, expected, id);
            return true;
        }
        "highestMemoryMibOf" => {
            replay_peak(input, expected, id);
            return true;
        }
        "secondsRounded" => {
            assert_number(
                seconds_rounded(input_number(input, "milliseconds")),
                &expected["value"],
                id,
            );
            return true;
        }
        "notRunControlLinesOf" => {
            assert_strings(
                &not_run_control_lines_of(input_text(input, "gateText")),
                expected,
                id,
            );
            return true;
        }
        "notRunControlLinesFromLinesOf" => {
            let lines = input_string_list(input, "lines");
            assert_strings(
                &not_run_control_lines_from_lines_of(&lines),
                expected,
                id,
            );
            return true;
        }
        "gateStatusLineOf" => {
            assert_text(
                &gate_status_line_of(
                    input_text(input, "gateText"),
                    input_text(input, "timelineText"),
                ),
                expected,
                id,
            );
            return true;
        }
        "stageLinesOf" => {
            assert_strings(
                &stage_lines_of(
                    input_text(input, "gateText"),
                    input_text(input, "samplesText"),
                    input_text(input, "timelineText"),
                ),
                expected,
                id,
            );
            return true;
        }
        "gateTailOf" => {
            let lines: i64 = input_number(input, "lines") as i64;
            assert_strings(
                &gate_tail_of(input_text(input, "gateText"), lines),
                expected,
                id,
            );
            return true;
        }
        "pidNamespaceSummary" => {
            let gate_text: &str = input_text(input, "gateText");
            assert_eq!(
                pid_namespace_controls_ran(gate_text),
                expected["ran"].as_bool().expect("ran boolean"),
                "case {id}"
            );
            assert_strings_direct(
                &pid_namespace_control_lines_of(gate_text),
                &expected["lines"],
                id,
            );
            return true;
        }
        "controlsRanCountOf" => {
            replay_count(input, expected, id);
            return true;
        }
        _other => {
            return false;
        }
    }
}
