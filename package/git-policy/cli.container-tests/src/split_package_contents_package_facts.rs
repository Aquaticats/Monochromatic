//! What:
//!  What one lifted package holds beside the facts its files answer:
//!  its page and task file,
//!  its dependency tables against the library crates its files name,
//!  and no path of its files into the program.
//! Why:
//!  The plan's step 10 asks a lift for a manifest with pinned path dependencies,
//!  a page and a task file,
//!  and the stand-alone test refuses a package that points into the program.
//!  Captured from
//!  `package/git-policy/cli/bin/the-crate-split-rounds-left-what-a-lifted-package-holds.ts`.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // import { whatALiftedPackageHolds } from './the-crate-split-rounds-left-what-a-lifted-package-holds.ts';
//! ```

/// Import the lifted library naming helpers.
/// What:
///  `library_package_folder_of` locates the package folder,
///  `library_crate_name_of` builds the manifest package name and
///  `crate_path_of` builds the Rust path prefix.
///  The sibling manifest reader would not know the package folder layout.
/// Why:
///  The package folder and crate names come from the shared naming module.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import {
///   cratePathOf,
///   libraryCrateNameOf,
///   libraryPackageFolderOf,
/// } from './the-crate-split-rounds-left-names-of-a-lifted-package.ts';
/// ```
use crate::split_lifted_crate_names_library_names::{
    crate_path_of,
    library_crate_name_of,
    library_package_folder_of,
};
/// Import the manifest dependency entry and path dependency readers.
/// What:
///  `dependency_lines_in` lists each dependency table entry and
///  `path_dependency_of` answers whether one crate is named,
///  has a path and pins its version.
///  The sibling raw manifest reader would not know dependency tables.
/// Why:
///  Both checks use the shared manifest grammar instead of a second parser.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { dependencyLinesIn } from './the-crate-split-rounds-left-manifest-dependency-lines.ts';
/// import { pathDependencyOf } from './the-crate-split-rounds-left-path-dependencies-in-a-manifest.ts';
/// ```
use crate::split_manifest_syntax::{
    dependency_lines_in,
    path_dependency_of,
};
/// Import the regular-file probe shared by the split readings.
/// What:
///  `exists` answers true only for a readable regular file,
///  false for a missing path or a directory.
///  The sibling `is_directory` asks the opposite file kind.
/// Why:
///  A directory named `README.md` or `BUILD` is no page or task file.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { exists } from './the-crate-split-rounds-left-sources.ts';
/// ```
use crate::split_placement_inputs_sources::exists;
/// Import the tree-relative path namer.
/// What:
///  `name_in_tree` returns a path relative to the repository root with forward slashes.
///  The sibling `last_segment_of` returns only the file name.
/// Why:
///  Program paths are reported as tree-relative paths that a reader can open.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { nameInTree } from './the-crate-split-rounds-left-lines.ts';
/// ```
use crate::split_syntax_in_code_lines::name_in_tree;
/// Import the code blanking scan so comments and literals name no crate.
/// What:
///  `text_outside_its_comments_and_literals` replaces every string and comment piece with spaces.
///  The sibling raw text reader would keep commented crate names.
/// Why:
///  A crate path a file writes is read only from its code,
/// as the TypeScript scan does.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { textOutsideItsCommentsAndLiterals } from './the-crate-split-rounds-left-code-scans.ts';
/// ```
use crate::split_syntax_in_code_scans::text_outside_its_comments_and_literals;
/// Import serde traits so captured package facts compare directly.
/// What:
///  `Serialize` and `Deserialize` map the five public fact fields.
///  The sibling `serde_json::Value` would not keep the typed record.
/// Why:
///  The corpus stores TypeScript JSON and callers need a public typed record.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type PackageFacts = {
///   readonly readmeStands: boolean;
///   readonly buildStands: boolean;
///   readonly unpinnedDependencies: readonly string[];
///   readonly programDependencies: readonly string[];
///   readonly programPaths: readonly string[];
/// };
/// ```
use serde::{
    Deserialize,
    Serialize,
};
/// Import the ordered path-to-text map and path types.
/// What:
///  `BTreeMap` keeps source paths in deterministic order,
///  `Path` is a borrowed path view and `PathBuf` owns stored paths.
///  The sibling `HashMap` would make the report order depend on hashing.
/// Why:
///  The API reads borrowed paths and keeps an ordered source text map.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // ReadonlyMap<string, string> keyed by absolute source paths.
/// ```
use std::collections::BTreeMap;
use std::path::{
    Path,
    PathBuf,
};

/// The page step 10 asks a lift to write beside the manifest.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const README_FILE = 'README.md';
/// ```
pub const README_FILE: &str = "README.md";
/// The task file step 10 asks a lift to write beside the manifest.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const BUILD_FILE = 'BUILD';
/// ```
pub const BUILD_FILE: &str = "BUILD";

/// What:
///  What one lifted package holds beside the files a lift brings with it.
/// Why:
///  The round's line prints one sentence for each false or nonempty fact.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type PackageFacts = {
///   readonly readmeStands: boolean;
///   readonly buildStands: boolean;
///   readonly unpinnedDependencies: readonly string[];
///   readonly programDependencies: readonly string[];
///   readonly programPaths: readonly string[];
/// };
/// ```
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct PackageFacts {
    /// Whether a `README.md` regular file stands beside the manifest.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// readmeStands: boolean;
    /// ```
    pub readme_stands: bool,
    /// Whether a `BUILD` regular file stands beside the manifest.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// buildStands: boolean;
    /// ```
    pub build_stands: bool,
    /// Library crates named by code whose manifest dependency is not a pinned path dependency.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// unpinnedDependencies: readonly string[];
    /// ```
    pub unpinned_dependencies: Vec<String>,
    /// Manifest dependency entries that name the program package or a folded crate.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// programDependencies: readonly string[];
    /// ```
    pub program_dependencies: Vec<String>,
    /// Package source files whose code writes the program crate path.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// programPaths: readonly string[];
    /// ```
    pub program_paths: Vec<String>,
}

/// What:
///  The borrowed inputs one lifted package fact reading takes.
/// Why:
///  The function reads a manifest,
///  a source text map and two lists without copying owned inputs,
///  and the optional program crate path mirrors an absent package name.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type LiftedPackageHolds = {
///   readonly root: string;
///   readonly library: string;
///   readonly manifest: string;
///   readonly manifestStands: boolean;
///   readonly texts: ReadonlyMap<string, string>;
///   readonly siblingLibraries: readonly string[];
///   readonly programPackages: readonly string[];
///   readonly programCratePath?: string;
/// };
/// ```
#[derive(Debug, Clone, Copy)]
pub struct LiftedPackageHolds<'a> {
    /// Repository root the package folders and relative paths are read from.
    pub root: &'a Path,
    /// The library's job name,
    /// which the plan gives its package folder.
    pub library: &'a str,
    /// The library's manifest text,
    /// whole.
    pub manifest: &'a str,
    /// Whether a manifest stands and declares a package.
    pub manifest_stands: bool,
    /// Each source of the library's own package,
    /// keyed by its absolute path in sorted order.
    pub texts: &'a BTreeMap<PathBuf, String>,
    /// Every library the plan lifts,
    /// which its files may name as a crate.
    pub sibling_libraries: &'a [String],
    /// Package names a lifted package may not depend on.
    pub program_packages: &'a [String],
    /// The path a file writes the program crate's name by,
    /// absent when the package name could not be read.
    pub program_crate_path: Option<&'a str>,
}

/// What:
///  Read one lifted package's page,
///  task file,
///  dependency checks and program path check.
/// Why:
///  One reading answers every file fact step 10 asks together,
///  and a package with no standing manifest answers all facts empty.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// async function whatALiftedPackageHolds({ root, library, manifest, manifestStands, texts,
///   siblingLibraries, programPackages, programCratePath }): Promise<PackageFacts>
/// ```
pub fn what_a_lifted_package_holds(input: LiftedPackageHolds<'_>) -> PackageFacts {
    if !input.manifest_stands {
        return PackageFacts {
            readme_stands: false,
            build_stands: false,
            unpinned_dependencies: Vec::new(),
            program_dependencies: Vec::new(),
            program_paths: Vec::new(),
        };
    }
    // The folder the library's manifest stands in, beside the page and task file.
    let package_folder: PathBuf = library_package_folder_of(input.root, input.library);
    // Each source of the package, with comments and literals blanked out.
    let mut code: Vec<(PathBuf, String)> = Vec::new();
    for (file, text) in input.texts {
        let blanked: String = text_outside_its_comments_and_literals(text.as_str());
        code.push((file.clone(), blanked));
    }
    // Whether any source's code writes a crate path prefix.
    let writes_in_code = |written: &str| -> bool {
        return code
            .iter()
            .any(|(_, file_code)| return file_code.contains(written));
    };
    // The sibling library crates the package's code names,
    // in the sibling list's order.
    let mut named_libraries: Vec<&String> = Vec::new();
    for one in input.sibling_libraries {
        if one == input.library {
            continue;
        }
        let written: String = crate_path_of(one.as_str());
        if writes_in_code(written.as_str()) {
            named_libraries.push(one);
        }
    }
    // The library crates whose manifest entry is not a pinned path dependency.
    let mut unpinned_dependencies: Vec<String> = Vec::new();
    for one in named_libraries {
        let crate_name: String = library_crate_name_of(one.as_str());
        let dependency = path_dependency_of(input.manifest, crate_name.as_str());
        if !dependency.named || !dependency.path || !dependency.pinned {
            unpinned_dependencies.push(crate_name);
        }
    }
    // Manifest entries that name the program package or a folded crate.
    let mut program_dependencies: Vec<String> = Vec::new();
    for entry in dependency_lines_in(input.manifest) {
        if input.program_packages.contains(&entry.package) {
            program_dependencies.push(format!(
                "{}: {} -> {}",
                entry.table, entry.crate_name, entry.package
            ));
        }
    }
    // Package source files whose code writes the program crate path.
    let mut program_paths: Vec<String> = Vec::new();
    if let Some(program_crate_path) = input.program_crate_path {
        for (file, written) in &code {
            if written.contains(program_crate_path) {
                program_paths.push(name_in_tree(input.root, file.as_path()));
            }
        }
    }
    // Whether the page stands beside the manifest.
    let readme_stands: bool = exists(package_folder.join(README_FILE).as_path());
    // Whether the task file stands beside the manifest.
    let build_stands: bool = exists(package_folder.join(BUILD_FILE).as_path());
    return PackageFacts {
        readme_stands,
        build_stands,
        unpinned_dependencies,
        program_dependencies,
        program_paths,
    };
}
