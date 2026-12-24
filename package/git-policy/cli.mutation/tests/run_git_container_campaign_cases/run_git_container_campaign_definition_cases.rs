//! Replay of the workflow definition composition cases.
//!
//! What:
//!  Builds each workflow definition with local inert effects and compares accepted fields and refusals.
//! Why:
//!  The composed images,
//!  key parts,
//!  command,
//!  pass one and manifest must match the captured TypeScript behavior.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // for (const testCase of fixture.cases.filter((c) => c.operation === 'definition')) compare(capture(testCase), testCase.expected);
//! ```

/// Import the recording effects setup and builder.
use crate::run_git_container_campaign_case_workflow::{
    build_case_workflow,
    recording_effects,
};
/// Import fixture readers and comparison helpers.
use crate::run_git_container_campaign_fixture_values::{
    assert_json_equal,
    materialize_case,
    normalize_value,
    repository_root_text,
    text,
};
/// Import the shared manifest facts and compact writer.
use monochromatic_mutation_test_cli_cargo_mutants::campaign_record_json_write::stringify_compact;
use monochromatic_mutation_test_cli_cargo_mutants::mutation_plan_campaign_definition::ManifestFacts;
/// Import the JSON document type.
use serde_json::Value as JsonValue;
/// Import JSON values and maps.
use serde_json::{
    Map,
    Number,
    Value,
};

/// Build a JSON number from a floating count.
fn count_json(value: f64) -> Value {
    if value.fract() == 0.0 && value >= i64::MIN as f64 && value <= i64::MAX as f64 {
        return Value::from(value as i64);
    }
    return Value::Number(Number::from_f64(value).expect("finite count"));
}

/// Convert a text list to a JSON array value.
fn strings_json(items: &[String]) -> Value {
    return Value::Array(
        items
            .iter()
            .map(|item| return Value::String(item.clone()))
            .collect(),
    );
}

/// Build the captured definition summary value from one composed workflow.
fn summary_value(
    workflow: &git_policy_cli_mutation::run_git_container_campaign_workflow::GitContainerCampaignWorkflow,
    lines: &[String],
    errors: &[String],
) -> Value {
    let definition = &workflow.definition;
    let facts: ManifestFacts = ManifestFacts {
        base_image: String::from("base-image"),
        campaign_image: String::from("campaign-image"),
        tool_sha256: String::from("tool-sha256"),
        container: String::from("container-id"),
        command: definition.command.clone(),
        baseline_proof: None,
        pass: None,
    };
    let manifest_text: String = stringify_compact(&workflow.hooks.manifest_value(&facts));
    let manifest: Value = serde_json::from_str(manifest_text.as_str()).expect("manifest is JSON");
    let mut limits: Map<String, Value> = Map::new();
    limits.insert(
        String::from("memory"),
        Value::String(definition.limits.memory.clone()),
    );
    limits.insert(String::from("cpus"), count_json(definition.limits.cpus));
    limits.insert(
        String::from("pidsLimit"),
        Value::from(definition.limits.pids_limit),
    );
    let pass_one: Value = match workflow.preparation.pass_one.as_ref() {
        Some(found) => {
            let mut object: Map<String, Value> = Map::new();
            object.insert(
                String::from("command"),
                strings_json(found.command.as_slice()),
            );
            Value::Object(object)
        }
        None => Value::Null,
    };
    let mut hooks: Map<String, Value> = Map::new();
    for name in ["baselineProof", "beforeBuild", "afterReport", "manifest"] {
        hooks.insert(String::from(name), Value::String(String::from("function")));
    }
    let mut value: Map<String, Value> = Map::new();
    value.insert(
        String::from("testImage"),
        Value::String(definition.test_image.clone()),
    );
    value.insert(
        String::from("mutationImage"),
        Value::String(definition.mutation_image.clone()),
    );
    value.insert(
        String::from("testImageHint"),
        Value::String(definition.test_image_hint.clone()),
    );
    value.insert(
        String::from("scratchBase"),
        Value::String(definition.scratch_base.clone()),
    );
    value.insert(
        String::from("keyParts"),
        strings_json(workflow.key_parts.as_slice()),
    );
    value.insert(
        String::from("contextPrefix"),
        Value::String(definition.context_prefix.clone()),
    );
    value.insert(
        String::from("evidenceRoot"),
        Value::String(definition.evidence_root.clone()),
    );
    value.insert(
        String::from("evidencePrefix"),
        Value::String(definition.evidence_prefix.clone()),
    );
    value.insert(String::from("limits"), Value::Object(limits));
    value.insert(
        String::from("containerReport"),
        Value::String(definition.container_report.clone()),
    );
    value.insert(
        String::from("command"),
        strings_json(definition.command.as_slice()),
    );
    value.insert(String::from("passOne"), pass_one);
    value.insert(String::from("hooks"), Value::Object(hooks));
    value.insert(String::from("manifest"), manifest);
    let mut outer: Map<String, Value> = Map::new();
    outer.insert(String::from("ok"), Value::Bool(true));
    outer.insert(String::from("value"), Value::Object(value));
    outer.insert(String::from("lines"), strings_json(lines));
    outer.insert(String::from("stderr"), strings_json(errors));
    outer.insert(String::from("runCampaignCalls"), Value::from(1));
    return Value::Object(outer);
}

/// Build the captured rejection value from one composition error.
fn rejection_value(
    name: &str,
    message: &str,
    lines: &[String],
    errors: &[String],
) -> Value {
    let mut error: Map<String, Value> = Map::new();
    error.insert(String::from("name"), Value::String(String::from(name)));
    error.insert(
        String::from("message"),
        Value::String(String::from(message)),
    );
    let mut value: Map<String, Value> = Map::new();
    value.insert(String::from("error"), Value::Object(error));
    value.insert(String::from("lines"), strings_json(lines));
    value.insert(String::from("stderr"), strings_json(errors));
    value.insert(String::from("ok"), Value::Bool(false));
    value.insert(String::from("runCampaignCalls"), Value::from(0));
    return Value::Object(value);
}

/// Replay every definition composition case.
pub fn replay(fixture: &JsonValue) {
    let cases = fixture["cases"]
        .as_array()
        .expect("fixture cases are an array");
    for test_case in cases {
        if text(test_case, "operation") != "definition" {
            continue;
        }
        let id: &str = text(test_case, "id");
        let case_input: &Value = &test_case["input"];
        let folder = materialize_case(case_input);
        let root_text: String = folder.path().to_string_lossy().into_owned();
        let repo_root: String = repository_root_text();
        let (state, effects) = recording_effects(fixture, case_input);
        let outcome = build_case_workflow(case_input, folder.path(), effects);
        let actual: Value = match outcome {
            Ok(workflow) => summary_value(
                &workflow,
                state.lines_snapshot().as_slice(),
                state.errors_snapshot().as_slice(),
            ),
            Err(error) => rejection_value(
                error.name(),
                error.to_string().as_str(),
                state.lines_snapshot().as_slice(),
                state.errors_snapshot().as_slice(),
            ),
        };
        let normalized: Value = normalize_value(&actual, root_text.as_str(), repo_root.as_str());
        assert_json_equal(&normalized, &test_case["expected"], id);
    }
}
