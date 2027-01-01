//! What:
//!  Pure-operation dispatch for the source-group-map folder-rule cases.
//! Why:
//!  Each captured pure case names a folder-rule reader or loop calculation,
//!  and this module runs the matching Rust function and builds the captured outcome shape.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! const actual = actualOf(testCase);
//! ```

/// Import the allow-list line readers.
use git_policy_cli_container_tests::source_groups_folder_rule_line::{
    read_the_list,
    use_naming_the_folder,
    use_of_the_pair,
};
/// Import the loop helpers.
use git_policy_cli_container_tests::source_groups_folder_rule_loops::{
    loop_lines_of,
    loops_of,
};
/// Import the tree path helpers.
use git_policy_cli_container_tests::source_groups_folder_rule_standing::{
    is_ancestor_of,
    link_of,
    no_group_folder_note,
};
/// Import the link-answer deciding-use reader.
use git_policy_cli_container_tests::source_groups_link_answers::deciding_use_of;
/// Import JSON values.
use serde_json::Value;
/// Import path types for the link plan input.
use std::path::Path;

use super::source_groups_normalization::{
    error_outcome,
    success_outcome,
};
use super::source_groups_value_parsing::{
    parse_loop_entries,
    parse_owed_line,
    parse_use_lines,
    text_field,
};

/// Run one folder-rule pure operation,
/// or return nothing for another group.
pub fn run_folder_rule_pure_case(
    operation: &str,
    input: &Value,
    root: &str,
) -> Option<Value> {
    return match operation {
        "folderRule.readTheList" => {
            let text: String = text_field(input, "text");
            let path: String = text_field(input, "path");
            match read_the_list(&text, &path) {
                Ok(reading) => Some(success_outcome(
                    serde_json::to_value(reading).expect("list reading serializes"),
                )),
                Err(error) => Some(error_outcome(
                    error.name(),
                    error.message().to_string(),
                    None,
                    root,
                )),
            }
        }
        "folderRule.useOfThePair" => {
            let uses = parse_use_lines(&input["uses"]);
            let from: String = text_field(input, "from");
            let to: String = text_field(input, "to");
            let found = use_of_the_pair(&uses, &from, &to);
            Some(success_outcome(
                serde_json::to_value(found).expect("use search serializes"),
            ))
        }
        "folderRule.useNamingTheFolder" => {
            let uses = parse_use_lines(&input["uses"]);
            let folder: String = text_field(input, "folder");
            let found = use_naming_the_folder(&uses, &folder);
            Some(success_outcome(
                serde_json::to_value(found).expect("use search serializes"),
            ))
        }
        "folderRule.isAncestorOf" => {
            let ancestor: String = text_field(input, "ancestor");
            let folder: String = text_field(input, "folder");
            Some(success_outcome(Value::Bool(is_ancestor_of(
                &ancestor, &folder,
            ))))
        }
        "folderRule.linkOf" => {
            let crate_root: String = text_field(input, "crateRoot");
            let from: String = text_field(input, "from");
            let to: String = text_field(input, "to");
            let plan = link_of(Path::new(&crate_root), &from, &to);
            Some(success_outcome(
                serde_json::to_value(plan).expect("link plan serializes"),
            ))
        }
        "folderRule.noGroupFolderNote" => {
            Some(success_outcome(Value::String(no_group_folder_note())))
        }
        "folderRule.loopsOf" => {
            let uses = parse_use_lines(&input["uses"]);
            let marks: Vec<Value> = loops_of(&uses)
                .into_iter()
                .map(|(name, mark)| {
                    return Value::Array(vec![Value::String(name), Value::from(mark as u64)]);
                })
                .collect();
            Some(success_outcome(Value::Array(marks)))
        }
        "folderRule.loopLinesOf" => {
            let uses = parse_use_lines(&input["uses"]);
            let loop_of = parse_loop_entries(&input["loopOfEntries"]);
            let lines: Vec<Value> = loop_lines_of(&uses, &loop_of)
                .into_iter()
                .map(|(mark, held)| {
                    let held_values: Vec<Value> = held
                        .into_iter()
                        .map(|line| return Value::from(line as u64))
                        .collect();
                    return Value::Array(vec![Value::from(mark as u64), Value::Array(held_values)]);
                })
                .collect();
            Some(success_outcome(Value::Array(lines)))
        }
        "folderRule.decidingUseOf" => {
            let uses = parse_use_lines(&input["uses"]);
            let owed = parse_owed_line(&input["owed"]);
            let found = deciding_use_of(&uses, &owed);
            Some(success_outcome(
                serde_json::to_value(found).expect("use search serializes"),
            ))
        }
        _ => None,
    };
}

/// What:
///  A folder path ending in a slash names its folder,
///  as Node's `path.posix.basename` answers,
///  so the link is named after the folder and not left empty.
/// Why:
///  The link plan names the entry after the target folder's last segment.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// expect(linkOf({ crateRoot: "/c", from: "src/native/a", to: "src/native/b/" }).entryPath).toBe("src/native/a/uses/b");
/// ```
#[test]
fn link_of_takes_the_folder_base_name_as_node_posix_basename() {
    // Node.js v26.15.1: path.posix.basename("src/native/b/") is "b".
    let plan = link_of(Path::new("/c"), "src/native/a", "src/native/b/");
    assert_eq!(plan.entry_path, "src/native/a/uses/b");
}
