//! What:
//!  Replay of the campaign-files and fs-guards reference cases.
//! Why:
//!  Their pure builders,
//!  JSON bytes and rejection messages are captured before the Rust port.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // for (const testCase of fixture.cases) replay(testCase);
//! ```

/// Import the fixture driver and value helpers.
use super::fixture_context_and_tree::CaseContext;
use super::fixture_driver::{
    OperationOutcome,
    replay_fixture,
};
use super::fixture_value_helpers::{
    convert_serde_json,
    input_bool,
    input_has,
    input_string,
    input_string_array,
    optional_string,
    optional_u64,
};
/// Import the campaign builder functions under replay.
use monochromatic_mutation_test_cli_cargo_mutants::campaign_files_build::{
    CampaignCommandInput,
    ExitRecordInput,
    campaign_command,
    campaign_containerfile,
    campaign_failure_message,
    exit_record,
    is_content_addressed_id,
    select_tests_arguments,
    skip_baseline_arguments,
};
/// Import constants exposed by the campaign-files module.
use monochromatic_mutation_test_cli_cargo_mutants::campaign_files_build::{
    DEFAULT_BUILD_TIMEOUT_SECONDS,
    MAXIMUM_BUILD_TIMEOUT_SECONDS,
};
use monochromatic_mutation_test_cli_cargo_mutants::campaign_files_errors::CampaignFilesError;
/// Import the object and missing-file guards.
use monochromatic_mutation_test_cli_cargo_mutants::campaign_files_guards::{
    is_missing,
    is_record,
};
/// Import existing ordered JSON and evidence rendering.
use monochromatic_mutation_test_cli_cargo_mutants::campaign_record_json::{
    JsObject,
    JsValue,
};
use monochromatic_mutation_test_cli_cargo_mutants::campaign_record_json_write::evidence_json;
/// Import the existing claim identity errors for the missing-code guard case.
use monochromatic_mutation_test_cli_cargo_mutants::claim_identity_errors::{
    ClaimIdentityError,
    SystemError,
};
use serde_json::Value;

/// What:
///  `replay()` runs every committed campaign-files and fs-guards case.
/// Why:
///  The fixture test calls one entry point for these two pure groups.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // replayFixture(fixture, operations);
/// ```
pub fn replay() {
    replay_fixture(
        include_str!("../../fixtures/campaign-file-lifecycle/campaign-files.json"),
        &[
            ("campaignFilesConstants", constants),
            ("isContentAddressedId", content_addressed),
            ("campaignCommand", command),
            ("selectTestsArguments", select_tests),
            ("skipBaselineArguments", skip_baseline),
            ("campaignContainerfile", containerfile),
            ("evidenceJson", evidence_json_case),
            ("exitRecordJson", exit_record_case),
            ("campaignFailureMessage", failure_message),
        ],
    );
    replay_fixture(
        include_str!("../../fixtures/campaign-file-lifecycle/fs-guards.json"),
        &[
            ("fsGuardsIsRecord", record_guard),
            ("fsGuardsIsMissing", missing_guard),
        ],
    );
}

/// Returns the exported campaign-files timeout constants as one object.
fn constants(
    _input: &Value,
    _context: &CaseContext,
) -> OperationOutcome {
    let mut record = JsObject::new();
    record.set(
        String::from("defaultBuildTimeoutSeconds"),
        JsValue::number_from_integer(DEFAULT_BUILD_TIMEOUT_SECONDS as i64),
    );
    record.set(
        String::from("maximumBuildTimeoutSeconds"),
        JsValue::number_from_integer(MAXIMUM_BUILD_TIMEOUT_SECONDS as i64),
    );
    return OperationOutcome::Value(JsValue::object(record));
}

/// Replays one content-addressed id check.
fn content_addressed(
    input: &Value,
    _context: &CaseContext,
) -> OperationOutcome {
    let text: String = input_string(input, "text");
    return OperationOutcome::Value(JsValue::Bool(is_content_addressed_id(text.as_str())));
}

/// Replays one campaign command builder case.
fn command(
    input: &Value,
    _context: &CaseContext,
) -> OperationOutcome {
    let output_directory: String = input_string(input, "outputDirectory");
    let timeout_seconds: u64 = super::fixture_value_helpers::input_u64(input, "timeoutSeconds");
    let build_timeout_seconds: u64 =
        super::fixture_value_helpers::input_u64(input, "buildTimeoutSeconds");
    let additional_exclusions = input_string_array(input, "additionalExclusions");
    let tail = input_string_array(input, "tail");
    let use_project_config: bool = input
        .get("useProjectConfig")
        .and_then(Value::as_bool)
        .unwrap_or(false);
    let arguments = campaign_command(&CampaignCommandInput {
        output_directory: output_directory.as_str(),
        timeout_seconds,
        build_timeout_seconds,
        additional_exclusions: additional_exclusions.as_slice(),
        tail: tail.as_slice(),
        use_project_config,
    });
    return OperationOutcome::Value(JsValue::strings(arguments.as_slice()));
}

/// Replays one test selection argument builder case.
fn select_tests(
    input: &Value,
    _context: &CaseContext,
) -> OperationOutcome {
    let command_text = input_string_array(input, "command");
    let filterset: String = input_string(input, "filterset");
    return match select_tests_arguments(command_text.as_slice(), filterset.as_str()) {
        Ok(result) => OperationOutcome::Value(JsValue::strings(result.as_slice())),
        Err(error) => OperationOutcome::Error(error),
    };
}

/// Replays one baseline skip argument builder case.
fn skip_baseline(
    input: &Value,
    _context: &CaseContext,
) -> OperationOutcome {
    let command_text = input_string_array(input, "command");
    return match skip_baseline_arguments(command_text.as_slice()) {
        Ok(result) => OperationOutcome::Value(JsValue::strings(result.as_slice())),
        Err(error) => OperationOutcome::Error(error),
    };
}

/// Replays one Containerfile case.
fn containerfile(
    input: &Value,
    _context: &CaseContext,
) -> OperationOutcome {
    let base_image: String = input_string(input, "baseImage");
    let command_text = input_string_array(input, "command");
    let text: String = campaign_containerfile(base_image.as_str(), command_text.as_slice());
    return OperationOutcome::Value(JsValue::string(text.as_str()));
}

/// Replays one evidence JSON rendering case.
fn evidence_json_case(
    input: &Value,
    _context: &CaseContext,
) -> OperationOutcome {
    let record = input
        .get("record")
        .expect("evidenceJson input holds a record");
    let value: JsValue = convert_serde_json(record);
    return OperationOutcome::Value(JsValue::string(evidence_json(&value).as_str()));
}

/// Replays one exit record JSON case.
fn exit_record_case(
    input: &Value,
    _context: &CaseContext,
) -> OperationOutcome {
    let status_value: Option<JsValue> = if input_has(input, "status") {
        input.get("status").map(convert_serde_json)
    } else {
        None
    };
    let signal_value: Option<JsValue> = if input_has(input, "signal") {
        input.get("signal").map(convert_serde_json)
    } else {
        None
    };
    let passes_value: Option<JsValue> = if input_has(input, "passes") {
        input.get("passes").map(convert_serde_json)
    } else {
        None
    };
    let report_copy_error: Option<String> = optional_string(input, "reportCopyError");
    let record = exit_record(&ExitRecordInput {
        status: status_value.as_ref(),
        signal: signal_value.as_ref(),
        report_copied: input_bool(input, "reportCopied"),
        report_copy_error: report_copy_error.as_deref(),
        attempt: optional_u64(input, "attempt"),
        skipped_mutants: optional_u64(input, "skippedMutants"),
        passes: passes_value.as_ref(),
    });
    return OperationOutcome::Value(JsValue::string(
        evidence_json(&JsValue::object(record)).as_str(),
    ));
}

/// Replays one campaign failure message case.
fn failure_message(
    input: &Value,
    _context: &CaseContext,
) -> OperationOutcome {
    let status: i32 = super::fixture_value_helpers::input_i64(input, "status") as i32;
    let report_copied: bool = input_bool(input, "reportCopied");
    let evidence: String = input_string(input, "evidence");
    let message: String = campaign_failure_message(status, report_copied, evidence.as_str());
    return OperationOutcome::Value(JsValue::string(message.as_str()));
}

/// Replays one isRecord guard case.
fn record_guard(
    input: &Value,
    _context: &CaseContext,
) -> OperationOutcome {
    let value = input.get("value").expect("guard input holds a value");
    let converted: JsValue = convert_serde_json(value);
    return OperationOutcome::Value(JsValue::Bool(is_record(&converted)));
}

/// Replays one isMissing guard case over the typed error representation.
fn missing_guard(
    input: &Value,
    _context: &CaseContext,
) -> OperationOutcome {
    let kind: String = input_string(input, "kind");
    if kind != "error" {
        return OperationOutcome::Value(JsValue::Bool(is_missing(None)));
    }
    let code: String = optional_string(input, "code").unwrap_or_default();
    let error: CampaignFilesError = CampaignFilesError::Claim(ClaimIdentityError::system(
        SystemError::new(code.as_str(), "fixture"),
    ));
    return OperationOutcome::Value(JsValue::Bool(is_missing(Some(&error))));
}
