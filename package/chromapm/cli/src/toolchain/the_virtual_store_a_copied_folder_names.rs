//! What:
//! Whether the `.modules.yaml` of a copied folder names a virtual store that leaves the folder
//! without pointing into pnpm's store or standing where it says.
//! Why:
//! pnpm writes `virtualStoreDir` in `node_modules/.modules.yaml` relative to `node_modules`
//! (`pnpm/crates/modules-yaml/src/lib.rs`,
//! `rewrite_virtual_store_dir_relative`,
//! at pnpm 12.31.0).
//! A copy at another depth makes that relative path lead elsewhere,
//! and the relative links of the packages below the root lead to the virtual store it names too.
//! The direct links under `node_modules` can look right,
//! as a copy made file by file rewrites a link into the store to its absolute path,
//! while pnpm's compatibility check rejects the recorded virtual store with `ERR_PNPM_UNEXPECTED_VIRTUAL_STORE`
//! (`pnpm/crates/package-manager/src/install/modules_state/settings_diff.rs`).
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! const moved = theCopyNamesAMovedVirtualStore(folder, pnpmStore);
//! ```

/// Imports the borrowed path type,
/// which lets this look run on the folder another file owns and on the store path it computed.
use std::path::Path;
/// Imports the owned path type,
/// because the resolved virtual store path is built and then compared.
use std::path::PathBuf;

/// Imports the path folding another part of this relink uses,
/// so a relative path with `..` is judged from the folder it is written in.
use super::background_package_relink::folded_path;

/// The directory pnpm links packages into.
const MODULES: &str = "node_modules";

/// The file pnpm writes with the layout of a folder's `node_modules`.
const MODULES_FILE: &str = ".modules.yaml";

/// The field of that file that names where pnpm keeps the virtual store.
const VIRTUAL_STORE_DIR: &str = "virtualStoreDir";

/// What:
/// The value of `virtualStoreDir` in `.modules.yaml`,
/// or nothing when the text does not hold one.
/// Why:
/// pnpm 12 writes that file as JSON and still reads the YAML older versions wrote
/// (`deserialize_modules` tries JSON first and then `serde_saphyr`),
/// so the JSON field is read first and a top-level YAML line is the fallback.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function virtualStoreDirSetting(text: string): string | undefined {
///   if (text.trimStart().startsWith('{')) return JSON.parse(text).virtualStoreDir;
///   for (const line of text.split('\n')) {
///     if (line.startsWith('virtualStoreDir:')) return unquote(line.slice(16).trim());
///   }
///   return undefined;
/// }
/// ```
fn virtual_store_dir_setting(text: &str) -> Option<String> {
    // What: a JSON document is read with the JSON parser pnpm uses first.
    // Why: pnpm 12 writes JSON, which is strict about escaping.
    if text.trim_start().starts_with('{') {
        let Ok(document) = serde_json::from_str::<serde_json::Value>(text) else {
            return None;
        };
        return Some(document.get(VIRTUAL_STORE_DIR)?.as_str()?.to_string());
    }
    // What: an old manifest's top-level line is read one line at a time.
    // Why: an older pnpm wrote YAML, where the value is the rest of its own line.
    for line in text.lines() {
        let Some(rest) = line.strip_prefix("virtualStoreDir:") else {
            continue;
        };
        let raw: &str = rest.trim();
        if raw.is_empty() || raw.starts_with('#') {
            return None;
        }
        if raw.starts_with('"') || raw.starts_with('\'') {
            let quote: char = raw.chars().next().unwrap_or('"');
            let inside: &str = &raw[1..];
            let value: &str = match inside.find(quote) {
                Some(end) => &inside[..end],
                None => raw,
            };
            return Some(value.to_string());
        }
        let value: &str = match raw.find(" #") {
            Some(comment) => raw[..comment].trim_end(),
            None => raw,
        };
        return Some(value.to_string());
    }
    return None;
}

/// What:
/// Whether the folder's `.modules.yaml` records a `virtualStoreDir` that,
/// resolved from where the folder stands now,
/// is outside the folder,
/// outside pnpm's store,
/// and does not stand as a directory.
/// Why:
/// A virtual store inside the folder moves with the copy and needs no relink,
/// and pnpm's store keeps its outside links right at any depth;
/// a path that leads elsewhere and does not exist was written for another depth or another checkout,
/// so the links to it are stale even when the direct links under `node_modules` look right.
/// A missing,
/// unreadable or unparsable file answers false,
/// because it is no reason to refuse an install.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function theCopyNamesAMovedVirtualStore(folder: string, root: string, store: string): boolean {
///   const text = readFile(folder + '/node_modules/.modules.yaml');
///   if (text === undefined) return false;
///   const setting = virtualStoreDirSetting(text);
///   if (!setting) return false;
///   const modules = folder + '/node_modules';
///   const target = isAbsolute(setting) ? setting : folded(modules + '/' + setting);
///   if (target.startsWith(root) || target.startsWith(folded(folder)) || target.startsWith(store)) return false;
///   return !isDirectory(target);
/// }
/// ```
pub(super) fn the_copy_names_a_moved_virtual_store(
    folder: &Path,
    root: &Path,
    store: &Path,
) -> bool {
    // What: the modules folder and the manifest pnpm writes in it.
    // Why: pnpm resolves `virtualStoreDir` against this folder.
    let modules: PathBuf = folder.join(MODULES);
    let Ok(text) = std::fs::read_to_string(modules.join(MODULES_FILE)) else {
        return false;
    };
    // What: the recorded setting, when the file holds one.
    // Why: a manifest without the field names no virtual store to compare.
    let Some(setting): Option<String> = virtual_store_dir_setting(text.as_str()) else {
        return false;
    };
    // What: an empty setting means pnpm's default `node_modules/.pnpm` inside the folder.
    // Why: that relative path moves with the copy and stays right at any depth.
    if setting.is_empty() {
        return false;
    }
    // What: the stored path as a path value.
    // Why: an absolute setting is already complete, a relative one starts at `node_modules`.
    let stored: PathBuf = PathBuf::from(setting);
    let joined: PathBuf = if stored.is_absolute() {
        stored
    } else {
        modules.join(stored)
    };
    // What: the target with its `.` and `..` parts folded.
    // Why: pnpm compares folded paths, and a stored relative path may climb.
    let target: PathBuf = folded_path(joined.as_path());
    // What: the folder's spelled path.
    // Why: a target inside the copy is right at any depth.
    let spelled_root: PathBuf = folded_path(folder);
    if target.starts_with(root) || target.starts_with(&spelled_root) || target.starts_with(store) {
        return false;
    }
    // What: whether a directory stands where the recorded virtual store path leads.
    // Why: a path that no longer exists is the stale relative value a copy leaves,
    // while a real virtual store outside the folder is left alone.
    return !target.is_dir();
}
