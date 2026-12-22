//! What:
//!  Replays the captured rewrite-text and braced-use cases.
//! Why:
//!  The TypeScript file asserts exact rewrite results on real inputs,
//!  so each is compared against its committed capture.

/// Import placement records and the braced-use rewrite.
use git_policy_cli_container_tests::source_placement::FilePlacement;
use git_policy_cli_container_tests::source_move_path_braced_uses::braced_use_rewrites_of;
/// Import the rewrite-text input,
/// rewrite function and rewrite type.
use git_policy_cli_container_tests::source_move_path_rewrite_text::RewriteTextInput;
use git_policy_cli_container_tests::source_move_path_rewrite_text::rewrite_text;
use git_policy_cli_container_tests::source_move_path_types::PathRewrite;
/// Import fixture helpers.
use super::fixture_files::ReplayedCase;
use super::fixture_files::disposable_temp;
use super::fixture_files::load_case;
/// Import outcome helpers.
use super::fixture_values::assert_captured;
use super::fixture_values::normalize_value;
use super::fixture_values::object_of;
/// Import JSON values.
use serde_json::Value;

/// Parse one JSON array of placement objects into placement records.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// request.placements as FilePlacement[];
/// ```
pub fn placements_from_json(value: &Value) -> Vec<FilePlacement> {
    // The parsed placement records.
    let mut placements: Vec<FilePlacement> = Vec::new();
    for item in value.as_array().map(Vec::as_slice).unwrap_or(&[]) {
        placements.push(FilePlacement {
            source: item["source"].as_str().expect("source").to_string(),
            module: item["module"].as_str().expect("module").to_string(),
            target: item["target"].as_str().expect("target").to_string(),
            target_module: item["targetModule"]
                .as_str()
                .expect("targetModule")
                .to_string(),
            target_folder: item["targetFolder"]
                .as_str()
                .expect("targetFolder")
                .to_string(),
            module_path: item["modulePath"]
                .as_str()
                .expect("modulePath")
                .to_string(),
            shelf: item
                .get("shelf")
                .and_then(Value::as_str)
                .map(str::to_string),
            crate_name: item["crate"].as_str().expect("crate").to_string(),
            rule: item["rule"].as_str().expect("rule").to_string(),
        });
    }
    return placements;
}

/// Parse one optional JSON array of path rewrites.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// request.paths as PathRewrite[] | undefined;
/// ```
fn rewrites_from_json(value: Option<&Value>) -> Vec<PathRewrite> {
    return match value {
        Some(array) => serde_json::from_value(array.clone()).expect("rewrites are valid JSON"),
        None => Vec::new(),
    };
}

/// Replay the captured rewrite-text case.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// rewriteText(request);
/// ```
pub fn replay_rewrite_text_case(case_name: &str) -> ReplayedCase {
    // The committed case JSON.
    let case: Value = load_case(case_name);
    // The request value the case holds.
    let request: &Value = case.get("request").expect("case carries request");
    // Imported placements the request names.
    let placements: Vec<FilePlacement> =
        placements_from_json(request.get("placements").unwrap_or(&Value::Null));
    // Imported path rewrites the request names.
    let paths: Vec<PathRewrite> = rewrites_from_json(request.get("paths"));
    // Optional re-export rewrites.
    let reexports: Vec<PathRewrite> = rewrites_from_json(request.get("reexports"));
    // Optional super-path rewrites.
    let super_rewrites: Vec<PathRewrite> = rewrites_from_json(request.get("superRewrites"));
    // Optional path-attribute rewrites.
    let path_attributes: Vec<PathRewrite> = rewrites_from_json(request.get("pathAttributes"));
    // Optional braced-use prefix rewrites.
    let braced_uses: Vec<PathRewrite> = rewrites_from_json(request.get("bracedUses"));
    // Optional declared path pairs.
    let declared_pairs: Vec<PathRewrite> = rewrites_from_json(request.get("declaredPairs"));
    // The rewritten text the pure function answers.
    let rewritten: String = rewrite_text(&RewriteTextInput {
        text: request["text"].as_str().expect("text"),
        folder: request["folder"].as_str().expect("folder"),
        source_folder: request.get("sourceFolder").and_then(Value::as_str),
        placements: placements.as_slice(),
        paths: paths.as_slice(),
        reexports: Some(reexports.as_slice()),
        super_rewrites: Some(super_rewrites.as_slice()),
        path_attributes: Some(path_attributes.as_slice()),
        includes: None,
        braced_uses: Some(braced_uses.as_slice()),
        declared_pairs: Some(declared_pairs.as_slice()),
        bare_folder: request
            .get("bareFolder")
            .and_then(Value::as_bool)
            .unwrap_or(false),
        the_folder_goes: request.get("theFolderGoes").and_then(Value::as_bool),
        names_every_target_folder: request
            .get("namesEveryTargetFolder")
            .and_then(Value::as_bool),
    });
    // The unnormalized outcome object.
    let raw: Value = object_of(vec![
        ("ok", Value::Bool(true)),
        ("value", Value::String(rewritten)),
    ]);
    // The normalized actual outcome.
    let outcome: Value = normalize_value(&raw, "");
    // The captured expected outcome.
    let expected: &Value = case.get("expected").expect("case carries expected outcome");
    assert_captured(case_name, &outcome, expected);
    return ReplayedCase {
        _temp: disposable_temp("rewrite-text"),
        root: String::new(),
        outcome,
        case,
    };
}

/// Replay the captured braced-use rewrite case.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// bracedUseRewritesOf(request);
/// ```
pub fn replay_braced_uses_case(case_name: &str) -> ReplayedCase {
    // The committed case JSON.
    let case: Value = load_case(case_name);
    // The request value the case holds.
    let request: &Value = case.get("request").expect("case carries request");
    // Imported placements the request names.
    let placements: Vec<FilePlacement> =
        placements_from_json(request.get("placements").unwrap_or(&Value::Null));
    // The unnormalized outcome object.
    let raw: Value = match braced_use_rewrites_of(
        request["text"].as_str().expect("text"),
        request["source"].as_str().expect("source"),
        request["oldFolder"].as_str().expect("oldFolder"),
        placements.as_slice(),
        request
            .get("theFolderGoes")
            .and_then(Value::as_bool)
            .unwrap_or(false),
    ) {
        Ok(rewrites) => object_of(vec![
            ("ok", Value::Bool(true)),
            (
                "value",
                serde_json::to_value(rewrites).expect("rewrites serialize"),
            ),
        ]),
        Err(refusal) => object_of(vec![
            ("ok", Value::Bool(false)),
            ("name", Value::String(refusal.name().to_string())),
            ("message", Value::String(refusal.message.clone())),
        ]),
    };
    // The normalized actual outcome.
    let outcome: Value = normalize_value(&raw, "");
    // The captured expected outcome.
    let expected: &Value = case.get("expected").expect("case carries expected outcome");
    assert_captured(case_name, &outcome, expected);
    return ReplayedCase {
        _temp: disposable_temp("braced-uses"),
        root: String::new(),
        outcome,
        case,
    };
}
