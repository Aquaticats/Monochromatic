//! What:
//!  Tree-operation dispatch for the group-record and layout fixtures.
//! Why:
//!  Each captured tree request names a reader or checker over a disposable root,
//!  and this module runs the matching Rust function and builds the captured outcome shape.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! const actual = await actualOf(topic, request, root);
//! ```

/// Import the group checker.
use git_policy_cli_container_tests::source_groups_group_check::{
    check_the_group_of_the_placement_data,
    findings_of_the_group,
};
/// Import group record reading.
use git_policy_cli_container_tests::source_groups_group_record::{
    GroupRecordReadError,
    read_group_record,
};
/// Import row-source reading.
use git_policy_cli_container_tests::source_groups_group_row_sources::read_the_group_of_each_target_folder;
/// Import layout block faults and list standing.
use git_policy_cli_container_tests::source_groups_layout_block_faults::faults_of_block;
use git_policy_cli_container_tests::source_groups_layout_block_record::list_stands;
/// Import the layout configuration reader.
use git_policy_cli_container_tests::source_groups_layout_configuration::layout_blocks_reading_of;
/// Import JSON values and maps.
use serde_json::Value;
/// Import paths for the disposable root.
use std::path::Path;

use super::source_groups_normalization::{
    error_outcome,
    normalize_text,
    normalize_value,
    success_outcome,
};
use super::source_groups_ordered_group_serialization::{
    serialize_ordered_group,
    serialize_read,
};
use super::source_groups_value_parsing::{
    string_list_field,
    text_field,
};

/// Build the raw refusal record of one group-record read error.
fn group_error_value(
    error: &GroupRecordReadError,
    root: &str,
) -> Value {
    let mut map = serde_json::Map::new();
    let _ = map.insert(
        "name".to_string(),
        Value::String(error.name().to_string()),
    );
    let _ = map.insert(
        "message".to_string(),
        Value::String(normalize_text(&error.message(), root)),
    );
    if let GroupRecordReadError::Record(_) = error {
        let findings: Vec<Value> = error
            .findings()
            .iter()
            .map(|finding| return Value::String(finding.clone()))
            .collect();
        let _ = map.insert("findings".to_string(), Value::Array(findings));
    }
    return normalize_value(&Value::Object(map), root);
}

/// Build the refusal outcome of one group-record read error.
fn group_error_outcome(
    error: &GroupRecordReadError,
    root: &str,
) -> Value {
    let findings: Option<Vec<String>> = match error {
        GroupRecordReadError::Record(_) => Some(error.findings().to_vec()),
        GroupRecordReadError::Failed { .. } => None,
    };
    return error_outcome(error.name(), error.message(), findings, root);
}

/// Build the check outcome value of one group record and placement.
fn check_outcome(
    group: &git_policy_cli_container_tests::source_groups_group_record::OrderedGroupRecord,
    placement: &git_policy_cli_container_tests::source_groups_group_row_sources::PlacementLists,
    root: &str,
) -> Value {
    return match check_the_group_of_the_placement_data(group, placement) {
        Ok(()) => success_outcome(Value::Null),
        Err(error) => error_outcome(
            error.name(),
            error.to_string(),
            Some(error.findings().to_vec()),
            root,
        ),
    };
}

/// Run one group or layout tree operation,
/// or return nothing for another topic.
pub fn run_group_layout_tree_case(
    operation: &str,
    request: &Value,
    root: &Path,
    root_text: &str,
) -> Option<Value> {
    return match operation {
        "group.findingsAndCheckFromRoot" => {
            let actual: Value = match read_the_group_of_each_target_folder(root) {
                Ok(read) => {
                    let findings: Vec<String> = findings_of_the_group(
                        &read.the_group,
                        &read.placement,
                    );
                    let finding_values: Vec<Value> = findings
                        .iter()
                        .map(|finding| return Value::String(finding.clone()))
                        .collect();
                    let check: Value = check_outcome(&read.the_group, &read.placement, root_text);
                    let mut map = serde_json::Map::new();
                    let _ = map.insert(
                        "findings".to_string(),
                        Value::Array(finding_values),
                    );
                    let _ = map.insert("check".to_string(), check);
                    normalize_value(&Value::Object(map), root_text)
                }
                Err(error) => {
                    let mut map = serde_json::Map::new();
                    let _ = map.insert(
                        "readError".to_string(),
                        group_error_value(&error, root_text),
                    );
                    normalize_value(&Value::Object(map), root_text)
                }
            };
            Some(actual)
        }
        "group.readFromRoot" => Some(match read_the_group_of_each_target_folder(root) {
            Ok(read) => success_outcome(normalize_value(
                &serialize_read(&read.the_group, &read.placement),
                root_text,
            )),
            Err(error) => group_error_outcome(&error, root_text),
        }),
        "group.readRecord" => {
            let path: String = text_field(request, "path");
            Some(match read_group_record(&root.join(path)) {
                Ok(group) => success_outcome(serialize_ordered_group(&group)),
                Err(error) => group_error_outcome(&error, root_text),
            })
        }
        "layout.layoutBlocksReadingOf" => {
            let covered: Option<Vec<String>> = if request["covered"].is_null() {
                None
            } else {
                Some(string_list_field(request, "covered"))
            };
            let reading = layout_blocks_reading_of(root, covered.as_deref());
            Some(success_outcome(
                serde_json::to_value(reading).expect("layout reading serializes"),
            ))
        }
        "layout.listStands" => {
            let path: String = text_field(request, "path");
            let standing = list_stands(&root.join(path));
            Some(success_outcome(
                serde_json::to_value(standing).expect("list standing serializes"),
            ))
        }
        "layout.faultsOfBlock" => {
            let job: String = text_field(request, "job");
            let block: String = text_field(request, "block");
            let files: Vec<String> = string_list_field(request, "files");
            let rules = match &request["rules"] {
                Value::Object(found) => found.clone(),
                _ => serde_json::Map::new(),
            };
            let faults = faults_of_block(&job, &block, &files, &rules, root);
            Some(success_outcome(
                serde_json::to_value(faults).expect("block faults serialize"),
            ))
        }
        _ => None,
    };
}
