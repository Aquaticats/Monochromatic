//! What:
//!  Controls that replay the captured foreign commit cases.
//! Why:
//!  The fixture pins the foreign argument vector,
//!  `core.lockfilePid` switch,
//!  complete environment,
//!  captures and ledger record.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // captured startForeignCommit cases from foreign-commit-fixture.ts
//! ```

use crate::concurrent_worker_foreign_replay::replay_foreign_commit_case;
use crate::concurrent_worker_recording_input::recording_process_from_input;
use crate::concurrent_worker_test_support::{
    fresh_root,
    write_input_files,
};
use serde_json::Value;
use std::fs;

/// Read the committed launch fixture that holds foreign commit cases.
fn fixture() -> Value {
    return serde_json::from_str(include_str!(
        "../fixtures/concurrent-worker/launch_cases.json"
    ))
    .expect("the launch fixture is JSON");
}

/// Replay every captured foreign commit case.
#[tokio::test(flavor = "multi_thread")]
async fn foreign_commit_cases_match_captured_cases() {
    let root: Value = fixture();
    let cases = root["cases"].as_array().expect("launch cases are a list");
    for case in cases {
        let input = &case["input"];
        let action = &input["action"];
        if action["kind"].as_str().expect("an action names its kind") != "startForeignCommit" {
            continue;
        }
        let scratch = fresh_root("concurrent-worker-foreign-");
        let fixture_root = scratch.path();
        write_input_files(fixture_root, &input["files"]);
        fs::create_dir_all(fixture_root.join("tools")).expect("the tools folder is made");
        let process = recording_process_from_input(input);
        replay_foreign_commit_case(case, &process, fixture_root).await;
    }
}
