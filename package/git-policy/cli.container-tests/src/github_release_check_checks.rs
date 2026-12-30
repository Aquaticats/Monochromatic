//! What:
//!  The checks split across two GitHub runner jobs and the merge of their logs.
//! Why:
//!  The checks do not wait for each other,
//!  so two machines finish them sooner than one,
//!  and the merge names a missing or red check exactly once.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // const checked = checkChecksParts(partCount, partsDir, expectedCommit);
//! ```

/// Import the list of every recorded check.
use crate::gate_verdict_constants::RECORDED_CHECK_TASKS;
/// Import the check end mark and the short check name.
use crate::remote_prepare_gate_script_words::{
    CHECK_END_MARK,
    check_source_name_of,
};
/// Import the marker a checks log uses to name its commit.
use crate::remote_verdict_checks_machine::CHECKS_COMMIT_MARK;
/// Import the stamped-line reader.
use crate::rented_options_log_lines::timed_lines_of;
/// Import the ordered map that holds each check's marks.
use std::collections::BTreeMap;
/// Import the path type.
use std::path::Path;

/// Prefix of one checks part's downloaded artifact folder.
pub const CHECK_PART_ARTIFACT_PREFIX: &str = "checks-part-";
/// Name of the checks log file in one part artifact.
pub const CHECK_LOG_FILE_NAME: &str = "rented-checks.log";
/// The tasks each checks part runs,
/// balanced by the times of run 52687286660:
/// the three packages of the first two parts compiled beside each other on one machine took 26 minutes,
/// and the last part took 11.
pub const CHECKS_TASK_PARTS: &[&[&str]] = &[
    &["//package/git-policy/cli.container-tests:test"],
    &[
        "//package/git-policy/cli.mutation:test",
        "//package/git-policy/cli.fuzz:lint.types",
    ],
    &[
        "//package/git-policy/cli:format.rust.check",
        "//package/git-policy/cli.e2e:test",
        "//package/git-policy/cli:lint.types",
        "//package/git-policy/cli.bench:lint.types",
    ],
];

/// The tasks one checks part runs.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function checksTasksOfPart(part: number, partCount: number): string[]
/// ```
pub fn checks_tasks_of_part(
    part: usize,
    part_count: usize,
) -> Result<Vec<&'static str>, String> {
    if part_count == 1 && part == 1 {
        return Ok(RECORDED_CHECK_TASKS.to_vec());
    }
    if part_count == CHECKS_TASK_PARTS.len() && part >= 1 && part <= part_count {
        return Ok(CHECKS_TASK_PARTS[part - 1].to_vec());
    }
    return Err(format!(
        "checks part {part} of {part_count} is not known: name a part of {}, or part 1 of 1",
        CHECKS_TASK_PARTS.len()
    ));
}

/// The answer of checking every checks part.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ChecksPartsCheck {
    /// Zero when every part is present and every check answered zero.
    pub status: i32,
    /// The one checks log the verdict job reads.
    pub log_text: String,
    /// Every fault found,
    /// in part order.
    pub problems: Vec<String>,
}

/// The commit a checks log says it checked.
pub fn checks_commit_of(checks_text: &str) -> Option<String> {
    for line in timed_lines_of(checks_text) {
        if let Some((_before, after)) = line.text.split_once(CHECKS_COMMIT_MARK) {
            return Some(after.trim().to_string());
        }
    }
    return None;
}

/// One check's last reported status in a checks log.
pub(crate) fn check_statuses_of(checks_text: &str) -> BTreeMap<String, String> {
    let mut statuses: BTreeMap<String, String> = BTreeMap::new();
    for line in timed_lines_of(checks_text) {
        let Some((name, status)) = check_mark_of(line.text.as_str()) else {
            continue;
        };
        statuses.insert(name, status);
    }
    return statuses;
}

/// The check name and status one stamped line carries after the end mark.
fn check_mark_of(line_text: &str) -> Option<(String, String)> {
    let at: usize = line_text.find(CHECK_END_MARK)?;
    let after: &str = &line_text[at + CHECK_END_MARK.len()..];
    let mut words = after.trim().split(' ');
    let name: &str = words.next()?;
    if name.is_empty() {
        return None;
    }
    let status: String = words.next().unwrap_or("").to_string();
    return Some((name.to_string(), status));
}

/// Check every checks part and merge their logs into one.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function checkChecksParts(partCount: number, partsDir: string, expectedCommit: string): ChecksPartsCheck
/// ```
pub fn check_checks_parts(
    part_count: usize,
    parts_dir: &str,
    expected_commit: &str,
) -> ChecksPartsCheck {
    let mut problems: Vec<String> = Vec::new();
    let mut logs: Vec<Option<String>> = Vec::new();
    for slot in 0..part_count {
        let index: usize = slot + 1;
        let path: std::path::PathBuf = Path::new(parts_dir)
            .join(format!("{CHECK_PART_ARTIFACT_PREFIX}{index}"))
            .join(CHECK_LOG_FILE_NAME);
        match std::fs::read_to_string(path.as_path()) {
            Ok(text) => logs.push(Some(text)),
            Err(error) => {
                problems.push(format!(
                    "checks part {index}: missing checks log {}: {error}",
                    path.display()
                ));
                logs.push(None);
            }
        }
    }
    let mut marks: BTreeMap<String, Vec<(usize, String)>> = BTreeMap::new();
    let mut log_text: String = String::new();
    for (slot, stored_log) in logs.iter().enumerate() {
        let index: usize = slot + 1;
        let Some(log) = stored_log.as_ref() else {
            continue;
        };
        match checks_commit_of(log.as_str()) {
            Some(found) if found == expected_commit => {}
            Some(found) => problems.push(format!(
                "checks part {index}: checked commit {found}, not {expected_commit}"
            )),
            None => problems.push(format!(
                "checks part {index}: missing {CHECKS_COMMIT_MARK} line"
            )),
        }
        for line in log.lines() {
            if let Some((name, status)) = check_mark_of(line) {
                marks.entry(name).or_default().push((index, status));
            }
        }
        log_text.push_str(log);
        if !log_text.ends_with('\n') {
            log_text.push('\n');
        }
    }
    for &task in RECORDED_CHECK_TASKS {
        let name: String = check_source_name_of(task);
        match marks.get(name.as_str()) {
            None => problems.push(format!("check {name}: left no answer in the checks' log")),
            Some(found) if found.len() > 1 => {
                let mut parts: Vec<String> = Vec::new();
                for (index, _status) in found {
                    parts.push(index.to_string());
                }
                problems.push(format!(
                    "check {name}: answered more than once (parts {})",
                    parts.join(", ")
                ));
            }
            Some(found) => {
                let (index, status) = &found[0];
                if status != "0" {
                    problems.push(format!(
                        "check {name}: exited {status} in checks part {index}"
                    ));
                }
            }
        }
    }
    for problem in &problems {
        log_text.push_str(format!("error {problem}\n").as_str());
    }
    let status: i32 = if problems.is_empty() { 0 } else { 1 };
    return ChecksPartsCheck {
        status,
        log_text,
        problems,
    };
}

/// Check the parts,
/// print the faults and write the merged checks log.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function writeMergedChecks(partCount: number, partsDir: string, expectedCommit: string, checksLogPath: string): number
/// ```
pub fn write_merged_checks(
    part_count: usize,
    parts_dir: &str,
    expected_commit: &str,
    checks_log_path: &str,
) -> i32 {
    let checked: ChecksPartsCheck = check_checks_parts(part_count, parts_dir, expected_commit);
    for problem in &checked.problems {
        println!("error {problem}");
    }
    if let Some(parent) = Path::new(checks_log_path).parent()
        && let Err(error) = std::fs::create_dir_all(parent)
    {
        eprintln!("the checks log folder could not be made: {error}");
        return 1;
    }
    if let Err(error) = std::fs::write(checks_log_path, checked.log_text.as_str()) {
        eprintln!("the merged checks log {checks_log_path} could not be written: {error}");
        return 1;
    }
    return checked.status;
}
