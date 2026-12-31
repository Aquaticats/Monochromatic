//! What one rented gate's call answers:
//! the whole gate's status and one line
//! for each of the checks,
//! read from the checks' own log marks.

/// Import the shortener that names a check's mark,
/// so the reader and the script that writes the mark spell it the same.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { checkSourceNameOf } from './remote_prepare_gate_script_words.ts';
/// ```
use crate::remote_prepare_gate_script_words::check_source_name_of;
/// Import the check mark constants and the task names the check lines are read from.
use crate::remote_verdict_script_constants::{
    CHECK_END_MARK,
    RENTED_GATE_CHECK_TASKS,
};
/// Import the JavaScript-compatible number printer and trimmer for the printed check lines.
use crate::rented_options_javascript_text::javascript_number_to_string;
/// Import the timed line reader that keeps each log line's time beside its text.
use crate::rented_options_log_lines::timed_lines_of;
/// Import the trim of both ends as JavaScript does it.
use monochromatic_javascript_text::trim_javascript as trim_javascript_whitespace;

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
            line: format!("check {name}: left no answer in the checks' log{NOT_GREEN_SUFFIX}"),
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

/// The name of the answer that sums up the checks which run the package's tests and format check.
///
/// What:
///  `&str` borrows text built into the program
///  (not `String`,
///  which would allocate it on each call).
/// Why:
///  the release step reads a `check test.unit:` line,
///  and `test.unit` is no longer one check of its own.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const TEST_UNIT_NAME = 'test.unit';
/// ```
const TEST_UNIT_NAME: &str = "test.unit";

/// The suffix of every check that is no part of `test.unit`.
///
/// What:
///  `&str` borrows the target suffix shared by the wrapper and its sidecar type checks;
///  `String` would allocate it on every call.
/// Why:
///  the wrapper and its sidecars each run a check named `lint.types`,
///  and none of them belongs to `test.unit`.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const typeCheckSuffix = ':lint.types';
/// ```
const TYPE_CHECK_TASK_SUFFIX: &str = ":lint.types";

/// The last status a check's mark carries.
///
/// What:
///  `&[CheckMark]` borrows the list (a `Vec` would hand it over);
///  `Option<&str>` is the borrowed status word or `None`,
///  TS's `string | undefined`;
///  `<'a>` says the answer is borrowed from `marks` and not from `name`.
/// Why:
///  a check that ran twice answers with its last run.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function lastStatusOf(marks: CheckMark[], name: string): string | undefined {
///   return marks.findLast((mark) => mark.name === name)?.status;
/// }
/// ```
fn last_status_of<'a>(
    marks: &'a [CheckMark],
    name: &str,
) -> Option<&'a str> {
    // What:     `.iter().rev()` walks the borrowed list from its end.
    // Why:      the first match from the end is the last mark.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // for (const mark of [...marks].reverse()) { if (mark.name === name) return mark.status; }
    // ```
    for mark in marks.iter().rev() {
        if mark.name == name {
            // What:     `.as_deref()` lends the owned `Option<String>` as `Option<&str>`.
            // Why:      the caller only reads the word.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // return mark.status;
            // ```
            return mark.status.as_deref();
        }
    }
    // What:     `None` is `undefined`.
    // Why:      no mark means the check left no answer.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return undefined;
    // ```
    return None;
}

/// Every check's answer as the call prints it:
/// `test.unit` first,
/// then each check in the order the script starts them.
/// `test.unit` carries the first status among its checks that is not zero,
/// and no answer while none is red and one left no mark.
pub fn checks_answer_lines_of(
    checks_text: &str,
    checks_deadline_seconds: f64,
) -> ChecksAnswerLines {
    let marks: Vec<CheckMark> = check_marks_of(checks_text);
    let mut lines: Vec<String> = Vec::new();
    let mut every_check_passed: bool = true;
    // What:     `Some("0")` wraps the word as "present"; `None` would be "no answer".
    //           `let mut` lets the loop replace it.
    // Why:      `test.unit` starts as passed and each of its checks may take that away.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // let testUnitStatus: string | undefined = '0';
    // ```
    let mut test_unit_status: Option<&str> = Some("0");
    // What:     `for &task in …` takes each borrowed name out of the list of borrowed names.
    // Why:      every check gets a line, also one that left no mark.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // for (const task of RENTED_GATE_CHECK_TASKS) {
    // ```
    for &task in RENTED_GATE_CHECK_TASKS {
        let name: String = check_source_name_of(task);
        let last_status: Option<&str> = last_status_of(&marks, &name);
        // A red status stays once taken; a missing one gives way to a red one.
        if !task.ends_with(TYPE_CHECK_TASK_SUFFIX) && matches!(test_unit_status, None | Some("0")) {
            // What:     `matches!` asks whether a value has one of the listed shapes; `|` is "or".
            // Why:      a passing part must not turn a missing answer back into a passed one.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // if (lastStatus !== '0') testUnitStatus = lastStatus;
            // ```
            if !matches!(last_status, Some("0")) {
                test_unit_status = last_status;
            }
        }
        let answer: AnswerLine = answer_line_of(&name, last_status, checks_deadline_seconds);
        if !answer.passed {
            every_check_passed = false;
        }
        lines.push(answer.line);
    }
    // What:     `.insert(0, …)` is `unshift`.
    // Why:      `test.unit` is printed first, where it always was.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // lines.unshift(answerLineOf(TEST_UNIT_NAME, testUnitStatus, deadline).line);
    // ```
    lines.insert(
        0,
        answer_line_of(TEST_UNIT_NAME, test_unit_status, checks_deadline_seconds).line,
    );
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

/// What:
///  `gate_verdict_with_podman_shadow_of` returns the status of a gate whose record must carry the podman shadow proof.
/// Why:
///  a container stage that ran without the proof cannot read green.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function gateVerdictWithPodmanShadowOf({ gateRunStatus, controlsRan, checksPassed, unacknowledgedBtrfsNotRunControls, podmanShadowAccepted }) {
///   if (!podmanShadowAccepted) return 1;
///   return gateVerdictWithBtrfsNotRunOf({ gateRunStatus, controlsRan, checksPassed, unacknowledgedBtrfsNotRunControls });
/// }
/// ```
pub fn gate_verdict_with_podman_shadow_of(
    gate_run_status: i32,
    controls_ran: bool,
    checks_passed: bool,
    unacknowledged_btrfs_not_run_controls: usize,
    podman_shadow_accepted: bool,
) -> i32 {
    if !podman_shadow_accepted {
        return 1;
    }
    return gate_verdict_with_btrfs_not_run_of(
        gate_run_status,
        controls_ran,
        checks_passed,
        unacknowledged_btrfs_not_run_controls,
    );
}

/// The status of a gate whose record must name every shell it asks with a version.
pub fn gate_verdict_with_shells_of(
    gate_run_status: i32,
    controls_ran: bool,
    checks_passed: bool,
    unacknowledged_btrfs_not_run_controls: usize,
    podman_shadow_accepted: bool,
    shells_accepted: bool,
) -> i32 {
    if !shells_accepted {
        return 1;
    }
    return gate_verdict_with_podman_shadow_of(
        gate_run_status,
        controls_ran,
        checks_passed,
        unacknowledged_btrfs_not_run_controls,
        podman_shadow_accepted,
    );
}
