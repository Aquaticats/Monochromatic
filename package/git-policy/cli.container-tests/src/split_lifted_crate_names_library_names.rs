//! What:
//!  The folder,
//!  manifest,
//!  crate name and Rust path of one lifted library.
//! Why:
//!  Three readings ask these names and none owns another,
//!  and the package folder and manifest path follow Node's path join rules.
//!  Captured from `package/git-policy/cli/bin/the-crate-split-rounds-left-names-of-a-lifted-package.ts`.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! libraryPackageFolderOf(...); libraryManifestPathOf(...); libraryCrateNameOf(...); cratePathOf(...);
//! ```

/// Import the core-rust folder constant.
use crate::source_layout_layout_block::CORE_RUST_FOLDER;
/// Import the shared Node path resolver.
use monochromatic_mutation_test_cli_cargo_mutants::mutation_arguments_paths::resolve_posix;
/// Import path types.
use std::path::{
    Path,
    PathBuf,
};

/// The prefix every library crate's package name adds its job name to.
pub const PACKAGE_NAME_PREFIX: &str = "monochromatic-";

// The manifest file every Cargo package publishes itself with.
const MANIFEST_FILE: &str = "Cargo.toml";

// Join a root and one relative path with Node's `path.join` spelling.
fn node_join(
    root: &Path,
    relative: &str,
) -> PathBuf {
    // The root as Node sees it, with an empty root spelled `.`.
    let root_text: String = root.to_string_lossy().into_owned();
    let base: &str = if root_text.is_empty() {
        "."
    } else {
        root_text.as_str()
    };
    // Node's normalized join of the root and relative path.
    let joined: String = resolve_posix(base, relative);
    return PathBuf::from(joined);
}

/// What:
///  The folder one lifted library's crate stands in.
/// Why:
///  The plan gives the folder as `package/<job>/core-rust`.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// join(root, 'package', library, 'core-rust')
/// ```
pub fn library_package_folder_of(
    root: &Path,
    library: &str,
) -> PathBuf {
    let relative: String = format!("package/{library}/{CORE_RUST_FOLDER}");
    return node_join(root, relative.as_str());
}

/// What:
///  The manifest one lifted library publishes itself with.
/// Why:
///  The lift writes its manifest beside its crate at `Cargo.toml`.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// join(libraryPackageFolderOf({ root, library }), 'Cargo.toml')
/// ```
pub fn library_manifest_path_of(
    root: &Path,
    library: &str,
) -> PathBuf {
    let relative: String = format!("package/{library}/{CORE_RUST_FOLDER}/{MANIFEST_FILE}");
    return node_join(root, relative.as_str());
}

/// What:
///  The crate name one lifted library publishes itself under.
/// Why:
///  Every crate of this repository shares the `monochromatic-` prefix.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// `${PACKAGE_NAME_PREFIX}${library}`
/// ```
pub fn library_crate_name_of(library: &str) -> String {
    return format!("{PACKAGE_NAME_PREFIX}{library}");
}

/// What:
///  The spelling a Rust file names a lifted library's crate by.
/// Why:
///  A Rust path spells a hyphenated crate name with underscores before `::`.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// `${libraryCrateNameOf({ library }).split('-').join('_')}::`
/// ```
pub fn crate_path_of(library: &str) -> String {
    // The crate's name with the underscores Rust spells a hyphen with.
    let identifier: String = library_crate_name_of(library).replace('-', "_");
    return format!("{identifier}::");
}
