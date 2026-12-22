//! What:
//!  Pure-operation dispatch for the source-group-map layout cases.
//! Why:
//!  Each captured pure case names a layout reader or path helper,
//!  and this module runs the matching Rust function and builds the captured outcome shape.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! const actual = actualOf(testCase);
//! ```

/// Import the layout block readers and path helpers.
use git_policy_cli_container_tests::source_groups_layout_block_record::{
    ALLOW_LIST_FOLDER,
    CORE_RUST_FOLDER,
    ERROR_SEVERITY,
    FILE_RULE,
    FILE_RULE_LIST_FILE,
    FOLDER_RULE,
    FOLDER_RULE_LIST_FILE,
    LAYOUT_BLOCK_PREFIX,
    RUST_SOURCE_ENDING,
    allow_list_of,
    block_of,
    crate_glob_of,
    packages_of,
    rule_of,
};
/// Import the configuration constants and reader.
use git_policy_cli_container_tests::source_groups_layout_configuration::{
    CONFIGURATION_FILE,
    COVERED_PACKAGES,
};
/// Import the JSONC block reader.
use git_policy_cli_container_tests::source_groups_layout_jsonc::configuration_blocks_of;
/// Import JSON values and maps.
use serde_json::Value;

use super::source_groups_normalization::{
    error_outcome,
    success_outcome,
};
use super::source_groups_value_parsing::text_field;

/// Build a JSON array from borrow strings.
fn borrowed_strings(items: &[&str]) -> Value {
    return Value::Array(
        items
            .iter()
            .map(|item| return Value::String((*item).to_string()))
            .collect(),
    );
}

/// Run one layout pure operation,
/// or return nothing for another group.
pub fn run_layout_pure_case(
    name: &str,
    operation: &str,
    input: &Value,
    root: &str,
) -> Option<Value> {
    return match operation {
        "layout.constants" => {
            let mut map = serde_json::Map::new();
            if name == "layout-block-constants" {
                let _ = map.insert(
                    "LAYOUT_BLOCK_PREFIX".to_string(),
                    Value::String(LAYOUT_BLOCK_PREFIX.to_string()),
                );
                let _ = map.insert(
                    "CORE_RUST_FOLDER".to_string(),
                    Value::String(CORE_RUST_FOLDER.to_string()),
                );
                let _ = map.insert(
                    "RUST_SOURCE_ENDING".to_string(),
                    Value::String(RUST_SOURCE_ENDING.to_string()),
                );
                let _ = map.insert(
                    "FOLDER_RULE".to_string(),
                    Value::String(FOLDER_RULE.to_string()),
                );
                let _ = map.insert(
                    "FILE_RULE".to_string(),
                    Value::String(FILE_RULE.to_string()),
                );
                let _ = map.insert(
                    "ERROR_SEVERITY".to_string(),
                    Value::String(ERROR_SEVERITY.to_string()),
                );
                let _ = map.insert(
                    "ALLOW_LIST_FOLDER".to_string(),
                    Value::String(ALLOW_LIST_FOLDER.to_string()),
                );
                let _ = map.insert(
                    "FOLDER_RULE_LIST_FILE".to_string(),
                    Value::String(FOLDER_RULE_LIST_FILE.to_string()),
                );
                let _ = map.insert(
                    "FILE_RULE_LIST_FILE".to_string(),
                    Value::String(FILE_RULE_LIST_FILE.to_string()),
                );
            } else {
                let _ = map.insert(
                    "COVERED_PACKAGES".to_string(),
                    borrowed_strings(COVERED_PACKAGES),
                );
                let _ = map.insert(
                    "CONFIGURATION_FILE".to_string(),
                    Value::String(CONFIGURATION_FILE.to_string()),
                );
            }
            Some(success_outcome(Value::Object(map)))
        }
        "layout.configurationBlocksOf" => {
            let text: String = text_field(input, "text");
            match configuration_blocks_of(&text) {
                Ok(blocks) => Some(success_outcome(Value::Array(blocks))),
                Err(error) => Some(error_outcome(
                    error.name(),
                    error.message().to_string(),
                    None,
                    root,
                )),
            }
        }
        "layout.blockOf" => {
            let json_text: String = text_field(input, "valueJson");
            let value: Value = serde_json::from_str(&json_text).expect("valueJson is valid JSON");
            let block = block_of(&value);
            let mut map = serde_json::Map::new();
            let _ = map.insert("name".to_string(), Value::String(block.name));
            let _ = map.insert(
                "files".to_string(),
                Value::Array(
                    block
                        .files
                        .iter()
                        .map(|item| return Value::String(item.clone()))
                        .collect(),
                ),
            );
            let _ = map.insert("rules".to_string(), Value::Object(block.rules));
            Some(success_outcome(Value::Object(map)))
        }
        "layout.ruleOf" => {
            let rules_text: String = text_field(input, "rulesJson");
            let rules_value: Value =
                serde_json::from_str(&rules_text).expect("rulesJson is valid JSON");
            let rules = match rules_value {
                Value::Object(found) => found,
                _ => serde_json::Map::new(),
            };
            let code: String = text_field(input, "code");
            let rule = rule_of(&rules, &code);
            Some(success_outcome(
                serde_json::to_value(rule).expect("rule serializes"),
            ))
        }
        "layout.packagesOf" => {
            let files_value = input["files"].as_array().expect("files are a list");
            let mut files: Vec<String> = Vec::new();
            for item in files_value {
                files.push(item.as_str().expect("file is a string").to_string());
            }
            let found: Vec<String> = packages_of(&files);
            Some(success_outcome(Value::Array(
                found
                    .iter()
                    .map(|item| return Value::String(item.clone()))
                    .collect(),
            )))
        }
        "layout.crateGlobOf" => {
            let job: String = text_field(input, "job");
            Some(success_outcome(Value::String(crate_glob_of(&job))))
        }
        "layout.allowListOf" => {
            let job: String = text_field(input, "job");
            let file: String = text_field(input, "file");
            Some(success_outcome(Value::String(allow_list_of(&job, &file))))
        }
        _ => None,
    };
}
