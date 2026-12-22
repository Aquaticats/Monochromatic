//! The decided-row suggestion one writer adds and its exact format.

use git_policy_cli_container_tests::source_placement_reading_where_a_file_stands::dirname_of;
use git_policy_cli_container_tests::split_file_placement_level::key_of_standing_path;
use git_policy_cli_container_tests::split_placement_destinations::place_of;
use serde::Serialize;
use std::collections::BTreeMap;

/// One target folder's row,
/// as the suggestion names it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TargetFolderRow {
    /// The crate the folder belongs to.
    pub crate_name: String,
    /// The folder's own name.
    pub folder: String,
    /// The sentence saying what the folder holds.
    pub sentence: String,
}

/// One suggested decided row's JSON object,
/// in the field order the writer prints.
#[derive(Serialize)]
struct SuggestedRow<'a> {
    /// The crate field,
    /// renamed because `crate` is a Rust keyword.
    #[serde(rename = "crate")]
    crate_name: &'a str,
    /// The target folder.
    folder: &'a str,
    /// The new file name without its Rust ending.
    file: String,
    /// The sentence naming why the file is one the folder holds.
    why: String,
}

/// The decided row a writer adds for a file the readers place differently.
///
/// Returns None for a sidecar or an index,
/// and for a file the mover placed in no target folder the group file names.
pub fn decided_row_suggestion_of(
    under: &str,
    folder: &str,
    target_rows: &BTreeMap<String, TargetFolderRow>,
    level: &str,
) -> Option<String> {
    let name: &str = under.rsplit('/').next().unwrap_or("");
    if name == "mod.rs" || name.ends_with("_tests.rs") {
        return None;
    }
    let target = target_rows.get(folder)?;
    let key: String = key_of_standing_path(under, level);
    let directory: String = dirname_of(key.as_str());
    let decided_folder: String = directory.split('/').collect::<Vec<&str>>().join("__");
    let place = place_of(under);
    let row = SuggestedRow {
        crate_name: target.crate_name.as_str(),
        folder: target.folder.as_str(),
        file: place.file,
        why: format!(
            "It is one of the files the folder holds: {}",
            target.sentence
        ),
    };
    let key_text: String = serde_json::to_string(key.as_str()).expect("key serializes");
    let row_text: String = serde_json::to_string(&row).expect("row serializes");
    return Some(format!(
        "add to layout-placement/decided/{decided_folder}.json the row {{{key_text}:{row_text}}}"
    ));
}

/// Findings for a suggestion that must equal the expected sentence.
pub fn suggestion_findings(
    actual: Option<&str>,
    expected: Option<&str>,
) -> Vec<String> {
    if actual == expected {
        return Vec::new();
    }
    return vec![format!("expected {expected:?}, got {actual:?}")];
}
