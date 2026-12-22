//! What:
//!  Reading the captured JSON placement,
//!  split-index and block records into the shared typed records.
//! Why:
//!  The captured corpus is plain JSON while the Rust operations take the typed records other modules share,
//!  so this boundary keeps every conversion in one flat module.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // const placements: FilePlacement[] = input.placements;
//! ```

/// Import the narrow target block record.
use git_policy_cli_container_tests::source_move_index_types::TargetBlock;
/// Import the shared placement records.
use git_policy_cli_container_tests::source_placement::{
    FilePlacement,
    PlacementAnswer,
    RetiredIndexTopDoc,
    SplitIndexPlacement,
};
/// Import serialization traits for the captured input records.
use serde::Deserialize;
/// Import ordered maps.
use std::collections::BTreeMap;

/// One captured file placement record.
#[derive(Debug, Clone, Deserialize)]
#[serde(rename_all = "camelCase")]
struct CapturedPlacement {
    source: String,
    module: String,
    target: String,
    target_module: String,
    target_folder: String,
    module_path: String,
    #[serde(default)]
    shelf: Option<String>,
    #[serde(rename = "crate")]
    crate_name: String,
    rule: String,
}

/// One captured split-index record.
#[derive(Debug, Clone, Deserialize)]
#[serde(rename_all = "camelCase")]
struct CapturedSplit {
    source: String,
    target_folder: String,
    target: String,
    module_path: String,
    text: String,
    #[serde(default)]
    carried: Vec<String>,
    #[serde(default)]
    reexported_names: Vec<String>,
    #[serde(default)]
    old_paragraph: String,
    #[serde(default)]
    old_note_after_the_list: String,
}

/// One captured retired-index top doc record.
#[derive(Debug, Clone, Deserialize)]
#[serde(rename_all = "camelCase")]
pub(crate) struct CapturedRetired {
    /// The old index's path under `src/`.
    pub(crate) source: String,
    /// The folder the index stood in.
    pub(crate) folder: String,
    /// The child folders its `mod` lines declared.
    pub(crate) children: Vec<String>,
    /// Its paragraph,
    /// note and pseudocode fence.
    pub(crate) top_doc: String,
}

/// Read one captured placement record.
pub(crate) fn placement_of_value(value: &serde_json::Value) -> FilePlacement {
    let captured: CapturedPlacement =
        serde_json::from_value(value.clone()).expect("captured placement matches the typed record");
    return FilePlacement {
        source: captured.source,
        module: captured.module,
        target: captured.target,
        target_module: captured.target_module,
        target_folder: captured.target_folder,
        module_path: captured.module_path,
        shelf: captured.shelf,
        crate_name: captured.crate_name,
        rule: captured.rule,
    };
}

/// Read every captured placement record.
pub(crate) fn placements_of(input: &serde_json::Value) -> Vec<FilePlacement> {
    let entries = match input["placements"].as_array() {
        Some(found) => found,
        None => return Vec::new(),
    };
    let mut placements: Vec<FilePlacement> = Vec::new();
    for entry in entries {
        placements.push(placement_of_value(entry));
    }
    return placements;
}

/// Read every captured split-index record.
pub(crate) fn split_indexes_of(input: &serde_json::Value) -> Vec<SplitIndexPlacement> {
    let entries = match input["splitIndexes"].as_array() {
        Some(found) => found,
        None => return Vec::new(),
    };
    let mut splits: Vec<SplitIndexPlacement> = Vec::new();
    for entry in entries {
        let captured: CapturedSplit = serde_json::from_value(entry.clone())
            .expect("captured split index matches the typed record");
        splits.push(SplitIndexPlacement {
            source: captured.source,
            target_folder: captured.target_folder,
            target: captured.target,
            module_path: captured.module_path,
            text: captured.text,
            carried: captured.carried,
            reexported_names: captured.reexported_names,
            old_paragraph: captured.old_paragraph,
            old_note_after_the_list: captured.old_note_after_the_list,
        });
    }
    return splits;
}

/// Read every captured retired top-doc record.
pub(crate) fn retired_top_docs_of(input: &serde_json::Value) -> Vec<RetiredIndexTopDoc> {
    let entries = match input["retiredIndexTopDocs"].as_array() {
        Some(found) => found,
        None => return Vec::new(),
    };
    let mut retired: Vec<RetiredIndexTopDoc> = Vec::new();
    for entry in entries {
        let captured: CapturedRetired = serde_json::from_value(entry.clone())
            .expect("captured retired index matches the typed record");
        retired.push(RetiredIndexTopDoc {
            source: captured.source,
            folder: captured.folder,
            children: captured.children,
            top_doc: captured.top_doc,
        });
    }
    return retired;
}

/// Build the placement answer the re-export planner reads.
pub(crate) fn placement_answer_of(input: &serde_json::Value) -> PlacementAnswer {
    return PlacementAnswer {
        placements: placements_of(input),
        refused: Vec::new(),
        target_folders: Vec::new(),
        split_indexes: split_indexes_of(input),
        removed_indexes: Vec::new(),
        retired_index_top_docs: Vec::new(),
        reported_target_folders: Vec::new(),
    };
}

/// Read every captured target folder block.
pub(crate) fn blocks_of(input: &serde_json::Value) -> BTreeMap<String, TargetBlock> {
    let mut blocks: BTreeMap<String, TargetBlock> = BTreeMap::new();
    let map = match input["blocks"].as_object() {
        Some(found) => found,
        None => return blocks,
    };
    for (folder, block) in map {
        let parsed: TargetBlock = serde_json::from_value(block.clone())
            .expect("captured target block matches the typed record");
        blocks.insert(folder.clone(), parsed);
    }
    return blocks;
}

/// Read one captured text field.
pub(crate) fn text_of(
    input: &serde_json::Value,
    field: &str,
) -> String {
    return input[field].as_str().unwrap_or("").to_string();
}
