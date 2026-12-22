//! The status lines one gate's verdict prints about the checks beside it.
//!
//! A gate that nothing started checks beside gets a line saying so,
//! and no line reads as green:
//! a run nothing started is not a run that passed.

/// Import the reader that loads a gate's answers beside its log.
///
/// What:
///     `read_gate_check_answers` returns the started run and its answers.
/// Why:
///     this module renders the reader's answer into printed lines.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { readGateCheckAnswers } from './native-check-answers-reading.ts';
/// ```
use crate::gate_verdict_check_answer_read::read_gate_check_answers;
/// Import the answer model this module renders.
///
/// What:
///     `AnswersEnd` and `GateCheckAnswers` are the reader's return shapes.
/// Why:
///     each check line is chosen from the run's end state and answers.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import type { AnswersEnd, GateCheckAnswers } from './native-check-answers.ts';
/// ```
use crate::gate_verdict_check_answer_types::{
    AnswersEnd,
    GateCheckAnswers,
};
/// Import the shared constants for the absence sentence and check list.
///
/// What:
///     `NO_CHECKS_STARTED_SENTENCE` is the fixed sentence and `RECORDED_CHECK_TASKS` is this package's three checks.
/// Why:
///     a gate with no checks prints one line per recorded task.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { noChecksStartedSentence, recordedCheckTasks } from './native-gate-check-lines.ts';
/// ```
use crate::gate_verdict_constants::{
    NO_CHECKS_STARTED_SENTENCE,
    RECORDED_CHECK_TASKS,
};
/// Import the refusal type a malformed record raises.
///
/// What:
///     `NativeGateError` is the gate command's refusal error.
/// Why:
///     reading answers can refuse and that refusal reaches the command.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { NativeGateError } from './native-gate-error.ts';
/// ```
use crate::gate_verdict_error::NativeGateError;

/// What one gate's verdict prints about the checks beside it.
///
/// What:
///     `CheckVerdictLines` holds the lines in order and whether every check passed.
///     Its sibling a tuple would hide which side is the boolean.
/// Why:
///     the command prints the lines and chooses its exit status from the flag.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type CheckVerdictLines = { lines: string[]; everyCheckPassed: boolean };
/// ```
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CheckVerdictLines {
    /// The lines to print,
    /// in order.
    pub lines: Vec<String>,
    /// Whether every check answered passed;
    /// a missing answer never is.
    pub every_check_passed: bool,
}

/// The line one check with no answer gets.
///
/// What:
///     says a check still runs,
///     or that the run ended without answering for it,
///     naming the checks unit and its status when ended.
/// Why:
///     the three cases differ in what a person does next.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function missingLineOf({ check, unit, running, end }) {
///   if (running) return `${check}: still running`;
///   if (end.kind === 'ended') return `${check}: the run ${unit} ended with status ${end.status} and left no answer for it`;
///   return `${check}: the run ${unit} is no longer running and left no answer for it`;
/// }
/// ```
fn missing_line_of(
    check: &str,
    unit: &str,
    running: bool,
    end: &AnswersEnd,
) -> String {
    if running {
        return format!("{}: still running", check);
    }
    match end {
        AnswersEnd::Ended {
            status,
        } => {
            return format!(
                "{}: the run {} ended with status {} and left no answer for it",
                check, unit, status
            );
        }
        AnswersEnd::Running => {
            return format!(
                "{}: the run {} is no longer running and left no answer for it",
                check, unit
            );
        }
    }
}

/// Lines printed when no checks started beside a gate.
///
/// What:
///     the absence sentence followed by one `was not started` line per recorded check,
///     and the flag is always false.
/// Why:
///     a gate started by hand must never read as green.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// {
///   lines: [noChecksStartedSentence, ...recordedCheckTasks.map((task) => `${task}: was not started`)],
///   everyCheckPassed: false,
/// }
/// ```
fn not_started_lines() -> CheckVerdictLines {
    let mut lines: Vec<String> = vec![NO_CHECKS_STARTED_SENTENCE.to_string()];
    for task in RECORDED_CHECK_TASKS {
        lines.push(format!("{}: was not started", task));
    }
    return CheckVerdictLines {
        lines,
        every_check_passed: false,
    };
}

/// The lines one gate's verdict prints about the checks started beside it.
///
/// What:
///     reads the answers,
///     asks `unit_still_running` about the checks unit only
///     when an answer is missing and the run has no end record,
///     and renders one status line per started check followed by a failed check's own lines.
/// Why:
///     the checks started beside a gate are part of its answer,
///     and an unreadable unit state is refused rather than read as stopped.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// await checkVerdictLinesOf({ logPath, unitStillRunning });
/// ```
pub fn check_verdict_lines_of<F>(
    log_path: &str,
    unit_still_running: &mut F,
) -> Result<CheckVerdictLines, NativeGateError>
where
    F: FnMut(&str) -> Result<bool, NativeGateError>,
{
    let answers: GateCheckAnswers = read_gate_check_answers(log_path)?;
    let (gate, unit, commit, checks, end, answer_map) = match answers {
        GateCheckAnswers::NotStarted => {
            return Ok(not_started_lines());
        }
        GateCheckAnswers::Started {
            gate,
            unit,
            commit,
            worktree: _worktree,
            checks,
            end,
            answers: answer_map,
        } => (gate, unit, commit, checks, end, answer_map),
    };
    let has_missing_answer: bool = answer_map.len() < checks.len();
    // What: `is_running` is asked only when an answer is missing and the run reports itself running.
    // Why:  an ended run needs no manager query, while a failed query must be refused.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const running = hasMissingAnswer && answers.end.kind === 'running' && await unitStillRunning(answers.unit);
    // ```
    let is_running: bool = match &end {
        AnswersEnd::Running => {
            if has_missing_answer {
                unit_still_running(unit.as_str())?
            } else {
                false
            }
        }
        AnswersEnd::Ended {
            status: _status,
        } => false,
    };
    let mut lines: Vec<String> = vec![format!(
        "the TypeScript checks started beside {}, run as {} on {}:",
        gate, unit, commit
    )];
    for check in &checks {
        match answer_map.get(check.task.as_str()) {
            None => {
                lines.push(missing_line_of(
                    check.task.as_str(),
                    unit.as_str(),
                    is_running,
                    &end,
                ));
            }
            Some(answer) => {
                let status_word: &str = if answer.passed { "passed" } else { "failed" };
                lines.push(format!("{}: {}", check.task, status_word));
                if !answer.passed {
                    for line in &answer.lines {
                        lines.push(line.clone());
                    }
                }
            }
        }
    }
    let mut every_check_passed: bool = !checks.is_empty();
    for check in &checks {
        match answer_map.get(check.task.as_str()) {
            Some(answer) => {
                if !answer.passed {
                    every_check_passed = false;
                }
            }
            None => {
                every_check_passed = false;
            }
        }
    }
    return Ok(CheckVerdictLines {
        lines,
        every_check_passed,
    });
}
