//! What:
//!  Captured-fixture controls for ledger content digests,
//!  snapshots and workload digests.
//! Why:
//!  The fixture covers absent and present content,
//!  snapshot independence,
//!  completion order and every digest input variation.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // ledger.unit.test.ts cases plus captured snapshots
//! ```

use crate::concurrent_report_ledger::{
    content_of,
    create_ledger,
    workload_digest,
};
use crate::concurrent_report_ledger_model::{
    AttemptRecord,
    AuxiliaryRecord,
    CapturedBytes,
    CapturedPath,
    ContentState,
    LedgerSnapshot,
};
use serde::Deserialize;
use serde_json::Value;

/// What:
///  Read the ledger fixture document.
/// Why:
///  One committed file holds content,
///  snapshot and digest cases.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const fixture = JSON.parse(await readFile('ledger_cases.json', 'utf8'));
/// ```
fn fixture() -> Value {
    return serde_json::from_str(include_str!(
        "../fixtures/commit-report/ledger_cases.json"
    ))
    .expect("the ledger reference fixture is JSON");
}

/// What:
///  Expected normalized worktree entry.
/// Why:
///  The fixture stores the map entries sorted as path and content pairs.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// { path: string; content: ContentState }
/// ```
#[derive(Debug, Deserialize, PartialEq)]
struct ExpectedWorktreeEntry {
    /// Repository path.
    path: String,
    /// Content state stored for that path.
    content: ContentState,
}

/// What:
///  Expected normalized ledger snapshot.
/// Why:
///  The fixture flattens the map and set into sorted arrays for stable bytes.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// { worktree: { path; content }[]; staged: string[]; attempts; auxiliaries }
/// ```
#[derive(Debug, Deserialize, PartialEq)]
struct ExpectedSnapshot {
    /// Sorted worktree entries.
    worktree: Vec<ExpectedWorktreeEntry>,
    /// Sorted staged path names.
    staged: Vec<String>,
    /// Attempts in completion order.
    attempts: Vec<AttemptRecord>,
    /// Auxiliaries in completion order.
    auxiliaries: Vec<AuxiliaryRecord>,
}

/// What:
///  Decode one fixture operation into its typed inputs and apply it.
/// Why:
///  Fixture snapshot cases are replayed through the public ledger methods.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// if (op.op === 'recordWorktree') ledger.recordWorktree(entry); ...
/// ```
fn apply_operation(
    ledger: &mut crate::concurrent_report_ledger::WorkloadLedger,
    operation: &Value,
) {
    let kind: &str = operation["op"]
        .as_str()
        .expect("an operation has a kind");
    if kind == "recordWorktree" {
        let present: bool = operation["present"]
            .as_bool()
            .expect("recordWorktree names present");
        let bytes: Option<CapturedBytes> = if present {
            let data: Vec<u8> = serde_json::from_value(operation["data"].clone())
                .expect("worktree data is a byte array");
            Some(CapturedBytes(data))
        } else {
            None
        };
        let entry: CapturedPath = CapturedPath {
            path: operation["path"]
                .as_str()
                .expect("worktree path is text")
                .to_string(),
            bytes,
        };
        ledger.record_worktree(&entry);
        return;
    }
    if kind == "recordStaged" {
        let path: &str = operation["path"]
            .as_str()
            .expect("staged path is text");
        let staged: bool = operation["staged"]
            .as_bool()
            .expect("recordStaged names staged");
        ledger.record_staged(path, staged);
        return;
    }
    if kind == "addAttempt" {
        let record: AttemptRecord =
            serde_json::from_value(operation["record"].clone())
                .expect("an attempt record parses");
        ledger.add_attempt(record);
        return;
    }
    if kind == "addAuxiliary" {
        let record: AuxiliaryRecord =
            serde_json::from_value(operation["record"].clone())
                .expect("an auxiliary record parses");
        ledger.add_auxiliary(record);
        return;
    }
    panic!("unknown ledger operation {kind}");
}

/// What:
///  Convert an actual snapshot into the fixture's normalized value shape.
/// Why:
///  Map and set insertion order is outside the captured normalized contract,
///  while attempt and auxiliary order stays as completion order.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// { worktree: [...map].sort(), staged: [...set].sort(), attempts, auxiliaries }
/// ```
fn normalized_snapshot(snapshot: &LedgerSnapshot) -> ExpectedSnapshot {
    let mut entries: Vec<(String, ContentState)> = snapshot.worktree.clone();
    entries.sort_by(|left, right| return left.0.cmp(&right.0));
    let mut worktree: Vec<ExpectedWorktreeEntry> = Vec::new();
    for (path, content) in entries {
        worktree.push(ExpectedWorktreeEntry { path, content });
    }
    let mut staged_names: Vec<String> = snapshot.staged.clone();
    staged_names.sort();
    return ExpectedSnapshot {
        worktree,
        staged: staged_names,
        attempts: snapshot.attempts.clone(),
        auxiliaries: snapshot.auxiliaries.clone(),
    };
}

/// What:
///  Compare every captured contentOf case.
/// Why:
///  Absent bytes and present bytes of several lengths and bytes must digest
///  exactly as the captured SHA-256 hex text.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// expect(contentOf(bytes)).toEqual(expected);
/// ```
#[test]
fn content_of_matches_captured_cases() {
    let root: Value = fixture();
    let cases: &Vec<Value> = root["contentOf"]
        .as_array()
        .expect("contentOf cases are a list");
    for test_case in cases {
        let name: &str = test_case["name"]
            .as_str()
            .expect("the contentOf case has a name");
        let present: bool = test_case["input"]["present"]
            .as_bool()
            .expect("content input names present");
        let actual: ContentState = if present {
            let data: Vec<u8> = serde_json::from_value(test_case["input"]["data"].clone())
                .expect("content bytes are a byte array");
            content_of(Some(data.as_slice()))
        } else {
            content_of(None)
        };
        let expected: ContentState =
            serde_json::from_value(test_case["output"].clone())
                .expect("expected content state parses");
        assert_eq!(actual, expected, "{name}");
    }
}

/// What:
///  Replay every captured ledger operation sequence and snapshot case.
/// Why:
///  Latest worktree intent,
///  staging clear,
///  snapshot independence and
///  completion order must match the captured snapshot values.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// for (const op of operations) apply(ledger, op);
/// expect(ledger.snapshot()).toEqual(expected);
/// ```
#[test]
fn ledger_snapshots_match_captured_cases() {
    let root: Value = fixture();
    let cases: &Vec<Value> = root["snapshots"]
        .as_array()
        .expect("snapshot cases are a list");
    for test_case in cases {
        let name: &str = test_case["name"]
            .as_str()
            .expect("the snapshot case has a name");
        let operations: &Vec<Value> = test_case["operations"]
            .as_array()
            .expect("operations are a list");
        let snapshots: &Vec<Value> = test_case["snapshots"]
            .as_array()
            .expect("expected snapshots are a list");
        let mut ledger = create_ledger();
        let mut applied: usize = 0;
        for snapshot_case in snapshots {
            let after_operation: usize = snapshot_case["afterOperation"]
                .as_u64()
                .expect("snapshot names an operation count") as usize;
            while applied < after_operation {
                apply_operation(&mut ledger, &operations[applied]);
                applied += 1;
            }
            let expected: ExpectedSnapshot =
                serde_json::from_value(snapshot_case["value"].clone())
                    .expect("expected snapshot parses");
            assert_eq!(
                normalized_snapshot(&ledger.snapshot()),
                expected,
                "{name} at operation {after_operation}"
            );
        }
        while applied < operations.len() {
            apply_operation(&mut ledger, &operations[applied]);
            applied += 1;
        }
        let final_expected: ExpectedSnapshot = serde_json::from_value(
            snapshots
                .last()
                .expect("each snapshot case has at least one snapshot")["value"]
                .clone(),
        )
        .expect("final expected snapshot parses");
        assert_eq!(normalized_snapshot(&ledger.snapshot()), final_expected, "{name}");
    }
}

/// What:
///  Compare every captured workloadDigest case.
/// Why:
///  The digest ignores completion order and timing facts but changes with
///  captured bytes,
///  path order,
///  labels and selection.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// expect(workloadDigest(attempts)).toBe(expected);
/// ```
#[test]
fn workload_digest_matches_captured_cases() {
    let root: Value = fixture();
    let cases: &Vec<Value> = root["workloadDigest"]
        .as_array()
        .expect("workloadDigest cases are a list");
    for test_case in cases {
        let name: &str = test_case["name"]
            .as_str()
            .expect("the workloadDigest case has a name");
        let attempts: Vec<AttemptRecord> =
            serde_json::from_value(test_case["input"].clone())
                .expect("digest attempts parse");
        let expected: &str = test_case["output"]
            .as_str()
            .expect("the expected digest is text");
        assert_eq!(workload_digest(attempts.as_slice()), expected, "{name}");
    }
}
