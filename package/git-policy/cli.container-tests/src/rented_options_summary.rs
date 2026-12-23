//! What:
//!  The human report lines one rented gate's log,
//!  samples and timeline make.
//! Why:
//!  Each stage is shown or reported absent,
//!  the status and wall time come from the gate's own end line,
//!  and controls that did not run are named without being counted as passed.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // import { gateStatusLineOf, stageLinesOf, pidNamespaceControlLinesOf, pidNamespaceControlsRan, notRunControlLinesFromLinesOf, notRunControlLinesOf, gateTailOf } from './native-rented-gate-summary.ts';
//! ```

/// What:
///  `GATE_END_MARK` is the prefix of the line that ends the gate.
/// Why:
///  The status line reads the gate's status from this end mark.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // import { GATE_END_MARK } from './rented_options_shared_constants.rs';
/// ```
use crate::rented_options_shared_constants::GATE_END_MARK;
/// What:
///  `javascript_number_to_string` formats numbers the way JavaScript's `String()` does.
/// Why:
///  Stage seconds and highest memory are printed through `String(...)`.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // import { javascript_number_to_string, safe_integer_of, parse_javascript_number, trim_javascript_whitespace } from './rented_options_javascript_text.rs';
/// ```
use crate::rented_options_javascript_text::{
    javascript_number_to_string,
    parse_javascript_number,
    safe_integer_of,
    trim_javascript_whitespace,
};
/// What:
///  `machine_samples_of` and `timed_lines_of` parse the machine's two files.
/// Why:
///  Every summary function begins by reading the timestamped files.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // import { machine_samples_of, timed_lines_of } from './rented_options_log_lines.rs';
/// ```
use crate::rented_options_log_lines::{
    machine_samples_of,
    timed_lines_of,
};
/// What:
///  `HighestMemoryMibOf` reads the machine's highest memory sample.
/// Why:
///  The summary prints the peak reading when one exists.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // import { highest_memory_mib_of } from './rented_options_timeline.rs';
/// ```
use crate::rented_options_timeline::{
    GateStages,
    MemoryPeak,
    gate_stages_of,
    highest_memory_mib_of,
};
/// What:
///  the not-run control reader and its marker are re-exported from their own module.
/// Why:
///  summary callers keep the TypeScript summary import surface.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // export { CONTROL_NOT_RUN_MARK, notRunControlLinesFromLinesOf, notRunControlLinesOf } from './rented_options_not_run_controls.rs';
/// ```
pub use crate::rented_options_not_run_controls::{
    BtrfsNotRunControls,
    CONTROL_NOT_RUN_MARK,
    btrfs_not_run_controls_of,
    btrfs_not_run_verdict_lines_of,
    not_run_control_lines_from_lines_of,
    not_run_control_lines_of,
};

/// What:
///  `REPORTED_STAGE_NAMES` lists the four stages in the order the report prints them.
/// Why:
///  Image build and compile come before the overlapping suite and Clippy stages.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export const REPORTED_STAGE_NAMES = ['image build', 'compile', 'suite', 'clippy'];
/// ```
pub const REPORTED_STAGE_NAMES: [&str; 4] = [
    "image build",
    "compile",
    "suite",
    "clippy",
];
/// What:
///  `CONTROLS_RAN_MARK` starts the line stating how many PID-namespace controls passed.
/// Why:
///  The gate's status line reads the last such line in its log.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const CONTROLS_RAN_MARK = 'PID NAMESPACE CONTROLS RAN:';
/// ```
const CONTROLS_RAN_MARK: &str = "PID NAMESPACE CONTROLS RAN:";
/// What:
///  `PID_NAMESPACE_CONTROL_COUNT` is the four controls the step runs.
/// Why:
///  A gate is green only when all four passed outside the containers.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const expected = PID_NAMESPACE_CONTROLS.length;
/// ```
pub const PID_NAMESPACE_CONTROL_COUNT: usize = 4;

/// What:
///  `ReportedStage` is a stage shown with a length or absent from the run's files.
/// Why:
///  An absent stage prints why instead of a zero length.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type ReportedStage = { kind: 'shown'; name: string; seconds: number } | { kind: 'absent'; name: string };
/// ```
enum ReportedStage<'name> {
    /// What:
    ///  `Shown` holds the stage name and its rounded seconds.
    /// Why:
    ///  The line prints both.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// { kind: 'shown'; name: string; seconds: number };
    /// ```
    Shown {
        /// What:
        ///  `name: &'name str` borrows the stage name.
        /// Why:
        ///  every stage name is a static literal in the report.
        ///
        /// In TS you'd write (pseudocode):
        /// ```ts
        /// readonly name: string;
        /// ```
        name: &'name str,
        /// What:
        ///  `seconds: f64` is the stage length in seconds.
        /// Why:
        ///  the printed line formats it as JavaScript `String(seconds)`.
        ///
        /// In TS you'd write (pseudocode):
        /// ```ts
        /// readonly seconds: number;
        /// ```
        seconds: f64,
    },
    /// What:
    ///  `Absent` holds only the stage name.
    /// Why:
    ///  the line says the files cannot show it.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// { kind: 'absent'; name: string };
    /// ```
    Absent {
        /// What:
        ///  `name: &'name str` borrows the stage name.
        /// Why:
        ///  the absent line names the stage it could not show.
        ///
        /// In TS you'd write (pseudocode):
        /// ```ts
        /// readonly name: string;
        /// ```
        name: &'name str,
    },
}

/// What:
///  `reported_stage_of` selects one stage from `GateStages` or marks it absent.
/// Why:
///  Each reported stage line comes from this one branch selection.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function reportedStageOf({ stages, name }) {
///   const span = name === 'image build' ? stages.imageBuild : name === 'compile' ? stages.compile : name === 'suite' ? stages.suite : stages.clippy;
///   return span ? { kind: 'shown', name, seconds: span.seconds } : { kind: 'absent', name };
/// }
/// ```
fn reported_stage_of<'name>(
    stages: &GateStages,
    name: &'name str,
) -> ReportedStage<'name> {
    // What: `match` chooses the span by stage name and borrows it as optional.
    // Why:  the four reported names map to the four stage fields exactly as TypeScript's ternary chain does.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const span = name === 'image build' ? stages.imageBuild : name === 'compile' ? stages.compile : name === 'suite' ? stages.suite : stages.clippy;
    // ```
    let span: Option<&crate::rented_options_timeline::StageSpan> = match name {
        "image build" => {
            stages.image_build.as_ref()
        }
        "compile" => {
            stages.compile.as_ref()
        }
        "suite" => {
            stages.suite.as_ref()
        }
        _other => {
            stages.clippy.as_ref()
        }
    };
    let Some(stage) = span else {
        return ReportedStage::Absent {
            name,
        };
    };
    return ReportedStage::Shown {
        name,
        seconds: stage.seconds,
    };
}

/// What:
///  `stage_line_of` formats one reported stage line.
/// Why:
///  The summary's four stage lines must match the TypeScript text.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function stageLineOf({ stage }) {
///   if (stage.kind === 'absent') return `stage ${stage.name}: not shown by this run`;
///   return `stage ${stage.name}: ${String(stage.seconds)} s`;
/// }
/// ```
fn stage_line_of(stage: &ReportedStage<'_>) -> String {
    return match stage {
        ReportedStage::Absent {
            name,
        } => {
            format!("stage {name}: not shown by this run")
        }
        ReportedStage::Shown {
            name,
            seconds,
        } => {
            format!(
                "stage {name}: {} s",
                javascript_number_to_string(*seconds)
            )
        }
    };
}

/// What:
///  `gate_status_line_of` returns the status line from the gate's end mark or last line and timeline mark.
/// Why:
///  A log without an end mark says what its last line and last marked step were.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export function gateStatusLineOf({ gateText, timelineText }) { /* end mark, else last line and timeline mark */ }
/// ```
pub fn gate_status_line_of(
    gate_text: &str,
    timeline_text: &str,
) -> String {
    let lines = timed_lines_of(gate_text);
    let mut end_text: Option<String> = None;
    for line in &lines {
        if line.text.starts_with(GATE_END_MARK) {
            end_text = Some(line.text[GATE_END_MARK.len()..].to_string());
            break;
        }
    }
    if let Some(status) = end_text {
        return format!("gate status: {status}");
    }
    let Some(last) = lines.last() else {
        return String::from("gate status: not shown by this run");
    };
    let mut line: String = format!(
        "gate status: not shown by this run, whose log holds no end mark: its last line is '{}'",
        last.text
    );
    let timeline_lines = timed_lines_of(timeline_text);
    if let Some(mark) = timeline_lines.last() {
        line.push_str(&format!(
            ", and the last step the machine marked is '{}'",
            mark.text
        ));
    }
    return line;
}

/// What:
///  `stage_lines_of` returns the seven report lines:
///  four stages,
///  wall time,
///  status and highest memory.
/// Why:
///  The gate call prints these lines for one run's own files.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export function stageLinesOf({ gateText, samplesText, timelineText }) { /* stages, wall, status, peak */ }
/// ```
pub fn stage_lines_of(
    gate_text: &str,
    samples_text: &str,
    timeline_text: &str,
) -> Vec<String> {
    let lines = timed_lines_of(gate_text);
    let samples = machine_samples_of(samples_text);
    let stages = gate_stages_of(&lines, &samples);
    let peak = highest_memory_mib_of(&samples);
    let wall: Option<f64> = match (
        stages.start_milliseconds,
        stages.end_milliseconds,
    ) {
        (Some(start), Some(end)) => Some(crate::rented_options_step_seconds::seconds_rounded(end - start)),
        _other => None,
    };
    let mut report: Vec<String> = Vec::new();
    for name in REPORTED_STAGE_NAMES {
        let stage = reported_stage_of(&stages, name);
        report.push(stage_line_of(&stage));
    }
    match wall {
        Some(seconds) => {
            report.push(format!(
                "gate wall time: {} s",
                javascript_number_to_string(seconds)
            ));
        }
        None => {
            report.push(String::from("gate wall time: not shown by this run"));
        }
    }
    report.push(gate_status_line_of(gate_text, timeline_text));
    match peak {
        MemoryPeak::Found {
            peak_mib,
        } => {
            report.push(format!(
                "highest memory in use: {} MiB, from the machine's own /proc/meminfo",
                javascript_number_to_string(peak_mib)
            ));
        }
        MemoryPeak::NotFound => {
            report.push(String::from("highest memory in use: not shown by this run"));
        }
    }
    return report;
}

/// What:
///  `StatedControlCount` is either a count line's number or the absence of a count line.
/// Why:
///  A stated zero and a missing line mean different things to the gate's verdict.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type StatedControlCount = { kind: 'stated'; count: number } | { kind: 'absent' };
/// ```
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum StatedControlCount {
    /// What:
    ///  `Stated` holds the whole safe integer the last count line stated.
    /// Why:
    ///  The verdict compares it with the four controls.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// { kind: 'stated'; count: number };
    /// ```
    Stated {
        /// What:
        ///  `count: i64` is the stated safe integer count.
        /// Why:
        ///  every JavaScript safe integer fits in signed 64 bits.
        ///
        /// In TS you'd write (pseudocode):
        /// ```ts
        /// readonly count: number;
        /// ```
        count: i64,
    },
    /// What:
    ///  `Absent` marks text with no count line stating a safe integer.
    /// Why:
    ///  The gate then reports the controls as not shown.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// { kind: 'absent' };
    /// ```
    Absent,
}

/// What:
///  `controls_ran_count_of` reads the last `PID NAMESPACE CONTROLS RAN:` line's first word as a number.
/// Why:
///  The gate's verdict takes its four-control count from this line.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export function controlsRanCountOf({ text }) {
///   const lines = text.split('\n');
///   const stated = lines.filter((line) => line.includes('PID NAMESPACE CONTROLS RAN:')).at(-1);
///   if (stated === undefined) return { kind: 'absent' };
///   const [count = ''] = stated.slice(stated.indexOf('PID NAMESPACE CONTROLS RAN:') + 'PID NAMESPACE CONTROLS RAN:'.length).trim().split(' ');
///   const number = Number(count);
///   return Number.isSafeInteger(number) ? { kind: 'stated', count: number } : { kind: 'absent' };
/// }
/// ```
pub fn controls_ran_count_of(text: &str) -> StatedControlCount {
    let mut stated_line: Option<&str> = None;
    for line in text.split('\n') {
        if line.contains(CONTROLS_RAN_MARK) {
            stated_line = Some(line);
        }
    }
    let Some(line) = stated_line else {
        return StatedControlCount::Absent;
    };
    let Some(mark_at) = line.find(CONTROLS_RAN_MARK) else {
        return StatedControlCount::Absent;
    };
    let after_mark: &str = &line[mark_at + CONTROLS_RAN_MARK.len()..];
    let trimmed: &str = trim_javascript_whitespace(after_mark);
    let mut words = trimmed.split(' ');
    let count_word: &str = words.next().unwrap_or_default();
    let Some(number) = parse_javascript_number(count_word) else {
        return StatedControlCount::Absent;
    };
    let Some(count) = safe_integer_of(number) else {
        return StatedControlCount::Absent;
    };
    return StatedControlCount::Stated {
        count,
    };
}

/// What:
///  `pid_namespace_control_lines_of` prints one line about the four controls that ran outside containers.
/// Why:
///  A gate with no count line or fewer than four passed is reported not green.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export function pidNamespaceControlLinesOf({ gateText }) { /* absent, wrong count or all four */ }
/// ```
pub fn pid_namespace_control_lines_of(gate_text: &str) -> Vec<String> {
    let stated = controls_ran_count_of(gate_text);
    let expected: usize = PID_NAMESPACE_CONTROL_COUNT;
    let line: String = match stated {
        StatedControlCount::Absent => format!(
            "pid-namespace controls: not shown by this run, whose log holds no {CONTROLS_RAN_MARK} line, so this gate is not green"
        ),
        StatedControlCount::Stated {
            count,
        } => {
            let expected_number: i64 = expected as i64;
            if count != expected_number {
                format!(
                    "pid-namespace controls: {count} of {expected} passed outside the containers, so this gate is not green"
                )
            } else {
                format!(
                    "pid-namespace controls: {count} of {expected} passed outside the containers on the machine, before the suite's container started"
                )
            }
        }
    };
    return vec![line];
}

/// What:
///  `pid_namespace_controls_ran` says whether the log states that all four controls passed.
/// Why:
///  A gate cannot read green when its step did not run or reported fewer than four.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export function pidNamespaceControlsRan({ gateText }) {
///   const stated = controlsRanCountOf({ text: gateText });
///   return stated.kind === 'stated' && stated.count === 4;
/// }
/// ```
pub fn pid_namespace_controls_ran(gate_text: &str) -> bool {
    let stated = controls_ran_count_of(gate_text);
    return matches!(stated, StatedControlCount::Stated { count } if count == PID_NAMESPACE_CONTROL_COUNT as i64);
}

/// What:
///  `gate_tail_of` prints the last stamped lines of a gate log with their millisecond clock.
/// Why:
///  A run that stops before printing a stage leaves its reason in these lines.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export function gateTailOf({ gateText, lines }) {
///   return timedLinesOf({ text: gateText }).slice(-lines).map((line) => `${String(line.atMilliseconds)} ${line.text}`);
/// }
/// ```
pub fn gate_tail_of(
    gate_text: &str,
    lines: i64,
) -> Vec<String> {
    let decoded = timed_lines_of(gate_text);
    let decoded_length: i128 = decoded.len() as i128;
    let start_argument: i128 = -(lines as i128);
    // What: `start_argument < 0` mirrors JavaScript slice's negative start behavior.
    // Why:  slice(-lines) keeps the last lines, and slice(0) returns every line.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const start = startArgument < 0 ? Math.max(length + startArgument, 0) : Math.min(startArgument, length);
    // ```
    let start_index: usize = if start_argument < 0 {
        let candidate: i128 = decoded_length + start_argument;
        let start: i128 = if candidate < 0 {
            0
        } else {
            candidate
        };
        start as usize
    } else {
        let start: i128 = if start_argument > decoded_length {
            decoded_length
        } else {
            start_argument
        };
        start as usize
    };
    let mut output: Vec<String> = Vec::new();
    for line in &decoded[start_index..] {
        output.push(format!(
            "{} {}",
            javascript_number_to_string(line.at_milliseconds),
            line.text
        ));
    }
    return output;
}
