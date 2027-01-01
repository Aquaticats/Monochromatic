//! What:
//!  Replay of the campaign-attempt reference cases.
//! Why:
//!  Campaign opening,
//!  identity refusals and prepared attempts are captured before the Rust port.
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
    input_string_array,
    optional_string_array,
};
/// Import the campaign attempt functions and input records.
use monochromatic_mutation_test_cli_cargo_mutants::campaign_files_attempt::{
    OpenCampaignInput,
    PrepareAttemptInput,
    open_campaign,
    prepare_attempt,
};
/// Import ordered JSON values for returned fixture values.
use monochromatic_mutation_test_cli_cargo_mutants::campaign_record_json::{
    JsObject,
    JsValue,
};
/// Import the pass mode and scored names record.
use monochromatic_mutation_test_cli_cargo_mutants::campaign_record_passes::CampaignPasses;
use monochromatic_mutation_test_cli_cargo_mutants::campaign_record_scored_names::ScoredNames;
use serde_json::Value;

/// What:
///  `replay()` runs every committed campaign-attempt case.
/// Why:
///  The fixture test calls this one entry point for the module.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // replayFixture(fixture, operations);
/// ```
pub fn replay() {
    replay_fixture(
        include_str!("../../fixtures/campaign-file-lifecycle/campaign-attempt.json"),
        &[
            ("openCampaign", open_campaign_case),
            ("prepareAttempt", prepare_attempt_case),
        ],
    );
}

/// Builds the JSON value of one scored name record.
fn scored_names_value(names: &ScoredNames) -> JsValue {
    let mut object = JsObject::new();
    object.set(
        String::from("caught"),
        JsValue::strings(names.caught.as_slice()),
    );
    object.set(
        String::from("missed"),
        JsValue::strings(names.missed.as_slice()),
    );
    object.set(
        String::from("timeout"),
        JsValue::strings(names.timeout.as_slice()),
    );
    object.set(
        String::from("unviable"),
        JsValue::strings(names.unviable.as_slice()),
    );
    return JsValue::object(object);
}

/// Replays one `openCampaign` case and releases the lock before returning.
fn open_campaign_case(
    input: &Value,
    _context: &CaseContext,
) -> OperationOutcome {
    let evidence_root: String = input_string(input, "evidenceRoot");
    let evidence_prefix: String = input_string(input, "evidencePrefix");
    let base_image: String = input_string(input, "baseImage");
    let command = input_string_array(input, "command");
    let key_parts = optional_string_array(input, "keyParts");
    let passes: CampaignPasses = if input.get("passes").and_then(Value::as_u64) == Some(2) {
        CampaignPasses::Two
    } else {
        CampaignPasses::One
    };
    let campaign_input = OpenCampaignInput {
        evidence_root: evidence_root.as_str(),
        evidence_prefix: evidence_prefix.as_str(),
        base_image: base_image.as_str(),
        command: command.as_slice(),
        key_parts: key_parts.as_slice(),
        passes,
    };
    let mut opened = match open_campaign(&campaign_input) {
        Ok(found) => found,
        Err(error) => return OperationOutcome::Error(error),
    };
    let mut value = JsObject::new();
    value.set(String::from("key"), JsValue::string(opened.key.as_str()));
    value.set(
        String::from("evidence"),
        JsValue::string(opened.evidence.as_str()),
    );
    if let Err(error) = opened.release() {
        return OperationOutcome::Error(error);
    }
    return OperationOutcome::Value(JsValue::object(value));
}

/// Replays one `prepareAttempt` case and releases the lock before returning.
fn prepare_attempt_case(
    input: &Value,
    _context: &CaseContext,
) -> OperationOutcome {
    let evidence_root: String = input_string(input, "evidenceRoot");
    let evidence_prefix: String = input_string(input, "evidencePrefix");
    let base_image: String = input_string(input, "baseImage");
    let command = input_string_array(input, "command");
    let key_parts = optional_string_array(input, "keyParts");
    let attempt_input = PrepareAttemptInput {
        evidence_root: evidence_root.as_str(),
        evidence_prefix: evidence_prefix.as_str(),
        base_image: base_image.as_str(),
        command: command.as_slice(),
        key_parts: key_parts.as_slice(),
    };
    let mut prepared = match prepare_attempt(&attempt_input) {
        Ok(found) => found,
        Err(error) => return OperationOutcome::Error(error),
    };
    let mut value = JsObject::new();
    value.set(String::from("key"), JsValue::string(prepared.key.as_str()));
    value.set(
        String::from("evidence"),
        JsValue::string(prepared.evidence.as_str()),
    );
    value.set(
        String::from("number"),
        JsValue::number_from_integer(prepared.number as i64),
    );
    value.set(
        String::from("reportDirectory"),
        JsValue::string(prepared.report_directory.as_str()),
    );
    value.set(
        String::from("scoredBefore"),
        scored_names_value(&prepared.scored_before),
    );
    value.set(
        String::from("seededMutants"),
        JsValue::number_from_integer(prepared.seeded_mutants as i64),
    );
    if let Err(error) = prepared.release() {
        return OperationOutcome::Error(error);
    }
    return OperationOutcome::Value(JsValue::object(value));
}
