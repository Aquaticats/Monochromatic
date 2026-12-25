//! What:
//!  The PATH entries the `shell-path` rule places:
//!  the launcher declaration's fixed entries split by where they stand,
//!  and the committed package bin folders derived from matching manifests.
//! Why:
//!  The launcher declaration owns the fixed folders,
//!  and a package bin folder must be listed whether or not pnpm created it on this checkout,
//!  so two checkouts of one commit generate the same shell files.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // kind-shell-path-entries.ts
//! function readDeclarationEntries(view: View, declaration: string): DeclarationPathEntries
//! function collectCommittedDirectoryEntries(view: View, directories: string[]): string[]
//! ```

/// Imports `Diagnostic` from `crate::diagnostic`.
use crate::diagnostic::Diagnostic;
/// Imports `collect_non_empty_directories` from `crate::kind_directory_path_list`.
use crate::kind_directory_path_list::collect_non_empty_directories;
/// Imports `parent_directory` from `crate::path_text`.
use crate::path_text::parent_directory;
/// Imports `EntryKind` from `crate::real_fs`.
use crate::real_fs::EntryKind;
/// Imports `View` from `crate::view`.
use crate::view::View;
/// Imports `expand_glob` from `crate::view_glob`.
use crate::view_glob::expand_glob;
/// Imports `BTreeSet` from `std::collections`.
use std::collections::BTreeSet;

/// The directory suffix whose globs name package bin folders.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const NODE_MODULES_BIN = 'node_modules/.bin';
/// ```
const NODE_MODULES_BIN: &str = "node_modules/.bin";

/// The leading-slash suffix a configured package bin glob ends with.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const NODE_MODULES_BIN_SUFFIX = '/node_modules/.bin';
/// ```
const NODE_MODULES_BIN_SUFFIX: &str = "/node_modules/.bin";

/// What:
///  Whether a declared path entry is a safe checkout-relative directory path.
/// Why:
///  The declaration is data outside this crate,
/// so an absolute path or a `..` segment is refused before it is read.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function isSafeRelativePath(entry: string): boolean
/// ```
fn is_safe_relative_path(entry: &str) -> bool {
    if entry.is_empty() || entry.starts_with('/') {
        return false;
    }
    for segment in entry.split('/') {
        if segment.is_empty() || segment == "." || segment == ".." {
            return false;
        }
    }
    return true;
}

/// What:
///  Collect the package bin folders from committed package manifests matching the globs.
/// Why:
///  A package folder whose `node_modules/.bin` is absent on this checkout must still be listed,
/// so two checkouts of one commit generate the same file;
/// a glob ending in `node_modules/.bin` names package bin folders and is derived from the `package.json` of each matching package folder.
///  Any other directory glob keeps listing existing non-empty directories.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function collectCommittedPackageBinDirectories(view: View, directories: string[]): string[]
/// ```
pub(super) fn collect_committed_directory_entries(
    view: &mut View,
    directories: &[String],
) -> Result<Vec<String>, Diagnostic> {
    let mut found: Vec<String> = Vec::new();
    for pattern in directories {
        let package_prefix = if pattern == NODE_MODULES_BIN {
            Some("")
        } else {
            pattern.strip_suffix(NODE_MODULES_BIN_SUFFIX)
        };
        if let Some(prefix) = package_prefix {
            let manifest_glob = if prefix.is_empty() {
                String::from("package.json")
            } else {
                format!("{prefix}/package.json")
            };
            for manifest in expand_glob(view, &manifest_glob, EntryKind::File)? {
                let package_dir = parent_directory(&manifest);
                if package_dir.is_empty() {
                    found.push(NODE_MODULES_BIN.to_string());
                } else {
                    found.push(format!("{package_dir}/{NODE_MODULES_BIN}"));
                }
            }
            continue;
        }
        for directory in collect_non_empty_directories(view, std::slice::from_ref(pattern))? {
            found.push(directory);
        }
    }
    found.sort();
    found.dedup();
    return Ok(found);
}

/// What:
///  The launcher declaration's path entries split by where the shell files place them.
/// Why:
///  Shadow folders must stand before the system's programs,
/// while other checkout tools stay behind every other copy.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type DeclarationPathEntries = { beforeInherited: string[]; afterInherited: string[] };
/// ```
pub(super) struct DeclarationPathEntries {
    /// Declaration entries named in `shellPathPrepend`,
    /// in declaration order.
    pub(super) before_inherited: Vec<String>,
    /// Remaining declaration entries,
    /// in declaration order.
    pub(super) after_inherited: Vec<String>,
}

/// What:
///  Read the `pathEntries` array and optional `shellPathPrepend` array from the launcher declaration through the view.
/// Why:
///  The launcher's declaration is the one owner of the fixed path entries;
/// the view records the read so watch follows the declaration.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function readDeclarationEntries(view: View, declaration: string): DeclarationPathEntries
/// ```
pub(super) fn read_declaration_entries(
    view: &mut View,
    declaration: &str,
) -> Result<DeclarationPathEntries, Diagnostic> {
    let Some(text) = view.read_text(declaration)? else {
        let message = format!("the launcher declaration {declaration} does not exist");
        return Err(Diagnostic::new("input-missing", &message).with_path(declaration));
    };
    let value: serde_json::Value = match serde_json::from_str(&text) {
        Ok(parsed) => parsed,
        Err(error) => {
            let message =
                format!("the launcher declaration {declaration} is not valid JSON: {error}");
            return Err(Diagnostic::new("declaration-invalid", &message).with_path(declaration));
        }
    };
    let Some(object) = value.as_object() else {
        let message = format!(
            "the launcher declaration {declaration} must be a JSON object with pathEntries"
        );
        return Err(Diagnostic::new("declaration-invalid", &message).with_path(declaration));
    };
    let Some(raw_entries) = object.get("pathEntries") else {
        let message = format!("the launcher declaration {declaration} has no pathEntries array");
        return Err(Diagnostic::new("declaration-invalid", &message).with_path(declaration));
    };
    let Some(entries_array) = raw_entries.as_array() else {
        let message = format!(
            "the launcher declaration {declaration} field pathEntries must be an array of strings"
        );
        return Err(Diagnostic::new("declaration-invalid", &message).with_path(declaration));
    };
    let mut entries: Vec<String> = Vec::new();
    let mut known_entries: BTreeSet<String> = BTreeSet::new();
    for raw in entries_array {
        let Some(entry) = raw.as_str() else {
            let message = format!(
                "the launcher declaration {declaration} field pathEntries must hold only strings"
            );
            return Err(Diagnostic::new("declaration-invalid", &message).with_path(declaration));
        };
        if !is_safe_relative_path(entry) {
            let message = format!(
                "the launcher declaration {declaration} pathEntries holds {entry:?}, which is not a checkout-relative path without empty, . or .. segments"
            );
            return Err(Diagnostic::new("declaration-invalid", &message).with_path(declaration));
        }
        // What:     `.insert` stores the entry in the set and reports whether it was new.
        // Why:      The set checks that every `shellPathPrepend` entry names a listed `pathEntries` entry.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // knownEntries.add(entry);
        // ```
        known_entries.insert(entry.to_string());
        entries.push(entry.to_string());
    }
    let mut prepend_names: BTreeSet<String> = BTreeSet::new();
    // What:     `if let Some(...)` runs the block only when the JSON object holds the key.
    // Why:      `shellPathPrepend` is optional so older declarations keep working.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const raw = object['shellPathPrepend'];
    // if (raw !== undefined) { ... }
    // ```
    if let Some(raw_prepend) = object.get("shellPathPrepend") {
        let Some(prepend_array) = raw_prepend.as_array() else {
            let message = format!(
                "the launcher declaration {declaration} field shellPathPrepend must be an array of strings"
            );
            return Err(Diagnostic::new("declaration-invalid", &message).with_path(declaration));
        };
        for raw in prepend_array {
            let Some(entry) = raw.as_str() else {
                let message = format!(
                    "the launcher declaration {declaration} field shellPathPrepend must hold only strings"
                );
                return Err(Diagnostic::new("declaration-invalid", &message).with_path(declaration));
            };
            if !is_safe_relative_path(entry) {
                let message = format!(
                    "the launcher declaration {declaration} shellPathPrepend holds {entry:?}, which is not a checkout-relative path without empty, . or .. segments"
                );
                return Err(Diagnostic::new("declaration-invalid", &message).with_path(declaration));
            }
            if !known_entries.contains(entry) {
                let message = format!(
                    "the launcher declaration {declaration} shellPathPrepend holds {entry:?}, which is not in pathEntries"
                );
                return Err(Diagnostic::new("declaration-invalid", &message).with_path(declaration));
            }
            // `.insert` records the name so the split below can test membership.
            prepend_names.insert(entry.to_string());
        }
    }
    let mut before_inherited: Vec<String> = Vec::new();
    let mut after_inherited: Vec<String> = Vec::new();
    for entry in entries {
        // What:     `.contains` checks whether the set holds this entry.
        // Why:      Entries named by `shellPathPrepend` go to the front of PATH and the rest stay behind it.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // if (prependNames.has(entry)) before.push(entry); else after.push(entry);
        // ```
        if prepend_names.contains(&entry) {
            before_inherited.push(entry);
        } else {
            after_inherited.push(entry);
        }
    }
    return Ok(DeclarationPathEntries {
        before_inherited,
        after_inherited,
    });
}
