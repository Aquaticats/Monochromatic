//! What:
//!  Request value builders for the pure split lifted path claims cases.
//! Why:
//!  Captured requests store plain JSON,
//!  and the pure cases rebuild the shared placement and expected records
//!  without a second parser.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // Build PlacementRow, WhereEachTargetFolderStands and ExpectedFiles from request JSON.
//! ```

/// Import JSON values for captured requests.
use serde_json::Value;
/// Import the shared target standing records.
use git_policy_cli_container_tests::crate_loop_placement_data::TargetStands;
/// Import the shared placement row record.
use git_policy_cli_container_tests::split_lifted_path_claims::PlacementRow;
/// Import the shared target standing map.
use git_policy_cli_container_tests::split_lifted_path_claims::WhereEachTargetFolderStands;
/// Import expected-file record.
use git_policy_cli_container_tests::split_lifted_path_claims::ExpectedFiles;
/// Import ordered collections.
use std::collections::{
    BTreeMap,
    BTreeSet,
};
/// Import owned path type.
use std::path::PathBuf;

use super::fixture_tree::string_list;

/// What:
///  Read one placement row from a captured request value.
/// Why:
///  Planned and given rows store crate,
///  folder and file as JSON strings.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// rowOf(value);
/// ```
pub(super) fn row_of(value: &Value) -> PlacementRow {
    return PlacementRow {
        crate_name: value["crate"]
            .as_str()
            .expect("row crate is text")
            .to_string(),
        folder: value["folder"]
            .as_str()
            .expect("row folder is text")
            .to_string(),
        file: value["file"]
            .as_str()
            .expect("row file is text")
            .to_string(),
    };
}

/// What:
///  Build the target folder standings one pure request names.
/// Why:
///  The captured stands record holds shelves and lifted crates,
///  which are the two fields the standing rule reads.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// standsFromRequest(request.stands);
/// ```
pub(super) fn stands_of(value: &Value) -> WhereEachTargetFolderStands {
    // The shelf each target folder stands under.
    let mut shelf_of: BTreeMap<String, String> = BTreeMap::new();
    if let Some(members) = value["shelves"].as_object() {
        for (key, shelf) in members {
            let _ = shelf_of.insert(
                key.clone(),
                shelf.as_str().expect("shelf is text").to_string(),
            );
        }
    }
    // The crate each spelled folder names.
    let mut crate_of_spelled_folder: BTreeMap<String, String> = BTreeMap::new();
    let mut crate_names: BTreeSet<String> = BTreeSet::new();
    for key in shelf_of.keys() {
        if let Some(crate_name) = key.split('/').next() {
            let _ = crate_names.insert(crate_name.to_string());
        }
    }
    // The crate names the split lifts.
    let mut lifted_crates: BTreeSet<String> = BTreeSet::new();
    for crate_name in string_list(&value["liftedCrates"]) {
        let _ = crate_names.insert(crate_name.clone());
        let _ = lifted_crates.insert(crate_name);
    }
    for crate_name in crate_names {
        let _ = crate_of_spelled_folder.insert(
            crate_name.replace('-', "_"),
            crate_name,
        );
    }
    let rows: usize = shelf_of.len();
    return WhereEachTargetFolderStands {
        stands: TargetStands {
            shelf_of,
            crate_of_spelled_folder,
            lifted_crates,
        },
        rows,
    };
}

/// What:
///  Read one expected-files record from a captured request value.
/// Why:
///  The sentence cases carry only paths,
///  count and missing shelves.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// { paths: expected.paths, count: expected.count, missingShelves: expected.missingShelves };
/// ```
pub(super) fn expected_of(value: &Value) -> ExpectedFiles {
    // The expected paths as owned paths.
    let mut paths: Vec<PathBuf> = Vec::new();
    for text in string_list(&value["paths"]) {
        paths.push(PathBuf::from(text));
    }
    let count: usize = value["count"]
        .as_u64()
        .expect("expected count is a number") as usize;
    let missing_shelves: Vec<String> = string_list(&value["missingShelves"]);
    return ExpectedFiles {
        paths,
        count,
        missing_shelves,
    };
}
