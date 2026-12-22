//! What:
//!  Replay of the directory-watch reference cases.
//! Why:
//!  Change,
//!  quiet,
//!  closed and missing-directory behavior are captured before the Rust port.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // for (const testCase of fixture.cases) replay(testCase);
//! ```

/// Import the fixture driver and input helpers.
use super::fixture_context_and_tree::CaseContext;
use super::fixture_driver::{
    OperationOutcome,
    replay_fixture,
};
use super::fixture_value_helpers::{
    input_string,
    input_u64,
};
/// Import the directory watch entry point.
use monochromatic_mutation_test_cli_cargo_mutants::campaign_files_watch::watch_directory_changes;
/// Import ordered JSON values for the returned outcome string.
use monochromatic_mutation_test_cli_cargo_mutants::campaign_record_json::JsValue;
use serde_json::Value;
use std::path::Path;
use std::time::Duration;

/// What:
///  `replay()` runs every committed directory-watch case.
/// Why:
///  The fixture test calls this one entry point for the module.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // replayFixture(fixture, operations);
/// ```
pub fn replay() {
    replay_fixture(
        include_str!("../../fixtures/campaign-file-lifecycle/directory-watch.json"),
        &[("watchDirectoryChanges", watch_case)],
    );
}

/// Replays one watch scenario against a disposable directory.
fn watch_case(
    input: &Value,
    _context: &CaseContext,
) -> OperationOutcome {
    let directory: String = input_string(input, "directory");
    let scenario: String = input_string(input, "scenario");
    let timeout_ms: u64 = input_u64(input, "timeoutMs");
    let runtime = tokio::runtime::Builder::new_current_thread()
        .enable_time()
        .build()
        .expect("current-thread runtime builds");
    let outcome: String = runtime.block_on(async move {
        let watch = watch_directory_changes(directory.as_str());
        let result: String = match scenario.as_str() {
            "created" => {
                let path = Path::new(directory.as_str()).join("slot-1.owner.1");
                std::fs::write(path, "x").expect("watch fixture file is written");
                first_of(&watch, timeout_ms).await
            }
            "quiet" => first_of(&watch, timeout_ms).await,
            "closed" => {
                watch.close();
                let path = Path::new(directory.as_str()).join("slot-1.owner.1");
                std::fs::write(path, "x").expect("watch fixture file is written");
                first_of(&watch, timeout_ms).await
            }
            "missing" => first_of(&watch, timeout_ms).await,
            other => panic!("unknown watch scenario {other}"),
        };
        watch.close();
        return result;
    });
    return OperationOutcome::Value(JsValue::string(outcome.as_str()));
}

/// Races the watch's changed future against its bounded test timeout.
async fn first_of(
    watch: &monochromatic_mutation_test_cli_cargo_mutants::campaign_files_watch::DirectoryWatch,
    timeout_ms: u64,
) -> String {
    let waited = tokio::time::timeout(Duration::from_millis(timeout_ms), watch.changed()).await;
    return match waited {
        Ok(()) => String::from("changed"),
        Err(_elapsed) => String::from("quiet"),
    };
}
