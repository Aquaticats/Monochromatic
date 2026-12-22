//! What:
//!  Tree-backed request dispatch for the split lifted path claims corpus.
//! Why:
//!  Every captured tree case builds its own repository root and calls the
//!  shared readers and this group's public operations.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! await runTreeRequest(request, root);
//! ```

/// Import JSON values.
use serde_json::Value;
/// Import the placement data reader and tree facts.
use git_policy_cli_container_tests::split_placement_tree::{
    placement_data_of,
    placement_tree_of,
};
/// Import the placement input and reader.
use git_policy_cli_container_tests::split_file_placement::{
    PlacementsInput,
    placements_in,
};
/// Import the lifted package folder namer.
use git_policy_cli_container_tests::split_lifted_crate_names_library_names::library_package_folder_of;
/// Import the shared source readers.
use git_policy_cli_container_tests::split_placement_inputs::{
    ReadingContext,
    read_crate_sources,
    source_root_of,
};
/// Import this group's public operations and inputs.
use git_policy_cli_container_tests::split_lifted_path_claims::{
    ExpectedFilesInput,
    LiftPathClaimsError,
    LiftedLibraryReadingsInput,
    PathsALiftOwesInput,
    expected_files_of,
    lifted_library_readings_of,
    paths_no_file_stands_at_of,
    paths_the_placing_gives_a_library,
};
/// Import internal conversions used to build declarations.
use git_policy_cli_container_tests::split_lifted_path_claims_conversions::{
    declared_files_by_path,
    tree_sources_from_inputs,
    tree_sources_from_lifted,
};
/// Import ordered paths.
use std::path::{
    Path,
    PathBuf,
};

use super::environment::{
    PathEnvironment,
    build_path_environment,
};
use super::fixture_tree::string_list;

// The two shared locals every lower-level path request builds.
struct TreeReading {
    data: git_policy_cli_container_tests::split_rust_source_paths::PlacementDataWithTheFacts,
    tree: git_policy_cli_container_tests::split_rust_source_paths::PlacementTree,
    environment: PathEnvironment,
}

// Read the placement data,
// tree facts and owned environment of one tree.
fn read_tree_request(
    root: &Path
) -> Result<TreeReading, LiftPathClaimsError> {
    let context = ReadingContext::new(root.to_path_buf());
    let sources = read_crate_sources(&context).map_err(LiftPathClaimsError::from)?;
    let data = placement_data_of(&context)?;
    let source_root: PathBuf = source_root_of(&context);
    let tree_sources = tree_sources_from_inputs(&sources);
    let tree = placement_tree_of(&tree_sources, source_root.as_path());
    let placements = placements_in(PlacementsInput {
        data: &data,
        tree: Some(&tree),
        files: None,
    })?;
    let environment = build_path_environment(
        root,
        &sources,
        &data,
        &placements,
        source_root.as_path(),
    )?;
    return Ok(TreeReading {
        data,
        tree,
        environment,
    });
}

// Rebuild the placement reading from a data and tree pair.
fn placements_of(
    reading: &TreeReading
) -> Result<git_policy_cli_container_tests::split_file_placement::Placements<'_>, LiftPathClaimsError> {
    let placements = placements_in(PlacementsInput {
        data: &reading.data,
        tree: Some(&reading.tree),
        files: None,
    })?;
    return Ok(placements);
}

// Read the lifted library readings of one request.
fn lifted_readings_of(
    root: &Path,
    request: &Value,
) -> Result<Value, LiftPathClaimsError> {
    let context = ReadingContext::new(root.to_path_buf());
    let sources = read_crate_sources(&context).map_err(LiftPathClaimsError::from)?;
    let libraries: Vec<String> = string_list(&request["libraries"]);
    let readings = lifted_library_readings_of(LiftedLibraryReadingsInput {
        root,
        sources: &sources,
        libraries: libraries.as_slice(),
    })?;
    return Ok(serde_json::to_value(readings).expect("readings serialize"));
}

// Read the expected files of one request.
fn expected_files_request(
    root: &Path,
    request: &Value,
) -> Result<Value, LiftPathClaimsError> {
    let reading = read_tree_request(root)?;
    let placements = placements_of(&reading)?;
    let library: &str = request["library"]
        .as_str()
        .expect("library is text");
    let stands = match reading.data.stands.as_ref() {
        Some(found) => found,
        None => panic!("expected-files case holds no shelf standings"),
    };
    let package_folder: PathBuf = library_package_folder_of(root, library);
    let own = reading.environment.packages.get(library);
    let package_source_folder: PathBuf = match own {
        Some(one) => one.source_folder.clone(),
        None => PathBuf::new(),
    };
    let package_declarations = match own {
        Some(one) => {
            let own_sources = tree_sources_from_lifted(one);
            Some(declared_files_by_path(&own_sources))
        }
        None => None,
    };
    let rows = match reading.environment.rows_of_crate.get(library) {
        Some(found) => found.as_slice(),
        None => &[],
    };
    let given = match reading.environment.given_by_crate.get(library) {
        Some(found) => found.as_slice(),
        None => &[],
    };
    let expected = expected_files_of(ExpectedFilesInput {
        library,
        package_folder: package_folder.as_path(),
        stands,
        level: reading.environment.level.as_str(),
        placements: &placements,
        rows,
        given,
        crate_declarations: &reading.environment.crate_declarations,
        crate_under_of: &reading.environment.under_of,
        package_source_folder: package_source_folder.as_path(),
        package_declarations: package_declarations.as_ref(),
    })?;
    return Ok(serde_json::to_value(expected).expect("expected files serialize"));
}

// Read the owed paths of one request.
fn owed_request(
    root: &Path,
    request: &Value,
) -> Result<Value, LiftPathClaimsError> {
    let reading = read_tree_request(root)?;
    let placements = placements_of(&reading)?;
    let library: &str = request["library"]
        .as_str()
        .expect("library is text");
    let own = reading.environment.packages.get(library);
    let package_declarations = match own {
        Some(one) => {
            let own_sources = tree_sources_from_lifted(one);
            Some(declared_files_by_path(&own_sources))
        }
        None => None,
    };
    let rows = match reading.environment.rows_of_crate.get(library) {
        Some(found) => found.as_slice(),
        None => &[],
    };
    let given = match reading.environment.given_by_crate.get(library) {
        Some(found) => found.as_slice(),
        None => &[],
    };
    let owed = paths_the_placing_gives_a_library(PathsALiftOwesInput {
        root,
        library,
        data: &reading.data,
        level: reading.environment.level.as_str(),
        placements: &placements,
        rows,
        given,
        crate_declarations: &reading.environment.crate_declarations,
        crate_under_of: &reading.environment.under_of,
        own_package: own,
        package_declarations: package_declarations.as_ref(),
    })?;
    return Ok(serde_json::to_value(owed).expect("owed paths serialize"));
}

// Read the missing paths of one request.
fn missing_paths_request(
    root: &Path,
    request: &Value,
) -> Result<Value, LiftPathClaimsError> {
    let mut paths: Vec<PathBuf> = Vec::new();
    for relative in string_list(&request["pathsUnderRoot"]) {
        paths.push(root.join(relative));
    }
    let missing = paths_no_file_stands_at_of(root, paths.as_slice());
    return Ok(serde_json::to_value(missing).expect("missing paths serialize"));
}

/// What:
///  Dispatch one captured tree request.
/// Why:
///  Each case calls only public operations over a freshly materialized root.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// async function runTreeRequest(request, root): Promise<unknown>
/// ```
pub(super) fn run_tree_request(
    request: &Value,
    root: &Path,
) -> Result<Value, LiftPathClaimsError> {
    let operation: &str = request["operation"]
        .as_str()
        .expect("tree operation is text");
    return match operation {
        "liftedLibraryReadingsOf" => lifted_readings_of(root, request),
        "expectedFilesOf" => expected_files_request(root, request),
        "pathsThePlacingGivesALibrary" => owed_request(root, request),
        "pathsNoFileStandsAtOf" => missing_paths_request(root, request),
        _ => panic!("unknown tree operation {operation}"),
    };
}
