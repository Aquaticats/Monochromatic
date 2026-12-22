//! What:
//!  The sidecar leftover operation over one materialized tree.
//! Why:
//!  The direct leftover cases rebuild the prepared inputs from the public
//!  placement tree and placement reading before calling the sidecar reader.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! leftoversRead({ root, sources, data, placements, stands, folded, underOf, inPlace });
//! ```

/// Import the public sidecar operations and records.
use git_policy_cli_container_tests::split_sidecar_positions::{
    CrateSources as InputSources,
    LeftoversInput,
    LeftoversReading,
    PlacementFolderFiles,
    PlacementsInput,
    ReadingContext,
    TreeSources,
    WhereEachTargetFolderStands,
    crate_of_row,
    leftovers_read,
    level_of_data_paths,
    placements_in,
    read_crate_sources,
    standing_twice_under,
    target_path_of,
    tree_sources_of_input,
};
/// Import the shared root helper.
use git_policy_cli_container_tests::split_placement_inputs::source_root_of;
/// Import the placement tree and data readers.
use git_policy_cli_container_tests::split_placement_tree::{
    files_of_each_folder_of,
    placement_data_of,
    placement_tree_of,
};
/// Import the source path helpers.
use git_policy_cli_container_tests::split_rust_source_paths::{
    crate_and_path_of,
    folder_of,
    is_old_index_file,
    is_sidecar,
    name_in_tree,
};
/// Import JSON values for the envelope.
use serde_json::Value;
/// Import ordered collections.
use std::collections::{
    BTreeMap,
    BTreeSet,
};
/// Import paths for materialized roots.
use std::path::{
    Path,
    PathBuf,
};

use super::split_sidecar_positions_envelopes::{
    error_envelope,
    success_envelope,
};

// Build the sidecar leftover inputs from a real materialized tree.
fn leftovers_of_tree(
    root: &Path,
) -> Result<LeftoversReading, String> {
    let context = ReadingContext::new(root.to_path_buf());
    let input_sources: InputSources =
        read_crate_sources(&context).map_err(|error| return error.message())?;
    let tree_sources: TreeSources = tree_sources_of_input(&input_sources);
    let data = placement_data_of(&context).map_err(|error| return error.message())?;
    let source_root: PathBuf = source_root_of(&context);
    // Each source's path under the crate's `src` folder.
    let mut under_of: BTreeMap<String, String> = BTreeMap::new();
    for file in &tree_sources.sources {
        let _ = under_of.insert(
            file.clone(),
            name_in_tree(source_root.as_path(), file.as_str()),
        );
    }
    let under_source: BTreeSet<String> = under_of.values().cloned().collect();
    let level: String = level_of_data_paths(&data);
    let mut standing_twice: Vec<String> = Vec::new();
    for under in &under_source {
        if standing_twice_under(under.as_str(), level.as_str(), &under_source).is_some() {
            standing_twice.push(under.clone());
        }
    }
    let passed_tree = placement_tree_of(&tree_sources, source_root.as_path());
    let tree_argument = if standing_twice.is_empty() {
        Some(&passed_tree)
    } else {
        None
    };
    let facts_for_files = tree_argument.or(data.tree.as_ref());
    let test_targets: BTreeSet<String> = data.test_targets.clone().unwrap_or_default();
    let folder_files: Option<PlacementFolderFiles> = facts_for_files.map(|facts| {
        let files = files_of_each_folder_of(facts, &test_targets);
        return PlacementFolderFiles {
            own: files.own,
            below: files.below,
        };
    });
    let placements = placements_in(PlacementsInput {
        data: &data,
        tree: tree_argument,
        files: folder_files.as_ref(),
    })
    .map_err(|error| return error.message())?;
    let stands: &WhereEachTargetFolderStands = placements
        .stands()
        .ok_or_else(|| return "the fixture tree has no target folder standings".to_string())?;
    let folded: BTreeSet<String> = data.folded.iter().cloned().collect();
    let mut in_place: BTreeSet<String> = BTreeSet::new();
    for under in &under_source {
        if is_old_index_file(under.as_str()) || is_sidecar(under.as_str()) {
            continue;
        }
        let placed = placements
            .row_of(under.as_str())
            .map_err(|error| return error.message())?;
        let row = match placed.row {
            Some(found) => found,
            None => continue,
        };
        let target = target_path_of(&row, &stands.stands);
        if target.missing.is_some() {
            continue;
        }
        let own = crate_and_path_of(under.as_str(), stands.crate_of_spelled_folder());
        let last_name: &str = own.path.split('/').next_back().unwrap_or("");
        let at_row: bool = own.crate_name == crate_of_row(&row, &folded)
            && folder_of(own.path.as_str()) == target.folder
            && (target.file.is_empty() || last_name == target.file);
        if at_row {
            let _ = in_place.insert(under.clone());
        }
    }
    return leftovers_read(&LeftoversInput {
        root,
        sources: &tree_sources,
        data: &data,
        placements: &placements,
        stands,
        folded: &folded,
        under_of: &under_of,
        in_place: &in_place,
    })
    .map_err(|error| return error.message());
}

/// Run the sidecar leftover reading and envelope its answer.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// expect(leftoversRead(input)).toEqual(expected);
/// ```
pub(super) fn leftovers_envelope(
    root: &Path,
    root_text: &str,
) -> Value {
    return match leftovers_of_tree(root) {
        Ok(reading) => {
            let value: Value =
                serde_json::to_value(&reading).expect("leftovers reading serializes");
            success_envelope(&value, root_text)
        }
        Err(message) => error_envelope("Error", message.as_str(), None, None, root_text),
    };
}
