//! What:
//!  The integrated library reading that pairs the ported layout readers with
//!  the ported program-use counters.
//! Why:
//!  The TypeScript suites assembled `programPathsOfTheLibrarysTestFiles` and
//!  `programPathsOfALibrary` from test-local helpers;
//!  these functions compose the same public Rust operations for the tests
//!  without changing the production surface.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! const reading = await programPathsOfTheLibrarysTestFiles({ root, library });
//! ```

use git_policy_cli_container_tests::source_layout_repair_library_tests::library_test_files_of;
use git_policy_cli_container_tests::split_dependency_uses::lifted_crates_of;
use git_policy_cli_container_tests::split_file_placement::{
    PlacementsInput,
    placements_in,
};
use git_policy_cli_container_tests::split_library_code_uses::{
    LiftedCrate,
    Use,
    counted_paths_of_a_crate_file,
    counted_paths_of_a_lifted_file,
    order_of,
};
use git_policy_cli_container_tests::split_library_source_rounds::{
    lifted_library_files_of,
    read_lifted_library_sources,
};
use git_policy_cli_container_tests::split_placement_inputs::{
    CrateSources,
    ReadingContext,
    read_crate_sources,
    source_root_of,
};
use git_policy_cli_container_tests::split_placement_tree::{
    PlacementDataWithTheFacts,
    placement_data_of,
};
use git_policy_cli_container_tests::split_round_five_files::program_roots_of;
use git_policy_cli_container_tests::split_round_five_known::{
    KnownFiles,
    known_files_of,
};
use git_policy_cli_container_tests::split_rust_source_paths::{
    module_chain_of,
    name_in_tree,
};
use serde::Serialize;
use std::collections::BTreeSet;
use std::path::{
    Path,
    PathBuf,
};

/// One path a library file writes that names a module of the program.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct ProgramPath {
    /// The file that writes the path,
    /// under the crate's source root or the repository root.
    pub file: String,
    /// The path as the file writes it.
    pub path: String,
}

/// What one repair-library test-file reading answered.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct LibraryTestFilesReading {
    /// How many test files the library holds.
    pub test_files: usize,
    /// The module names of those files.
    pub names: Vec<String>,
    /// Every path of those files that names a module of the program.
    pub program_paths: Vec<ProgramPath>,
}

/// What one version-bump-library reading answered.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct LibraryReading {
    /// How many library files the reading found.
    pub library_files: usize,
    /// Every path of those files that names a module of the program.
    pub program_paths: Vec<ProgramPath>,
}

// The facts every library reading needs from the crate, placement data and tree.
struct PlacedFacts {
    // The reading context used for the lifted libraries.
    context: ReadingContext,
    // The placement data with the facts read from the tree.
    data: PlacementDataWithTheFacts,
    // Every placed file and its module lookup maps.
    known: KnownFiles,
    // The crate order the use counters consult.
    order: Vec<String>,
    // The program's root module names used by lifted file paths.
    program_roots: BTreeSet<String>,
}

// Read the shared placement facts once for one repository root.
//
// In TS you'd write (pseudocode):
// ```ts
// const sources = await readCrateSources({ root });
// const data = await placementDataOf({ root });
// const tree = placementTreeOf({ sources, sourceRoot });
// const placements = placementsIn({ data, tree });
// ```
fn placed_facts_of(root: &Path) -> Result<PlacedFacts, String> {
    // What: The reading context for this root.
    // Why:  The source and lifted-library readers share one context.
    let context: ReadingContext = ReadingContext::new(root.to_path_buf());
    // What: Every source file of the program crate with its text.
    // Why:  The placement tree and known-file maps are built from one walk.
    let sources: CrateSources = read_crate_sources(&context).map_err(|error| return error.to_string())?;
    // What: The planning data with the tree facts it read.
    // Why:  Placements use its own tree for rows and sidecar subjects.
    let data: PlacementDataWithTheFacts = placement_data_of(&context).map_err(|error| return error.to_string())?;
    // What: The folder under which row paths are keyed.
    // Why:  File names under `src` are computed relative to this folder.
    let source_root: PathBuf = source_root_of(&context);
    // What: The tree facts inside the placement data.
    // Why:  Placement lookup needs the subjects and source paths it holds.
    let tree = match data.tree.as_ref() {
        Some(found) => found,
        None => return Err("the placement data reading built no tree".to_string()),
    };
    // What: Every file's placement row and rule.
    // Why:  Both library readings ask one row per source file.
    let placements = placements_in(PlacementsInput {
        data: &data,
        tree: Some(tree),
    })
    .map_err(|error| return error.to_string())?;
    // What: Every placed file and the module maps a use counter needs.
    // Why:  This is the same collection the TypeScript helpers build by hand.
    let known: KnownFiles = known_files_of(&sources, tree, &placements, source_root.as_path())
        .map_err(|error| return error.to_string())?;
    // What: The crate order for program, above and below use categories.
    // Why:  The counted path readers consult this order.
    let order: Vec<String> = order_of(data.lifted.as_slice(), data.folded.as_slice());
    // What: The program crate's root module names.
    // Why:  Lifted file paths resolve against these names.
    let program_roots: BTreeSet<String> = program_roots_of(&known.module_chains, data.folded.as_slice());
    return Ok(PlacedFacts {
        context,
        data,
        known,
        order,
        program_roots,
    });
}

// One library's lifted crate record, with an empty one when its package is absent.
//
// In TS you'd write (pseudocode):
// ```ts
// const crate = held.crates.get(library) ?? { chains: new Set(), items: new Set(), programRoots };
// ```
fn lifted_crate_for(
    held: &git_policy_cli_container_tests::split_dependency_uses::LiftedCrates,
    library: &str,
    program_roots: &BTreeSet<String>,
) -> LiftedCrate {
    return match held.crates.get(library) {
        Some(found) => found.clone(),
        None => LiftedCrate {
            chains: BTreeSet::new(),
            items: BTreeSet::new(),
            program_roots: program_roots.clone(),
        },
    };
}

/// Read the repair library's test files and every path of theirs naming the program.
///
/// What:
///  uses the ported `library_test_files_of` for the files and counts,
///  then counts each file's paths with the ported crate-file and lifted-file readers.
/// Why:
///  This reproduces the TypeScript `programPathsOfTheLibrarysTestFiles` answer
///  without adding a second production layout reader.
pub fn program_paths_of_the_librarys_test_files(
    root: &Path,
    library: &str,
) -> Result<LibraryTestFilesReading, String> {
    // What: The library's test files and module names from the ported layout operation.
    // Why:  The TypeScript helper's file selection is already owned by this reader.
    let layout = library_test_files_of(root, library).map_err(|error| return error.to_string())?;
    // What: The shared placement facts and use lookup maps.
    // Why:  Counting one file's paths needs the maps the command builds.
    let facts: PlacedFacts = placed_facts_of(root)?;
    // What: Every lifted library's sources.
    // Why:  The lifted crate records and package test files come from them.
    let libraries = read_lifted_library_sources(&facts.context).map_err(|error| return error.to_string())?;
    // What: Each lifted library's crate and file module chains.
    // Why:  A lifted test file's crate paths resolve against its own library.
    let held = lifted_crates_of(libraries.as_slice(), &facts.program_roots);
    // What: This library's own lifted crate record.
    // Why:  An absent package answers empty chains and items.
    let lifted_crate: LiftedCrate = lifted_crate_for(&held, library, &facts.program_roots);
    // What: The paths that name the program, in file walk order.
    // Why:  The captured TypeScript outcomes are compared in this order.
    let mut program_paths: Vec<ProgramPath> = Vec::new();
    // What: The tree's subjects for crate file module chains.
    // Why:  A crate test file's own chain comes from the placement tree.
    let subjects = match facts.data.tree.as_ref() {
        Some(tree) => &tree.subjects,
        None => return Err("the placement data reading built no tree".to_string()),
    };
    for file in &layout.files {
        if file.lifted {
            // What: The module chain of one lifted package file.
            // Why:  A path in it is resolved against its own module chain.
            let own_chain: Vec<String> = held
                .chains_of_files
                .get(Path::new(file.file.as_str()))
                .cloned()
                .unwrap_or_default();
            // What: The counted paths of this lifted test file.
            // Why:  Only paths that use the program are reported.
            let counted = counted_paths_of_a_lifted_file(
                file.text.as_str(),
                own_chain.as_slice(),
                &lifted_crate,
                library,
                facts.order.as_slice(),
                facts.data.folded.as_slice(),
            );
            for path in counted {
                if path.use_kind == Use::Program {
                    program_paths.push(ProgramPath {
                        file: file.under.clone(),
                        path: path.written,
                    });
                }
            }
            continue;
        }
        // What: The module chain of one crate test file.
        // Why:  Its `crate::` and relative paths are resolved from this chain.
        let own_chain: Vec<String> = module_chain_of(file.under.as_str(), subjects);
        // What: The counted paths of this crate test file.
        // Why:  The shared crate-file reader assigns each path a use.
        let counted = counted_paths_of_a_crate_file(
            file.text.as_str(),
            own_chain.as_slice(),
            &facts.known.chains_by_name,
            &facts.known.module_chains,
            &facts.known.tree_chains,
            library,
            facts.order.as_slice(),
            facts.data.folded.as_slice(),
        );
        for path in counted {
            if path.use_kind == Use::Program {
                program_paths.push(ProgramPath {
                    file: file.under.clone(),
                    path: path.written,
                });
            }
        }
    }
    return Ok(LibraryTestFilesReading {
        test_files: layout.test_files,
        names: layout.names,
        program_paths,
    });
}

/// Read every file of one library and every path of theirs naming the program.
///
/// What:
///  takes all placed crate files the plan gives the library and all files in its
///  lifted package,
///  and counts each with the corresponding ported path reader.
/// Why:
///  This reproduces the TypeScript `programPathsOfALibrary` answer over either
///  tree shape and over a lifted package.
pub fn program_paths_of_a_library(
    root: &Path,
    library: &str,
) -> Result<LibraryReading, String> {
    // What: The shared placement facts and use lookup maps.
    // Why:  Both crate and lifted files need the same crate order and maps.
    let facts: PlacedFacts = placed_facts_of(root)?;
    // What: Every lifted library's sources.
    // Why:  The lifted crate records and package files come from them.
    let libraries = read_lifted_library_sources(&facts.context).map_err(|error| return error.to_string())?;
    // What: Each lifted library's crate and file module chains.
    // Why:  A lifted file's `crate::` path resolves against its own library.
    let held = lifted_crates_of(libraries.as_slice(), &facts.program_roots);
    // What: This library's own lifted crate record.
    // Why:  An absent package answers empty chains and items.
    let lifted_crate: LiftedCrate = lifted_crate_for(&held, library, &facts.program_roots);
    // What: How many files the library holds.
    // Why:  A zero count is how a tree that holds no library file is noticed.
    let mut library_files: usize = 0;
    // What: Every path of those files that names the program.
    // Why:  The captured TypeScript outcomes are compared in this order.
    let mut program_paths: Vec<ProgramPath> = Vec::new();
    for file in &facts.known.files {
        if file.crate_name != library {
            continue;
        }
        library_files += 1;
        // What: The counted paths of one crate library file.
        // Why:  Only paths that use the program are reported.
        let counted = counted_paths_of_a_crate_file(
            file.text.as_str(),
            file.own_chain.as_slice(),
            &facts.known.chains_by_name,
            &facts.known.module_chains,
            &facts.known.tree_chains,
            library,
            facts.order.as_slice(),
            facts.data.folded.as_slice(),
        );
        for path in counted {
            if path.use_kind == Use::Program {
                program_paths.push(ProgramPath {
                    file: file.named.clone(),
                    path: path.written,
                });
            }
        }
    }
    // What: Every file standing in a lifted package.
    // Why:  The library's package sources are counted beside crate files.
    let package_files = lifted_library_files_of(libraries.as_slice());
    for file in package_files {
        if file.library != library {
            continue;
        }
        library_files += 1;
        // What: The package file's path from the repository root.
        // Why:  The captured path names the file where it stands after the lift.
        let path_text: String = file.file.to_string_lossy().into_owned();
        let under: String = name_in_tree(root, path_text.as_str());
        // What: The module chain of this lifted file.
        // Why:  Its own-crate paths resolve against its module chain.
        let own_chain: Vec<String> = held
            .chains_of_files
            .get(&file.file)
            .cloned()
            .unwrap_or_default();
        // What: The counted paths of this lifted library file.
        // Why:  Only paths that use the program are reported.
        let counted = counted_paths_of_a_lifted_file(
            file.text.as_str(),
            own_chain.as_slice(),
            &lifted_crate,
            library,
            facts.order.as_slice(),
            facts.data.folded.as_slice(),
        );
        for path in counted {
            if path.use_kind == Use::Program {
                program_paths.push(ProgramPath {
                    file: under.clone(),
                    path: path.written,
                });
            }
        }
    }
    return Ok(LibraryReading {
        library_files,
        program_paths,
    });
}
