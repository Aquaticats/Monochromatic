//! What:
//!  The owned row,
//!  given-file,
//!  declaration and package maps of one lifted path request.
//! Why:
//!  Both lower-level tree operations read the same inputs the combined
//!  reading builds,
//!  and this computes them once over the shared placement readers.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! const p = await pathsInputs(root, request);
//! ```

/// Import the placement data record and source walk.
use git_policy_cli_container_tests::split_placement_inputs::CrateSources;
/// Import the placement reader and its errors.
use git_policy_cli_container_tests::split_file_placement::Placements;
/// Import the lifted library source reader.
use git_policy_cli_container_tests::split_library_source_rounds::{
    LiftedLibrarySources,
    read_lifted_library_sources,
};
/// Import the lifted library source record uses.
use git_policy_cli_container_tests::split_placement_inputs::ReadingContext;
/// Import the data with facts record.
use git_policy_cli_container_tests::split_rust_source_paths::PlacementDataWithTheFacts;
/// Import the path helpers and record types.
use git_policy_cli_container_tests::split_lifted_path_claims::{
    CrateUnderOf,
    DeclaredFilesByFile,
    GivenFile,
    LiftPathClaimsError,
    NamedRow,
};
/// Import internal conversions and level reader.
use git_policy_cli_container_tests::split_lifted_path_claims_conversions::{
    declared_files_by_path,
    tree_name_of,
    tree_sources_from_inputs,
};
use git_policy_cli_container_tests::split_file_placement::level_of_data_paths;
use git_policy_cli_container_tests::split_library_code_uses::is_the_program;
/// Import ordered maps.
use std::collections::BTreeMap;
/// Import borrowed path type.
use std::path::Path;

/// What:
///  The owned inputs built from one tree for a lower-level path reading.
/// Why:
///  The placement itself borrows its data and tree,
///  so the maps built from it stay owned beside the caller's locals.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type PathEnvironment = {
///   underOf: Map<string, string>;
///   givenByCrate: Map<string, GivenFile[]>;
///   rowsOfCrate: Map<string, NamedRow[]>;
///   level: string;
///   crateDeclarations: Map<string, DeclaredFile[]>;
///   packages: Map<string, LiftedLibrarySources>;
/// };
/// ```
pub(super) struct PathEnvironment {
    /// Each source's path under the crate's `src` folder.
    pub under_of: CrateUnderOf,
    /// The given files of each crate name.
    pub given_by_crate: BTreeMap<String, Vec<GivenFile>>,
    /// The plan rows of each crate name.
    pub rows_of_crate: BTreeMap<String, Vec<NamedRow>>,
    /// The level every data path key carries.
    pub level: String,
    /// Every file the program crate's own files declare.
    pub crate_declarations: DeclaredFilesByFile,
    /// Each lifted library's own package sources.
    pub packages: BTreeMap<String, LiftedLibrarySources>,
}

/// What:
///  Build the owned maps a lower-level path reading takes.
/// Why:
///  The maps mirror the combined reading's inputs over shared placement
///  and declaration readers.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function buildPathEnvironment(root, sources, data, placements, sourceRoot)
/// ```
pub(super) fn build_path_environment(
    root: &Path,
    sources: &CrateSources,
    data: &PlacementDataWithTheFacts,
    placements: &Placements<'_>,
    source_root: &Path,
) -> Result<PathEnvironment, LiftPathClaimsError> {
    // Each source's path under `src`,
    // and the files the placing gives each library.
    let mut under_of: CrateUnderOf = BTreeMap::new();
    let mut given_by_crate: BTreeMap<String, Vec<GivenFile>> = BTreeMap::new();
    for source in &sources.sources {
        let under: String = tree_name_of(source_root, source.as_path());
        let _ = under_of.insert(source.clone(), under.clone());
        let answer = placements.row_of(under.as_str())?;
        let row = match answer.row {
            Some(found) => found,
            None => continue,
        };
        if is_the_program(row.crate_name.as_str(), data.folded.as_slice()) {
            continue;
        }
        let held = given_by_crate.entry(row.crate_name.clone()).or_default();
        held.push(GivenFile {
            file: source.clone(),
            row,
        });
    }
    // Each crate's rows in planning then decided order.
    let mut rows_of_crate: BTreeMap<String, Vec<NamedRow>> = BTreeMap::new();
    for (key, row) in data.placements.iter().chain(data.decided.iter()) {
        let named = rows_of_crate.entry(row.crate_name.clone()).or_default();
        named.push(NamedRow {
            key: key.clone(),
            row: row.clone(),
        });
    }
    let level: String = level_of_data_paths(data);
    let tree_sources = tree_sources_from_inputs(sources);
    let crate_declarations: DeclaredFilesByFile =
        declared_files_by_path(&tree_sources);
    // Each lifted library's own package sources.
    let context = ReadingContext::new(root.to_path_buf());
    let mut packages: BTreeMap<String, LiftedLibrarySources> = BTreeMap::new();
    for one in read_lifted_library_sources(&context)? {
        let _ = packages.insert(one.library.clone(), one);
    }
    return Ok(PathEnvironment {
        under_of,
        given_by_crate,
        rows_of_crate,
        level,
        crate_declarations,
        packages,
    });
}
