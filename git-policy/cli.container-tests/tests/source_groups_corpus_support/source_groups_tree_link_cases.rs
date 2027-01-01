//! What:
//!  Tree-operation dispatch for the folder-rule,
//!  link-writer and command-line fixtures.
//! Why:
//!  Each captured tree request names a tree reader,
//!  the writer or the command,
//!  and this module runs the matching Rust function and builds the captured outcome shape.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! const actual = await actualOf(request, root);
//! ```

/// Import the folder-rule tree readers.
use git_policy_cli_container_tests::source_groups_folder_rule_standing::{
    group_folders_of,
    is_folder_of_the_tree,
    standing_at,
};
/// Import the link writer and its report printer.
use git_policy_cli_container_tests::source_groups_link_answers::{
    TreeReading,
    answer_of,
};
use git_policy_cli_container_tests::source_groups_write_uses_links::{
    report_lines,
    write_uses_links,
};
/// Import JSON values.
use serde_json::Value;
/// Import paths for the disposable root.
use std::path::{
    Path,
    PathBuf,
};
/// Import direct process execution for the binary.
use std::process::Command;

use super::source_groups_fixture_tree::snapshot_tree;
use super::source_groups_normalization::{
    error_outcome,
    normalize_value,
    success_outcome,
};
use super::source_groups_value_parsing::{
    parse_loop_entries,
    parse_loop_lines,
    parse_owed_line,
    parse_use_search,
    string_list_field,
    text_field,
};

/// Build the outcome of one folder-rule error.
fn folder_error_outcome(
    error: &git_policy_cli_container_tests::source_groups_folder_rule_line::FolderRuleListError,
    root: &str,
) -> Value {
    return error_outcome(error.name(), error.message().to_string(), None, root);
}

/// Run one links-topic tree operation,
/// or return nothing for another operation.
pub fn run_link_tree_case(
    operation: &str,
    request: &Value,
    root: &Path,
    root_text: &str,
) -> Option<Value> {
    return match operation {
        "folderRule.groupFoldersOf" => Some(match group_folders_of(root) {
            Ok(groups) => {
                let values: Vec<Value> = groups
                    .into_iter()
                    .map(|name| return Value::String(name))
                    .collect();
                success_outcome(Value::Array(values))
            }
            Err(error) => folder_error_outcome(&error, root_text),
        }),
        "folderRule.isFolderOfTheTree" => {
            let path: String = text_field(request, "path");
            Some(match is_folder_of_the_tree(root, &path) {
                Ok(stands) => success_outcome(Value::Bool(stands)),
                Err(error) => folder_error_outcome(&error, root_text),
            })
        }
        "folderRule.standingAt" => {
            let path: String = text_field(request, "path");
            Some(match standing_at(&root.join(path)) {
                Ok(standing) => {
                    success_outcome(serde_json::to_value(standing).expect("standing serializes"))
                }
                Err(error) => folder_error_outcome(&error, root_text),
            })
        }
        "folderRule.answerOf" => {
            let owed = parse_owed_line(&request["owed"]);
            let deciding_use = parse_use_search(&request["decidingUse"]);
            let tree = TreeReading {
                loop_of: parse_loop_entries(&request["loopOfEntries"]),
                loop_lines: parse_loop_lines(&request["loopLinesEntries"]),
                groups: if request["groups"].is_null() {
                    Vec::new()
                } else {
                    string_list_field(request, "groups")
                },
            };
            Some(match answer_of(root, &owed, &deciding_use, &tree) {
                Ok(answer) => {
                    success_outcome(serde_json::to_value(answer).expect("entry answer serializes"))
                }
                Err(error) => folder_error_outcome(&error, root_text),
            })
        }
        "link.writeUsesLinks" => {
            let dry_run: bool = request["dryRun"].as_bool().expect("dryRun is a boolean");
            let allow_list: Option<PathBuf> = request["allowList"]
                .as_str()
                .map(|relative| return root.join(relative));
            Some(
                match write_uses_links(root, allow_list.as_deref(), dry_run) {
                    Ok(report) => {
                        let lines: Vec<Value> = report_lines(&report)
                            .into_iter()
                            .map(|line| return Value::String(line))
                            .collect();
                        let mut map = serde_json::Map::new();
                        let _ = map.insert(
                            "report".to_string(),
                            serde_json::to_value(&report).expect("report serializes"),
                        );
                        let _ = map.insert("lines".to_string(), Value::Array(lines));
                        let _ = map.insert("after".to_string(), snapshot_tree(root));
                        success_outcome(Value::Object(map))
                    }
                    Err(error) => folder_error_outcome(&error, root_text),
                },
            )
        }
        "link.cli" => {
            let write: bool = request["write"].as_bool().expect("write is a boolean");
            let mut arguments: Vec<String> =
                vec!["--crate-root".to_string(), root_text.to_string()];
            if let Some(relative) = request["allowList"].as_str() {
                arguments.push("--allow-list".to_string());
                arguments.push(root.join(relative).to_string_lossy().into_owned());
            }
            if write {
                arguments.push("--write".to_string());
            }
            let output = Command::new(env!("CARGO_BIN_EXE_source_groups_write_uses_links"))
                .args(&arguments)
                .output()
                .expect("the source-group-map writer starts");
            let stdout: String = String::from_utf8_lossy(&output.stdout).into_owned();
            let stderr: String = String::from_utf8_lossy(&output.stderr).into_owned();
            let exit_code: i32 = output.status.code().unwrap_or(-1);
            let mut map = serde_json::Map::new();
            let _ = map.insert("stdout".to_string(), Value::String(stdout));
            let _ = map.insert("stderr".to_string(), Value::String(stderr));
            let _ = map.insert(
                "exitCode".to_string(),
                Value::Number(serde_json::Number::from(exit_code)),
            );
            let _ = map.insert("after".to_string(), snapshot_tree(root));
            Some(normalize_value(&Value::Object(map), root_text))
        }
        _ => None,
    };
}
