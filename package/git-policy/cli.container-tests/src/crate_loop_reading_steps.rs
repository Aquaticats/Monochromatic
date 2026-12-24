//! What:
//!  The steps one loops reading takes:
//!  where each release file is placed after the move,
//!  which uses count,
//!  and the graphs and loops between files,
//!  folders and groups.
//! Why:
//!  Each step is its own function so the reading that calls them reads as the
//!  sentence a reader needs and a control can hold one step without the walk.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // package/git-policy/cli/bin/the-crate-split-loops-reading-steps.ts
//! ```

/// Import folder lookup helpers.
use crate::crate_loop_folders::{
    crate_of_folder,
    folder_id_of,
    group_of,
};
/// Import graph construction.
use crate::crate_loop_graph_sets::{
    Edge,
    Graph,
    graph_of,
};
/// Import strongly-connected loop discovery.
use crate::crate_loop_graphs::loops_of;
/// Import the loop records.
use crate::crate_loop_reading_shapes::{
    FileLoop,
    FolderLoop,
    GroupLoop,
};
/// Import the use record.
use crate::crate_loop_use_shapes::Use;
/// Import ordered collections for deterministic results.
use std::collections::{
    BTreeMap,
    BTreeSet,
};

/// One placement row:
/// crate,
/// target folder and new file name.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type PlacementRow = { crate: string; folder: string; file: string };
/// ```
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PlacementRow {
    /// The plan's name for the crate the file moves into.
    pub crate_name: String,
    /// The target folder under that crate,
    /// empty for the crate's own root.
    pub folder: String,
    /// The new file name without its `.rs` ending.
    pub file: String,
}

/// Where each release file stands after the move,
/// and the unplaced files.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// { folderOfFile: ReadonlyMap<string, string>; unplaced: readonly string[] };
/// ```
pub struct ReadFoldersResult {
    /// The folder of each placed file,
    /// written `crate/folder`.
    pub folder_of_file: BTreeMap<String, String>,
    /// The release files no placement row covers,
    /// in release order.
    pub unplaced: Vec<String>,
}

/// The uses that count and the uses left out,
/// each counted by reason.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// { placedUses: Use[]; usesNamingAnUnplacedFile: number; usesNamingATestOnlyFile: number };
/// ```
#[derive(Debug, Clone, PartialEq, Eq, serde::Serialize)]
#[serde(rename_all = "camelCase")]
pub struct CountUsesResult {
    /// The uses whose two ends both stand in placed folders,
    /// in the order given.
    pub placed_uses: Vec<Use>,
    /// How many uses name a file no placement row covers.
    pub uses_naming_an_unplaced_file: usize,
    /// How many uses name a file outside the release build.
    pub uses_naming_a_test_only_file: usize,
}

/// Where each release file stands after the move.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// readFolders({ releaseFiles, placements });
/// ```
pub fn read_folders(
    release_files: &[String],
    row_of: &dyn Fn(&str) -> Option<PlacementRow>,
) -> ReadFoldersResult {
    let mut folder_of_file: BTreeMap<String, String> = BTreeMap::new();
    let mut unplaced: Vec<String> = Vec::new();
    for file in release_files {
        let row: PlacementRow = match row_of(file) {
            Some(found) => found,
            None => {
                unplaced.push(file.clone());
                continue;
            }
        };
        let _ = folder_of_file.insert(file.clone(), folder_id_of(&row.crate_name, &row.folder));
    }
    return ReadFoldersResult {
        folder_of_file,
        unplaced,
    };
}

/// The uses that count,
/// leaving out unplaced and test-only targets.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// countUses({ uses, release, folderOfFile });
/// ```
pub fn count_uses(
    uses: &[Use],
    release: &BTreeSet<String>,
    folder_of_file: &BTreeMap<String, String>,
) -> CountUsesResult {
    let mut placed_uses: Vec<Use> = Vec::new();
    let mut uses_naming_an_unplaced_file: usize = 0;
    let mut uses_naming_a_test_only_file: usize = 0;
    for use_item in uses {
        if !release.contains(&use_item.to) {
            uses_naming_a_test_only_file += 1;
            continue;
        }
        if !folder_of_file.contains_key(&use_item.from)
            || !folder_of_file.contains_key(&use_item.to)
        {
            uses_naming_an_unplaced_file += 1;
            continue;
        }
        placed_uses.push(use_item.clone());
    }
    return CountUsesResult {
        placed_uses,
        uses_naming_an_unplaced_file,
        uses_naming_a_test_only_file,
    };
}

/// The loops between files,
/// each with its inside-use count.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// fileLoopsOf({ uses });
/// ```
pub fn file_loops_of(uses: &[Use]) -> Vec<FileLoop> {
    let edges: Vec<Edge> = uses
        .iter()
        .map(|use_item| {
            return Edge {
                from: use_item.from.clone(),
                to: use_item.to.clone(),
            };
        })
        .collect();
    let graph: Graph = graph_of(&edges);
    let mut loops: Vec<FileLoop> = Vec::new();
    for files in loops_of(&graph) {
        let uses_inside: usize = uses
            .iter()
            .filter(|use_item| {
                return files.contains(&use_item.from) && files.contains(&use_item.to);
            })
            .count();
        loops.push(FileLoop {
            size: files.len(),
            files,
            uses_inside,
        });
    }
    return loops;
}

/// The folder graph of the move,
/// one node per placed folder and one edge per cross-folder use.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// folderGraphOf({ uses, folderOfFile });
/// ```
pub fn folder_graph_of(
    uses: &[Use],
    folder_of_file: &BTreeMap<String, String>,
) -> Graph {
    let mut edges: Vec<Edge> = Vec::new();
    for use_item in uses {
        let from: Option<&String> = folder_of_file.get(&use_item.from);
        let to: Option<&String> = folder_of_file.get(&use_item.to);
        if from == to {
            continue;
        }
        edges.push(Edge {
            from: match from {
                Some(folder) => folder.clone(),
                None => String::new(),
            },
            to: match to {
                Some(folder) => folder.clone(),
                None => String::new(),
            },
        });
    }
    return graph_of(&edges);
}

/// The loops between target folders,
/// each with its crates.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// folderLoopsOf({ graph });
/// ```
pub fn folder_loops_of(graph: &Graph) -> Vec<FolderLoop> {
    let mut loops: Vec<FolderLoop> = Vec::new();
    for folders in loops_of(graph) {
        let mut crates: BTreeSet<String> = BTreeSet::new();
        for folder in &folders {
            let _ = crates.insert(crate_of_folder(folder));
        }
        loops.push(FolderLoop {
            size: folders.len(),
            folders,
            crates: crates.into_iter().collect(),
        });
    }
    return loops;
}

/// The loops between groups of target folders.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// groupLoopsOf({ uses, folderOfFile, groups });
/// ```
pub fn group_loops_of(
    uses: &[Use],
    folder_of_file: &BTreeMap<String, String>,
    groups: &[(String, String)],
) -> Vec<GroupLoop> {
    let mut edges: Vec<Edge> = Vec::new();
    for use_item in uses {
        let from: &String = match folder_of_file.get(&use_item.from) {
            Some(found) => found,
            None => continue,
        };
        let to: &String = match folder_of_file.get(&use_item.to) {
            Some(found) => found,
            None => continue,
        };
        let from_group: String = match group_of(groups, from) {
            Some(found) => found,
            None => continue,
        };
        let to_group: String = match group_of(groups, to) {
            Some(found) => found,
            None => continue,
        };
        if from_group == to_group {
            continue;
        }
        edges.push(Edge {
            from: from_group,
            to: to_group,
        });
    }
    let graph: Graph = graph_of(&edges);
    let mut loops: Vec<GroupLoop> = Vec::new();
    for names in loops_of(&graph) {
        loops.push(GroupLoop {
            size: names.len(),
            groups: names,
        });
    }
    return loops;
}
