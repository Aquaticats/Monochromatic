//! Reading a try command's guest log:
//! step status lines,
//! the tests nextest ran,
//! each failed test and its whole panic message.

/// Import the record of the controls that asked for Btrfs,
/// the reader of the guest's line about them and the taking back of their first failure.
use crate::remote_try_controls_that_asked_for_btrfs::{
    AskedForBtrfs,
    btrfs_line_of,
    take_the_reds_that_asked,
};

/// One line of a guest log that records a step and its status.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type StepRecord = { name: string; status: number; detail: string };
/// ```
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct StepRecord {
    /// The step word:
    /// `COMMIT`,
    /// `FMT`,
    /// `FETCH`,
    /// `CLIPPY`,
    /// `TESTS`,
    /// `TYPES` or `END`.
    pub name: String,
    /// The exit status printed after the step word,
    /// or zero when the line carries none.
    pub status: i32,
    /// The remaining words of the line after the status.
    pub detail: String,
}

/// What one guest log says about the run.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type LogReport = { steps: StepRecord[]; reds: string[]; messages: Map<string, string[]>; summary: string; testsRun?: number };
/// ```
#[derive(Clone, Debug, Default, Eq, PartialEq)]
pub struct LogReport {
    /// Every step status line in the order the guest printed it.
    pub steps: Vec<StepRecord>,
    /// Distinct failed test names in appearance order.
    pub reds: Vec<String>,
    /// For each failed test,
    /// its whole panic message as lines.
    pub messages: Vec<(String, Vec<String>)>,
    /// The last nextest `Summary [...]` line,
    /// when the run printed one.
    pub summary: String,
    /// How many tests nextest reported run,
    /// when a summary named a count.
    pub tests_run: Option<u64>,
    /// How many tests the cli.container-tests run reported,
    /// when its summary named a count.
    pub container_tests_run: Option<u64>,
    /// The controls whose first run asked for a btrfs folder and what became of them,
    /// when there were any.
    pub asked_for_btrfs: Option<AskedForBtrfs>,
}

/// Remove terminal colour escapes from one log line.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// line.replaceAll(/\x1b\[[0-9;]*m/gu, '');
/// ```
pub fn strip_ansi(line: &str) -> String {
    let mut output: String = String::new();
    let mut iterator = line.chars().peekable();
    while let Some(character) = iterator.next() {
        if character != '\u{1b}' {
            output.push(character);
            continue;
        }
        let mut lookahead = iterator.clone();
        if lookahead.next() != Some('[') {
            output.push(character);
            continue;
        }
        let mut matched: bool = false;
        loop {
            match lookahead.next() {
                Some(next_character)
                    if next_character.is_ascii_digit() || next_character == ';' => {}
                Some('m') => {
                    matched = true;
                    iterator = lookahead;
                    break;
                }
                _other => break,
            }
        }
        if !matched {
            output.push(character);
        }
    }
    return output;
}

/// Whether a line is a nextest failure line and the test name it names.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const match = /^\s+(FAIL|TIMEOUT|ABORT|LEAK-FAIL|SIG\w+) \[[^\]]*\] .* (\S+)$/.exec(line);
/// ```
fn failure_line_name(line: &str) -> Option<String> {
    if line.is_empty() || !line.starts_with(char::is_whitespace) {
        return None;
    }
    let trimmed: &str = line.trim_start();
    let bracket_at: usize = trimmed.find(" [")?;
    let status: &str = &trimmed[..bracket_at];
    let status_matches: bool = matches!(status, "FAIL" | "TIMEOUT" | "ABORT" | "LEAK-FAIL")
        || (status.starts_with("SIG") && status.len() > 3);
    if !status_matches {
        return None;
    }
    let close: usize = trimmed[bracket_at..].find(']')? + bracket_at;
    let after: &str = trimmed[close + 1..].trim_start();
    let last = after.split_whitespace().last()?;
    return Some(last.to_owned());
}

/// Record a failure name once,
/// in appearance order.
fn add_once(
    names: &mut Vec<String>,
    name: &str,
) {
    if !names.iter().any(|existing| return existing == name) {
        names.push(name.to_owned());
    }
}

/// Record or extend the message of one failed test.
fn add_message_line(
    messages: &mut Vec<(String, Vec<String>)>,
    name: &str,
    line: &str,
) {
    let found: Option<&mut Vec<String>> = messages
        .iter_mut()
        .find(|(existing, _lines)| return existing == name)
        .map(|(existing_name, lines)| {
            return {
                let _ = existing_name;
                lines
            };
        });
    match found {
        Some(lines) => lines.push(line.to_owned()),
        None => {
            messages.push((name.to_owned(), vec![line.to_owned()]));
        }
    }
}

/// Read the test name from a nextest panic line `thread '<name>' (...) panicked at ...`.
fn panic_line_name(line: &str) -> Option<String> {
    let trimmed: &str = line.trim_start();
    if !trimmed.starts_with("thread '") || !trimmed.contains(" panicked at ") {
        return None;
    }
    let start: usize = "thread '".len();
    let end: usize = trimmed[start..].find('\'')? + start;
    return Some(trimmed[start..end].to_owned());
}

/// Parse the summary line's count of tests run,
/// which the runner words in the singular for a single test.
fn tests_run_of(summary: &str) -> Option<u64> {
    let marker_at: usize = summary
        .find(" tests run:")
        .or_else(|| return summary.find(" test run:"))?;
    let before: &str = summary[..marker_at].trim_end();
    let number_word: &str = before.split_whitespace().last()?;
    return number_word.parse::<u64>().ok();
}

/// The status of a step line whose status is missing or no number.
///
/// It is not zero,
/// so a cut or garbled line never counts as a green step.
const UNREADABLE_STATUS: i32 = -1;

/// Parse one step status line,
/// or nothing for ordinary output.
fn step_record_of(line: &str) -> Option<StepRecord> {
    let trimmed: &str = line.trim_start();
    let mut words = trimmed.split_whitespace();
    let name: &str = words.next()?;
    let known: bool = matches!(
        name,
        "COMMIT" | "FMT" | "FETCH" | "CLIPPY" | "TESTS" | "TYPES" | "END"
    );
    if !known {
        return None;
    }
    // What: the commit line names the commit and no status, so its word is kept as the detail.
    // Why:  a hash read as a number would print as a status nobody gave.
    // In TS: `if (name === 'COMMIT') return { name, status: 0, detail: words.join(' ') };`
    if name == "COMMIT" {
        return Some(StepRecord {
            name: name.to_owned(),
            status: 0,
            detail: words.collect::<Vec<&str>>().join(" "),
        });
    }
    let second: Option<&str> = words.next();
    let status: i32 = match second {
        Some(word) => word.parse::<i32>().unwrap_or(UNREADABLE_STATUS),
        None => UNREADABLE_STATUS,
    };
    let detail: String = if second.is_some() {
        words.collect::<Vec<&str>>().join(" ")
    } else {
        String::new()
    };
    return Some(StepRecord {
        name: name.to_owned(),
        status,
        detail,
    });
}

/// Whether a panic message line ends the current test's block.
fn ends_message_block(line: &str) -> bool {
    if line.trim().is_empty() {
        return false;
    }
    if panic_line_name(line).is_some() {
        return true;
    }
    if !line.starts_with(char::is_whitespace) {
        return true;
    }
    let trimmed: &str = line.trim_start();
    return trimmed.starts_with("error: test run failed")
        || trimmed.starts_with("Summary [")
        || trimmed.starts_with("FAIL ")
        || trimmed.starts_with("TIMEOUT ")
        || trimmed.starts_with("SIGKILL ")
        || trimmed.starts_with("ABORT ");
}

/// Parse one whole guest log.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const report = logReportOf(text);
/// ```
pub fn log_report_of(text: &str) -> LogReport {
    let mut report = LogReport::default();
    let mut current_message: Option<String> = None;
    let mut current_tests_detail: Option<String> = None;
    for raw_line in text.split('\n') {
        let cleaned: String = strip_ansi(raw_line);
        let line: &str = cleaned.trim_end_matches('\r');
        if line.starts_with("```") {
            continue;
        }
        if let Some(mut ending) = btrfs_line_of(line) {
            ending.asked = take_the_reds_that_asked(&mut report.reds, &mut report.messages);
            report.asked_for_btrfs = Some(ending);
            current_message = None;
            continue;
        }
        if let Some(record) = step_record_of(line) {
            let is_end: bool = record.name == "END";
            if record.name == "TESTS" {
                current_tests_detail = Some(record.detail.clone());
            }
            report.steps.push(record);
            if is_end {
                current_message = None;
                current_tests_detail = None;
            }
            continue;
        }
        if line.trim_start().starts_with("Summary [") {
            report.summary = line.trim().to_owned();
            let detail: &str = current_tests_detail.as_deref().unwrap_or_default();
            let run: Option<u64> = tests_run_of(report.summary.as_str());
            if detail.ends_with("cli.container-tests") {
                report.container_tests_run = run;
            } else if !detail.ends_with("cli.fuzz") {
                // What: the summary after the guest's line about Btrfs is the second run's.
                // Why:  its count is compared with the controls that asked, and the first run's stays the whole one.
                match report.asked_for_btrfs.as_mut() {
                    Some(asked) => asked.ran_again = run,
                    None => report.tests_run = run,
                }
            }
            current_message = None;
            continue;
        }
        if let Some(name) = failure_line_name(line) {
            add_once(&mut report.reds, name.as_str());
            current_message = None;
            continue;
        }
        if let Some(name) = panic_line_name(line) {
            add_once(&mut report.reds, name.as_str());
            add_message_line(&mut report.messages, name.as_str(), line);
            current_message = Some(name);
            continue;
        }
        if let Some(owner) = current_message.as_deref() {
            if ends_message_block(line) {
                current_message = None;
            } else {
                add_message_line(&mut report.messages, owner, line);
            }
        }
    }
    return report;
}

/// The first lines of one test's message,
/// as the short output prints them.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const head = firstMessageLines(report, name, MESSAGE_LINES_IN_OUTPUT);
/// ```
pub fn first_message_lines(
    report: &LogReport,
    name: &str,
    count: usize,
) -> Vec<String> {
    let Some((_owner, lines)) = report
        .messages
        .iter()
        .find(|(owner, _message_lines)| return owner == name)
    else {
        return Vec::new();
    };
    let mut kept: Vec<String> = Vec::new();
    for line in lines.iter().take(count) {
        kept.push(line.trim().to_owned());
    }
    return kept;
}
