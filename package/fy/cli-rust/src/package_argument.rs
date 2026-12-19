//! What:
//!     Classifies the positional crate argument and asks whether a Cargo workspace can stand above a folder.
//! Why:
//!     Path-shaped words go straight to path lookup,
//!     while bare words need a workspace or repository search anchored at the current folder.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! function looksLikePath(argument: string): boolean
//! function hasCargoManifestAncestor(start: string): boolean
//! ```

/// What:
///     `Path` is a borrowed filesystem path.
/// Why:
///     Both helpers only inspect a path and never store one.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // A plain string.
/// ```
use std::path::Path;

/// What:
///     `looks_like_path` says whether the crate word has path shape.
/// Why:
///     A bare word may name a workspace package even when a same-named folder exists;
///     separators,
///     absolute paths,
///     `.` and `..`,
///     and `.toml` names always mean paths.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function looksLikePath(argument: string): boolean {
///   return isAbsolute(argument) || argument.includes('/') || argument.endsWith('.toml');
/// }
/// ```
pub(crate) fn looks_like_path(argument: &Path) -> bool {
    // An absolute path always names a path on disk.
    if argument.is_absolute() {
        return true;
    }
    // More than one component means a separator appeared in the word.
    if argument.components().count() > 1 {
        return true;
    }
    // `.`, `..` and a `.toml` word are path spellings even when the file is missing.
    if let Some(text) = argument.to_str()
        && (text == "." || text == ".." || text.ends_with(".toml"))
    {
        return true;
    }
    return false;
}

/// What:
///     `has_cargo_manifest_ancestor` says whether `start` or an ancestor holds a `Cargo.toml` file.
/// Why:
///     `cargo metadata` can only answer inside a workspace,
///     and skipping it outside one keeps the repository search off that failed process.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function hasCargoManifestAncestor(start: string): boolean {
///   return ancestors(start).some(dir => statSync(join(dir, 'Cargo.toml'), { throwIfNoEntry: false })?.isFile() === true);
/// }
/// ```
pub(crate) fn has_cargo_manifest_ancestor(start: &Path) -> bool {
    for directory in start.ancestors() {
        if directory.join("Cargo.toml").is_file() {
            return true;
        }
    }
    return false;
}

/// The controls of this file,
/// compiled only for a test run.
#[cfg(test)]
#[path = "package_argument_tests.rs"]
mod tests;
