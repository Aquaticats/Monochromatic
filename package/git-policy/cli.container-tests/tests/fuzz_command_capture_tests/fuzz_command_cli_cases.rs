//! What:
//!  Replays every captured fuzz command case through the reusable campaign runner.
//! Why:
//!  The captured status,
//!  streams,
//!  evidence tree,
//!  cleanup,
//!  invocations and Containerfiles decide whether the Rust runner keeps the TypeScript behavior.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // for (const testCase of fixture.cliCases) assert.deepEqual(outcomeOf(testCase), testCase.outcome);
//! ```

use crate::fuzz_command_support::load_fixture;
use crate::fuzz_command_support::make_project;
use crate::fuzz_command_support::outcome::outcome_value;
use crate::fuzz_command_support::run_campaign;
use crate::fuzz_command_support::strings;
use serde_json::Value;

#[test]
fn every_captured_cli_case_matches_the_rust_campaign() {
    let fixture: Value = load_fixture();
    let cases = fixture["cliCases"].as_array().expect("cli cases array");
    assert!(!cases.is_empty());
    let mut seen: usize = 0;
    for case in cases {
        seen += 1;
        let id: &str = case["id"].as_str().expect("case id");
        let arguments: Vec<String> = strings(&case["args"]);
        let case_environment: &Value = &case["environment"];
        let project = make_project(id);
        let (status, stdout, stderr) =
            run_campaign(&project, arguments.as_slice(), case_environment);
        let actual: Value =
            outcome_value(&project, status, stdout.as_str(), stderr.as_str());
        assert_eq!(
            actual,
            case["outcome"],
            "captured case {id} must match its normalized outcome"
        );
    }
    assert_eq!(seen, 12);
}
