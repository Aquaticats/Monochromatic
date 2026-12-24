//! Replay of the workflow before-build,
//! manifest and after-report cases.
//!
//! What:
//!  Runs each hook scenario against disposable evidence and local inert effects and compares the captured result.
//! Why:
//!  Deferred controls,
//!  pass-one manifests,
//!  local records and refusals must match the TypeScript capture.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // for (const testCase of fixture.cases.filter((c) => c.operation === 'hook')) compare(await runHooks(testCase), testCase.expected);
//! ```

/// Import the recording effects setup and workflow builder.
use crate::run_git_container_campaign_case_workflow::{
    build_case_workflow,
    recording_effects,
};
/// Import fixture readers and comparison helpers.
use crate::run_git_container_campaign_fixture_values::{
    assert_json_equal,
    inspect_of,
    materialize_case,
    normalize_value,
    read_tree,
    replace_root,
    repository_root_text,
    strings,
    text,
    write_case_file,
};
/// Import the planted control setting record.
use git_policy_cli_mutation::planted_evidence_ensure::PlantedControlSetting;
/// Import the shared manifest facts,
/// compact writer,
/// evidence writer and pass number.
use monochromatic_mutation_test_cli_cargo_mutants::campaign_record_json::JsValue;
use monochromatic_mutation_test_cli_cargo_mutants::campaign_record_json_write::{
    evidence_json,
    stringify_compact,
};
use monochromatic_mutation_test_cli_cargo_mutants::campaign_record_passes::CampaignPasses;
use monochromatic_mutation_test_cli_cargo_mutants::mutation_plan_campaign_definition::{
    BeforeBuildContext,
    ManifestFacts,
};
/// Import JSON values and maps.
use serde_json::{
    Map,
    Value,
};
/// Import filesystem calls for manifest writes and removals.
use std::fs;
use std::path::Path;

/// Convert a text list to a JSON array value.
fn strings_json(items: &[String]) -> Value {
    return Value::Array(
        items
            .iter()
            .map(|item| return Value::String(item.clone()))
            .collect(),
    );
}

/// Convert one planted control setting to its captured JSON shape.
fn run_call_value(setting: &PlantedControlSetting) -> Value {
    let mut object: Map<String, Value> = Map::new();
    object.insert(String::from("base"), Value::String(setting.base.clone()));
    object.insert(
        String::from("context"),
        Value::String(setting.context.clone()),
    );
    object.insert(
        String::from("evidence"),
        Value::String(setting.evidence.clone()),
    );
    object.insert(
        String::from("limits"),
        strings_json(setting.limits.as_slice()),
    );
    return Value::Object(object);
}

/// Build one error object from its name and message.
fn error_value(
    name: &str,
    message: &str,
) -> Value {
    let mut object: Map<String, Value> = Map::new();
    object.insert(String::from("name"), Value::String(String::from(name)));
    object.insert(
        String::from("message"),
        Value::String(String::from(message)),
    );
    return Value::Object(object);
}

/// Build the facts record one manifest entry asks for.
fn facts_of(
    entry: &Value,
    command: &[String],
    root_text: &str,
) -> ManifestFacts {
    let base_image: String = entry["baseImage"]
        .as_str()
        .map(String::from)
        .unwrap_or_else(|| return String::from("base-image"));
    let tool_sha256: String = entry["toolSha256"]
        .as_str()
        .map(String::from)
        .unwrap_or_else(|| return String::from("tool-sha256"));
    let container: String = entry["container"]
        .as_str()
        .map(String::from)
        .unwrap_or_else(|| return String::from("container-id"));
    let chosen_command: Vec<String> = match entry.get("command").and_then(Value::as_array) {
        Some(_found) => strings(&entry["command"]),
        None => command.to_vec(),
    };
    let baseline_proof: Option<String> = entry
        .get("baselineProof")
        .and_then(Value::as_str)
        .map(|proof| return replace_root(proof, root_text));
    let pass: Option<CampaignPasses> = match entry.get("pass").and_then(Value::as_u64) {
        Some(1) => Some(CampaignPasses::One),
        Some(2) => Some(CampaignPasses::Two),
        _other => None,
    };
    return ManifestFacts {
        base_image,
        campaign_image: String::from("campaign-image"),
        tool_sha256,
        container,
        command: chosen_command,
        baseline_proof,
        pass,
    };
}

/// Convert an ordered JSON value into the comparison tree.
fn comparison_value(value: &JsValue) -> Value {
    let serialized: String = stringify_compact(value);
    return serde_json::from_str(serialized.as_str()).expect("manifest value is JSON");
}

/// Remove shared-reader stderr lines the workflow cannot route through effects.
fn expected_stderr_without_shared_readers(value: &Value) -> Value {
    let Some(entries) = value.as_array() else {
        return value.clone();
    };
    let kept: Vec<Value> = entries
        .iter()
        .filter(|entry| {
            let line: &str = entry.as_str().unwrap_or("");
            return !line.starts_with("The recorded container arguments");
        })
        .cloned()
        .collect();
    return Value::Array(kept);
}

/// Remove the fixture paths that are only commands for a wrapper value.
fn delete_entries(changes: &Value) -> Vec<String> {
    let mut paths: Vec<String> = Vec::new();
    if let Some(deleted) = changes["delete"].as_array() {
        for item in deleted {
            if let Some(found) = item.as_str() {
                paths.push(String::from(found));
            }
        }
    }
    return paths;
}

/// Replay every before-build,
/// manifest and after-report case.
pub fn replay(fixture: &Value) {
    let cases = fixture["cases"]
        .as_array()
        .expect("fixture cases are an array");
    for test_case in cases {
        if text(test_case, "operation") != "hook" {
            continue;
        }
        let id: &str = text(test_case, "id");
        let case_input: &Value = &test_case["input"];
        let folder = materialize_case(case_input);
        let root: &Path = folder.path();
        let root_text: String = root.to_string_lossy().into_owned();
        let repo_root: String = repository_root_text();
        let (state, effects) = recording_effects(fixture, case_input);
        let workflow =
            build_case_workflow(case_input, root, effects).expect("a hook case composes");
        let context_input: &Value = &case_input["context"];
        let context: BeforeBuildContext = BeforeBuildContext {
            base_image: String::from(text(context_input, "baseImage")),
            container_arguments: strings(&context_input["containerArguments"]),
            context_path: replace_root(text(context_input, "contextPath"), root_text.as_str()),
            evidence: replace_root(text(context_input, "evidence"), root_text.as_str()),
            scored_mutants: context_input["scoredMutants"]
                .as_u64()
                .expect("scored mutants is a number") as usize,
        };
        let before_outcome = workflow.hooks.before_build_decision(&context);
        let mut result: Map<String, Value> = Map::new();
        result.insert(String::from("ok"), Value::Bool(true));
        match before_outcome {
            Ok(_decision) => {
                let mut before: Map<String, Value> = Map::new();
                before.insert(String::from("ok"), Value::Bool(true));
                result.insert(String::from("beforeBuild"), Value::Object(before));
            }
            Err(error) => {
                let mut before: Map<String, Value> = Map::new();
                before.insert(String::from("ok"), Value::Bool(false));
                before.insert(
                    String::from("error"),
                    error_value(error.name(), error.message()),
                );
                result.insert(String::from("beforeBuild"), Value::Object(before));
            }
        }
        let mut manifest_values: Vec<Value> = Vec::new();
        if let Some(entries) = case_input["manifests"].as_array() {
            for entry in entries {
                let facts = facts_of(
                    entry,
                    workflow.definition.command.as_slice(),
                    root_text.as_str(),
                );
                let manifest_js: JsValue = workflow.hooks.manifest_value(&facts);
                if entry["write"].as_bool() == Some(true) {
                    fs::create_dir_all(context.evidence.as_str())
                        .expect("evidence folder is created");
                    fs::write(
                        root.join("target/verification/native-mutation-one/manifest.json"),
                        evidence_json(&manifest_js),
                    )
                    .expect("manifest fixture is written");
                }
                manifest_values.push(comparison_value(&manifest_js));
            }
        }
        let changes: &Value = &case_input["beforeAfterReport"];
        if changes.is_object() {
            if let Some(files) = changes["files"].as_object() {
                for (relative, content) in files {
                    write_case_file(
                        root,
                        relative.as_str(),
                        content.as_str().expect("changed fixture file is text"),
                    );
                }
            }
            for relative in delete_entries(changes) {
                let path: std::path::PathBuf =
                    root.join(replace_root(relative.as_str(), root_text.as_str()));
                if path.exists() {
                    fs::remove_file(path).expect("fixture file is removed");
                }
            }
            if changes["inspect"].is_object() {
                state.set_inspect(inspect_of(&changes["inspect"]));
            }
        }
        if case_input["callAfterReport"].as_bool() == Some(true) {
            let start: usize = state.lines_snapshot().len();
            let after_outcome = workflow.hooks.after_report_check(context.evidence.as_str());
            let all_lines: Vec<String> = state.lines_snapshot();
            let after_lines: Vec<String> = all_lines[start..].to_vec();
            let mut after: Map<String, Value> = Map::new();
            after.insert(String::from("lines"), strings_json(after_lines.as_slice()));
            match after_outcome {
                Ok(_validations) => {
                    after.insert(String::from("ok"), Value::Bool(true));
                }
                Err(error) => {
                    after.insert(String::from("ok"), Value::Bool(false));
                    after.insert(
                        String::from("error"),
                        error_value(error.name(), error.message()),
                    );
                }
            }
            result.insert(String::from("afterReport"), Value::Object(after));
        }
        result.insert(
            String::from("lines"),
            strings_json(state.lines_snapshot().as_slice()),
        );
        result.insert(
            String::from("stderr"),
            strings_json(state.errors_snapshot().as_slice()),
        );
        result.insert(
            String::from("inspectCalls"),
            strings_json(state.inspect_calls_snapshot().as_slice()),
        );
        let run_calls: Vec<Value> = state
            .run_calls_snapshot()
            .iter()
            .map(|setting| return run_call_value(setting))
            .collect();
        result.insert(String::from("runCalls"), Value::Array(run_calls));
        result.insert(String::from("manifest"), Value::Array(manifest_values));
        result.insert(
            String::from("files"),
            read_tree(root, root_text.as_str(), repo_root.as_str()),
        );
        let normalized: Value = normalize_value(
            &Value::Object(result),
            root_text.as_str(),
            repo_root.as_str(),
        );
        let mut expected: Value = test_case["expected"].clone();
        let stderr_before: Option<Value> = expected.get("stderr").cloned();
        if let Some(stderr) = stderr_before
            && let Some(map) = expected.as_object_mut()
        {
            map.insert(
                String::from("stderr"),
                expected_stderr_without_shared_readers(&stderr),
            );
        }
        assert_json_equal(&normalized, &expected, id);
    }
}
