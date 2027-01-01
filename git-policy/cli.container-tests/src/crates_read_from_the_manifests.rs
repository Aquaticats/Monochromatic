//! The wrapper's crate and every crate it needs,
//! read from the manifests
//!
//! What:
//!     Starts at `package/git-policy/cli/Cargo.toml`,
//!     follows every `path = "..."` dependency,
//!     then every one of those crates' own,
//!     until no new crate turns up.
//! Why:
//!     Cargo reads the manifest of every path dependency,
//!     tests included,
//!     so a container that lacks one of them fails with "failed to load manifest for dependency".
//!     A list kept by hand missed one and cost a rented machine its run.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! export function wrapperCratesOf(packageRoot: string): string[]
//! ```

/// Import the way this package renders a path as text.
/// What:
///     `path_text` turns a path into text with forward slashes.
/// Why:
///     Crate folders are kept as text such as `jsonc-edit/core-rust`.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { pathText } from './fuzz-options-paths';
/// ```
use crate::fuzz_options_paths::path_text;
/// Import the path cleanup this package already has.
/// What:
///     `resolve_lexically` joins a relative path onto a folder and removes `.` and `..` without reading the disk.
/// Why:
///     A dependency is written relative to the crate that names it,
///     as in `../../jsonc-edit/core-rust`.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { resolveLexically } from './fuzz-options-paths';
/// ```
use crate::fuzz_options_paths::resolve_lexically;
/// Import the borrowed filesystem path.
/// What:
///     `Path` is a borrowed filesystem path (its sibling `PathBuf` owns one).
/// Why:
///     The package folder is only read,
///     never kept.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in, so there is nothing to import: a path is a string.
/// ```
use std::path::Path;

/// What:
///     `SUBJECT_CRATE` is the wrapper's folder below `package`.
///     `&str` is borrowed text baked into the program (its sibling `String` is built while running).
/// Why:
///     It is the one crate named by hand:
///     every other one is found from its manifest.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const subjectCrate = 'git-policy/cli';
/// ```
pub const SUBJECT_CRATE: &str = "git-policy/cli";

/// What:
///     The names of the manifest tables that list dependencies,
///     both at the top of a manifest and under each `[target.'cfg(..)']`.
///     `[&str; 3]` is an array of exactly three texts (its sibling `Vec<&str>` can grow).
/// Why:
///     Cargo loads a path dependency whichever of the three names it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const dependencyTables = ['dependencies', 'dev-dependencies', 'build-dependencies'] as const;
/// ```
const DEPENDENCY_TABLES: [&str; 3] = ["dependencies", "dev-dependencies", "build-dependencies"];

/// What:
///     A made-up absolute folder that stands for `package` while a dependency path is worked out.
/// Why:
///     A path that ends outside it has left `package`,
///     whatever the real folder is.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const standIn = '/stand-in-for-package';
/// ```
const STAND_IN_PACKAGE_ROOT: &str = "/stand-in-for-package";

/// What:
///     Adds the `path` of every dependency in one table to `found`.
///     `Option<&toml::Value>` is "a parsed TOML value or nothing".
///     `&mut Vec<String>` lends the list so this function can append to it.
/// Why:
///     The same reading serves the top tables,
///     the target tables and the workspace table.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function collectPaths(table: unknown, found: string[]): void
/// ```
fn collect_paths(
    table: Option<&toml::Value>,
    found: &mut Vec<String>,
) {
    // What: `let ... else` unpacks the table or returns; `and_then` runs only when there is a value.
    // Why:  Most manifests lack most of these tables.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // if (!isTable(table)) return;
    // ```
    let Some(dependencies) = table.and_then(toml::Value::as_table) else {
        return;
    };
    for dependency in dependencies.values() {
        // What: `if let Some(..)` runs the block only when the dependency is a table with a text `path`.
        // Why:  `serde = "1"` is plain text and names no folder.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // if (typeof dependency?.path === 'string') found.push(dependency.path);
        // ```
        if let Some(path) = dependency.get("path").and_then(toml::Value::as_str) {
            // What: `to_owned` copies the borrowed text into one this list owns.
            // Why:  The parsed manifest is dropped before the list is used.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // found.push(path);
            // ```
            found.push(path.to_owned());
        }
    }
}

/// What:
///     Every path written in one parsed manifest:
///     the three top tables,
///     the same three under each target,
///     and `[workspace.dependencies]`.
///     `toml::Table` is a parsed TOML document.
/// Why:
///     A member may inherit a path from its own workspace table,
///     so that table counts too.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function pathDependenciesOf(manifest: Record<string, unknown>): string[]
/// ```
fn path_dependencies_of(manifest: &toml::Table) -> Vec<String> {
    // What: `Vec::new()` is an empty growable list.
    // Why:  The three readings below all append to it.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const found: string[] = [];
    // ```
    let mut found: Vec<String> = Vec::new();
    for name in DEPENDENCY_TABLES {
        collect_paths(manifest.get(name), &mut found);
    }
    // What: `if let Some(..)` runs only when the manifest has `[target.*]` tables.
    // Why:  A dependency for one platform is loaded on every platform.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // for (const target of Object.values(manifest.target ?? {})) for (const name of dependencyTables) ...
    // ```
    if let Some(targets) = manifest.get("target").and_then(toml::Value::as_table) {
        for target in targets.values() {
            for name in DEPENDENCY_TABLES {
                collect_paths(target.get(name), &mut found);
            }
        }
    }
    // What: `if let Some(..)` runs only when the manifest has a `[workspace]` table.
    // Why:  `{ workspace = true }` takes the path from its `dependencies`.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // if (manifest.workspace) collectPaths(manifest.workspace.dependencies, found);
    // ```
    if let Some(workspace) = manifest.get("workspace") {
        collect_paths(workspace.get("dependencies"), &mut found);
    }
    return found;
}

/// What:
///     The folders below `package` that the manifest of one crate names.
///     A manifest that cannot be read or parsed names none,
///     and a warning says so.
/// Why:
///     The snapshot still copies that crate,
///     so a missing manifest fails the copy and a broken one fails Cargo,
///     which names the file and the line better than this could.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function dependencyFoldersOf(packageRoot: string, crateFolder: string): string[]
/// ```
fn dependency_folders_of(
    package_root: &Path,
    crate_folder: &str,
) -> Vec<String> {
    // What: `join` appends one path part; `read_to_string` answers with the text or an error.
    // Why:  The manifest is the only place the dependencies are written.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const file = join(packageRoot, crateFolder, 'Cargo.toml');
    // ```
    let manifest_path = package_root.join(crate_folder).join("Cargo.toml");
    // What: `match` takes the text on success (`Ok`) and returns early on failure (`Err`).
    // Why:  An unreadable manifest names no dependencies; the copy reports it.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // try { text = readFileSync(file, 'utf8'); } catch (error) { warn(error); return []; }
    // ```
    let text: String = match std::fs::read_to_string(&manifest_path) {
        Ok(text) => text,
        Err(error) => {
            tracing::warn!(tag = "wrapperCratesOf", manifest = %manifest_path.display(), %error, "the manifest was not read");
            return Vec::new();
        }
    };
    // What: `toml::from_str` parses TOML text; the type after `let` says what to parse into.
    // Why:  A real parser reads every spelling of a dependency, a line search does not.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // try { manifest = parseToml(text); } catch (error) { warn(error); return []; }
    // ```
    let manifest: toml::Table = match toml::from_str(&text) {
        Ok(manifest) => manifest,
        Err(error) => {
            tracing::warn!(tag = "wrapperCratesOf", manifest = %manifest_path.display(), %error, "the manifest is not TOML");
            return Vec::new();
        }
    };
    let stand_in: &Path = Path::new(STAND_IN_PACKAGE_ROOT);
    let crate_stand_in = stand_in.join(crate_folder);
    let mut folders: Vec<String> = Vec::new();
    for written in path_dependencies_of(&manifest) {
        let resolved = resolve_lexically(&crate_stand_in, Path::new(&written));
        // What: `strip_prefix` answers `Ok` with the rest of the path when it starts with the folder.
        // Why:  The build context holds `package` only.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // if (resolved.startsWith(standIn + '/')) folders.push(relative(standIn, resolved));
        // ```
        match resolved.strip_prefix(stand_in) {
            Ok(inside) => folders.push(path_text(inside)),
            Err(error) => {
                tracing::warn!(tag = "wrapperCratesOf", manifest = %manifest_path.display(), written, %error, "a path dependency outside package is not copied");
            }
        }
    }
    return folders;
}

/// What:
///     The wrapper's crate first,
///     then every crate it reaches through path dependencies,
///     in the order the manifests are read:
///     the wrapper's own dependencies first,
///     then theirs,
///     each table's in the order of their names.
///     `package_root` is the repository's `package` folder.
/// Why:
///     Every container snapshot and the gate's Containerfile take their crates from this,
///     and the same manifests give the same order,
///     so an image is not built again for an order that changed.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function wrapperCratesOf(packageRoot: string): string[]
/// ```
pub fn wrapper_crates_of(package_root: &Path) -> Vec<String> {
    // What: `vec![..]` is a growable list with these members; `to_owned` copies borrowed text into owned text.
    // Why:  The list is both what was found and what is still to read.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const crates = [subjectCrate];
    // ```
    let mut crates: Vec<String> = vec![SUBJECT_CRATE.to_owned()];
    // What: `next_to_read` counts how many manifests are read;
    //       `usize` is the list-index integer (not `u32` or `u64`).
    // Why:  A loop over a growing list walks the chain without a function calling itself.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // for (let nextToRead = 0; nextToRead < crates.length; nextToRead++) { ... }
    // ```
    let mut next_to_read: usize = 0;
    while next_to_read < crates.len() {
        let folders = dependency_folders_of(package_root, &crates[next_to_read]);
        for dependency in folders {
            // What: `contains` asks whether the list already holds this text.
            // Why:  A crate is read once, which also ends a cycle of dependencies.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // if (!crates.includes(dependency)) crates.push(dependency);
            // ```
            if !crates.contains(&dependency) {
                crates.push(dependency);
            }
        }
        next_to_read += 1;
    }
    return crates;
}
