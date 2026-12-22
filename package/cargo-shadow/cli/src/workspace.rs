//! What:
//! Finds the repository that uses the Rust dependency catalog and the Cargo workspace that holds a directory.
//! Why:
//! The install step runs for exactly one Cargo workspace,
//! the one cargo itself would use for the current directory,
//! and only inside a repository that has a `rust-catalog.toml`;
//! anywhere else the shadow is silent.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // workspace.ts
//! export function findCatalogRoot(start: string): string | undefined
//! export function findCargoRoot(start: string): string | undefined
//! ```

// Imports `std::path::{Path, PathBuf}`.
// What:     `PathBuf` is an owned file path and `&Path` the borrowed view of one (the same pair as `String` and `&str`).
// Why:      Joined or stored paths are owned; paths passed in are borrowed.
//
// In TS you'd write (pseudocode):
// ```ts
// // TS has one type for this: string
// ```
/// What:
/// `use std::path::{Path, PathBuf};` imports `Path`,
/// `PathBuf` from the standard library so this file can name them unqualified.
/// Why:
/// `Path` is used by `find_catalog_root`,
/// `find_cargo_root`;
/// `PathBuf` is used by `find_catalog_root`,
/// `find_cargo_root`.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { Path, PathBuf } from 'std/path';
/// ```
use std::path::{
    Path,
    PathBuf,
};

/// What:
/// `use toml_edit::DocumentMut;` imports `DocumentMut` from the external crate `toml_edit` so this file can name it unqualified.
/// Why:
/// `DocumentMut` is used by `find_cargo_root`,
/// `workspace_excludes`.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { DocumentMut } from 'toml_edit';
/// ```
use toml_edit::DocumentMut;

/// What:
/// `use crate::constants::{CATALOG_MARKER, CATALOG_ROOT_CRATE_DIR, MANIFEST_NAME};` imports `CATALOG_MARKER`,
/// `CATALOG_ROOT_CRATE_DIR`,
/// `MANIFEST_NAME` from another module of this crate so this file can name them unqualified.
/// Why:
/// `CATALOG_MARKER` is used by `find_catalog_root`;
/// `CATALOG_ROOT_CRATE_DIR` is used by `relative_crate_dir`;
/// `MANIFEST_NAME` is used by `find_cargo_root`.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { CATALOG_MARKER, CATALOG_ROOT_CRATE_DIR, MANIFEST_NAME } from 'crate/constants';
/// ```
use crate::constants::{
    CATALOG_MARKER,
    CATALOG_ROOT_CRATE_DIR,
    MANIFEST_NAME,
};

/// What:
/// `use crate::lean_text::read_regular_text;` imports `read_regular_text`,
/// this crate's reader of a whole regular file that never waits on a pipe,
/// from the shared text module so this file can name it unqualified.
/// Why:
/// `read_regular_text` is used by `find_cargo_root`,
/// whose manifest name a writer may replace with a named pipe.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { read_regular_text } from 'crate/lean_text';
/// ```
use crate::lean_text::read_regular_text;

/// The nearest ancestor (the directory itself included) that holds `rust-catalog.toml`.
pub fn find_catalog_root(start: &Path) -> Option<PathBuf> {
    for directory in start.ancestors() {
        if directory.join(CATALOG_MARKER).is_file() {
            // What:     `Some(value)` is the "present" variant of `Option<T>` and `None` is the "absent" one (siblings: `Result<T, E>`, which carries an error; a TS `T | undefined`).
            // Why:      Absence is a value the caller must check; there is no `null`.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // // Some(value) is  value
            // // None        is  undefined
            // ```
            return Some(directory.to_path_buf());
        }
    }
    // `None`: the present or the absent value of an `Option`.
    return None;
}

/// Whether one workspace manifest keeps the package at `package_dir` out of itself.
/// Why:
/// Cargo reads `exclude` as the folders that stay out of a workspace,
/// and a package in one of them is its own workspace with its own lockfile
/// (`cargo metadata --no-deps` answers that package's folder as `workspace_root`,
/// measured with cargo 1.102.0-nightly on 2026-12-11).
fn workspace_excludes(
    document: &DocumentMut,
    workspace_dir: &Path,
    package_dir: Option<&Path>,
) -> bool {
    let Some(crate_root): Option<&Path> = package_dir else {
        return false;
    };
    let Ok(relative): Result<&Path, _> = crate_root.strip_prefix(workspace_dir) else {
        return false;
    };
    let crate_dir: String = relative.to_string_lossy().replace('\\', "/");
    if crate_dir.is_empty() {
        // The workspace's own manifest is not a package the workspace can exclude.
        return false;
    }
    let Some(workspace) = document
        .get("workspace")
        .and_then(|table| return table.as_table_like())
    else {
        return false;
    };
    let Some(exclude) = workspace
        .get("exclude")
        .and_then(|list| return list.as_array())
    else {
        return false;
    };
    for entry in exclude.iter() {
        let Some(named) = entry.as_str() else {
            continue;
        };
        if same_folder(named, &crate_dir) {
            return true;
        }
    }
    return false;
}

/// Whether one `exclude` entry names the same folder as one crate dir.
/// Why:
/// A folder has more than one spelling (`a`,
/// `a/`,
/// `./a`),
/// and Cargo compares them as paths below the workspace root,
/// so this does too.
fn same_folder(
    entry: &str,
    crate_dir: &str,
) -> bool {
    return folder_spelling(entry) == folder_spelling(crate_dir);
}

/// One path below a workspace root as the folder it names,
/// or as nothing when it names none.
fn folder_spelling(path: &str) -> String {
    let parts: Vec<&str> = path
        .split('/')
        .filter(|part| return !part.is_empty() && *part != ".")
        .collect();
    return parts.join("/");
}

/// What:
/// `pub fn find_cargo_root(start: &Path) -> Option<PathBuf>` walks up from `start` to the nearest manifest that declares
/// `[workspace]` and does not exclude the package the walk started below;
/// with none,
/// it is the nearest manifest of any kind.
/// Why:
/// Cargo's own rule:
/// a package belongs to the closest ancestor workspace that lists it,
/// and a package in a folder that workspace's `exclude` list names is its own workspace,
/// so a step that answered the excluding workspace would read a lockfile no command in that package resolves.
/// In this repository every crate is its own workspace root,
/// so the nearest manifest is nearly always the answer.
/// A manifest is read only as a regular file,
/// so a pipe,
/// a device or a folder at the name is skipped without waiting,
/// while a symbolic link is followed and a missing name is skipped as before.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export function findCargoRoot(start: string): string | undefined
/// ```
pub fn find_cargo_root(start: &Path) -> Option<PathBuf> {
    // `None`: the present or the absent value of an `Option`.
    // What:     `let mut x` declares a variable that can be reassigned or changed; plain `let x` is a constant binding (TS `const`).
    // Why:      The value is built up or replaced step by step below.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // let x = ...;   // plain Rust `let` is TS `const`
    // ```
    // What:     `let name: Type = value;` declares a variable with an explicit type, written after a colon, as in TS.
    // Why:      The type is stated so the reader sees what the value is without tracing the right-hand side.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const name: Type = value;
    // ```
    let mut nearest: Option<PathBuf> = None;
    for directory in start.ancestors() {
        // Typed binding: `manifest: PathBuf`.
        let manifest: PathBuf = directory.join(MANIFEST_NAME);
        // `match`: picks the arm whose pattern fits the value.
        // What:     `&x` lends `x` read-only to the callee, `&mut x` lends it for changes; nothing is copied and the caller keeps ownership. `*x` reads through such a reference.
        // Why:      Large values (lists, texts, paths) are passed without copying and the callee cannot keep them.
        // Gotcha:   A borrow cannot outlive the value it points to; the compiler rejects code that would keep one.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // // TS passes objects by reference already; `&x` is just `x`, `&mut x` is `x` that the callee may mutate
        // ```
        // Typed binding: `text: String`.
        // What:     `String` is an owned, growable UTF-8 text; the sibling `&str` is a borrowed read-only view that owns nothing.
        // Why:      A returned value or a stored field must own its text, so `String` and not `&str`.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // // TS has one type for this: string
        // ```
        // What:     `read_regular_text(&manifest)` opens the manifest without waiting, follows a symbolic link,
        //           and answers only when the entry it reached is a regular file.
        // Why:      a pipe at a manifest holds a plain read until a writer arrives, and no writer is promised;
        //           a name it cannot read as a regular file is skipped and the walk above it still answers.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const text = readRegularText(manifest);
        // ```
        let text: String = match read_regular_text(&manifest) {
            // `Ok(...)`: builds the success or the failure variant of a `Result`.
            Ok(found) => found,
            // `Err(...)`: builds the success or the failure variant of a `Result`.
            Err(_) => continue,
        };
        if nearest.is_none() {
            // `Some`: the present or the absent value of an `Option`.
            nearest = Some(directory.to_path_buf());
        }
        // `match`: picks the arm whose pattern fits the value.
        // What:     `.parse::<DocumentMut>()` reads the manifest's text as a TOML document, and `Err` when it is not one.
        // Why:      A manifest that does not parse is no workspace root, and the walk above it still answers.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // let document: Document; try { document = parseToml(text); } catch { continue; }
        // ```
        let document: DocumentMut = match text.parse::<DocumentMut>() {
            Ok(found) => found,
            // A manifest this walk cannot read declares no workspace it can read.
            Err(_) => continue,
        };
        if !document.contains_key("workspace") {
            continue;
        }
        // Borrow `&document`: lends the value without copying or giving it away.
        // Borrow `&nearest`: lends the value without copying or giving it away.
        if workspace_excludes(&document, directory, nearest.as_deref()) {
            continue;
        }
        // `Some`: the present or the absent value of an `Option`.
        return Some(directory.to_path_buf());
    }
    return nearest;
}

/// What:
/// `pub fn relative_crate_dir(catalog_root: &Path, cargo_root: &Path) -> Option<String>` names one crate root by its folder
/// below the catalog root,
/// with forward slashes,
/// and answers `None` when it does not stand inside that repository.
/// Why:
/// The crate dir is what the install,
/// the journal and the remembered passes name one crate root by,
/// and it is a folder a printed line can name and a file name can be built from:
/// the crate root that IS the catalog root has an empty relative path,
/// which would name no folder and would put a leading `/` in front of the lockfile's own name,
/// so that one is spelled `.` instead.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export function relativeCrateDir(catalogRoot: string, cargoRoot: string): string | undefined
/// ```
pub fn relative_crate_dir(
    catalog_root: &Path,
    cargo_root: &Path,
) -> Option<String> {
    // `?`: returns the failure of the call before it to the caller, otherwise unwraps the value.
    let relative: &Path = cargo_root.strip_prefix(catalog_root).ok()?;
    let text: String = relative.to_string_lossy().replace('\\', "/");
    if text.is_empty() {
        return Some(CATALOG_ROOT_CRATE_DIR.to_string());
    }
    return Some(text);
}

/// What:
/// `#[cfg(test)] mod workspace_tests;` declares the tests in `src/workspace_tests.rs`;
/// the attribute compiles it only for test builds (a TS test file that production code never imports).
/// Why:
/// Its header says:
/// "The unit tests of the repository and workspace lookup."
/// so the behavior of `workspace` is pinned where a change shows up as a red test.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // workspace_tests.test.ts, run by the test runner only
/// ```
/// `#[path]` keeps its file beside this one and named for what it holds,
/// so each module declares its own controls and the crate root's list stays a list of subjects.
#[cfg(test)]
#[path = "workspace_tests.rs"]
mod workspace_tests;
