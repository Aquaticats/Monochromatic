//! What:
//!  The counted paths of each library file,
//!  both files the placement reading gives a library under the crate's `src`
//!  and files standing in a lifted library's own package.
//! Why:
//!  Round five counts every path a library file writes,
//!  wherever the file stands,
//!  and resolves crate paths against the crate that file belongs to.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // filesOfTheCrate and filesOfThePackages
//! ```

/// Import the lifted crate holdings reader.
use crate::split_dependency_uses::lifted_crates_of;
/// Import the counted path record and use categories.
use crate::split_library_code_uses::{
    CountedPath,
    LiftedCrate,
    counted_paths_of_a_crate_file,
    counted_paths_of_a_lifted_file,
    is_the_program,
};
/// Import the lifted package source reader and file filter.
use crate::split_library_source_rounds::{
    LiftedLibrarySources,
    lifted_library_files_of,
};
/// Import the known file records.
use crate::split_round_five_known::KnownFiles;
/// Import the module chain separator.
use crate::split_rust_path_tokens_characters::CHAIN_SEPARATOR;
/// Import the path-based tree relative namer.
use crate::split_syntax_in_code_lines::name_in_tree;
/// Import ordered maps and sets for program root names.
use std::collections::{
    BTreeMap,
    BTreeSet,
};
/// Import the borrowed path type for the repository root.
use std::path::Path;

/// What:
///  One library file's name and the paths its text writes.
/// Why:
///  Round five counts every path and names the file each forbidden path stands in.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type NamedPaths = { readonly named: string; readonly paths: readonly CountedPath[] };
/// ```
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct NamedPaths {
    /// The file's path relative to the repository root.
    pub named: String,
    /// Every path the file writes,
    /// with the use it makes.
    pub paths: Vec<CountedPath>,
}

/// What:
///  Count the paths of every crate file the placement reading gives a library.
/// Why:
///  A file standing under the crate's `src` is read as a program crate file
///  until its lift,
///  so its `crate::` and `super::` paths resolve against the program's tree.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// known.files
///   .filter((file) => !isTheProgram({ crate: file.crate, folded }))
///   .map((file) => ({
///     named: file.named,
///     paths: countedPathsOfACrateFile({ text: file.text, ownChain: file.ownChain, chainsByName, moduleChains, treeChains, own: file.crate, order, folded }),
///   }));
/// ```
pub fn files_of_the_crate(
    known: &KnownFiles,
    folded: &[String],
    order: &[String],
) -> Vec<NamedPaths> {
    // The crate files a library holds.
    let mut files: Vec<NamedPaths> = Vec::new();
    for file in &known.files {
        if is_the_program(file.crate_name.as_str(), folded) {
            continue;
        }
        files.push(NamedPaths {
            named: file.named.clone(),
            paths: counted_paths_of_a_crate_file(
                file.text.as_str(),
                file.own_chain.as_slice(),
                &known.chains_by_name,
                &known.module_chains,
                &known.tree_chains,
                file.crate_name.as_str(),
                order,
                folded,
            ),
        });
    }
    return files;
}

/// What:
///  The root module names the program's crate holds.
/// Why:
///  A lifted file's `crate::` path whose first name the library does not hold
///  names the program when the program's crate holds that name at its root.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const programRoots = new Set();
/// for (const [chain, crate] of moduleChains) {
///   if (!isTheProgram({ crate, folded })) continue;
///   const [first] = chain.split(CHAIN_SEPARATOR);
///   if (first !== undefined) programRoots.add(first);
/// }
/// ```
pub fn program_roots_of(
    module_chains: &BTreeMap<String, String>,
    folded: &[String],
) -> BTreeSet<String> {
    // The program root module names found so far.
    let mut roots: BTreeSet<String> = BTreeSet::new();
    for (chain, crate_name) in module_chains {
        if !is_the_program(crate_name.as_str(), folded) {
            continue;
        }
        // The first module name of this chain.
        if let Some(first) = chain.split(CHAIN_SEPARATOR).next() {
            let _ = roots.insert(first.to_string());
        }
    }
    return roots;
}

/// What:
///  Count the paths of every file standing in a lifted library's own package.
/// Why:
///  A file of a lifted package belongs to its library's crate,
///  so its crate paths resolve against that library's own modules and items.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const held = liftedCratesOf({ libraries, programRoots });
/// const everyPackageFile = liftedLibraryFilesOf({ libraries });
/// everyPackageFile.map((file) => ({
///   named: nameInTree({ root, path: file.file }),
///   paths: countedPathsOfALiftedFile({ text: file.text, ownChain, crate, own: file.library, order, folded }),
/// }));
/// ```
pub fn files_of_the_packages(
    root: &Path,
    libraries: &[LiftedLibrarySources],
    program_roots: &BTreeSet<String>,
    folded: &[String],
    order: &[String],
) -> Vec<NamedPaths> {
    // Each library's own crate and each package file's module chain.
    let held = lifted_crates_of(libraries, program_roots);
    // Every source file of every lifted package.
    let every_package_file = lifted_library_files_of(libraries);
    // The counted files found so far.
    let mut files: Vec<NamedPaths> = Vec::new();
    for file in &every_package_file {
        // The crate this file belongs to,
        // with an empty crate when its library holds no entry.
        let crate_record: LiftedCrate = match held.crates.get(file.library.as_str()) {
            Some(found) => found.clone(),
            None => LiftedCrate {
                chains: BTreeSet::new(),
                items: BTreeSet::new(),
                program_roots: program_roots.clone(),
            },
        };
        // The modules this file stands inside,
        // its own module last.
        let own_chain: Vec<String> = held
            .chains_of_files
            .get(&file.file)
            .cloned()
            .unwrap_or_default();
        // The file's path relative to the repository root.
        let named: String = name_in_tree(root, file.file.as_path());
        files.push(NamedPaths {
            named,
            paths: counted_paths_of_a_lifted_file(
                file.text.as_str(),
                own_chain.as_slice(),
                &crate_record,
                file.library.as_str(),
                order,
                folded,
            ),
        });
    }
    return files;
}
