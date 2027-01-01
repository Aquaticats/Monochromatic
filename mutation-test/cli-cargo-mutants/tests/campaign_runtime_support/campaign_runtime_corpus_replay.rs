//! What:
//!  Drives every case of the committed campaign runtime corpus.
//! Why:
//!  The nextest test calls one entry point for installed paths,
//!  campaign runs and direct starts.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! for (const testCase of loadFixture('runtime.json').cases) await replay(testCase);
//! ```

use super::campaign_runtime_value_helpers::{
    load_fixture,
    text,
};
use serde_json::Value;

/// What:
///  `replay_runtime` replays every case of the committed runtime corpus.
/// Why:
///  The nextest test calls one entry point for all runtime reference cases.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// for (const testCase of loadFixture('runtime.json').cases) await replay(testCase);
/// ```
pub async fn replay_runtime() {
    // What: Load the runtime fixture document.
    // Why:  It holds the captured installed paths,
    //  campaign scenarios and direct starts.
    let fixture: Value = load_fixture("runtime.json");
    let cases: &Vec<Value> = fixture["cases"].as_array().expect("runtime cases");
    assert!(!cases.is_empty(), "runtime corpus has cases");
    for case in cases {
        let operation: &str = text(case, "operation");
        if operation == "runCampaignScenario" {
            super::campaign_runtime_runtime_replay::replay_run_scenario(case).await;
        } else {
            super::campaign_runtime_direct_replay::replay_direct_case(case).await;
        }
    }
    return;
}
