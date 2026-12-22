//! Naming rules for one gate's answer folder,
//! unit,
//! file names and check labels.
//!
//! The folder is derived from the gate's own log path and never looked up by recency,
//! so answers another gate wrote are never read as this gate's.

/// Import `BTreeMap` to count label uses.
///
/// What:
///     `BTreeMap` is an ordered map;
///     its `HashMap` sibling would not order keys
///     and is not needed because labels are few.
/// Why:
///     each repeated label gets its position appended,
///     which needs one count per base label.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// new Map<string, number>()
/// ```
use std::collections::BTreeMap;

/// Import the named-check record this module builds.
///
/// What:
///     `NamedCheck` pairs a task with its unique label.
/// Why:
///     `named_checks` returns one entry per task in input order.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import type { NamedCheck } from './native-check-answers.ts';
/// ```
use crate::gate_verdict_check_answer_types::NamedCheck;
/// Import the shared suffix and file-name constants.
///
/// What:
///     `ANSWERS_DIRECTORY_SUFFIX`,
///     `STARTED_ANSWER_FILE_NAME` and `ENDED_ANSWER_FILE_NAME` are the spellings the fixture freezes.
/// Why:
///     the writer and reader derive the same paths from these constants.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { answersDirectorySuffix, startedAnswerFileName, endedAnswerFileName } from './native-check-answers.ts';
/// ```
use crate::gate_verdict_constants::ANSWERS_DIRECTORY_SUFFIX;
/// Import the ended-record file name constant.
///
/// What:
///     `ENDED_ANSWER_FILE_NAME` is the shared ended-record spelling.
/// Why:
///     the reader and writer look up the same file beside a gate log.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { endedAnswerFileName } from './native-check-answers.ts';
/// ```
use crate::gate_verdict_constants::ENDED_ANSWER_FILE_NAME;
/// Import the started-record file name constant.
///
/// What:
///     `STARTED_ANSWER_FILE_NAME` is the shared started-record spelling.
/// Why:
///     the reader and writer look up the same file beside a gate log.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { startedAnswerFileName } from './native-check-answers.ts';
/// ```
use crate::gate_verdict_constants::STARTED_ANSWER_FILE_NAME;
/// Import the refusal type for a task with no label characters.
///
/// What:
///     `NativeGateError` is the gate command's refusal error.
/// Why:
///     a task name that produces an empty label is refused with a sentence.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { NativeGateError } from './native-gate-error.ts';
/// ```
use crate::gate_verdict_error::NativeGateError;

/// What a gate's log file ends with.
///
/// What:
///     `GATE_LOG_SUFFIX` is the borrowed static `.log` suffix.
/// Why:
///     the answers folder replaces it and the checks log adds it back.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const gateLogSuffix = '.log';
/// ```
const GATE_LOG_SUFFIX: &str = ".log";

/// Longest label a scope name or answer file name carries.
///
/// What:
///     `LABEL_LIMIT` is a `usize` count of label characters;
///     its siblings `u32`
///     or `u64` would be cast when truncating a string by character count.
/// Why:
///     two long task names of one package stay apart by their own words rather
///     than by a counter.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const labelLimit = 48;
/// ```
const LABEL_LIMIT: usize = 48;

/// Tells whether one lowered character is a label character.
///
/// What:
///     accepts ASCII lowercase letters and ASCII digits only;
///     a `char` sibling check with `is_alphanumeric` would accept accented letters.
/// Why:
///     unit and file names keep only lowercase letters and digits.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// 'abcdefghijklmnopqrstuvwxyz0123456789'.includes(character)
/// ```
fn is_label_character(character: char) -> bool {
    return character.is_ascii_lowercase() || character.is_ascii_digit();
}

/// Map one task character to its lowercase label character or a separator.
///
/// What:
///     lowercases the character through Unicode and keeps it only when that yields one label character;
///     otherwise returns a hyphen.
/// Why:
///     every other character of a task name becomes a hyphen between words.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const lowered = character.toLowerCase();
/// return labelCharacters.includes(lowered) ? lowered : '-';
/// ```
fn label_character(character: char) -> char {
    let lowered: String = character.to_lowercase().collect();
    if lowered.len() == 1 {
        let lowered_character: char = lowered.chars().next().unwrap_or('-');
        if is_label_character(lowered_character) {
            return lowered_character;
        }
    }
    return '-';
}

/// The label one task's scope and answer file carry.
///
/// What:
///     lowercases the task,
///     maps every other character to a hyphen,
///     collapses runs of hyphens,
///     trims trailing hyphens,
///     cuts to 48 characters,
///     and refuses an empty result naming the task.
/// Why:
///     the label names the answer file and the scope a check runs in.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// scopeLabelOfTask({ task });
/// ```
pub fn scope_label_of_task(task: &str) -> Result<String, NativeGateError> {
    let mut characters: Vec<char> = Vec::new();
    for character in task.chars() {
        let written: char = label_character(character);
        if written == '-' && (characters.is_empty() || characters.last() == Some(&'-')) {
            continue;
        }
        characters.push(written);
    }
    while characters.last() == Some(&'-') {
        characters.pop();
    }
    let label: String = characters.into_iter().take(LABEL_LIMIT).collect();
    if label.is_empty() {
        return Err(NativeGateError::new(format!(
            "the task \"{}\" holds nothing a scope name can be made of, so the check cannot be named.",
            task
        )));
    }
    return Ok(label);
}

/// Pair every task with the unique label its answer file carries.
///
/// What:
///     computes each task's base label and appends `-2`,
///     `-3` and so on to repeats,
///     keeping input order.
/// Why:
///     two tasks that share a label would otherwise write one answer file and
///     the second answer would replace the first.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// namedChecks({ tasks });
/// ```
pub fn named_checks(tasks: &[String]) -> Result<Vec<NamedCheck>, NativeGateError> {
    let mut used: BTreeMap<String, usize> = BTreeMap::new();
    let mut checks: Vec<NamedCheck> = Vec::new();
    for task in tasks {
        let base_label: String = scope_label_of_task(task)?;
        let count: usize = used.get(&base_label).copied().unwrap_or(0) + 1;
        used.insert(base_label.clone(), count);
        let unique_label: String = if count == 1 {
            base_label
        } else {
            format!("{}-{}", base_label, count)
        };
        checks.push(NamedCheck {
            task: task.clone(),
            label: unique_label,
        });
    }
    return Ok(checks);
}

/// The gate log's path without the `.log` suffix.
///
/// What:
///     strips one trailing `.log` when present and lends the rest.
/// Why:
///     the answers folder and checks log replace that suffix.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// logPath.endsWith('.log') ? logPath.slice(0, -'.log'.length) : logPath
/// ```
fn without_log_suffix(log_path: &str) -> &str {
    return log_path.strip_suffix(GATE_LOG_SUFFIX).unwrap_or(log_path);
}

/// The folder one gate's checks leave their answers in.
///
/// What:
///     appends `-ts-checks` to the log path without `.log`.
/// Why:
///     the folder carries the gate unit and commit in its own name.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// answersDirectoryOf({ logPath });
/// ```
pub fn answers_directory_of(log_path: &str) -> String {
    return format!(
        "{}{}",
        without_log_suffix(log_path),
        ANSWERS_DIRECTORY_SUFFIX
    );
}

/// The log the run of one gate's checks writes beside the gate's own log.
///
/// What:
///     appends `.log` to the answers folder path.
/// Why:
///     the checks' own log sits beside the gate log it belongs to.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// checksLogPathOf({ logPath });
/// ```
pub fn checks_log_path_of(log_path: &str) -> String {
    return format!("{}{}", answers_directory_of(log_path), GATE_LOG_SUFFIX);
}

/// The unit one gate's checks run as.
///
/// What:
///     appends `-ts-checks` to the gate unit name without `.service`.
/// Why:
///     the systemd unit name is what the verdict asks about when an answer is missing.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// checksUnitNameOf({ gateUnit });
/// ```
pub fn checks_unit_name_of(gate_unit: &str) -> String {
    return format!("{}{}", gate_unit, ANSWERS_DIRECTORY_SUFFIX);
}

/// The file one check's answer lies in.
///
/// What:
///     appends `.json` to the check's label.
/// Why:
///     the reader looks the answer up by the label the start record carries.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// answerFileNameOf({ label });
/// ```
pub fn answer_file_name_of(label: &str) -> String {
    return format!("{}.json", label);
}

/// The record name that says a gate's checks were started.
///
/// What:
///     returns the shared started-record file name.
/// Why:
///     reader and writer both name it without duplicating the literal.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// startedAnswerFileName
/// ```
pub fn started_answer_file_name() -> &'static str {
    return STARTED_ANSWER_FILE_NAME;
}

/// The record name that says how a gate's checks ended.
///
/// What:
///     returns the shared ended-record file name.
/// Why:
///     reader and writer both name it without duplicating the literal.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// endedAnswerFileName
/// ```
pub fn ended_answer_file_name() -> &'static str {
    return ENDED_ANSWER_FILE_NAME;
}
