//! What:
//!  Captured-fixture controls for repository options and seed files.
//! Why:
//!  The TypeScript capture pins default option fields,
//!  override pass-through and exact seeded file bytes.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // captured seedTexts and repositoryOptions cases
//! ```

use crate::commit_helper_hook_program::HookEvent;
use crate::concurrent_report_ledger_model::CapturedBytes;
use crate::concurrent_repository_model::{
    RepositoryHookMode,
    RepositoryHooks,
    RepositoryOptions,
    RepositoryWorktree,
    SeedFile,
};
use crate::scenario_worker_plans_repository_options::{
    RepositoryOverrides,
    repository_options,
    seed_texts,
};
use crate::seeded_random::SeededRandom;
use serde_json::Value;
use std::collections::BTreeMap;

/// Read one committed fixture file as JSON.
fn fixture(text: &str) -> Value {
    return serde_json::from_str(text).expect("the scenario worker plans fixture is JSON");
}

/// Parse exact bytes from the Node Buffer wire shape.
fn buffer_bytes(value: &Value) -> Vec<u8> {
    let captured: CapturedBytes =
        serde_json::from_value(value.clone()).expect("the captured bytes are a Buffer");
    return captured.0;
}

/// Parse worktree kind from a captured option word.
fn worktree_option(value: &Value) -> Option<RepositoryWorktree> {
    let word: &str = value.as_str().expect("a captured worktree word is text");
    return Some(RepositoryWorktree::from_word(word).expect("the captured worktree word is known"));
}

/// Parse hook source from a captured option word.
fn hooks_option(value: &Value) -> Option<RepositoryHooks> {
    let word: &str = value.as_str().expect("a captured hooks word is text");
    return Some(RepositoryHooks::from_word(word).expect("the captured hooks word is known"));
}

/// Parse hook event words into the closed typed set.
fn hook_event_option(value: &Value) -> Option<Vec<HookEvent>> {
    if value.is_null() {
        return None;
    }
    let entries: Vec<String> =
        serde_json::from_value(value.clone()).expect("hook events are strings");
    let mut events: Vec<HookEvent> = Vec::with_capacity(entries.len());
    for entry in entries {
        events.push(HookEvent::from_word(entry.as_str()).expect("the hook event word is known"));
    }
    return Some(events);
}

/// Parse the optional lint-staged hook mode word.
fn hook_mode_option(value: &Value) -> Option<RepositoryHookMode> {
    if value.is_null() {
        return None;
    }
    let word: &str = value.as_str().expect("the hook mode is text");
    assert_eq!(word, "lint-staged", "captured hook mode is lint-staged");
    return Some(RepositoryHookMode::LintStaged);
}

/// Parse optional boolean field from a captured option object.
fn boolean_option(value: &Value) -> Option<bool> {
    return value.as_bool();
}

/// Parse seed files from the Node Buffer wire shape.
fn seed_files_option(value: &Value) -> Vec<SeedFile> {
    let rows: Vec<Value> = serde_json::from_value(value.clone()).expect("seed files are a list");
    let mut files: Vec<SeedFile> = Vec::with_capacity(rows.len());
    for row in rows {
        let path: String = row["path"]
            .as_str()
            .expect("a seed file names its path")
            .to_owned();
        let bytes: Vec<u8> = buffer_bytes(&row["bytes"]);
        files.push(SeedFile {
            path,
            bytes,
        });
    }
    return files;
}

/// Build overrides from one captured input object.
fn overrides_from_case(input: &Value) -> RepositoryOverrides {
    let object: &serde_json::Map<String, Value> =
        input.as_object().expect("an option input is an object");
    let worktree: Option<RepositoryWorktree> = match object.get("worktree") {
        Some(value) => worktree_option(value),
        None => None,
    };
    let hooks: Option<RepositoryHooks> = match object.get("hooks") {
        Some(value) => hooks_option(value),
        None => None,
    };
    let hook_events: Option<Vec<HookEvent>> = match object.get("hookEvents") {
        Some(value) => hook_event_option(value),
        None => None,
    };
    let seed_files: Vec<SeedFile> = seed_files_option(&input["seedFiles"]);
    return RepositoryOverrides {
        worktree,
        hooks,
        hook_events,
        hook_mode: hook_mode_option(&input["hookMode"]),
        signing: boolean_option(&input["signing"]),
        editor_trailer: boolean_option(&input["editorTrailer"]),
        after_commit_records: boolean_option(&input["afterCommitRecords"]),
        seed_files,
    };
}

/// Parse the optional editor trailer field from an expected options object.
fn expected_editor_trailer(value: &Value) -> Option<bool> {
    if value.is_null() {
        return None;
    }
    return value.as_bool();
}

/// Verify every captured seedTexts case and exact file bytes.
#[test]
fn seed_texts_match_captured_cases() {
    let root: Value = fixture(include_str!(
        "../fixtures/scenario-worker-plans/seed_texts.json"
    ));
    let cases = root["cases"]
        .as_array()
        .expect("seed text cases are a list");
    for case in cases {
        let name: &str = case["name"].as_str().expect("a seed case names itself");
        let seed: u32 = u32::try_from(case["seed"].as_u64().expect("a seed is unsigned"))
            .expect("the seed fits u32");
        let paths: Vec<String> =
            serde_json::from_value(case["paths"].clone()).expect("seed paths are strings");
        let random: SeededRandom = SeededRandom::new(seed);
        let actual: Vec<SeedFile> =
            seed_texts(&random, paths.as_slice()).expect("seed text synthesis succeeds");
        let expected_rows = case["expected"]
            .as_array()
            .expect("expected seed files are a list");
        assert_eq!(actual.len(), expected_rows.len(), "{name} file count");
        for (file, expected) in actual.iter().zip(expected_rows.iter()) {
            let expected_path: &str = expected["path"].as_str().expect("expected path");
            assert_eq!(file.path, expected_path, "{name} path");
            let expected_bytes: Vec<u8> = buffer_bytes(&expected["bytes"]);
            assert_eq!(
                file.bytes, expected_bytes,
                "{name} bytes for {expected_path}"
            );
        }
    }
}

/// Verify every captured workerPaths case.
#[test]
fn worker_paths_match_captured_cases() {
    let root: Value = fixture(include_str!(
        "../fixtures/scenario-worker-plans/worker_paths.json"
    ));
    let cases = root["cases"]
        .as_array()
        .expect("worker path cases are a list");
    for case in cases {
        let name: &str = case["name"].as_str().expect("a path case names itself");
        let prefix: &str = case["prefix"]
            .as_str()
            .expect("a path case names its prefix");
        let count: f64 = case["count"].as_f64().expect("a path case names its count");
        let expected: Vec<String> =
            serde_json::from_value(case["expected"].clone()).expect("expected paths are strings");
        let actual: Vec<String> = crate::scenario_worker_plans_workers::worker_paths(prefix, count);
        assert_eq!(actual, expected, "{name} worker paths");
    }
}

/// Verify every captured disjointPlans case.
#[test]
fn disjoint_plans_match_captured_cases() {
    let root: Value = fixture(include_str!(
        "../fixtures/scenario-worker-plans/disjoint_plans.json"
    ));
    let cases = root["cases"]
        .as_array()
        .expect("disjoint plan cases are a list");
    for case in cases {
        let name: &str = case["name"].as_str().expect("a plan case names itself");
        let count: f64 = case["count"].as_f64().expect("a plan case names its count");
        let expected_rows = case["expected"]
            .as_array()
            .expect("expected plans are a list");
        let actual = crate::scenario_worker_plans_workers::disjoint_plans(count);
        assert_eq!(actual.len(), expected_rows.len(), "{name} plan count");
        for (plan, expected) in actual.iter().zip(expected_rows.iter()) {
            let expected_label: &str = expected["label"].as_str().expect("expected label");
            let expected_paths: Vec<String> = serde_json::from_value(expected["paths"].clone())
                .expect("expected plan paths are strings");
            assert_eq!(plan.label, expected_label, "{name} label");
            assert_eq!(
                plan.paths, expected_paths,
                "{name} paths for {expected_label}"
            );
        }
    }
}

/// Verify every captured repositoryOptions case and field presence.
#[test]
fn repository_options_match_captured_cases() {
    let root: Value = fixture(include_str!(
        "../fixtures/scenario-worker-plans/repository_options.json"
    ));
    let cases = root["cases"].as_array().expect("option cases are a list");
    for case in cases {
        let name: &str = case["name"].as_str().expect("an option case names itself");
        let input: &Value = &case["input"];
        let expected: &Value = &case["expected"];
        let overrides: RepositoryOverrides = overrides_from_case(input);
        let actual: RepositoryOptions = repository_options(overrides);
        let expected_worktree: RepositoryWorktree =
            worktree_option(&expected["worktree"]).expect("expected worktree is present");
        assert_eq!(actual.worktree, expected_worktree, "{name} worktree");
        let expected_hooks: RepositoryHooks =
            hooks_option(&expected["hooks"]).expect("expected hooks are present");
        assert_eq!(actual.hooks, expected_hooks, "{name} hooks");
        let expected_events: Vec<HookEvent> =
            hook_event_option(&expected["hookEvents"]).expect("expected hook events are present");
        assert_eq!(actual.hook_events, expected_events, "{name} hookEvents");
        assert_eq!(
            actual.hook_mode,
            hook_mode_option(&expected["hookMode"]),
            "{name} hookMode"
        );
        assert_eq!(
            actual.signing,
            expected["signing"]
                .as_bool()
                .expect("expected signing flag"),
            "{name} signing"
        );
        assert_eq!(
            actual.editor_trailer,
            expected_editor_trailer(&expected["editorTrailer"]),
            "{name} editorTrailer"
        );
        assert_eq!(
            actual.after_commit_records,
            expected_editor_trailer(&expected["afterCommitRecords"]),
            "{name} afterCommitRecords"
        );
        let expected_seed_files: Vec<SeedFile> = seed_files_option(&expected["seedFiles"]);
        assert_eq!(actual.seed_files, expected_seed_files, "{name} seedFiles");
        let mut actual_option_names: BTreeMap<&str, bool> = BTreeMap::new();
        actual_option_names.insert("hook_mode", actual.hook_mode.is_some());
        actual_option_names.insert("editor_trailer", actual.editor_trailer.is_some());
        actual_option_names.insert(
            "after_commit_records",
            actual.after_commit_records.is_some(),
        );
        let expected_option_presence: BTreeMap<&str, bool> = BTreeMap::from([
            (
                "after_commit_records",
                expected.get("afterCommitRecords").is_some(),
            ),
            ("editor_trailer", expected.get("editorTrailer").is_some()),
            ("hook_mode", expected.get("hookMode").is_some()),
        ]);
        assert_eq!(
            actual_option_names, expected_option_presence,
            "{name} optional fields"
        );
    }
}
