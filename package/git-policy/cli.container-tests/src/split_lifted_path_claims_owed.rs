//! What:
//!  The paths one lifted library's package owes and the paths no file stands
//!  at.
//! Why:
//!  Round eleven reads that a lift wrote each of its files where its placement
//!  names it,
//!  and this joins the expected-set reading with the missing-file probe.
//!  Captured from
//!  `the-crate-split-rounds-left-the-paths-a-lift-owes.ts`.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // pathsThePlacingGivesALibrary in the-paths-a-lift-owes.ts
//! ```

/// Import the shared placement reading.
use crate::split_file_placement::Placements;
/// Import the shared placement data with facts.
use crate::split_rust_source_paths::PlacementDataWithTheFacts;
/// Import the lifted library source record.
use crate::split_library_source_rounds::LiftedLibrarySources;
/// Import the lifted package folder namer.
use crate::split_lifted_crate_names_library_names::library_package_folder_of;
/// Import the path claims error.
use crate::split_lifted_path_claims_error::LiftPathClaimsError;
/// Import the expected-files reading and its input.
use crate::split_lifted_path_claims_expected_files::{
    ExpectedFilesInput,
    expected_files_of,
};
/// Import the empty expected set and missing-path probe.
use crate::split_lifted_path_claims_shapes::{
    no_expected_files,
    paths_no_file_stands_at_of,
};
/// Import this group's records.
use crate::split_lifted_path_claims_types::{
    CrateUnderOf,
    DeclaredFilesByFile,
    GivenFile,
    NamedRow,
    PathsALiftOwes,
};
/// Import borrowed path types.
use std::path::{
    Path,
    PathBuf,
};

/// What:
///  The borrowed inputs of one lifted library's owed paths.
/// Why:
///  The function reads the tree's data,
///  rows and declarations without copying them.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type PathsALiftOwesInput = {
///   root: string; library: string; data: PlacementData; level: string;
///   placements: Placements; rows: readonly NamedRow[];
///   given: readonly GivenFile[];
///   crateDeclarations: ReadonlyMap<string, readonly DeclaredFile[]>;
///   crateUnderOf: ReadonlyMap<string, string>;
///   ownPackage?: LiftedLibrarySources;
///   packageDeclarations?: ReadonlyMap<string, readonly DeclaredFile[]>;
/// };
/// ```
#[derive(Clone, Copy)]
pub struct PathsALiftOwesInput<'a, 'p> {
    /// Repository root the package is read from.
    pub root: &'a Path,
    /// The library's job name.
    pub library: &'a str,
    /// The plan's placement data with the facts its reader built.
    pub data: &'a PlacementDataWithTheFacts,
    /// The level every path key of the plan's data carries.
    pub level: &'a str,
    /// The placing of one file of the crate.
    pub placements: &'a Placements<'p>,
    /// The rows of the plan's data that name the library.
    pub rows: &'a [NamedRow],
    /// The files standing in the program crate that the placing gives it.
    pub given: &'a [GivenFile],
    /// Every file the program crate's own files declare.
    pub crate_declarations: &'a DeclaredFilesByFile,
    /// Each crate file's path under the crate's `src` folder.
    pub crate_under_of: &'a CrateUnderOf,
    /// The library's own package sources,
    /// absent when no package stands for it.
    pub own_package: Option<&'a LiftedLibrarySources>,
    /// Every file the package's own files declare,
    /// absent when no package stands for it.
    pub package_declarations: Option<&'a DeclaredFilesByFile>,
}

/// What:
///  Read the paths one lifted library's package owes and the ones no file
///  stands at.
/// Why:
///  A tree whose shelf file could not be read answers an empty expected set,
///  and otherwise the expected set is compared with the files on disk.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function pathsThePlacingGivesALibrary(input): Promise<PathsALiftOwes>
/// ```
pub fn paths_the_placing_gives_a_library(
    input: PathsALiftOwesInput<'_, '_>
) -> Result<PathsALiftOwes, LiftPathClaimsError> {
    // The expected set: empty when the shelf file could not be read.
    let expected = match input.data.stands.as_ref() {
        None => no_expected_files(),
        Some(stands) => {
            // The folder the library's crate stands in.
            let package_folder: PathBuf = library_package_folder_of(
                input.root,
                input.library,
            );
            // The folder the package's sources stand in, empty without a package.
            let package_source_folder: PathBuf = match input.own_package {
                Some(own) => own.source_folder.clone(),
                None => PathBuf::new(),
            };
            expected_files_of(ExpectedFilesInput {
                library: input.library,
                package_folder: package_folder.as_path(),
                stands,
                level: input.level,
                placements: input.placements,
                rows: input.rows,
                given: input.given,
                crate_declarations: input.crate_declarations,
                crate_under_of: input.crate_under_of,
                package_source_folder: package_source_folder.as_path(),
                package_declarations: input.package_declarations,
            })?
        }
    };
    // The expected paths no regular file stands at.
    let paths_no_file_stands_at: Vec<String> =
        paths_no_file_stands_at_of(input.root, expected.paths.as_slice());
    return Ok(PathsALiftOwes {
        expected,
        paths_no_file_stands_at,
    });
}
