//! What:
//!  How many Rust sources one lifted library's package holds of its own.
//! Why:
//!  A package folder that does not stand holds none,
//!  and a folder that cannot be read is a reported failure rather than zero.
//!  Captured from
//!  `package/git-policy/cli/bin/the-crate-split-rounds-left-what-a-lifted-package-holds.ts`.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! import { packageSourceCountOf } from './the-crate-split-rounds-left-what-a-lifted-package-holds.ts';
//! ```

/// Import the lifted package folder naming helper.
/// What:
///  `library_package_folder_of` turns a root and library job name into
///  `package/<job>/core-rust`.
///  The sibling manifest path helper appends `Cargo.toml`,
/// which this count does not need.
/// Why:
///  The source count walks the same package folder the fact reading inspects.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { libraryPackageFolderOf } from './the-crate-split-rounds-left-names-of-a-lifted-package.ts';
/// ```
use crate::split_lifted_crate_names_library_names::library_package_folder_of;
/// Import the shared read refusal type.
/// What:
///  `SplitPlacementInputsError` keeps the failing path and I/O kind.
///  A plain `std::io::Error` would lose the path the TypeScript caller reported.
/// Why:
///  The split's source readers report unreadable folders through one typed refusal.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // throw new Error(...)
/// ```
use crate::split_placement_inputs_error::SplitPlacementInputsError;
/// Import the directory probe and no-link source walk.
/// What:
///  `is_directory` answers whether the package folder exists,
///  and `source_tree_files` lists every regular file below it without descending links.
///  The sibling `read_crate_sources` would read file text the count never uses.
/// Why:
///  A missing or non-folder package path answers zero,
///  and the walk enters each real folder once.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { isDirectory } from './the-crate-split-rounds-left-sources.ts';
/// import { sourceTreeFiles } from './source-tree-files.ts';
/// ```
use crate::split_placement_inputs_sources::{
    is_directory,
    source_tree_files,
};
/// Import path types for borrowed and owned paths.
/// What:
///  `Path` borrows the caller's root and `PathBuf` owns the package folder and walked files.
///  The sibling `String` would lose the path type across the shared helpers.
/// Why:
///  The public API takes borrowed root input,
///  and the shared walk answers owned path records.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // string paths from node:path.
/// ```
use std::path::{
    Path,
    PathBuf,
};

/// The ending a Rust source carries.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const RUST_ENDING = '.rs';
/// ```
const RUST_ENDING: &str = ".rs";

/// What:
///  Count the `.rs` files under one lifted package's folder.
/// Why:
///  Round eleven reads whether a package holds Rust source of its own,
///  and a folder that cannot be listed is a tool failure rather than an empty count.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// async function packageSourceCountOf({ root, library }: { root: string; library: string }): Promise<number>
/// ```
pub fn package_source_count_of(
    root: &Path,
    library: &str,
) -> Result<usize, SplitPlacementInputsError> {
    // The library's package folder.
    let folder: PathBuf = library_package_folder_of(root, library);
    if !is_directory(folder.as_path()) {
        return Ok(0);
    }
    // Every file the package folder holds, without following links.
    let files: Vec<PathBuf> = match source_tree_files(folder.as_path()) {
        Ok(found) => found,
        Err(error) => {
            return Err(SplitPlacementInputsError::read(folder.as_path(), &error));
        }
    };
    // How many of those files end in the Rust source ending.
    let mut count: usize = 0;
    for file in files {
        if file.to_string_lossy().ends_with(RUST_ENDING) {
            count += 1;
        }
    }
    return Ok(count);
}
