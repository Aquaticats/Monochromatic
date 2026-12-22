//! What:
//!  The forbidden dependency entries of a lifted library's manifest:
//!  the program's package,
//!  or a library the plan's order puts below the library's own.
//! Why:
//!  A library file can name the program through an alias or a bare import
//!  without writing a path the code reading sees,
//!  so every alias still needs the manifest entry that names the package.
//!  The manifest dependency reader already owns what an entry is and its
//!  package answer,
//!  so this reading only classifies the entries of each standing library's
//!  manifest.
//!  Captured from
//!  `package/git-policy/cli/bin/the-crate-split-rounds-left-library-manifest-uses.ts`.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // import { libraryManifestUsesOf, type LibraryManifestUse } from './the-crate-split-rounds-left-library-manifest-uses.ts';
//! ```

/// Import the manifest path helper of the assigned reading.
/// What:
///  `library_manifest_of` returns the package manifest path under one root.
/// Why:
///  Every lifted library's manifest is found through this single path
///  calculation.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { libraryManifestOf } from './the-crate-split-rounds-left-library-and-folder-readings.ts';
/// ```
use crate::split_dependency_uses_library_and_folder_readings::library_manifest_of;
/// Import the tree-relative name helper of the assigned reading.
/// What:
///  `named_in_tree` turns the manifest's absolute path into the path a line
///  about the tree prints.
/// Why:
///  Each recorded use names the manifest from the repository root.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { nameInTree } from './the-crate-split-rounds-left-lines.ts';
/// ```
use crate::split_dependency_uses_library_and_folder_readings::named_in_tree;
/// Import the shared use category enum.
/// What:
///  `Use` names the five library path use categories,
///  including the `program`,
///  `below` and `unplaced` values this reading answers.
/// Why:
///  Reusing the shared enum keeps manifest and path counts on one typed
///  spelling and serialization.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type Use = 'program' | 'below' | 'above' | 'own' | 'unplaced';
/// ```
use crate::split_library_code_uses_library_path_counts::Use;
/// Import the crate name and program predicates.
/// What:
///  `crate_of_package` maps a package name to its crate,
///  `is_the_program` recognizes the program and folded crates,
///  and `is_above` compares two positions in the lift order.
/// Why:
///  The manifest entry's package is ranked by dividing the same crate name
///  and order rules the path reading uses.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { crateOfPackage, isAbove, isTheProgram } from './the-crate-split-rounds-left-library-uses.ts';
/// ```
use crate::split_library_code_uses_library_uses::{
    crate_of_package,
    is_above,
    is_the_program,
};
/// Import the dependency entry record and reader.
/// What:
///  `dependency_lines_in` returns each dependency entry of a manifest in
///  file order,
///  and `DependencyEntry` carries its table,
///  key,
///  package and span flag.
/// Why:
///  This file adds no second manifest grammar;
///  it classifies the entries the shared reader already answers.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { dependencyLinesIn, type DependencyEntry } from './the-crate-split-rounds-left-manifest-dependency-lines.ts';
/// ```
use crate::split_manifest_syntax::{
    DependencyEntry,
    dependency_lines_in,
};
/// Import the standing-manifest question and the text reader.
/// What:
///  `manifest_stands` tests that a manifest is a file declaring `[package]`,
///  and `read_text` reads its text.
/// Why:
///  A folder with sources and no standing manifest compiles nothing and
///  names no dependency,
///  while a read failure must stay a refused reading.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { manifestStands, readText } from './the-crate-split-rounds-left-sources.ts';
/// ```
use crate::split_placement_inputs::{
    SplitPlacementInputsError,
    manifest_stands,
    read_text,
};
/// Import serde traits for the captured manifest use record.
/// What:
///  `Serialize` and `Deserialize` map the record's fields,
///  including the renamed `use` field.
/// Why:
///  Captured cases compare this public typed record with the TypeScript
///  answer shape.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type LibraryManifestUse = { readonly use: 'program' | 'below' | 'unplaced'; readonly manifest: string; readonly table: string; readonly key: string; readonly package: string };
/// ```
use serde::{
    Deserialize,
    Serialize,
};
/// Import borrowed path input.
/// What:
///  `Path` borrows the repository root without taking ownership.
/// Why:
///  Every manifest path of the reading is resolved under the caller's root.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// root: string;
/// ```
use std::path::Path;

/// One dependency entry of a lifted library's manifest and the use it makes.
///
/// What:
///  carries the forbidden use kind,
///  the manifest path,
///  the dependency table,
///  the key the entry is written under and the package it names.
/// Why:
///  A reader finds the exact manifest line by its path,
///  table and key whatever crate spelling stands between.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type LibraryManifestUse = { readonly use: 'program' | 'below' | 'unplaced'; readonly manifest: string; readonly table: string; readonly key: string; readonly package: string };
/// ```
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct LibraryManifestUse {
    /// Which forbidden use the entry makes,
    /// or `unplaced` when its inline table spans lines.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// use: 'program' | 'below' | 'unplaced';
    /// ```
    #[serde(rename = "use")]
    pub use_kind: Use,
    /// The manifest path relative to the repository root.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// manifest: string;
    /// ```
    pub manifest: String,
    /// The dependency table path as the manifest writes it.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// table: string;
    /// ```
    pub table: String,
    /// The key the dependency entry is written under.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// key: string;
    /// ```
    pub key: String,
    /// The package the dependency entry depends on.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// package: string;
    /// ```
    pub package: String,
}

// Which of the five package uses one manifest entry makes,
// including the crates no library of the split is.
//
// In TS you'd write (pseudocode):
// ```ts
// 'program' | 'below' | 'above' | 'own' | 'other';
// ```
enum PackageUse {
    // The entry names the program or a folded crate.
    Program,
    // The entry names a library below its own library.
    Below,
    // The entry names a library above its own library.
    Above,
    // The entry names the library's own package.
    Own,
    // The entry names a crate no library of the split is.
    Other,
}

// Classify one manifest entry's package against its library and the order.
//
// In TS you'd write (pseudocode):
// ```ts
// function useOfPackage({ packageName, own, order, folded }) {
//   const crate = crateOfPackage({ packageName });
//   if (isTheProgram({ crate, folded })) return 'program';
//   if (crate === own) return 'own';
//   if (!order.includes(crate)) return 'other';
//   return isAbove({ order, user: own, named: crate }) ? 'above' : 'below';
// }
// ```
fn use_of_package(
    package_name: &str,
    own: &str,
    order: &[String],
    folded: &[String],
) -> PackageUse {
    // The crate name the package belongs to.
    let crate_name: String = crate_of_package(package_name);
    if is_the_program(crate_name.as_str(), folded) {
        return PackageUse::Program;
    }
    if crate_name == own {
        return PackageUse::Own;
    }
    if !order.iter().any(|one| return one == &crate_name) {
        return PackageUse::Other;
    }
    if is_above(order, own, crate_name.as_str()) {
        return PackageUse::Above;
    }
    return PackageUse::Below;
}

// Turn one manifest entry into the public record and use kind.
//
// In TS you'd write (pseudocode):
// ```ts
// { use, manifest, table: entry.table, key: entry.crate, package: entry.package };
// ```
fn use_record_of(
    use_kind: Use,
    manifest: &str,
    entry: &DependencyEntry,
) -> LibraryManifestUse {
    return LibraryManifestUse {
        use_kind,
        manifest: manifest.to_string(),
        table: entry.table.clone(),
        key: entry.crate_name.clone(),
        package: entry.package.clone(),
    };
}

/// Every forbidden dependency use of each standing lifted library's manifest.
///
/// What:
///  reads each library in lift order,
///  skips a package whose manifest does not stand,
///  and returns each program or below entry and each spanning entry.
/// Why:
///  Round five counts these manifest entries as uses of the program or a
///  below library,
///  and a standing manifest that cannot be read is a refusal.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// async function libraryManifestUsesOf({ root, lifted, folded, order }): Promise<readonly LibraryManifestUse[]>
/// ```
pub fn library_manifest_uses_of(
    root: &Path,
    lifted: &[String],
    folded: &[String],
    order: &[String],
) -> Result<Vec<LibraryManifestUse>, SplitPlacementInputsError> {
    // Every forbidden use found so far, in library and manifest-line order.
    let mut uses: Vec<LibraryManifestUse> = Vec::new();
    for library in lifted {
        // The manifest path this library would publish itself with.
        let manifest_path = library_manifest_of(root, library.as_str());
        if !manifest_stands(manifest_path.as_path())? {
            continue;
        }
        // The manifest's whole text.
        let text: String = read_text(manifest_path.as_path())?;
        // The manifest path as a tree line names it.
        let manifest: String = named_in_tree(root, manifest_path.as_path());
        // The manifest's dependency entries in file order.
        let entries: Vec<DependencyEntry> = dependency_lines_in(text.as_str());
        for entry in &entries {
            // An entry whose inline table spans lines cannot be placed.
            if entry.spans_lines {
                uses.push(use_record_of(
                    Use::Unplaced,
                    manifest.as_str(),
                    entry,
                ));
                continue;
            }
            // Which package use this entry makes.
            let package_use: PackageUse = use_of_package(
                entry.package.as_str(),
                library.as_str(),
                order,
                folded,
            );
            match package_use {
                PackageUse::Program => {
                    uses.push(use_record_of(
                        Use::Program,
                        manifest.as_str(),
                        entry,
                    ));
                }
                PackageUse::Below => {
                    uses.push(use_record_of(
                        Use::Below,
                        manifest.as_str(),
                        entry,
                    ));
                }
                PackageUse::Above | PackageUse::Own | PackageUse::Other => {}
            }
        }
    }
    return Ok(uses);
}
