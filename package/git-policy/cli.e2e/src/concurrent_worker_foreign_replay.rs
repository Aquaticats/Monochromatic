//! What:
//!  Replay of one captured foreign commit case against the recording stand-in.
//! Why:
//!  The launch and foreign tests share the same structured foreign fixture assertions.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // test-only foreign commit capture assertion
//! ```

/// What:
///  The imported names used below.
/// Why:
///  This module uses them through the shared workspace.
use crate::concurrent_report_ledger::create_ledger;
/// What:
///  The imported names used below.
/// Why:
///  This module uses them through the shared workspace.
use crate::concurrent_report_ledger_model::AttemptRecord;
/// What:
///  The imported names used below.
/// Why:
///  This module uses them through the shared workspace.
use crate::concurrent_worker_foreign_commit::start_foreign_commit;
/// What:
///  The imported names used below.
/// Why:
///  This module uses them through the shared workspace.
use crate::concurrent_worker_recording_process::RecordingProcess;
/// What:
///  The imported names used below.
/// Why:
///  This module uses them through the shared workspace.
use crate::concurrent_worker_test_support::{
    ExpectedInvocation,
    ExpectedSnapshot,
    launch_repository,
    normalize_attempt,
    normalized_snapshot,
};
/// What:
///  The imported names used below.
/// Why:
///  This module uses them through the shared workspace.
use serde_json::Value;
/// What:
///  The imported names used below.
/// Why:
///  This module uses them through the shared workspace.
use std::path::Path;
/// What:
///  The imported names used below.
/// Why:
///  This module uses them through the shared workspace.
use std::sync::atomic::Ordering;

/// Replay every captured foreign commit case through the launched process boundary.
pub(crate) async fn replay_foreign_commit_case(
    case: &Value,
    process: &RecordingProcess,
    fixture_root: &Path,
) {
    let action = &case["input"]["action"];
    let name = case["name"].as_str().expect("a foreign case has a name");
    let repository = launch_repository(fixture_root);
    let mut ledger = create_ledger();
    let label = action["label"]
        .as_str()
        .expect("foreign action names label");
    let paths: Vec<String> =
        serde_json::from_value(action["paths"].clone()).expect("foreign action paths are strings");
    let lockfile_pid = action["lockfilePid"]
        .as_bool()
        .expect("foreign action names lockfilePid");
    let attempt = start_foreign_commit(process, &repository, label, &paths, lockfile_pid)
        .await
        .expect("the foreign attempt starts");
    let record = normalize_attempt(
        attempt
            .finish(&mut ledger)
            .await
            .expect("the foreign attempt settles"),
    );
    let expected: AttemptRecord = serde_json::from_value(case["result"]["value"].clone())
        .expect("the expected foreign attempt record parses");
    assert_eq!(record, expected, "{name}");
    assert!(
        case["result"]["rejection"].is_null(),
        "{name} is not rejected"
    );
    let expected_snapshot: ExpectedSnapshot =
        serde_json::from_value(case["result"]["ledger"].clone())
            .expect("the expected ledger snapshot parses");
    assert_eq!(
        normalized_snapshot(&ledger.snapshot()),
        expected_snapshot,
        "{name} ledger"
    );
    let actual_invocations = process.normalized_invocations(fixture_root);
    let wrapper_actual: Vec<ExpectedInvocation> = actual_invocations
        .iter()
        .filter(|invocation| return invocation.command == "git")
        .cloned()
        .collect();
    let real_git_actual: Vec<ExpectedInvocation> = actual_invocations
        .iter()
        .filter(|invocation| return invocation.command != "git")
        .cloned()
        .collect();
    let wrapper_expected: Vec<ExpectedInvocation> =
        serde_json::from_value(case["result"]["wrapperInvocations"].clone())
            .expect("expected wrapper invocations parse");
    let real_git_expected: Vec<ExpectedInvocation> =
        serde_json::from_value(case["result"]["realGitInvocations"].clone())
            .expect("expected real Git invocations parse");
    assert!(
        wrapper_actual.is_empty() && wrapper_expected.is_empty(),
        "{name} no wrapper"
    );
    assert_eq!(
        real_git_actual, real_git_expected,
        "{name} real Git invocations"
    );
    assert_eq!(
        process.kill_calls.load(Ordering::SeqCst),
        0,
        "{name} kill calls"
    );
}
