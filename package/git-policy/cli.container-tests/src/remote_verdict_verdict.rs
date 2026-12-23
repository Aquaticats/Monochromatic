//! What one rented gate's call answers:
//! the whole gate's status and one line
//! for each of the checks,
//! read from the checks' own log marks.

/// Import the check mark constants and the task names the check lines are read from.
use crate::remote_verdict_script_constants::{
    CHECK_END_MARK,
    CHECK_TASK_PACKAGE_PREFIX,
    RENTED_GATE_CHECK_TASKS,
};
/// Import the JavaScript-compatible number printer and trimmer for the printed check lines.
use crate::rented_options_javascript_text::{
    javascript_number_to_string,
    trim_javascript_whitespace,
};
/// Import the timed line reader that keeps each log line's time beside its text.
use crate::rented_options_log_lines::timed_lines_of;

/// One check's answer as its mark spells it.
#[derive(Debug, Clone, PartialEq, Eq)]
struct CheckMark {
    /// The check's name with its package prefix removed.
    name: String,
    /// The status word the check wrote after its end mark,
    /// absent when the mark carried none.
    status: Option<String>,
}

/// One check's printed line and whether the gate counts it as passed.
#[derive(Debug, Clone, PartialEq, Eq)]
struct AnswerLine {
    /// The line the gate prints for this check,
    /// ending in the red suffix when it did not pass.
    line: String,
    /// Whether the gate counts this check as passed,
    /// which is true only for status zero.
    passed: bool,
}

/// The status `timeout` gives a command it stopped at its own bound.
const STATUS_OF_A_COMMAND_TIMEOUT_STOPPED: &str = "124";

/// The sentence every red check line ends with.
const NOT_GREEN_SUFFIX: &str = ", so this gate is not green";

/// Whether a word holds at least one ASCII decimal digit and nothing else.
fn is_status_word(word: &str) -> bool {
    if word.is_empty() {
        return false;
    }
    for character in word.chars() {
        if !character.is_ascii_digit() {
            return false;
        }
    }
    return true;
}

/// The name one check's mark carries:
/// the task without its package prefix.
fn check_source_name_of(task: &str) -> String {
    return task.replace(CHECK_TASK_PACKAGE_PREFIX, "");
}

/// Every answer one run's checks left,
/// in machine order.
fn check_marks_of(checks_text: &str) -> Vec<CheckMark> {
    let mut marks: Vec<CheckMark> = Vec::new();
    for line in timed_lines_of(checks_text) {
        if !line.text.contains(CHECK_END_MARK) {
            continue;
        }
        let Some(mark_at) = line.text.find(CHECK_END_MARK) else {
            continue;
        };
        let after_mark: &str = &line.text[mark_at + CHECK_END_MARK.len()..];
        let trimmed: &str = trim_javascript_whitespace(after_mark);
        let words: Vec<&str> = trimmed.split(' ').collect();
        let name: String = words.first().copied().unwrap_or("").to_string();
        // What: `status` copies the optional second word into an owned string through a function path.
        // Why:
        //  a status word is kept with the mark, and no closure is needed for the copy.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const status = words.length > 1 ? words[1] : undefined;
        // ```
        let status: Option<String> = words.get(1).copied().map(str::to_string);
        if name.is_empty() {
            continue;
        }
        marks.push(CheckMark {
            name,
            status,
        });
    }
    return marks;
}

/// One check's line and pass answer.
fn answer_line_of(
    name: &str,
    status: Option<&str>,
    checks_deadline_seconds: f64,
) -> AnswerLine {
    let Some(status_word) = status else {
        return AnswerLine {
            line: format!(
                "check {name}: left no answer in the checks' log{NOT_GREEN_SUFFIX}"
            ),
            passed: false,
        };
    };
    if !is_status_word(status_word) {
        return AnswerLine {
            line: format!(
                "check {name}: the checks' log names no status for it (\"{status_word}\"){NOT_GREEN_SUFFIX}"
            ),
            passed: false,
        };
    }
    if status_word == "0" {
        return AnswerLine {
            line: format!("check {name}: exit 0"),
            passed: true,
        };
    }
    if status_word == STATUS_OF_A_COMMAND_TIMEOUT_STOPPED {
        return AnswerLine {
            line: format!(
                "check {name}: exit {status_word}, the status timeout gives a check it stopped at its {} s deadline{NOT_GREEN_SUFFIX}",
                javascript_number_to_string(checks_deadline_seconds)
            ),
            passed: false,
        };
    }
    return AnswerLine {
        line: format!("check {name}: exit {status_word}{NOT_GREEN_SUFFIX}"),
        passed: false,
    };
}

/// The answer lines of every check and whether every one passed.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ChecksAnswerLines {
    /// The lines to print,
    /// in script order.
    pub lines: Vec<String>,
    /// Whether every check answered zero.
    pub every_check_passed: bool,
}

/// Every check's answer as the call prints it,
/// in the order the script starts them.
pub fn checks_answer_lines_of(
    checks_text: &str,
    checks_deadline_seconds: f64,
) -> ChecksAnswerLines {
    let marks: Vec<CheckMark> = check_marks_of(checks_text);
    let mut lines: Vec<String> = Vec::new();
    let mut every_check_passed: bool = true;
    for task in RENTED_GATE_CHECK_TASKS {
        let name: String = check_source_name_of(task);
        // What: `last_status` holds the last status written for this check name.
        // Why:
        //  the loop scans the marks backwards without a closure capturing the name.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // let lastStatus = undefined;
        // for (const mark of [...marks].reverse()) { if (mark.name === name) { lastStatus = mark.status; break; } }
        // ```
        let mut last_status: Option<&str> = None;
        for mark in marks.iter().rev() {
            if mark.name == name {
                last_status = mark.status.as_deref();
                break;
            }
        }
        let answer: AnswerLine = answer_line_of(
            name.as_str(),
            last_status,
            checks_deadline_seconds,
        );
        if !answer.passed {
            every_check_passed = false;
        }
        lines.push(answer.line);
    }
    return ChecksAnswerLines {
        lines,
        every_check_passed,
    };
}

/// The status one whole gate's call ends with:
/// zero only when every part passed.
pub fn gate_verdict_of(
    gate_run_status: i32,
    controls_ran: bool,
    checks_passed: bool,
) -> i32 {
    if gate_run_status != 0 {
        return 1;
    }
    if !controls_ran {
        return 1;
    }
    if !checks_passed {
        return 1;
    }
    return 0;
}

/// What:
///  `gate_verdict_with_btrfs_not_run_of` returns the status of a gate whose log may name btrfs controls that did not run.
/// Why:
///  a btrfs control that ended with `BTRFS CONTROL NOT RUN` without being acknowledged makes the gate not green.
///  `usize` matches the count of distinct controls;
///  the sibling `u32` or `u64` would need casts at the reader.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function gateVerdictWithBtrfsNotRunOf({ gateRunStatus, controlsRan, checksPassed, unacknowledgedBtrfsNotRunControls }) {
///   if (unacknowledgedBtrfsNotRunControls > 0) return 1;
///   return gateVerdictOf({ gateRunStatus, controlsRan, checksPassed });
/// }
/// ```
pub fn gate_verdict_with_btrfs_not_run_of(
    gate_run_status: i32,
    controls_ran: bool,
    checks_passed: bool,
    unacknowledged_btrfs_not_run_controls: usize,
) -> i32 {
    if unacknowledged_btrfs_not_run_controls > 0 {
        return 1;
    }
    return gate_verdict_of(gate_run_status, controls_ran, checks_passed);
}
