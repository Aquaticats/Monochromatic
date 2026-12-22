//! Test-only replay of the captured pure-function fixture cases.

use crate::source_move_sweep_support_fixture::materialize_named_tree;
use crate::source_move_sweep_support_fixture::parse_placement_answer;
use crate::source_move_sweep_support_fixture::read_json;
use crate::source_move_sweep_support_pure_data::decided_of;
use crate::source_move_sweep_support_pure_data::group_of;
use crate::source_move_sweep_support_pure_data::number_value;
use crate::source_move_sweep_support_pure_data::object_of;
use crate::source_move_sweep_support_pure_data::placement_data_of;
use crate::source_move_sweep_support_pure_data::string_array;
use crate::source_move_sweep_support_pure_data::strings_of;
use crate::source_move_sweep_support_pure_data::options_value;
use crate::source_move_sweep_support_pure_data::uses_of;
use git_policy_cli_container_tests::source_move_sweep_failure::SweepFailure;
use git_policy_cli_container_tests::source_move_sweep_failure::refusal_of;
use git_policy_cli_container_tests::source_move_sweep_folders_placed::already_at_its_target;
use git_policy_cli_container_tests::source_move_sweep_folders_placed::named_folders;
use git_policy_cli_container_tests::source_move_sweep_folders_placed::row_folders_of;
use git_policy_cli_container_tests::source_move_sweep_folders_placed::target_folders_of;
use git_policy_cli_container_tests::source_move_sweep_folders_standing::folders_holding_placed_rust;
use git_policy_cli_container_tests::source_move_sweep_folders_standing::folders_standing;
use git_policy_cli_container_tests::source_move_sweep_folders_standing::folders_that_hold_rust;
use git_policy_cli_container_tests::source_move_sweep_folders_standing::resolved_source_folders;
use git_policy_cli_container_tests::source_move_sweep_folders_standing::segments_of;
use git_policy_cli_container_tests::source_move_sweep_folders_visits::folders_named;
use git_policy_cli_container_tests::source_move_sweep_folders_visits::folders_placed;
use git_policy_cli_container_tests::source_move_sweep_folders_visits::unnamed_folders;
use git_policy_cli_container_tests::source_move_sweep_options::WordDefaults;
use git_policy_cli_container_tests::source_move_sweep_options::parse_sweep_words;
use git_policy_cli_container_tests::source_move_sweep_order::folder_uses;
use git_policy_cli_container_tests::source_move_sweep_order::folders_bottom_first;
use serde_json::Value;
use std::collections::BTreeMap;

fn actual_of(case: &Value) -> Value {
    let operation: &str = case
        .get("operation")
        .and_then(Value::as_str)
        .expect("pure case operation");
    let input: &Value = case.get("input").unwrap_or(&Value::Null);
    return match operation {
        "foldersBottomFirst" => {
            let folders: Vec<String> = strings_of(input.get("folders").unwrap_or(&Value::Null));
            let uses = uses_of(input.get("uses").unwrap_or(&Value::Null));
            return string_array(&folders_bottom_first(&folders, &uses));
        }
        "folderUses" => {
            let tree_name: &str = input
                .get("tree")
                .and_then(Value::as_str)
                .expect("tree name");
            let temp = materialize_named_tree(tree_name);
            let folders: Vec<String> = strings_of(input.get("folders").unwrap_or(&Value::Null));
            let source_root: &str = input
                .get("sourceRoot")
                .and_then(Value::as_str)
                .unwrap_or("");
            let uses = folder_uses(temp.path(), source_root, &folders)
                .expect("folder uses reads");
            let mut pairs: Vec<Value> = Vec::new();
            for (folder, used) in &uses {
                pairs.push(Value::Array(vec![
                    Value::String(folder.clone()),
                    string_array(used),
                ]));
            }
            Value::Array(pairs)
        }
        "foldersPlaced" => {
            let folders: Vec<String> = strings_of(input.get("folders").unwrap_or(&Value::Null));
            let source_folders: Vec<String> =
                strings_of(input.get("sourceFolders").unwrap_or(&Value::Null));
            let target_folders: Vec<String> =
                strings_of(input.get("targetFolders").unwrap_or(&Value::Null));
            return string_array(&folders_placed(
                &folders,
                &source_folders,
                &target_folders,
            ));
        }
        "foldersNamed" => {
            let queued: Vec<String> = strings_of(input.get("queued").unwrap_or(&Value::Null));
            let targets: Vec<String> = strings_of(input.get("targets").unwrap_or(&Value::Null));
            let rows: Vec<String> = strings_of(input.get("rows").unwrap_or(&Value::Null));
            return string_array(&folders_named(&queued, &targets, &rows));
        }
        "unnamedFolders" => {
            let standing: Vec<String> = strings_of(input.get("standing").unwrap_or(&Value::Null));
            let named: Vec<String> = strings_of(input.get("named").unwrap_or(&Value::Null));
            return string_array(&unnamed_folders(&standing, &named));
        }
        "resolvedSourceFolders" => {
            let keys: Vec<String> = strings_of(input.get("keys").unwrap_or(&Value::Null));
            let standing: Vec<String> =
                strings_of(input.get("standing").unwrap_or(&Value::Null));
            let resolved = resolved_source_folders(&keys, &standing);
            return object_of(vec![
                ("folders", string_array(&resolved.folders)),
                ("missing", string_array(&resolved.missing)),
            ]);
        }
        "segmentsOf" => {
            let paths: Vec<String> = strings_of(input.get("paths").unwrap_or(&Value::Null));
            let mut values: Vec<Value> = Vec::new();
            for path in &paths {
                values.push(number_value(segments_of(path)));
            }
            return object_of(vec![("values", Value::Array(values))]);
        }
        "foldersStanding" => {
            let tree_name: &str = input
                .get("tree")
                .and_then(Value::as_str)
                .expect("tree name");
            let temp = materialize_named_tree(tree_name);
            let source_root: &str = input
                .get("sourceRoot")
                .and_then(Value::as_str)
                .unwrap_or("");
            let folders = folders_standing(temp.path(), source_root).expect("folders stand");
            return string_array(&folders);
        }
        "foldersHoldingPlacedRust" => {
            let tree_name: &str = input
                .get("tree")
                .and_then(Value::as_str)
                .expect("tree name");
            let temp = materialize_named_tree(tree_name);
            let source_root: &str = input
                .get("sourceRoot")
                .and_then(Value::as_str)
                .unwrap_or("");
            let mut placements: BTreeMap<String, ()> = BTreeMap::new();
            for module in strings_of(input.get("placements").unwrap_or(&Value::Null)) {
                let _old = placements.insert(module, ());
            }
            let folders = folders_holding_placed_rust(temp.path(), source_root, &placements)
                .expect("placed folders read");
            return string_array(&folders);
        }
        "foldersThatHoldRust" => {
            let tree_name: &str = input
                .get("tree")
                .and_then(Value::as_str)
                .expect("tree name");
            let temp = materialize_named_tree(tree_name);
            let source_root: &str = input
                .get("sourceRoot")
                .and_then(Value::as_str)
                .unwrap_or("");
            let folders = folders_that_hold_rust(temp.path(), source_root)
                .expect("Rust folders read");
            return string_array(&folders);
        }
        "alreadyAtItsTarget" => {
            let temp = materialize_named_tree("target");
            let answer = parse_placement_answer(input.get("answer").unwrap_or(&Value::Null));
            let at_target = already_at_its_target(temp.path(), &answer)
                .expect("already-at-target reads");
            Value::Bool(at_target)
        }
        "namedFolders" => {
            let data = placement_data_of(input.get("data").unwrap_or(&Value::Null));
            let group = group_of(input.get("group").unwrap_or(&Value::Null));
            let source_root: &str = input
                .get("sourceRoot")
                .and_then(Value::as_str)
                .unwrap_or("");
            let decided = decided_of(input.get("decided").unwrap_or(&Value::Null));
            return string_array(&named_folders(
                &data,
                group.as_ref(),
                source_root,
                decided.as_ref(),
            ));
        }
        "rowFoldersOf" => {
            let data = placement_data_of(input.get("data").unwrap_or(&Value::Null));
            let source_root: &str = input
                .get("sourceRoot")
                .and_then(Value::as_str)
                .unwrap_or("");
            return string_array(&row_folders_of(&data, source_root));
        }
        "targetFoldersOf" => {
            let data = placement_data_of(input.get("data").unwrap_or(&Value::Null));
            let source_root: &str = input
                .get("sourceRoot")
                .and_then(Value::as_str)
                .unwrap_or("");
            return string_array(&target_folders_of(&data, source_root));
        }
        "refusalOf" => {
            let error_kind: &str = input
                .get("errorKind")
                .and_then(Value::as_str)
                .unwrap_or("");
            let failure: SweepFailure = match error_kind {
                "refusal-move" => SweepFailure::Refusal("move refused".to_string()),
                "refusal-placement-data" => {
                    SweepFailure::PlacementData("data refused".to_string())
                }
                _other => SweepFailure::Other("other error".to_string()),
            };
            return match refusal_of(&failure) {
                git_policy_cli_container_tests::source_move_sweep_failure::CaughtRefusal::Refused {
                    message,
                } => object_of(vec![
                    ("kind", Value::String("refused".to_string())),
                    ("message", Value::String(message)),
                ]),
                git_policy_cli_container_tests::source_move_sweep_failure::CaughtRefusal::NotARefusal => {
                    object_of(vec![("kind", Value::String("not-a-refusal".to_string()))])
                }
            };
        }
        "optionsOf" => {
            let argv: Vec<String> = strings_of(input.get("argv").unwrap_or(&Value::Null));
            let defaults = WordDefaults {
                crate_root: input
                    .get("crateRoot")
                    .and_then(Value::as_str)
                    .unwrap_or("")
                    .to_string(),
                repository_root: input
                    .get("repositoryRoot")
                    .and_then(Value::as_str)
                    .unwrap_or("")
                    .to_string(),
            };
            return match parse_sweep_words(&defaults, &argv) {
                Ok(words) => options_value(&words),
                Err(refusal) => object_of(vec![
                    ("ok", Value::Bool(false)),
                    (
                        "error",
                        object_of(vec![
                            ("name", Value::String(refusal.name().to_string())),
                            ("message", Value::String(refusal.message.clone())),
                        ]),
                    ),
                ]),
            };
        }
        _other => panic!("unknown pure operation {operation}"),
    };
}

pub fn assert_pure_case(case: &Value) {
    let name: &str = case
        .get("name")
        .and_then(Value::as_str)
        .unwrap_or("unnamed");
    let expected: &Value = case.get("expected").unwrap_or(&Value::Null);
    let actual: Value = actual_of(case);
    assert_eq!(
        &actual,
        expected,
        "pure case {name} differs\nactual: {}\nexpected: {}",
        serde_json::to_string_pretty(&actual).expect("actual serializes"),
        serde_json::to_string_pretty(expected).expect("expected serializes")
    );
}

pub fn run_pure_named(name: &str) {
    let cases_path = crate::source_move_sweep_support_fixture::fixture_root()
        .join("cases/pure-cases.json");
    let corpus: Value = read_json(&cases_path);
    let cases: &Vec<Value> = corpus
        .get("cases")
        .and_then(Value::as_array)
        .expect("pure cases list");
    let mut found: Option<&Value> = None;
    for case in cases {
        if case.get("name").and_then(Value::as_str) == Some(name) {
            found = Some(case);
            break;
        }
    }
    let case: &Value = found.unwrap_or_else(|| panic!("pure case {name} is present"));
    assert_pure_case(case);
}
