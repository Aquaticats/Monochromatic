//! What:
//!  Reading one nextest call's answer for one PID-namespace control and running all four.
//! Why:
//!  A control counts passed only with exactly one PASS line ending in its own name and no
//!  failure line,
//!  and a failed call reports its own panic line rather than only the runner summary.
//!  Captured from `package/git-policy/cli/bin/native-rented-gate-pid-namespace-controls.ts`.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // theCallsOwnReason({ output }), outcomeOf({ control, status, output }), runThePidNamespaceControls({ crateDirectory })
//! ```

/// What:
/// imports GateCommandOutcome,
/// GateCommandRequest,
/// GateCommandRunner,
/// PlainGateCommands.
/// Why:
/// the module keeps each helper it reads named at its boundary.
use crate::remote_prepare_gate_command::{
    GateCommandOutcome,
    GateCommandRequest,
    GateCommandRunner,
    PlainGateCommands,
};
/// What:
/// imports CONTROL_DEADLINE_MILLISECONDS,
/// CONTROL_FAILED_MARK,
/// CONTROL_PASSED_MARK,
/// NEXTEST.
/// Why:
/// the module keeps each helper it reads named at its boundary.
use crate::remote_prepare_pid_control_words::{
    CONTROL_DEADLINE_MILLISECONDS,
    CONTROL_FAILED_MARK,
    CONTROL_PASSED_MARK,
    NEXTEST_PASS_MARK,
    PID_NAMESPACE_CONTROLS,
    PidNamespaceControl,
    control_program_words_of,
    controls_ran_line_of,
    running_as_root,
};
/// What:
/// imports crate::remote_prepare_machine_constants::RENTED_CRATE_DIR.
/// Why:
/// the module keeps each helper it reads named at its boundary.
use crate::remote_prepare_machine_constants::RENTED_CRATE_DIR;
/// What:
/// imports crate::rented_options_javascript_text::trim_javascript_whitespace.
/// Why:
/// the module keeps each helper it reads named at its boundary.
use crate::rented_options_javascript_text::trim_javascript_whitespace;
/// What:
/// imports std::path::Path.
/// Why:
/// the module keeps each helper it reads named at its boundary.
use std::path::Path;

/// What:
///  `FAILED_CALL_REASON_LIMIT` is the longest reason one failed control's line carries.
/// Why:
///  The line stays readable while naming where the control failed.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const FAILED_CALL_REASON_LIMIT = 400;
/// ```
const FAILED_CALL_REASON_LIMIT: usize = 400;

/// What:
///  `FAILED_CALL_TAIL_LINES` is how many of a failed call's last non-empty lines are quoted.
/// Why:
///  A call with no panic still says why it refused.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const FAILED_CALL_TAIL_LINES = 4;
/// ```
const FAILED_CALL_TAIL_LINES: usize = 4;

/// What:
///  `FAILED_CALL_PANIC_LINES` is how many lines from a panic are joined as the reason.
/// Why:
///  The panic location and the sentence under it are what the control found.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const FAILED_CALL_PANIC_LINES = 3;
/// ```
const FAILED_CALL_PANIC_LINES: usize = 3;

/// What:
///  `CAPTURED_STDERR_MARK` is nextest's marker opening a failed test's captured error stream.
/// Why:
///  A call with no panic falls back to the captured stream after this mark.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const CAPTURED_STDERR_MARK = 'stderr ───';
/// ```
const CAPTURED_STDERR_MARK: &str = "stderr ───";

/// What:
///  `SUMMARY_MARK` opens nextest's whole-run summary that ends a failed test's own output.
/// Why:
///  The reason reader ignores the runner's summary when a panic line exists.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const SUMMARY_MARK = 'Summary [';
/// ```
const SUMMARY_MARK: &str = "Summary [";

/// What:
///  `PANICKED_MARK` is the phrase in a Rust panic's location line.
/// Why:
///  The failure reader starts its captured lines at this phrase.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const PANICKED_MARK = 'panicked at';
/// ```
const PANICKED_MARK: &str = "panicked at";

/// What:
///  `ControlOutcome` records what one control's nextest output proved.
/// Why:
///  The step prints nextest's PASS line for a pass and the reason for a refusal.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type ControlOutcome = { readonly control: string; readonly passed: boolean; readonly passLine: string; readonly failedBecause: string };
/// ```
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ControlOutcome {
    /// The control's own name.
    pub control: String,
    /// Whether exactly one pass line named this control and nothing failed.
    pub passed: bool,
    /// Nextest's own PASS line,
    /// empty when none was printed.
    pub pass_line: String,
    /// Why it did not pass,
    /// empty when it did.
    pub failed_because: String,
}

/// What:
///  `StepOutcome` is the status and all printed lines of the four-control step.
/// Why:
///  The gate reads the count line from the printed lines and the status.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type StepOutcome = { readonly status: number; readonly lines: readonly string[] };
/// ```
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct StepOutcome {
    /// Zero only when all four controls passed.
    pub status: i32,
    /// Every line printed in order.
    pub lines: Vec<String>,
}

/// What:
///  `prefix_characters` keeps at most the requested number of characters.
/// Why:
///  A reason line is cut to a fixed readable length without splitting a character.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// text.slice(0, limit);
/// ```
fn prefix_characters(
    text: &str,
    limit: usize,
) -> String {
    return text.chars().take(limit).collect();
}

/// What:
///  `captured_since_stderr` returns lines after the last captured stderr marker up to the summary.
/// Why:
///  A failed control without a panic still prints its own captured error.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function capturedSinceStderr({ lines, ownOutputEnds }): string[] { const openedAt = lines.findIndex((line) => line.includes(CAPTURED_STDERR_MARK)); return openedAt === -1 ? [] : lines.slice(openedAt + 1, ownOutputEnds); }
/// ```
fn captured_since_stderr(
    lines: &[&str],
    own_output_ends: usize,
) -> Vec<String> {
    let mut opened_at: Option<usize> = None;
    for (index, line) in lines.iter().enumerate() {
        if line.contains(CAPTURED_STDERR_MARK) {
            opened_at = Some(index);
        }
    }
    let Some(opened) = opened_at else {
        return Vec::new();
    };
    let start: usize = opened + 1;
    let end: usize = own_output_ends.min(lines.len());
    if start >= end {
        return Vec::new();
    }
    let mut kept: Vec<String> = Vec::new();
    for line in &lines[start..end] {
        kept.push((*line).to_owned());
    }
    return kept;
}

/// What:
///  `the_calls_own_reason` extracts a failed control's own words from nextest output.
/// Why:
///  The runner summary alone hides the panic sentence naming what failed.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function theCallsOwnReason({ output }): string
/// ```
pub fn the_calls_own_reason(output: &str) -> String {
    let lines: Vec<&str> = output.split('\n').collect();
    let mut panicked_at: Option<usize> = None;
    let mut summary_at: Option<usize> = None;
    for (index, line) in lines.iter().enumerate() {
        if line.contains(PANICKED_MARK) && panicked_at.is_none() {
            panicked_at = Some(index);
        }
        if line.contains(SUMMARY_MARK) && summary_at.is_none() {
            summary_at = Some(index);
        }
    }
    let own_output_ends: usize = summary_at.unwrap_or(lines.len());
    let own: Vec<String> = match panicked_at {
        Some(at) => {
            let end: usize = (at + FAILED_CALL_PANIC_LINES).min(lines.len());
            let mut kept: Vec<String> = Vec::new();
            for line in &lines[at..end] {
                kept.push((*line).to_owned());
            }
            kept
        }
        None => captured_since_stderr(lines.as_slice(), own_output_ends),
    };
    let mut held: Vec<String> = Vec::new();
    for line in &own {
        let trimmed: String = trim_javascript_whitespace(line.as_str()).to_owned();
        if !trimmed.is_empty() {
            held.push(trimmed);
        }
    }
    if !held.is_empty() {
        let said: String = held.join(" | ");
        return prefix_characters(said.as_str(), FAILED_CALL_REASON_LIMIT);
    }
    let mut non_empty: Vec<String> = Vec::new();
    for line in &lines {
        let trimmed: String = trim_javascript_whitespace(line).to_owned();
        if !trimmed.is_empty() {
            non_empty.push(trimmed);
        }
    }
    let start: usize = non_empty.len().saturating_sub(FAILED_CALL_TAIL_LINES);
    let tail: Vec<String> = non_empty[start..].to_vec();
    if tail.is_empty() {
        return String::from("it printed nothing at all");
    }
    let said: String = tail.join(" | ");
    return prefix_characters(said.as_str(), FAILED_CALL_REASON_LIMIT);
}

/// What:
///  `outcome_of` judges one nextest call's output for one control.
/// Why:
///  A filter matching two tests,
///  no test,
///  a skipped test or a neighbour is refused rather than read as green.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function outcomeOf({ control, status, output }): ControlOutcome
/// ```
pub fn outcome_of(
    control: &str,
    status: i32,
    output: &str,
) -> ControlOutcome {
    let lines: Vec<&str> = output.split('\n').collect();
    let mut all_passes: Vec<String> = Vec::new();
    let mut failures: Vec<String> = Vec::new();
    for line in &lines {
        if line.contains(NEXTEST_PASS_MARK) {
            all_passes.push((*line).to_owned());
        }
        let trimmed: &str = trim_javascript_whitespace(line);
        if trimmed.starts_with("FAIL [")
            || trimmed.starts_with("TIMEOUT [")
            || trimmed.starts_with("SIGABRT [")
            || trimmed.starts_with("SIGKILL [")
        {
            failures.push((*line).to_owned());
        }
    }
    let pass_line: String = match all_passes.first() {
        Some(line) => line.clone(),
        None => String::new(),
    };
    if status != 0 {
        return ControlOutcome {
            control: control.to_owned(),
            passed: false,
            pass_line,
            failed_because: format!(
                "the call exited {status}: {}",
                the_calls_own_reason(output)
            ),
        };
    }
    if !failures.is_empty() {
        return ControlOutcome {
            control: control.to_owned(),
            passed: false,
            pass_line,
            failed_because: format!("nextest named a failure: {}", failures.join(" | ")),
        };
    }
    if all_passes.len() != 1 {
        return ControlOutcome {
            control: control.to_owned(),
            passed: false,
            pass_line,
            failed_because: format!(
                "nextest printed {} pass lines, and exactly one proves that this control and no neighbour ran",
                all_passes.len()
            ),
        };
    }
    if !trim_javascript_whitespace(pass_line.as_str()).ends_with(control) {
        return ControlOutcome {
            control: control.to_owned(),
            passed: false,
            pass_line,
            failed_because: String::from("the one test that ran is not this control"),
        };
    }
    return ControlOutcome {
        control: control.to_owned(),
        passed: true,
        pass_line,
        failed_because: String::new(),
    };
}

/// What:
///  `PidControlRunner` runs one control's nextest call.
/// Why:
///  Production uses the shared supervisor,
///  while tests answer with recorded outcomes.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// interface PidControlRunner { runControl(program, args, crateDirectory, deadlineMilliseconds): GateCommandOutcome }
/// ```
pub trait PidControlRunner {
    /// Run one control call and return its outcome.
    fn run_control(
        &mut self,
        program: &str,
        args: &[String],
        crate_directory: &str,
        deadline_milliseconds: u64,
    ) -> GateCommandOutcome;
}

/// What:
/// implements this module trait or inherent methods.
/// Why:
/// callers read the behavior through this implementation block.
impl PidControlRunner for PlainGateCommands {
    /// Run one control through the plain command runner.
    fn run_control(
        &mut self,
        program: &str,
        args: &[String],
        crate_directory: &str,
        deadline_milliseconds: u64,
    ) -> GateCommandOutcome {
        let request: GateCommandRequest<'_> = GateCommandRequest {
            program,
            args,
            deadline_milliseconds,
            working_directory: Some(Path::new(crate_directory)),
            environment_additions: &[],
            environment_removals: &[],
        };
        return self.run_gate(&request);
    }
}

/// What:
///  `outcome_of_one_control` runs one control as root or the account and judges its output.
/// Why:
///  Every control is one nextest call with its own name as the only filter.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// async function outcomeOfOneControl({ control, crateDirectory }): Promise<ControlOutcome>
/// ```
pub fn outcome_of_one_control(
    control: &PidNamespaceControl,
    crate_directory: &str,
    run_as_root: bool,
    runner: &mut dyn PidControlRunner,
) -> ControlOutcome {
    let words = control_program_words_of(control, run_as_root);
    let ran: GateCommandOutcome = runner.run_control(
        words.program.as_str(),
        words.args.as_slice(),
        crate_directory,
        CONTROL_DEADLINE_MILLISECONDS,
    );
    return outcome_of(
        control.control,
        ran.status,
        format!("{}{}", ran.stdout, ran.stderr).as_str(),
    );
}

/// What:
///  `run_the_pid_namespace_controls_with` runs all four controls and returns their lines and status.
/// Why:
///  The four share one build folder and each call is read before the next starts.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// async function runThePidNamespaceControls({ crateDirectory }): Promise<StepOutcome>
/// ```
pub fn run_the_pid_namespace_controls_with(
    crate_directory: &str,
    run_as_root: bool,
    runner: &mut dyn PidControlRunner,
    mut print_line: impl FnMut(&str),
) -> StepOutcome {
    let mut outcomes: Vec<ControlOutcome> = Vec::new();
    for control in &PID_NAMESPACE_CONTROLS {
        let outcome: ControlOutcome = outcome_of_one_control(
            control,
            crate_directory,
            run_as_root,
            runner,
        );
        outcomes.push(outcome);
    }
    let mut passed: usize = 0;
    for outcome in &outcomes {
        if outcome.passed {
            passed += 1;
        }
    }
    let mut lines: Vec<String> = Vec::new();
    for outcome in &outcomes {
        if outcome.passed {
            let said: &str = trim_javascript_whitespace(outcome.pass_line.as_str());
            lines.push(format!("{CONTROL_PASSED_MARK} {said}"));
        } else {
            lines.push(format!(
                "{CONTROL_FAILED_MARK} {} ({})",
                outcome.control, outcome.failed_because
            ));
        }
    }
    lines.push(controls_ran_line_of(passed));
    for line in &lines {
        print_line(line.as_str());
    }
    let status: i32 = if passed == PID_NAMESPACE_CONTROLS.len() {
        0
    } else {
        1
    };
    return StepOutcome {
        status,
        lines,
    };
}

/// What:
///  `run_the_pid_namespace_controls` runs all four controls with the production runner.
/// Why:
///  The gate step and the runnable binary call this entry point.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// async function runThePidNamespaceControls({ crateDirectory = RENTED_CRATE_DIR } = {}): Promise<StepOutcome>
/// ```
pub fn run_the_pid_namespace_controls(crate_directory: &str) -> StepOutcome {
    let mut runner: PlainGateCommands = PlainGateCommands::new();
    let run_as_root: bool = running_as_root();
    return run_the_pid_namespace_controls_with(
        crate_directory,
        run_as_root,
        &mut runner,
        |line: &str| {
            println!("{line}");
        },
    );
}

/// What:
///  `default_crate_directory` is the machine crate folder when no caller names one.
/// Why:
///  The runnable binary uses the same default as the TypeScript module.
pub fn default_crate_directory() -> &'static str {
    return RENTED_CRATE_DIR;
}
