//! What:
//!  Dispatch of the pure file-list and entry-line fixture operations.
//! Why:
//!  These operations take only text and records,
//!  so they answer the captured JSON without touching a disposable folder.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // return fileList.indexListOf({ text: input.text });
//! ```

/// Import the outcome helpers and input readers.
use super::super::success_outcome;
use super::input_records::text_of;
/// Import the file-list operations.
use git_policy_cli_container_tests::source_move_index_dependency_order::dependency_order;
use git_policy_cli_container_tests::source_move_index_file_list::{
    doc_entries_of,
    entry_line,
    index_list_of,
    index_with_entries,
    index_with_list,
};
/// Import the narrow target block record.
use git_policy_cli_container_tests::source_move_index_types::{
    TargetBlock,
    TargetFolderFile,
};

/// Run one file-list operation,
/// answering nothing when the operation belongs to another module.
pub(crate) fn run_file_list_operation(
    operation: &str,
    input: &serde_json::Value,
) -> Option<serde_json::Value> {
    return match operation {
        "indexListOf" => Some(success_outcome(
            serde_json::to_value(index_list_of(&text_of(input, "text")))
                .expect("index list serializes"),
        )),
        "dependencyOrder" => {
            let mut files: Vec<TargetFolderFile> = Vec::new();
            if let Some(entries) = input["files"].as_array() {
                for entry in entries {
                    files.push(TargetFolderFile {
                        name: entry["name"].as_str().unwrap_or("").to_string(),
                        module: entry["module"].as_str().unwrap_or("").to_string(),
                        text: entry["text"].as_str().unwrap_or("").to_string(),
                    });
                }
            }
            Some(success_outcome(
                serde_json::to_value(dependency_order(&files))
                    .expect("dependency order serializes"),
            ))
        }
        "indexWithList" => {
            let mut order: Vec<String> = Vec::new();
            if let Some(entries) = input["order"].as_array() {
                for entry in entries {
                    if let Some(text) = entry.as_str() {
                        order.push(text.to_string());
                    }
                }
            }
            let block: Option<TargetBlock> = input["block"].as_object().map(|_| {
                return serde_json::from_value(input["block"].clone())
                    .expect("block matches the typed record");
            });
            Some(success_outcome(serde_json::Value::String(index_with_list(
                &text_of(input, "text"),
                &order,
                block.as_ref(),
            ))))
        }
        "entryLine" => Some(success_outcome(serde_json::Value::String(entry_line(
            &text_of(input, "name"),
            &text_of(input, "sentence"),
        )))),
        "docEntriesOf" => Some(success_outcome(
            serde_json::to_value(doc_entries_of(&text_of(input, "text")))
                .expect("doc entries serialize"),
        )),
        "indexWithEntries" => {
            let mut entries: Vec<Vec<String>> = Vec::new();
            if let Some(rows) = input["entries"].as_array() {
                for row in rows {
                    let mut lines: Vec<String> = Vec::new();
                    if let Some(items) = row.as_array() {
                        for item in items {
                            if let Some(text) = item.as_str() {
                                lines.push(text.to_string());
                            }
                        }
                    }
                    entries.push(lines);
                }
            }
            Some(success_outcome(serde_json::Value::String(
                index_with_entries(&text_of(input, "text"), &entries),
            )))
        }
        _ => None,
    };
}
