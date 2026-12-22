//! What:
//!  Every path a lifted library's files must stand at,
//!  read from its rows,
//!  the files given to it and the declarations beside them.
//! Why:
//!  A lift must write each placed file where its placement names it,
//!  whether the placing gave it by a row or by the sidecar or split rule.
//!  Captured from
//!  `the-crate-split-rounds-left-the-path-a-lifted-file-stands-at.ts`.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // expectedFilesOf in the-path-a-lifted-file-stands-at.ts
//! ```

/// Import the shared placement and target standing types.
use crate::split_file_placement::{
    Placements,
    WhereEachTargetFolderStands,
};
/// Import the shared source path helpers.
use crate::split_rust_source_paths::{
    folder_of,
    is_sidecar,
    module_of,
};
/// Import the source folder constant.
use crate::split_placement_inputs::SOURCE_FOLDER;
/// Import the placement error for the row lookup.
use crate::split_lifted_path_claims_error::LiftPathClaimsError;
/// Import the path builder.
use crate::split_lifted_path_claims_shapes::library_target_path_of;
/// Import the sidecar path builder.
use crate::split_lifted_path_claims_sidecars::hold_sidecar_of;
/// Import this group's records.
use crate::split_lifted_path_claims_types::{
    CrateUnderOf,
    DeclaredFilesByFile,
    ExpectedFiles,
    GivenFile,
    NamedRow,
    PlacedPath,
};
/// Import the tree-relative path namer.
use crate::split_lifted_path_claims_conversions::tree_name_of;
/// Import ordered paths.
use std::collections::BTreeSet;
/// Import borrowed and owned path types.
use std::path::{
    Path,
    PathBuf,
};

/// What:
///  The borrowed inputs of one expected-files reading.
/// Why:
///  Every input is borrowed so the reading compares a tree without copies,
///  and the optional package declarations stay absent when no package stands.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type ExpectedFilesInput = {
///   library: string; packageFolder: string; stands: WhereEachTargetFolderStands;
///   level: string; placements: Placements; rows: readonly NamedRow[];
///   given: readonly GivenFile[];
///   crateDeclarations: ReadonlyMap<string, readonly DeclaredFile[]>;
///   crateUnderOf: ReadonlyMap<string, string>;
///   packageSourceFolder: string;
///   packageDeclarations?: ReadonlyMap<string, readonly DeclaredFile[]>;
/// };
/// ```
#[derive(Clone, Copy)]
pub struct ExpectedFilesInput<'a, 'p> {
    /// The library's job name.
    pub library: &'a str,
    /// The folder the library's crate stands in.
    pub package_folder: &'a Path,
    /// Where each target folder stands after the move.
    pub stands: &'a WhereEachTargetFolderStands,
    /// The level every path key of the plan's data carries.
    pub level: &'a str,
    /// The placing of one file in the crate.
    pub placements: &'a Placements<'p>,
    /// The rows of the plan's data naming the library.
    pub rows: &'a [NamedRow],
    /// The files the placing gives the library from the program crate.
    pub given: &'a [GivenFile],
    /// Every file the program crate's own files declare.
    pub crate_declarations: &'a DeclaredFilesByFile,
    /// Each crate source's path under its `src` folder.
    pub crate_under_of: &'a CrateUnderOf,
    /// The folder the library package's sources stand in.
    pub package_source_folder: &'a Path,
    /// Every file the library package's own files declare,
    /// absent when no package stands.
    pub package_declarations: Option<&'a DeclaredFilesByFile>,
}

// Hold one placed path in the expected set or the missing shelf set.
fn hold_path(
    placed: PlacedPath,
    expected: &mut Vec<PathBuf>,
    seen: &mut BTreeSet<PathBuf>,
    missing_shelves: &mut Vec<String>,
    package_folder: &Path,
) {
    if let Some(missing) = placed.missing
        && !missing_shelves.contains(&missing)
    {
        missing_shelves.push(missing);
    }
    if let Some(path) = placed.path {
        let full: PathBuf = package_folder.join(path.as_str());
        if seen.insert(full.clone()) {
            expected.push(full);
        }
    }
}

/// What:
///  The paths one library's files must stand at inside its package.
/// Why:
///  Rows,
///  given files,
///  `#[path]` sidecars and folder index declarations are all sources of a
///  file the placing gives the library.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function expectedFilesOf(input: ExpectedFilesInput): ExpectedFiles
/// ```
pub fn expected_files_of(
    input: ExpectedFilesInput<'_, '_>
) -> Result<ExpectedFiles, LiftPathClaimsError> {
    // The expected paths in discovery order.
    let mut expected: Vec<PathBuf> = Vec::new();
    // The paths already held.
    let mut seen: BTreeSet<PathBuf> = BTreeSet::new();
    // The target folders no shelf row names.
    let mut missing_shelves: Vec<String> = Vec::new();
    for named in input.rows {
        let placed: PlacedPath = library_target_path_of(
            &named.row,
            named.key.as_str(),
            input.stands,
            input.level,
        );
        hold_path(
            placed,
            &mut expected,
            &mut seen,
            &mut missing_shelves,
            input.package_folder,
        );
    }
    for file in input.given {
        // The key a row that names no file keeps for this given file.
        let key: String = file_name_of_given_file(file, input.crate_under_of);
        let placed: PlacedPath = library_target_path_of(
            &file.row,
            key.as_str(),
            input.stands,
            "",
        );
        hold_path(
            placed,
            &mut expected,
            &mut seen,
            &mut missing_shelves,
            input.package_folder,
        );
    }
    for (declaring_file, declared) in input.crate_declarations {
        // The declaring file's path under the program crate's `src` folder.
        let mut declaring_under: &str = "";
        if let Some(found) = input.crate_under_of.get(declaring_file.as_path()) {
            declaring_under = found.as_str();
        }
        for one in declared {
            // The declared file's old path under `src`.
            let declared_under: String = under_of_declared(
                declaring_under,
                one.name.as_str(),
            );
            let answer = input.placements.row_of(declared_under.as_str())?;
            if let Some(placed_row) = answer.row
                && placed_row.crate_name == input.library
            {
                let placed: PlacedPath = library_target_path_of(
                    &placed_row,
                    declared_under.as_str(),
                    input.stands,
                    input.level,
                );
                hold_path(
                    placed,
                    &mut expected,
                    &mut seen,
                    &mut missing_shelves,
                    input.package_folder,
                );
                continue;
            }
            if let Some(placed) = hold_sidecar_of(
                one,
                declaring_file.as_path(),
                declaring_under,
                input.given,
                input.library,
                input.stands,
                input.level,
            ) {
                hold_path(
                    placed,
                    &mut expected,
                    &mut seen,
                    &mut missing_shelves,
                    input.package_folder,
                );
            }
        }
    }
    if let Some(package_declarations) = input.package_declarations {
        for (declaring_file, declared) in package_declarations {
            // The declaring file's path under the package's source folder.
            let declaring_under: String = tree_name_of(
                input.package_source_folder,
                declaring_file.as_path(),
            );
            // The folder the declaring file stands in.
            let folder: String = folder_of(declaring_under.as_str());
            for one in declared {
                // The declared file's path under the package's source folder.
                let declared_under: String = under_of_declared(
                    declaring_under.as_str(),
                    one.name.as_str(),
                );
                let answer = input.placements.row_of(declared_under.as_str())?;
                if let Some(placed_row) = answer.row
                    && placed_row.crate_name == input.library
                {
                    let placed: PlacedPath = library_target_path_of(
                        &placed_row,
                        declared_under.as_str(),
                        input.stands,
                        input.level,
                    );
                    hold_path(
                        placed,
                        &mut expected,
                        &mut seen,
                        &mut missing_shelves,
                        input.package_folder,
                    );
                    continue;
                }
                if is_sidecar(one.name.as_str()) {
                    // The path beside the declaring file keeping the declared name.
                    let mut segments: Vec<&str> = Vec::new();
                    if !SOURCE_FOLDER.is_empty() {
                        segments.push(SOURCE_FOLDER);
                    }
                    if !folder.is_empty() {
                        segments.push(folder.as_str());
                    }
                    if !one.name.is_empty() {
                        segments.push(one.name.as_str());
                    }
                    let placed = PlacedPath {
                        path: Some(segments.join("/")),
                        missing: None,
                    };
                    hold_path(
                        placed,
                        &mut expected,
                        &mut seen,
                        &mut missing_shelves,
                        input.package_folder,
                    );
                }
            }
        }
    }
    let count: usize = expected.len();
    return Ok(ExpectedFiles {
        paths: expected,
        count,
        missing_shelves,
    });
}

// The path of one declared file under the source folder that declares it.
fn under_of_declared(
    declaring_under: &str,
    name: &str,
) -> String {
    // The folder the declaring file stands in.
    let folder: String = folder_of(declaring_under);
    if folder.is_empty() {
        return name.to_string();
    }
    return format!("{folder}/{name}");
}

/// What:
///  The path a given file's own module name gives,
///  used when its row names no file.
/// Why:
///  A given file's row keeps its own name,
///  which is the module its path under `src` spells.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function fileNameOfGivenFile({ file, crateUnderOf }): string
/// ```
fn file_name_of_given_file(
    file: &GivenFile,
    crate_under_of: &CrateUnderOf,
) -> String {
    // The file's path under the program crate's `src` folder.
    let under: String = match crate_under_of.get(file.file.as_path()) {
        Some(found) => found.clone(),
        None => String::new(),
    };
    return module_of(under.as_str());
}
