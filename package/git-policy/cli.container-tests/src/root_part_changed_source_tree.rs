//! What:
//!  The source files the code that runs as root can reach,
//!  and the other crates that code names.
//! Why:
//!  Replacing root's copy of the program needs a touch of a security key,
//!  so the release asks whether any source file root's modes reach changed.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // const reach = reachOf(crateTree);
//! ```

/// Import the crate manifest readers that give the target roots and library name.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // import { crateRootsOf, libraryNameOf } from './crate-loop-crate-manifest.ts';
/// ```
use crate::crate_loop_crate_manifest::{
    crate_roots_of,
    library_name_of,
};
/// Import the one-file scanner and its path records.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // import { type OneFileScan, type PathWritten, scanOf } from './crate-loop-file-scan.ts';
/// ```
use crate::crate_loop_file_scan::{
    OneFileScan,
    PathWritten,
    scan_of,
};
/// Import the module tree reader that follows `mod` declarations.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // import { type ModuleTree, moduleTreeOf } from './crate-loop-module-tree.ts';
/// ```
use crate::crate_loop_module_tree::{
    ModuleTree,
    module_tree_of,
};
/// Import the path resolver and its reached kinds.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // import { type Reached, type ResolutionContext, reachedByPath } from './crate-loop-path-resolution.ts';
/// ```
use crate::crate_loop_path_resolution::{
    Reached,
    ResolutionContext,
    reached_by_path,
};
/// Import the use follower that resolves re-exports to defining files.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // import { usesOfPath } from './crate-loop-uses.ts';
/// ```
use crate::crate_loop_uses::uses_of_path;
/// Import ordered maps and sets for the file map and reached path sets.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // const files = new Map<string, string>();
/// // const reached = new Set<string>();
/// ```
use std::collections::{
    BTreeMap,
    BTreeSet,
};

/// The repository path prefix of this crate's source folder.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const sourcePrefix = 'package/git-policy/cli/src/';
/// ```
pub const SOURCE_PATH_PREFIX: &str = "package/git-policy/cli/src/";

/// The folders of this crate that hold the code root's modes start in.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const rootFolders = ['removing_a_worktree_clone_and_settling_what_it_leaves/running_the_root_handler_and_the_sweep_it_begins', 'the_parts_that_run_as_root_and_the_scans_they_make'];
/// ```
pub const ROOT_FOLDERS: [&str; 2] = [
    "removing_a_worktree_clone_and_settling_what_it_leaves/running_the_root_handler_and_the_sweep_it_begins",
    "the_parts_that_run_as_root_and_the_scans_they_make",
];

/// What:
///  The program's entry file.
/// Why:
///  It chooses root's modes,
///  so its own text is root's code;
///  what it starts for the account is not,
///  so its paths are not followed.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const entryFile = 'main.rs';
/// ```
pub const ENTRY_FILE: &str = "main.rs";

/// The prefix of another crate of this repository that root's code may name.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const cratePrefix = 'monochromatic_';
/// ```
const MONOCHROMATIC_CRATE_PREFIX: &str = "monochromatic_";

/// One commit's Cargo manifest and source files of this crate.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type CrateTree = { manifest: string; files: Map<string, string> };
/// ```
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CrateTree {
    /// The crate's `Cargo.toml` text.
    pub manifest: String,
    /// Every `.rs` file below the source folder,
    /// keyed by its slash-separated path under it.
    pub files: BTreeMap<String, String>,
}

/// What root's code can reach in one crate tree.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type Reach = { files: Set<string>; otherCrates: Set<string> };
/// ```
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Reach {
    /// Every source file root's code can reach,
    /// as a path under the source folder.
    pub files: BTreeSet<String>,
    /// Every other project crate root's code names.
    pub other_crates: BTreeSet<String>,
    /// The repository folder of each of those crates,
    /// ending in a slash.
    pub other_packages: BTreeSet<String>,
}

/// The repository folder of one path dependency this crate's manifest lists.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function packageFolderOf(manifest: string, crateName: string): string | undefined
/// ```
fn package_folder_of(
    manifest: &str,
    crate_name: &str,
) -> Option<String> {
    let dependency: String = crate_name.replace('_', "-");
    for line in manifest.lines() {
        let Some(rest) = line.trim().strip_prefix(dependency.as_str()) else {
            continue;
        };
        if !rest.trim_start().starts_with('=') {
            continue;
        }
        let (_, after) = rest.split_once("path = \"")?;
        let (relative, _) = after.split_once('"')?;
        let folder: &str = relative.strip_prefix("../../")?;
        return Some(format!("package/{folder}/"));
    }
    return None;
}

/// The repository path of one source file under this crate's `src` folder.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const repositoryPathOf = (sourceFile: string) => `package/git-policy/cli/src/${sourceFile}`;
/// ```
pub fn repository_path_of(source_file: &str) -> String {
    return format!("{SOURCE_PATH_PREFIX}{source_file}");
}

/// Add one target file to the reach when it is release code not yet seen.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function addReachedFile(target: string, releaseFiles: Set<string>, reached: Set<string>, pending: string[]): void
/// ```
fn add_reached_file(
    target: String,
    release_files: &BTreeSet<String>,
    reached: &mut BTreeSet<String>,
    pending: &mut Vec<String>,
) {
    if !release_files.contains(target.as_str()) {
        return;
    }
    if reached.insert(target.clone()) {
        pending.push(target);
    }
}

/// The paths one file writes in its `use` lines and crate-rooted references.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function pathsOfScan(scan: OneFileScan): PathWritten[]
/// ```
fn paths_of_scan(scan: &OneFileScan) -> Vec<PathWritten> {
    // What: `paths` also holds the `use` entries with their bound names dropped.
    // Why:  the resolver reads only the path segments and glob flag.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const paths: PathWritten[] = [];
    // ```
    let mut paths: Vec<PathWritten> = Vec::new();
    for entry in &scan.named {
        paths.push(PathWritten {
            written: entry.written.clone(),
            segments: entry.segments.clone(),
            glob: entry.glob,
        });
    }
    paths.extend(scan.paths.iter().cloned());
    return paths;
}

/// The source files root's code reaches in one crate tree.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function reachOf(tree: CrateTree): Reach
/// ```
pub fn reach_of(tree: &CrateTree) -> Result<Reach, String> {
    let roots = crate_roots_of(tree.manifest.as_str());
    let files: Vec<String> = tree.files.keys().cloned().collect();
    let module_tree: ModuleTree = module_tree_of(&roots, files.as_slice(), &|file: &str| {
        return tree.files.get(file).cloned().unwrap_or_default();
    });
    let crate_names: Vec<String> = match library_name_of(tree.manifest.as_str()) {
        Some(name) => vec![name],
        None => Vec::new(),
    };
    // What: `release_files` are the source files not gated on tests.
    // Why:  root's copy does not need replacing for a test-only file.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const releaseFiles = new Set(files.filter((file) => !moduleTree.positionOf(file).testOnly));
    // ```
    let mut release_files: BTreeSet<String> = BTreeSet::new();
    for file in &files {
        if module_tree
            .position_of(file.as_str())
            .is_some_and(|position| return !position.test_only)
        {
            let _ = release_files.insert(file.clone());
        }
    }
    // What: `scans` holds each release file's declarations and paths.
    // Why:  path resolution asks target files for their definitions and re-exports.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const scans = new Map<string, OneFileScan>();
    // ```
    let mut scans: BTreeMap<String, OneFileScan> = BTreeMap::new();
    for file in &release_files {
        if let Some(text) = tree.files.get(file) {
            let scan: OneFileScan = scan_of(text.as_str(), crate_names.as_slice());
            let _ = scans.insert(file.clone(), scan);
        }
    }
    let context: ResolutionContext = ResolutionContext {
        tree: &module_tree,
        scans: &scans,
        crate_names: crate_names.as_slice(),
    };
    // What: `reached` begins with every release file in root's own folders.
    // Why:  root's modes start in those folders and any of their files is root's own code.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const reached = new Set([...releaseFiles].filter((file) => rootFolders.some((folder) => file.startsWith(`${folder}/`))));
    // ```
    let mut reached: BTreeSet<String> = BTreeSet::new();
    for folder in ROOT_FOLDERS {
        let folder_prefix: String = format!("{folder}/");
        for file in &release_files {
            if file.starts_with(folder_prefix.as_str()) {
                let _ = reached.insert(file.clone());
            }
        }
    }
    let mut pending: Vec<String> = reached.iter().cloned().collect();
    if pending.is_empty() {
        return Err(format!(
            "no file stands in {}, where root's code starts, so whether root's code changed cannot be said",
            ROOT_FOLDERS.join(" or in ")
        ));
    }
    if release_files.contains(ENTRY_FILE) {
        let _ = reached.insert(String::from(ENTRY_FILE));
    }
    // What: `other_crates` collects project crate names used outside this package.
    // Why:  the answer must name them without claiming root reaches into them.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const otherCrates = new Set<string>();
    // ```
    let mut other_crates: BTreeSet<String> = BTreeSet::new();
    while let Some(file) = pending.pop() {
        let Some(scan) = scans.get(file.as_str()) else {
            continue;
        };
        for path in paths_of_scan(scan) {
            let direct: Reached =
                reached_by_path(path.segments.as_slice(), file.as_str(), &context);
            match direct {
                Reached::Outside => {
                    if let Some(first) = path.segments.first()
                        && first.starts_with(MONOCHROMATIC_CRATE_PREFIX)
                    {
                        let _ = other_crates.insert(first.clone());
                    }
                    continue;
                }
                Reached::Module {
                    file: target,
                    ..
                }
                | Reached::Item {
                    file: target,
                    ..
                } => {
                    add_reached_file(target, &release_files, &mut reached, &mut pending);
                }
                Reached::NoModule | Reached::Nothing => {}
            }
            let followed = uses_of_path(&path, file.as_str(), &context);
            for use_item in followed.uses {
                add_reached_file(use_item.to, &release_files, &mut reached, &mut pending);
            }
        }
    }
    let other_packages: BTreeSet<String> = other_crates
        .iter()
        .filter_map(|name| return package_folder_of(tree.manifest.as_str(), name.as_str()))
        .collect();
    return Ok(Reach {
        files: reached,
        other_crates,
        other_packages,
    });
}
