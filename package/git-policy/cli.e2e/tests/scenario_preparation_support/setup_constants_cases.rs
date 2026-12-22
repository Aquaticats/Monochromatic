//! What:
//!  Captured constant and hook event selection control.
//! Why:
//!  Setup commits disable all four hook events and trace replay uses one change cap.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // replay constants row of fixtures/scenario-preparation/scenario_setup_cases.json
//! ```

/// Import the constant values under test.
/// What:
///     `ALL_HOOK_EVENTS` and `TRACE_MAX_CHANGES` are the ported constants.
/// Why:
///     This control pins them against the TypeScript capture.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { ALL_HOOK_EVENTS, TRACE_MAX_CHANGES } from './scenario-setup-fixture.ts';
/// ```
use git_policy_cli_e2e::commit_helper_hook_program::hook_disable_arguments;
use git_policy_cli_e2e::scenario_preparation_constants::{
    ALL_HOOK_EVENTS,
    TRACE_MAX_CHANGES,
};

/// Import the captured fixture reader and string list parser.
/// What:
///     `fixture` and `string_list` read the committed constant rows.
/// Why:
///     Expected values come from the durable TypeScript oracle.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { fixture, stringList } from './setup_fixtures.ts';
/// ```
use super::setup_fixtures::{
    fixture,
    string_list,
};
use serde_json::Value;

/// What:
///  Check the constant values and hook event selection vector.
/// Why:
///  The TypeScript corpus pins all hook event names and their disable arguments.
#[test]
fn constants_match_captured_vectors() {
    let root: Value = fixture();
    let constants: &Value = &root["constants"];
    let events: Vec<String> = ALL_HOOK_EVENTS
        .iter()
        .map(|event| return event.word().to_owned())
        .collect();
    assert_eq!(events, string_list(&constants["allHookEvents"]));
    assert_eq!(
        TRACE_MAX_CHANGES,
        constants["traceMaxChanges"]
            .as_u64()
            .expect("traceMaxChanges is an integer") as usize
    );
    assert_eq!(
        hook_disable_arguments(&ALL_HOOK_EVENTS),
        string_list(&constants["hookDisableArguments"])
    );
}
