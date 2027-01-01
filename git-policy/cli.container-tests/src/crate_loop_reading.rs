//! What:
//!  The whole loops reading of one crate tree:
//!  walk the sources,
//!  build the module tree,
//!  follow every release use,
//!  place every file by the plan,
//!  graph the files,
//!  folders and groups,
//!  and name what ends each mutual folder pair.
//! Why:
//!  One orchestration holds the walk once and answers with the same record the command prints and writes as JSON.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // package/git-policy/cli/bin/the-crate-split-loops-reading.ts
//! ```

/// Import the manifest readers.
use crate::crate_loop_crate_manifest::{
    crate_roots_of,
    library_name_of,
};
/// Import the one-file scan and `use` follower.
use crate::crate_loop_file_scan::scan_of;
/// Import the pair reader.
use crate::crate_loop_folder_pairs::pairs_of;
/// Import the folder lookup helpers.
use crate::crate_loop_folders::{
    group_of,
    groups_in,
};
/// Import the loop membership record.
use crate::crate_loop_graphs::loop_member_of;
/// Import the JSON order parser.
use crate::crate_loop_json_order::ordered_json_from_str;
/// Import the module file location's source path helper.
use crate::crate_loop_module_file_location::under_source;
/// Import the module tree builder.
use crate::crate_loop_module_tree::module_tree_of;
/// Import the path resolution context.
use crate::crate_loop_path_resolution::ResolutionContext;
/// Import placement data reading.
use crate::crate_loop_placement_data::{
    GROUPS_FILE,
    MANIFEST,
    PACKAGE,
    parse_json_file,
    placement_data_of,
    read_text_file,
};
/// Import the placement row resolver.
use crate::crate_loop_placement_rows::Placements;
/// Import the graph loops and steps.
use crate::crate_loop_reading_shapes::{
    GroupsInfo,
    LoopsReading,
    PairEnds,
    ReadCounts,
};
/// Import the reading steps.
use crate::crate_loop_reading_steps::{
    count_uses,
    file_loops_of,
    folder_graph_of,
    folder_loops_of,
    group_loops_of,
    read_folders,
};
/// Import the use follower.
use crate::crate_loop_uses::uses_of;
/// Import ordered collections.
use std::collections::{
    BTreeMap,
    BTreeSet,
};
/// Import path types for the source walk.
use std::path::{
    Path,
    PathBuf,
};

/// What:
///  walk every regular file under `folder` into `files`,
///  descending into subfolders and never following a symbolic link,
///  and answer the folder and entry name when a read fails.
/// Why:
///  the reading lists the crate's sources from the tree itself,
///  and a link to another tree must not pull files into the reading.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// for (const entry of readdirSync(folder, { withFileTypes: true })) { if (entry.isDirectory()) walk(...); else if (entry.isFile()) files.push(...); }
/// ```
fn walk_source_tree(
    folder: &Path,
    files: &mut Vec<PathBuf>,
) -> Result<(), String> {
    let entries = match std::fs::read_dir(folder) {
        Ok(found) => found,
        Err(error) => return Err(format!("{}: {error}", folder.display())),
    };
    for listed in entries {
        let directory_entry = match listed {
            Ok(found) => found,
            Err(error) => return Err(format!("{}: {error}", folder.display())),
        };
        let path: PathBuf = directory_entry.path();
        let kind = match directory_entry.file_type() {
            Ok(found) => found,
            Err(error) => return Err(format!("{}: {error}", path.display())),
        };
        if kind.is_dir() {
            walk_source_tree(&path, files)?;
        } else if kind.is_file() {
            files.push(path);
        }
    }
    return Ok(());
}

/// What:
///  answer one file's path under the source folder with forward slashes,
///  or a refusal naming the file when it stands outside that folder.
/// Why:
///  every scan,
///  module chain and placement key in the reading uses this slash-separated form.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// path.relative(sourceFolder, file).split(path.sep).join('/');
/// ```
fn relative_source_path(
    source_folder: &Path,
    file: &Path,
) -> Result<String, String> {
    let relative: &Path = match file.strip_prefix(source_folder) {
        Ok(value) => value,
        Err(_) => return Err(format!("{} is outside the source folder", file.display())),
    };
    let mut pieces: Vec<String> = Vec::new();
    for component in relative.components() {
        pieces.push(component.as_os_str().to_string_lossy().into_owned());
    }
    return Ok(pieces.join("/"));
}

/// What:
///  read one optional file whole,
///  answering nothing when it is missing and a named error when it is unreadable.
/// Why:
///  the group shelf file may be absent in a tree before it is generated,
///  and only its absence leaves the group level out of the reading.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// fs.existsSync(path) ? fs.readFileSync(path, 'utf8') : undefined;
/// ```
fn read_if_stands(path: &Path) -> Result<Option<String>, String> {
    return match std::fs::read_to_string(path) {
        Ok(text) => Ok(Some(text)),
        Err(error) if error.kind() == std::io::ErrorKind::NotFound => Ok(None),
        Err(error) => Err(format!("{}: {error}", path.display())),
    };
}

/// Read one repository tree and answer its crate-loop reading.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// readLoops({ root });
/// ```
pub fn read_loops(root: &Path) -> Result<LoopsReading, String> {
    let source_folder: PathBuf = root.join(PACKAGE).join("src");
    let mut walked: Vec<PathBuf> = Vec::new();
    walk_source_tree(&source_folder, &mut walked)?;
    walked.sort();
    let source_folder_text: String = source_folder.to_string_lossy().into_owned();
    let mut files: Vec<String> = Vec::new();
    let mut texts: BTreeMap<String, String> = BTreeMap::new();
    for path in &walked {
        let absolute_text: String = path.to_string_lossy().into_owned();
        if !absolute_text.ends_with(".rs") {
            continue;
        }
        let relative: String = relative_source_path(&source_folder, path)?;
        let _ = under_source(&source_folder_text, &absolute_text);
        let text: String = read_text_file(path)?;
        let _ = texts.insert(relative.clone(), text);
        files.push(relative);
    }
    files.sort();
    // The requested relative path list is the sorted file list.
    let manifest_text: String = read_text_file(&root.join(MANIFEST))?;
    let roots = crate_roots_of(&manifest_text);
    let tree = module_tree_of(&roots, &files, &|file: &str| {
        return texts.get(file).cloned().unwrap_or_default();
    });
    let crate_names: Vec<String> = match library_name_of(&manifest_text) {
        Some(name) => vec![name],
        None => Vec::new(),
    };
    let release_files: Vec<String> = files
        .iter()
        .filter(|file| {
            return !tree
                .position_of(file)
                .map(|position| return position.test_only)
                .unwrap_or(false);
        })
        .cloned()
        .collect();
    let mut scans: BTreeMap<String, crate::crate_loop_file_scan::OneFileScan> = BTreeMap::new();
    for file in &files {
        if tree.position_of(file).is_none() {
            continue;
        }
        let text: String = texts.get(file).cloned().unwrap_or_default();
        let _ = scans.insert(file.clone(), scan_of(&text, &crate_names));
    }
    let followed = uses_of(
        &release_files,
        &scans,
        &ResolutionContext {
            tree: &tree,
            scans: &scans,
            crate_names: &crate_names,
        },
    );
    let placement_data = placement_data_of(root)?;
    let placements = Placements::new(placement_data, &files, &texts, &manifest_text);
    let folders = read_folders(&release_files, &|file: &str| {
        return placements.row_of(file);
    });
    let release_set: BTreeSet<String> = release_files.iter().cloned().collect();
    let counted = count_uses(&followed.uses, &release_set, &folders.folder_of_file);
    let file_loops = file_loops_of(&counted.placed_uses);
    let loop_lists: Vec<Vec<String>> = file_loops
        .iter()
        .map(|loop_record| return loop_record.files.clone())
        .collect();
    let loop_of_file = loop_member_of(&loop_lists);
    let folder_graph = folder_graph_of(&counted.placed_uses, &folders.folder_of_file);
    let folder_loops = folder_loops_of(&folder_graph);
    let groups_path: PathBuf = root.join(GROUPS_FILE);
    let groups_read: Option<String> = read_if_stands(&groups_path)?;
    let stands: bool = groups_read.is_some();
    let groups: Vec<(String, String)> = match &groups_read {
        Some(text) => {
            let parsed = parse_json_file(&groups_path, text)?;
            groups_in(&parsed)
        }
        None => Vec::new(),
    };
    let ungrouped_folders: Vec<String> = folder_graph
        .nodes
        .iter()
        .filter(|folder| return group_of(&groups, folder).is_none())
        .cloned()
        .collect();
    let group_loops = if stands {
        group_loops_of(&counted.placed_uses, &folders.folder_of_file, &groups)
    } else {
        Vec::new()
    };
    let pairs = pairs_of(
        &folder_graph,
        &counted.placed_uses,
        &release_files,
        &folders.folder_of_file,
        &loop_of_file,
    );
    let any_loop: bool = !file_loops.is_empty()
        || !folder_loops.is_empty()
        || !group_loops.is_empty()
        || pairs
            .iter()
            .any(|pair| return pair.ends == PairEnds::Row && pair.moved.is_empty());
    let test_only_files: usize = files
        .iter()
        .filter(|file| {
            return tree
                .position_of(file)
                .map(|position| return position.test_only)
                .unwrap_or(false);
        })
        .count();
    let read: ReadCounts = ReadCounts {
        source_files: files.len(),
        release_files: release_files.len(),
        test_only_files,
        unreached_files: tree.unreached.clone(),
        paths_written: followed.paths_written,
        uses_inside_one_file: followed.uses_inside_one_file,
        paths_of_another_crate: followed.paths_of_another_crate,
        target_folders: folder_graph.nodes.len(),
        mutual_pairs: pairs.len(),
        uses_followed: followed.uses.len(),
        uses_naming_an_unplaced_file: counted.uses_naming_an_unplaced_file,
        uses_naming_a_test_only_file: counted.uses_naming_a_test_only_file,
    };
    let _ = ordered_json_from_str;
    return Ok(LoopsReading {
        read,
        uses: counted.placed_uses,
        unfollowed: followed.unfollowed,
        file_loops,
        folder_loops,
        groups: GroupsInfo {
            stands,
            file: GROUPS_FILE.to_string(),
            ungrouped_folders,
        },
        group_loops,
        pairs,
        unplaced: folders.unplaced,
        any_loop,
    });
}
