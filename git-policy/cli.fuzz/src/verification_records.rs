//! The production readers consume bytes from Git,
//! the suite and command logs.
//! A format failure may reject that input.
//! It must not merge separate records,
//! turn invalid evidence into a matching control or change a replay on the return trip.

use git_policy_cli_container_tests::gate_proof::parse_gate_record;
use git_policy_cli_e2e::commit_shape_log_parser::{
    COMMIT_RECORD_SEPARATOR,
    parse_commit_shape_log,
};
use git_policy_cli_e2e::commit_shape_trace::serialize_commit_shape_trace;
use git_policy_cli_e2e::commit_shape_trace_reader::parse_commit_shape_trace;
use git_policy_cli_e2e::concurrent_report_jsonl_events::extract_policy_events;
use git_policy_cli_mutation::planted_evidence_proof::record_is_of_controls;
use git_policy_cli_mutation::planted_evidence_record::ControlsKey;

/// Empty records do not create commits.
/// A separator must end the current path or count list.
pub fn check_commit_shape_log(bytes: &[u8]) {
    let input = String::from_utf8_lossy(bytes);
    let Ok(commits) = parse_commit_shape_log(&input) else {
        return;
    };
    let records = input
        .split(COMMIT_RECORD_SEPARATOR)
        .filter(|s| return !s.is_empty());
    assert_eq!(commits.len(), records.count());
    let terminated = format!("{input}{COMMIT_RECORD_SEPARATOR}");
    assert_eq!(
        parse_commit_shape_log(&terminated).expect("trailing separator"),
        commits
    );
    for commit in commits {
        for change in commit.changes {
            assert!(!change.path.contains(['\0', COMMIT_RECORD_SEPARATOR]));
        }
    }
}

/// The trace writer must preserve the path namespace and the order of every accepted change.
pub fn check_commit_shape_trace(bytes: &[u8]) {
    let Ok(trace) = parse_commit_shape_trace(&String::from_utf8_lossy(bytes)) else {
        return;
    };
    assert_eq!(trace.commit_count, trace.commits.len() as u64);
    for commit in &trace.commits {
        for change in &commit.changes {
            assert!(change.path < trace.path_count);
            if let Some(source) = change.from {
                assert!(source < trace.path_count);
            }
        }
    }
    let stored = serialize_commit_shape_trace(&trace);
    assert_eq!(
        parse_commit_shape_trace(&stored).expect("written trace"),
        trace
    );
}

/// Prefixing a line of ordinary Git output must not change event numbering or hide a broken event.
pub fn check_policy_events(bytes: &[u8]) {
    let input = String::from_utf8_lossy(bytes);
    let read = extract_policy_events(&input);
    let prefixed = format!("ordinary output\n{input}");
    let again = extract_policy_events(&prefixed);
    assert_eq!(again.events, read.events);
    assert_eq!(again.issues, read.issues);
    if read.issues.is_empty() {
        for (sequence, event) in read.events.iter().enumerate() {
            assert_eq!(event.sequence, sequence as f64);
            assert_ne!(event.event_type, "trust-warning");
        }
    }
}

/// The gate reader distinguishes objects from scalars and refuses trailing non-JSON input.
pub fn check_gate_record(bytes: &[u8]) {
    let Ok(Some(record)) = parse_gate_record(bytes) else {
        return;
    };
    let text = String::from_utf8_lossy(bytes);
    assert!(text.trim_start().starts_with('{'));
    let mut next = bytes.to_vec();
    next.push(b'\n');
    assert_eq!(parse_gate_record(&next).expect("line ending"), Some(record));
    next.push(b'!');
    assert!(parse_gate_record(&next).is_err());
}

/// A changed digest cannot prove the same controls,
/// even when the names match.
/// A malformed member must not be silently removed from the list.
pub fn check_controls_record(bytes: &[u8]) {
    let Ok(Some(record)) = parse_gate_record(bytes) else {
        return;
    };
    let digest = record.get("controlsSha256").and_then(|v| return v.as_str());
    let entries = record.get("controls").and_then(|v| return v.as_array());
    let mut key = ControlsKey {
        sha256: digest.unwrap_or_default().to_owned(),
        names: Vec::new(),
    };
    let Some(values) = entries else {
        assert!(!record_is_of_controls(&record, &key));
        return;
    };
    for item in values {
        let Some(name) = item.as_str() else {
            assert!(!record_is_of_controls(&record, &key));
            return;
        };
        key.names.push(name.to_owned());
    }
    key.names.sort_by(|a, b| {
        return git_policy_cli_mutation::planted_evidence_proof::compare_control_names(a, b);
    });
    assert_eq!(record_is_of_controls(&record, &key), digest.is_some());
    key.sha256.push('!');
    assert!(!record_is_of_controls(&record, &key));
}

#[cfg(test)]
#[path = "verification_records_tests.rs"]
mod tests;
