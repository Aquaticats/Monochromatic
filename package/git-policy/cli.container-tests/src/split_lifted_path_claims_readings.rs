//! What:
//!  Whether each library the plan lifts has left the program crate,
//!  combining its manifest,
//!  package sources,
//!  placed files,
//!  program dependencies and package facts.
//! Why:
//!  Rounds 3,
//!  9,
//!  10 and 11 read one typed record per library,
//!  and a manifest standing while a file remains in the crate is not a lift.
//!  Captured from `the-crate-split-rounds-left-whether-a-library-has-left-the-library-readings.ts`.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // liftedLibraryReadingsOf in whether-a-library-has-left-the-library-readings.ts
//! ```

/// Import the shared placement reading and tree facts builder.
use crate::split_file_placement::{
    PlacementsInput,
    placements_in,
};
/// Import the builders of the placement data and its tree facts.
///
/// What:
///     `placement_data_of` reads the plan's data from the crate's sources,
///     and `placement_tree_of` builds the tree facts the placement rules need;
///     their sibling a hand-built record would drift from the readers the mover uses.
/// Why:
///     a lifted library's owed paths are read from the same data the mover places with.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { placementDataOf, placementTreeOf } from './split-placement-tree.ts';
/// ```
use crate::split_placement_tree::{
    placement_data_of,
    placement_tree_of,
};
/// Import the shared reading inputs and constants.
use crate::split_placement_inputs::{
    CrateSources,
    PACKAGE_FOLDER,
    PLACEMENT_DATA,
    PROGRAM_MANIFEST,
    ReadingContext,
    exists,
    manifest_stands,
};
/// Import the source reader and tree namer.
use crate::split_placement_inputs::read_text;
/// Import the reader of the crate's source root folder.
///
/// What:
///     `source_root_of` returns the folder under `src` the crate's sources stand in;
///     its sibling `CrateSources` keeps the files without naming the root.
/// Why:
///     the tree facts name their source root beside the files they hold.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { sourceRootOf } from './split-placement-inputs.ts';
/// ```
use crate::split_placement_inputs::source_root_of;
/// Import the lifted package contents readers.
use crate::split_package_contents::{
    LiftedPackageHolds,
    package_source_count_of,
    program_packages_in,
    what_a_lifted_package_holds,
    why_the_package_falls_short,
};
/// Import the lifted library source reader.
use crate::split_library_source_rounds::{
    LiftedLibrarySources,
    read_lifted_library_sources,
};
/// Import the library name helpers.
use crate::split_lifted_crate_names_library_names::{
    library_crate_name_of,
    library_manifest_path_of,
    library_package_folder_of,
};
/// Import the program predicate.
use crate::split_library_code_uses::is_the_program;
/// Import the program manifest and crate-name helpers.
use crate::split_lifted_path_claims_manifest_names::{
    manifest_names_library,
    program_files_naming_of,
};
/// Import the data path level reader.
use crate::split_file_placement::level_of_data_paths;
/// Import the conversions and path readings.
use crate::split_lifted_path_claims_conversions::{
    declared_files_by_path,
    tree_name_of,
    tree_sources_from_inputs,
    tree_sources_from_lifted,
};
/// Import the refusal this reading answers with.
///
/// What:
///     `LiftPathClaimsError` is the typed refusal of the lifted path readings,
///     carrying the tree,
///     input or placement refusal it came from;
///     its sibling a bare `String` would lose the JavaScript error class name fixtures compare.
/// Why:
///     each lifted path reading answers this one refusal type.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { LiftPathClaimsError } from './split-lifted-path-claims-error.ts';
/// ```
use crate::split_lifted_path_claims_error::LiftPathClaimsError;
/// Import the reader of the paths one lifted library owes.
///
/// What:
///     `PathsALiftOwesInput` is the borrowed inputs of one library's owed paths,
///     and `paths_the_placing_gives_a_library` answers the paths the placing gives it
///     and the ones no file stands at;
///     their sibling a fresh walk per file would read the tree again for each.
/// Why:
///     the reading prints which of a library's owed paths still stand in the program crate.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { pathsThePlacingGivesALibrary, type PathsALiftOwesInput } from './split-lifted-path-claims-owed.ts';
/// ```
use crate::split_lifted_path_claims_owed::{
    PathsALiftOwesInput,
    paths_the_placing_gives_a_library,
};
/// Import the sentence writer for a library's missing files.
///
/// What:
///     `unplaced_files_sentence_of` answers the sentence a library's line owes for missing files,
///     and `UnplacedFilesSentenceInput` is its input record;
///     their sibling a sentence built inline would repeat the shelf checks.
/// Why:
///     an unreadable shelf comes first,
///     then a shelf holding none of the owed paths.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { unplacedFilesSentenceOf, type UnplacedFilesSentenceInput } from './split-lifted-path-claims-shapes.ts';
/// ```
use crate::split_lifted_path_claims_shapes::{
    UnplacedFilesSentenceInput,
    unplaced_files_sentence_of,
};
/// Import the record shapes of the lifted path readings.
///
/// What:
///     `CrateUnderOf` maps each source file to its path under its crate's `src`,
///     `DeclaredFilesByFile` maps each declaring file to the files it declares,
///     `GivenFile` is one file the placing gives a library with its row or rule,
///     `LiftedLibraryReading` is one library's lift as the tree facts answer it,
///     and `NamedRow` is a plan row naming a library;
///     their sibling loose maps would let the readers drift apart.
/// Why:
///     the readers hand these records between each other and print them as one answer.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import type { CrateUnderOf, DeclaredFilesByFile, GivenFile, LiftedLibraryReading, NamedRow } from './split-lifted-path-claims-types.ts';
/// ```
use crate::split_lifted_path_claims_types::{
    CrateUnderOf,
    DeclaredFilesByFile,
    GivenFile,
    LiftedLibraryReading,
    NamedRow,
};
/// Import the shared few-name formatter.
use crate::split_syntax_in_code_lines::first_few;
/// Import ordered maps.
use std::collections::BTreeMap;
/// Import borrowed and owned path types.
use std::path::{
    Path,
    PathBuf,
};

/// What:
///  The borrowed inputs of the combined lifted-library readings.
/// Why:
///  Rounds hold the program crate's sources,
///  and the function reads the plan's data from the root itself.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type LiftedLibraryReadingsInput = ReadingContext & {
///   sources: CrateSources; libraries: readonly string[];
/// };
/// ```
#[derive(Debug, Clone, Copy)]
pub struct LiftedLibraryReadingsInput<'a> {
    /// Repository root the data,
    /// manifest and package folders are read from.
    pub root: &'a Path,
    /// The program crate's sources,
    /// read once for every predicate.
    pub sources: &'a CrateSources,
    /// The libraries to read,
    /// in the order the line prints them.
    pub libraries: &'a [String],
}

/// What:
///  Read whether each named library the plan lifts has left the program crate.
/// Why:
///  The plan's placement data is read here,
///  and a library no row of it names is refused with the plan's own sentence.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function liftedLibraryReadingsOf(input): Promise<readonly LiftedLibraryReading[]>
/// ```
pub fn lifted_library_readings_of(
    input: LiftedLibraryReadingsInput<'_>
) -> Result<Vec<LiftedLibraryReading>, LiftPathClaimsError> {
    // The reading context built around the repository root.
    let context = ReadingContext::new(input.root.to_path_buf());
    // The folder the program crate's sources sit in.
    let source_root: PathBuf = source_root_of(&context);
    // The plan's placement data,
    // whose rows say which files the placing gives each crate.
    let data = placement_data_of(&context)?;
    // The supplied source walk in the older tree reader's shape.
    let tree_sources = tree_sources_from_inputs(input.sources);
    // The tree facts the placing reads for this source walk.
    let tree = placement_tree_of(&tree_sources, source_root.as_path());
    // The placing of every file of the crate.
    let placements = placements_in(PlacementsInput {
        data: &data,
        tree: Some(&tree),
    })?;
    // The files the placing gives each library,
    // by crate name,
    // and the files of the program in source walk order.
    let mut given: BTreeMap<String, Vec<GivenFile>> = BTreeMap::new();
    let mut program: Vec<PathBuf> = Vec::new();
    // Each source's path under its `src` folder,
    // by absolute path.
    let mut under_of: CrateUnderOf = BTreeMap::new();
    for source in &input.sources.sources {
        // This file's path under the crate's `src` folder.
        let under: String = tree_name_of(source_root.as_path(), source.as_path());
        let _ = under_of.insert(source.clone(), under.clone());
        // Where the plan puts this file.
        let answer = placements.row_of(under.as_str())?;
        let row = match answer.row {
            Some(found) => found,
            None => continue,
        };
        if is_the_program(row.crate_name.as_str(), data.folded.as_slice()) {
            program.push(source.clone());
            continue;
        }
        // The files already given to this library.
        let held = given.entry(row.crate_name.clone()).or_default();
        held.push(GivenFile {
            file: source.clone(),
            row,
        });
    }
    // Each crate's rows in planning row then decided row order.
    let mut rows_of_crate: BTreeMap<String, Vec<NamedRow>> = BTreeMap::new();
    for (key, row) in data.placements.iter().chain(data.decided.iter()) {
        let named = rows_of_crate.entry(row.crate_name.clone()).or_default();
        named.push(NamedRow {
            key: key.clone(),
            row: row.clone(),
        });
    }
    // The level every path key of the data carries.
    let level: String = level_of_data_paths(&data);
    // Every file the program crate's own files declare.
    let crate_declarations: DeclaredFilesByFile = declared_files_by_path(&tree_sources);
    // Each lifted library's own package sources by job name.
    let mut packages: BTreeMap<String, LiftedLibrarySources> = BTreeMap::new();
    for one in read_lifted_library_sources(&context)? {
        let _ = packages.insert(one.library.clone(), one);
    }
    // The program's manifest path and whole text.
    let manifest_path: PathBuf = input.root.join(PROGRAM_MANIFEST);
    let program_manifest_text: String = read_text(manifest_path.as_path())?;
    // The package names a lifted package may not depend on.
    let forbidden = program_packages_in(
        program_manifest_text.as_str(),
        data.folded.as_slice(),
    );
    // One reading per requested library in asked order.
    let mut readings: Vec<LiftedLibraryReading> = Vec::new();
    for library in input.libraries {
        // This library's manifest path as a reader opens it.
        let manifest: PathBuf = library_manifest_path_of(input.root, library.as_str());
        let there: bool = exists(manifest.as_path());
        let stands: bool = manifest_stands(manifest.as_path())?;
        let named: String = tree_name_of(input.root, manifest.as_path());
        // The files the placing gives it that still stand in the program crate.
        let mut still_standing: Vec<String> = Vec::new();
        if let Some(list) = given.get(library.as_str()) {
            for one in list {
                still_standing.push(
                    under_of
                        .get(one.file.as_path())
                        .cloned()
                        .unwrap_or_default(),
                );
            }
        }
        // The program files naming this library's crate.
        let program_files_naming: Vec<String> = program_files_naming_of(
            program.as_slice(),
            input.sources,
            &under_of,
            library.as_str(),
        );
        // Whether the program manifest depends on this library.
        let dependency_libraries: [String; 1] = [library.clone()];
        let manifest_names: bool = manifest_names_library(
            program_manifest_text.as_str(),
            dependency_libraries.as_slice(),
        );
        // How many Rust sources the library's package holds.
        let package_sources: usize =
            package_source_count_of(input.root, library.as_str())?;
        // The library's own package sources and declarations.
        let own_package = packages.get(library.as_str());
        let mut package_declarations: Option<DeclaredFilesByFile> = None;
        if let Some(own) = own_package {
            let own_sources = tree_sources_from_lifted(own);
            package_declarations = Some(declared_files_by_path(&own_sources));
        }
        // The rows and given files of this library.
        let rows: &[NamedRow] = match rows_of_crate.get(library.as_str()) {
            Some(found) => found.as_slice(),
            None => &[],
        };
        let given_files: &[GivenFile] = match given.get(library.as_str()) {
            Some(found) => found.as_slice(),
            None => &[],
        };
        // The paths its lift owes and the paths no file stands at.
        let owed = paths_the_placing_gives_a_library(PathsALiftOwesInput {
            root: input.root,
            library: library.as_str(),
            data: &data,
            level: level.as_str(),
            placements: &placements,
            rows,
            given: given_files,
            crate_declarations: &crate_declarations,
            crate_under_of: &under_of,
            own_package,
            package_declarations: package_declarations.as_ref(),
        })?;
        // The manifest's text when it stands,
        // and empty otherwise.
        let manifest_text: String = if stands {
            read_text(manifest.as_path())?
        } else {
            String::new()
        };
        // The empty text map used when no package stands.
        let empty_texts: BTreeMap<PathBuf, String> = BTreeMap::new();
        let texts = match own_package {
            Some(own) => &own.texts,
            None => &empty_texts,
        };
        // What the package's page,
        // task file,
        // manifest and files answer.
        let package_facts = what_a_lifted_package_holds(LiftedPackageHolds {
            root: input.root,
            library: library.as_str(),
            manifest: manifest_text.as_str(),
            manifest_stands: stands,
            texts,
            sibling_libraries: data.lifted.as_slice(),
            program_packages: forbidden.program_packages.as_slice(),
            program_crate_path: forbidden.program_crate_path.as_deref(),
        });
        // The facts that do not hold,
        // in the line's order.
        let mut why: Vec<String> = Vec::new();
        if !stands {
            if there {
                why.push(format!(
                    "the manifest at {named} declares no package"
                ));
            } else {
                why.push(format!("no manifest stands at {named}"));
            }
        }
        if package_sources == 0 {
            let package_folder =
                library_package_folder_of(input.root, library.as_str());
            let folder = tree_name_of(input.root, package_folder.as_path());
            why.push(format!(
                "its package at {folder} holds no Rust source of its own"
            ));
        }
        if !rows_of_crate.contains_key(library.as_str()) {
            why.push(format!(
                "no row of {PLACEMENT_DATA} names it, so the plan gives it no file"
            ));
        }
        if !still_standing.is_empty() {
            why.push(format!(
                "files the placing gives it that still stand in {PACKAGE_FOLDER}/src: {}, first {}",
                still_standing.len(),
                first_few(still_standing.as_slice())
            ));
        }
        let package_stands_with_source: bool = stands && package_sources > 0;
        if package_stands_with_source
            && let Some(sentence) = unplaced_files_sentence_of(
                UnplacedFilesSentenceInput {
                    library: library.as_str(),
                    expected: &owed.expected,
                    paths_no_file_stands_at: owed
                        .paths_no_file_stands_at
                        .as_slice(),
                    shelf_readable: data.stands.is_some(),
                    shelf_problem: data.stands_problem.as_deref(),
                },
            )
        {
            why.push(sentence);
        }
        if !program_files_naming.is_empty() && !manifest_names {
            why.push(format!(
                "{PROGRAM_MANIFEST} names no {}, which {} files of the program name",
                library_crate_name_of(library.as_str()),
                program_files_naming.len()
            ));
        }
        if package_stands_with_source {
            why.extend(why_the_package_falls_short(&package_facts, named.as_str()));
        }
        let named_places: usize = match rows_of_crate.get(library.as_str()) {
            Some(found) => found.len(),
            None => 0,
        };
        let lifted: bool = why.is_empty();
        let files_expected: usize = owed.expected.count;
        let paths_no_file_stands_at: Vec<String> = owed.paths_no_file_stands_at;
        readings.push(LiftedLibraryReading {
            library: library.clone(),
            manifest: named,
            manifest_stands: stands,
            package_sources,
            named_places,
            still_standing,
            paths_no_file_stands_at,
            files_expected,
            program_files_naming,
            manifest_names,
            readme_stands: package_facts.readme_stands,
            build_stands: package_facts.build_stands,
            unpinned_dependencies: package_facts.unpinned_dependencies,
            program_dependencies: package_facts.program_dependencies,
            program_paths: package_facts.program_paths,
            lifted,
            why,
        });
    }
    return Ok(readings);
}
