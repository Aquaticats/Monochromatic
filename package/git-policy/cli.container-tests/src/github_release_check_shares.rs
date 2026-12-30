//! What:
//!  The last check over the GitHub release check's gate shares and the one gate log it makes.
//! Why:
//!  A missing share,
//!  a missing or red stage,
//!  an unlisted test and a red test all make the verdict red,
//!  and the merged log names every red test.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // const checked = checkGateShares(shareCount, sharesDir);
//! ```

/// Import the marker the merged log ends with.
use crate::gate_verdict_constants::GATE_EXIT_STATUS_MARKER;
/// Import the gate verdict reader that checks controls,
/// shadow,
/// shells and btrfs skips.
use crate::github_release_check_verdict::gate_final_status_of;
/// Import the stamped-line reader.
use crate::rented_options_log_lines::timed_lines_of;
/// Import the list reader that a share's list file is checked with.
use crate::suite_test_list::read_suite_test_list;
/// Import the ordered set and map used to compare the union with the list.
use std::collections::{
    BTreeMap,
    BTreeSet,
};
/// Import the path type.
use std::path::Path;

/// Prefix of each share's downloaded artifact folder.
pub const GATE_SHARE_ARTIFACT_PREFIX: &str = "gate-share-";
/// Name of the gate log file in a share artifact.
pub const GATE_LOG_FILE_NAME: &str = "rented-gate.log";
/// Name of the full test list file in a share artifact.
pub const GATE_TEST_LIST_FILE_NAME: &str = "rented-gate-test-list.txt";
/// Every stage a share's gate log must report with status zero.
const REQUIRED_GATE_STAGES: &[&str] = &[
    "base image",
    "compile",
    "pid-namespace controls",
    "suite",
    "clippy",
];

/// The answer of checking every share.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ShareGateCheck {
    /// Zero when every share is present,
    /// green and covers the list.
    pub status: i32,
    /// The one gate log the verdict job reads.
    pub log_text: String,
    /// Every fault found,
    /// in share order.
    pub problems: Vec<String>,
}

/// Whether one status word is a nextest result row tag.
fn is_result_status(status: &str) -> bool {
    if matches!(
        status,
        "PASS" | "FAIL" | "SKIP" | "UNRUN" | "LEAK" | "TIMEOUT"
    ) {
        return true;
    }
    return status.starts_with("SIG")
        && status.len() > 3
        && status[3..].chars().all(|character| {
            return character.is_ascii_uppercase()
                || character.is_ascii_digit()
                || character == '_';
        });
}

/// Parse one nextest result row into its status word and test name.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function nextestResultRowOf(line: string): { status: string; name: string } | undefined
/// ```
fn nextest_result_row_of(line: &str) -> Option<(String, String)> {
    let trimmed: &str = line.trim_start();
    let bracket_at: usize = trimmed.find(" [")?;
    let status: &str = &trimmed[..bracket_at];
    if !is_result_status(status) {
        return None;
    }
    let after_open: &str = &trimmed[bracket_at + 2..];
    let close: usize = after_open.find(']')?;
    let mut after: &str = &after_open[close + 1..];
    if !after.starts_with(' ') {
        return None;
    }
    after = &after[1..];
    if after.starts_with('(') {
        let progress_end: usize = after.find(')')?;
        after = &after[progress_end + 1..];
        if !after.starts_with(' ') {
            return None;
        }
        after = &after[1..];
    }
    if after.contains('\r') {
        return None;
    }
    let mut parts = after.splitn(2, ' ');
    let suite: &str = parts.next()?;
    let name: &str = parts.next()?.trim();
    if suite.is_empty() || name.is_empty() {
        return None;
    }
    return Some((status.to_string(), name.to_string()));
}

/// Add one line to the merged log only once.
fn push_once(
    lines: &mut Vec<String>,
    seen: &mut BTreeSet<String>,
    line: &str,
) {
    let owned: String = line.trim_end().to_string();
    if seen.insert(owned.clone()) {
        lines.push(owned);
    }
}

/// Check every share's log and list and build the merged gate log.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function checkGateShares(shareCount: number, sharesDir: string): ShareGateCheck
/// ```
pub fn check_gate_shares(
    share_count: usize,
    shares_dir: &str,
) -> ShareGateCheck {
    let mut problems: Vec<String> = Vec::new();
    let mut logs: Vec<Option<String>> = vec![None; share_count];
    let mut lists: Vec<Option<Vec<String>>> = vec![None; share_count];
    for slot in 0..share_count {
        let index: usize = slot + 1;
        let folder: std::path::PathBuf =
            Path::new(shares_dir).join(format!("{GATE_SHARE_ARTIFACT_PREFIX}{index}"));
        let log_path: std::path::PathBuf = folder.join(GATE_LOG_FILE_NAME);
        match std::fs::read_to_string(log_path.as_path()) {
            Ok(text) => logs[slot] = Some(text),
            Err(error) => problems.push(format!(
                "share {index}: missing gate log {}: {error}",
                log_path.display()
            )),
        }
        let list_path: std::path::PathBuf = folder.join(GATE_TEST_LIST_FILE_NAME);
        let list_path_text: String = list_path.to_string_lossy().into_owned();
        match read_suite_test_list(list_path_text.as_str()) {
            Ok(names) => lists[slot] = Some(names),
            Err(error) => problems.push(format!("share {index}: test list is red: {error}")),
        }
    }
    let mut expected: Option<(usize, Vec<String>)> = None;
    for (slot, list) in lists.iter().enumerate() {
        let Some(names) = list.as_ref() else {
            continue;
        };
        if let Some((first, base)) = expected.as_ref() {
            if base != names {
                problems.push(format!(
                    "share {}: test list differs from share {first} and is red",
                    slot + 1
                ));
            }
        } else {
            expected = Some((slot + 1, names.clone()));
        }
    }
    let expected_names: Vec<String> = expected
        .as_ref()
        .map(|(_, names)| return names.clone())
        .unwrap_or_default();
    let expected_set: BTreeSet<&str> = expected_names.iter().map(String::as_str).collect();
    let mut ran_by: BTreeMap<String, Vec<usize>> = BTreeMap::new();
    let mut merged_lines: Vec<String> = Vec::new();
    let mut merged_seen: BTreeSet<String> = BTreeSet::new();
    let mut failed_lines: Vec<String> = Vec::new();
    let mut failed_seen: BTreeSet<String> = BTreeSet::new();
    for (slot, stored_log) in logs.iter().enumerate() {
        let index: usize = slot + 1;
        let Some(log) = stored_log.as_ref() else {
            continue;
        };
        let mut raw_status: Option<i32> = None;
        for line in log.lines() {
            if let Some(rest) = line.trim().strip_prefix(GATE_EXIT_STATUS_MARKER) {
                raw_status = rest.trim().parse::<i32>().ok();
            }
        }
        match raw_status {
            None => problems.push(format!(
                "share {index}: missing {GATE_EXIT_STATUS_MARKER} line"
            )),
            Some(status) => {
                if gate_final_status_of(log.as_str(), status) != 0 {
                    problems.push(format!(
                        "share {index}: gate verdict is not green (gate-exit-status {status})"
                    ));
                }
            }
        }
        let timed = timed_lines_of(log.as_str());
        let texts: Vec<&str> = timed.iter().map(|line| return line.text.as_str()).collect();
        for stage in REQUIRED_GATE_STAGES {
            let prefix: String = format!("stage {stage}: ");
            let found: Option<&&str> = texts
                .iter()
                .rev()
                .find(|text| return text.starts_with(prefix.as_str()));
            match found {
                None => problems.push(format!("share {index}: missing stage {stage}")),
                Some(text) => {
                    if !text.ends_with("status 0") {
                        problems.push(format!(
                            "share {index}: stage {stage} is not status 0: {text}"
                        ));
                    }
                }
            }
        }
        for text in &texts {
            if text.starts_with("stage ") || text.contains("Summary [") {
                push_once(&mut merged_lines, &mut merged_seen, text);
            }
        }
        let mut share_failed: BTreeSet<String> = BTreeSet::new();
        for text in &texts {
            let Some((status, name)) = nextest_result_row_of(text) else {
                continue;
            };
            ran_by.entry(name.clone()).or_default().push(index);
            if status != "PASS" {
                share_failed.insert(name.clone());
                let key: String = format!("{status} {name}");
                let owned: String = text.trim_end().to_string();
                if failed_seen.insert(key) {
                    failed_lines.push(owned);
                }
            }
            if !expected_set.contains(name.as_str()) {
                problems.push(format!("share {index}: not in the test list: {name}"));
            }
        }
        for name in &share_failed {
            problems.push(format!("share {index}: failed test {name}"));
        }
    }
    for name in &expected_names {
        match ran_by.get(name) {
            None => problems.push(format!("never ran: {name}")),
            Some(shares) => {
                if shares.len() > 1 {
                    problems.push(format!(
                        "ran in more than one share: {name} (shares {shares:?})"
                    ));
                }
            }
        }
    }
    let status: i32 = if problems.is_empty() { 0 } else { 1 };
    let mut log_text: String = String::new();
    for line in merged_lines {
        log_text.push_str(line.as_str());
        log_text.push('\n');
    }
    for problem in &problems {
        log_text.push_str(format!("error {problem}\n").as_str());
    }
    for line in failed_lines {
        log_text.push_str(line.as_str());
        log_text.push('\n');
    }
    log_text.push_str(
        format!(
            "    Summary [combined] {} tests listed, {} tests seen, {} problems\n",
            expected_names.len(),
            ran_by.len(),
            problems.len()
        )
        .as_str(),
    );
    log_text.push_str(format!("{GATE_EXIT_STATUS_MARKER}{status}\n").as_str());
    return ShareGateCheck {
        status,
        log_text,
        problems,
    };
}

/// Check the shares,
/// print the faults and write the merged gate log.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function writeCheckedShares(shareCount: number, sharesDir: string, gateLogPath: string): number
/// ```
pub fn write_checked_shares(
    share_count: usize,
    shares_dir: &str,
    gate_log_path: &str,
) -> i32 {
    let checked: ShareGateCheck = check_gate_shares(share_count, shares_dir);
    for problem in &checked.problems {
        println!("error {problem}");
    }
    if let Some(parent) = Path::new(gate_log_path).parent()
        && let Err(error) = std::fs::create_dir_all(parent)
    {
        eprintln!("the gate log folder could not be made: {error}");
        return 1;
    }
    if let Err(error) = std::fs::write(gate_log_path, checked.log_text.as_str()) {
        eprintln!("the merged gate log {gate_log_path} could not be written: {error}");
        return 1;
    }
    return checked.status;
}
