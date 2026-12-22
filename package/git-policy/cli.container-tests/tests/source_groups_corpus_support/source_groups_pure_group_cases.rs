//! What:
//!  Pure-operation dispatch for the source-group-map group-record cases.
//! Why:
//!  Each captured pure case names an operation and its input,
//!  and this module runs the matching Rust function and builds the captured outcome shape.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! const actual = actualOf(testCase);
//! ```

/// Import document-ordered JSON parsing.
use git_policy_cli_container_tests::crate_loop_json_order::ordered_json_from_str;
/// Import the checker functions.
use git_policy_cli_container_tests::source_groups_group_check::{
    check_the_group_of_the_placement_data,
    findings_of_the_group,
};
/// Import the lifts list reader.
use git_policy_cli_container_tests::source_groups_group_libraries::libraries_of;
/// Import group record readers.
use git_policy_cli_container_tests::source_groups_group_record::{
    THE_DECIDED_ROWS,
    THE_GROUP_FILE,
    THE_LIFTED_LIBRARIES,
    THE_PLACEMENT_DATA,
    group_of_record_ordered,
    is_a_record,
};
/// Import the row-source readers.
use git_policy_cli_container_tests::source_groups_group_row_sources::{
    decided_target_folders_of,
    target_folders_of,
};
/// Import the sentence rules.
use git_policy_cli_container_tests::source_groups_group_sentence_rules::{
    begins_as_placeholder,
    is_one_sentence,
    only_repeats_the_folder_name,
};
/// Import JSON values.
use serde_json::Value;

use super::source_groups_normalization::{
    error_outcome,
    success_outcome,
};
use super::source_groups_ordered_group_serialization::serialize_ordered_group;
use super::source_groups_value_parsing::{
    parse_group_entries,
    parse_placement,
    text_field,
};

/// Build a JSON array from strings.
fn strings_value(items: &[String]) -> Value {
    return Value::Array(
        items
            .iter()
            .map(|item| return Value::String(item.clone()))
            .collect(),
    );
}

/// Run one group-record pure operation,
/// or return nothing for another group.
pub fn run_group_pure_case(
    operation: &str,
    input: &Value,
    root: &str,
) -> Option<Value> {
    return match operation {
        "group.isOneSentence" => {
            let text: String = text_field(input, "text");
            Some(success_outcome(Value::Bool(is_one_sentence(&text))))
        }
        "group.beginsAsAPlaceholder" => {
            let sentence: String = text_field(input, "sentence");
            Some(success_outcome(Value::Bool(begins_as_placeholder(&sentence))))
        }
        "group.onlyRepeatsTheFolderName" => {
            let sentence: String = text_field(input, "sentence");
            let folder: String = text_field(input, "folder");
            Some(success_outcome(Value::Bool(
                only_repeats_the_folder_name(&sentence, &folder),
            )))
        }
        "group.constants" => {
            let mut map = serde_json::Map::new();
            let _ = map.insert(
                "THE_GROUP_FILE".to_string(),
                Value::String(THE_GROUP_FILE.to_string()),
            );
            let _ = map.insert(
                "THE_LIFTED_LIBRARIES".to_string(),
                Value::String(THE_LIFTED_LIBRARIES.to_string()),
            );
            let _ = map.insert(
                "THE_PLACEMENT_DATA".to_string(),
                Value::String(THE_PLACEMENT_DATA.to_string()),
            );
            let _ = map.insert(
                "THE_DECIDED_ROWS".to_string(),
                Value::String(THE_DECIDED_ROWS.to_string()),
            );
            Some(success_outcome(Value::Object(map)))
        }
        "group.isARecord" => {
            let json_text: String = text_field(input, "valueJson");
            let value: Value = serde_json::from_str(&json_text).expect("valueJson is valid JSON");
            Some(success_outcome(Value::Bool(is_a_record(&value))))
        }
        "group.librariesOf" => {
            let json_text: String = text_field(input, "parsedJson");
            let parsed = ordered_json_from_str(&json_text).expect("parsedJson is valid JSON");
            match libraries_of(&parsed) {
                Ok(lists) => {
                    let mut map = serde_json::Map::new();
                    let _ = map.insert("folded".to_string(), strings_value(&lists.folded));
                    let _ = map.insert("lifted".to_string(), strings_value(&lists.lifted));
                    Some(success_outcome(Value::Object(map)))
                }
                Err(error) => Some(error_outcome(
                    error.name(),
                    error.to_string(),
                    Some(error.findings().to_vec()),
                    root,
                )),
            }
        }
        "group.theGroupOfRecord" => {
            let json_text: String = text_field(input, "recordJson");
            let record = ordered_json_from_str(&json_text).expect("recordJson is valid JSON");
            match group_of_record_ordered(&record) {
                Ok(group) => Some(success_outcome(serialize_ordered_group(&group))),
                Err(error) => Some(error_outcome(
                    error.name(),
                    error.to_string(),
                    Some(error.findings().to_vec()),
                    root,
                )),
            }
        }
        "group.targetFoldersOf" => {
            let json_text: String = text_field(input, "afterTheReformatJson");
            let after = ordered_json_from_str(&json_text).expect("afterTheReformatJson is valid JSON");
            Some(success_outcome(strings_value(&target_folders_of(&after))))
        }
        "group.decidedTargetFoldersOf" => {
            let rows_value = input["rows"].as_array().expect("rows are a list");
            let mut pairs: Vec<(String, String)> = Vec::new();
            for row in rows_value {
                pairs.push((text_field(row, "crate"), text_field(row, "folder")));
            }
            Some(success_outcome(strings_value(&decided_target_folders_of(&pairs))))
        }
        "group.findingsAndCheck" => {
            let group = parse_group_entries(&input["theGroup"]);
            let placement = parse_placement(&input["placement"]);
            let findings: Vec<String> = findings_of_the_group(&group, &placement);
            let check_error: Value = match check_the_group_of_the_placement_data(&group, &placement) {
                Ok(()) => Value::Null,
                Err(error) => {
                    let mut error_map = serde_json::Map::new();
                    let _ = error_map.insert(
                        "name".to_string(),
                        Value::String(error.name().to_string()),
                    );
                    let _ = error_map.insert(
                        "message".to_string(),
                        Value::String(error.to_string()),
                    );
                    let _ = error_map.insert(
                        "findings".to_string(),
                        strings_value(error.findings()),
                    );
                    Value::Object(error_map)
                }
            };
            let mut value = serde_json::Map::new();
            let _ = value.insert("findings".to_string(), strings_value(&findings));
            let _ = value.insert("checkError".to_string(), check_error);
            Some(success_outcome(Value::Object(value)))
        }
        _ => None,
    };
}
