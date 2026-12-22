//! What:
//!  The manifest path of one lifted library and a tree-relative path name.
//! Why:
//!  Round thirteen and the library manifest uses reading both ask where a
//!  library's manifest stands,
//!  and a line about the tree names an absolute path from the root with
//!  forward slashes.
//!  The existing crate-split readers already own both calculations,
//!  so this module only exposes them under the assigned contract names.
//!  Captured from
//!  `package/git-policy/cli/bin/the-crate-split-rounds-left-library-and-folder-readings.ts`.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // import { libraryManifestOf, namedInTree } from './the-crate-split-rounds-left-library-and-folder-readings.ts';
//! ```

/// Import the existing lifted-library manifest path reader.
/// What:
///  `library_manifest_path_of` joins the repository root with
///  `package/<job>/core-rust/Cargo.toml` using Node's path join normalization.
/// Why:
///  The assigned TypeScript helper computes the same path,
///  and reusing the existing reader keeps trailing slashes,
///  relative roots and dot segments normalized in one place.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { libraryManifestPathOf } from './the-crate-split-rounds-left-names-of-a-lifted-package.ts';
/// ```
use crate::split_lifted_crate_names_library_names::library_manifest_path_of;
/// Import the existing tree-relative path name reader.
/// What:
///  `name_in_tree` returns `path` relative to `root` with forward slashes,
///  as `node:path`'s `relative` does.
/// Why:
///  The assigned TypeScript helper wraps this exact `lines.ts` function,
///  so delegating keeps its path answers and edge cases identical.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { nameInTree } from './the-crate-split-rounds-left-lines.ts';
/// ```
use crate::split_syntax_in_code_lines::name_in_tree;
/// Import borrowed and owned filesystem path types.
/// What:
///  `Path` is a borrowed path view,
///  and `PathBuf` is an owned path that outlives the call.
/// Why:
///  Both helpers take borrowed inputs,
///  and the manifest path is returned owned because a caller keeps it past
///  the borrowed root.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// root: string; library: string; path: string;
/// ```
use std::path::{
    Path,
    PathBuf,
};

/// The manifest one lifted library publishes itself with.
///
/// What:
///  joins the repository root with `package/<library>/core-rust/Cargo.toml`.
/// Why:
///  A library manifest is the package declaration the split reads for one
///  lifted library,
///  and every path of it starts at the repository root.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function libraryManifestOf({ root, library }): string {
///   return join(root, 'package', library, CORE_RUST_FOLDER, 'Cargo.toml');
/// }
/// ```
pub fn library_manifest_of(
    root: &Path,
    library: &str,
) -> PathBuf {
    // The existing reader's manifest path for this library.
    return library_manifest_path_of(root, library);
}

/// One absolute path as a line about the tree names it.
///
/// What:
///  returns `path` relative to `root` with forward slashes.
/// Why:
///  Refusal sentences and manifest use records name files from the
///  repository's top level,
///  never by their disposable absolute root.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function namedInTree({ root, path }): string {
///   return nameInTree({ root, path });
/// }
/// ```
pub fn named_in_tree(
    root: &Path,
    path: &Path,
) -> String {
    // The existing lines reader's tree-relative name.
    return name_in_tree(root, path);
}
