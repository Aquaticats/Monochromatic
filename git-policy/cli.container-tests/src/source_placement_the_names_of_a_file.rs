//! What:
//!  A Rust file's module name,
//!  sidecar predicate and folder-index predicate.
//! Why:
//!  Nearly every placement reading asks one of the three facts about a file's name.
//!  Captured from `native-source-folder-placement-the-names-of-a-file.ts`.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // import { isIndex, isSidecar, moduleOfFile } from './native-source-folder-placement-the-names-of-a-file.ts';
//! ```

/// The module name of a Rust file,
/// which is its file name without `.rs`.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function moduleOfFile({ file }: { file: string }): string {
///   return basename(file, '.rs');
/// }
/// ```
pub fn module_of_file(file: &str) -> String {
    // The last path segment, or the whole text when no separator stands in it.
    let segment: &str = file.rsplit('/').next().unwrap_or(file);
    return segment.strip_suffix(".rs").unwrap_or(segment).to_string();
}

/// Whether a file name ends in `_tests.rs`.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function isSidecar({ file }: { file: string }): boolean { return file.endsWith('_tests.rs'); }
/// ```
pub fn is_sidecar(file: &str) -> bool {
    return file.ends_with("_tests.rs");
}

/// Whether a module name is its folder's index,
/// spelled `mod`.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function isIndex({ module }: { module: string }): boolean { return module === 'mod'; }
/// ```
pub fn is_index(module: &str) -> bool {
    return module == "mod";
}
