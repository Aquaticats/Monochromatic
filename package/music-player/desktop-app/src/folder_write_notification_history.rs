//! Persisted folder-and-situation history for folder write notifications on Linux.
//!
//! What:
//! `load` reads the keyed folder hashes and their situation codes from the app's config folder,
//! `save` replaces that file atomically,
//! and `entry_key` reads the OS-keystore secret quietly.
//! Why:
//! the once-per-folder-and-situation rule must survive a restart,
//! and the file holds only keyed hashes and small numbers,
//! never a readable folder path.

/// What:
/// `BTreeMap` holds the folder hash to situation code map in sorted order.
/// Why:
/// the stored JSON keys are fixed-width numbers,
/// and sorted order makes the saved file stable.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // TS has Map built in; no import is needed.
/// ```
use std::collections::BTreeMap;
/// What:
/// `io` is the standard I/O error type of reading and writing the history file.
/// Why:
/// the load and save functions report file failures through it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Node throws an Error for fs failures; no import is needed.
/// ```
use std::io;
/// What:
/// `Path` and `PathBuf` are the borrowed and owned filesystem path types.
/// Why:
/// the history file is joined below the config folder and read by path.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type Path = string;
/// ```
use std::path::{
    Path,
    PathBuf,
};

/// What:
/// `replace_file` publishes the history snapshot atomically.
/// Why:
/// a crash during the save must leave the previous complete history rather than half a file.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { replaceFile } from "./session";
/// ```
use crate::session::replace_file;

/// What:
/// `HISTORY_FILE` is the file name under the app's config folder that holds the folder hashes.
/// Why:
/// it is separate from the unplayable-file history so the two rules cannot race in one file.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const HISTORY_FILE = "folder-write-notices.json";
/// ```
const HISTORY_FILE: &str = "folder-write-notices.json";

/// What:
/// `history_file_in` joins the history file name under one config directory.
/// Why:
/// the caller resolves the directory and this adds the one file name.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function historyFileIn(dir: string): string { return path.join(dir, HISTORY_FILE); }
/// ```
fn history_file_in(dir: PathBuf) -> PathBuf {
    return dir.join(HISTORY_FILE);
}

/// What:
/// `parse_versions` decodes one persisted history file into its folder-to-situation map.
/// Why:
/// a corrupt file is logged and treated as empty instead of hiding a notification.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function parseVersions(data: Uint8Array): Map<number, number> { return JSON.parse(text); }
/// ```
fn parse_versions(data: Vec<u8>) -> io::Result<BTreeMap<u64, u8>> {
    // What:     `serde_json::from_slice` parses the JSON bytes and maps its error to `io::Error`. Tail expression.
    // Why:      the load path reports one I/O error shape.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return JSON.parse(new TextDecoder().decode(data));
    // ```
    return serde_json::from_slice(&data).map_err(io::Error::other);
}

/// What:
/// `file` resolves the history file path under the app's config folder.
/// Why:
/// no config folder means the in-memory rule alone still works.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function file(): string | undefined { return configDir() ? historyFileIn(configDir()) : undefined; }
/// ```
fn file() -> Option<PathBuf> {
    return crate::identity::config_dir().map(history_file_in);
}

/// What:
/// `exists` says whether a persisted folder history file lies in the config folder.
/// Why:
/// forget reads the list only when there is one to take an entry out of.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function exists(): boolean { const path = file(); return path ? fs.existsSync(path) : false; }
/// ```
pub(super) fn exists() -> bool {
    return file().as_deref().is_some_and(std::path::Path::exists);
}

/// What:
/// `entry_key` reads the 32-byte key that domain-separates persisted folder hashes.
/// Why:
/// offline readers cannot test guessed folder names against the stored hashes.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function entryKey(): Uint8Array | undefined { ... }
/// ```
#[cfg(not(test))]
pub(super) fn entry_key() -> Option<[u8; 32]> {
    // What:     `load_quiet` asks the keystore without raising an unlock prompt.
    // Why:      startup must never block on a keyring dialog.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const answer = keystore.loadQuiet();
    // ```
    return match crate::peakcache::keystore::load_quiet() {
        // What:     `Opened(secret)` gives the present 32-byte secret.
        // Why:      the persisted keys use it.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // case "opened": return secret;
        // ```
        truepeak_core::KeystoreAnswer::Opened(secret) => Some(secret),
        // What:     Every other answer means no secret is available.
        // Why:      the ledger keeps the rule in memory only rather than writing unkeyed hashes.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // default: return undefined;
        // ```
        _ => None,
    };
}

/// What:
/// `entry_key` returns a deterministic test key so restart tests stay isolated from the host keyring.
/// Why:
/// no unit test may touch the real keystore or the real home folder.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function entryKey(): Uint8Array { return new Uint8Array(32).fill(0x42); }
/// ```
#[cfg(test)]
pub(super) fn entry_key() -> Option<[u8; 32]> {
    // What:     `Some(...)` wraps a fixed 32-byte test key. Tail expression.
    // Why:      the key is stable within a test process and touches no host service.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return new Uint8Array(32).fill(0x42);
    // ```
    return Some([0x42_u8; 32]);
}

/// What:
/// `load` reads the last successfully announced situation of each folder hash.
/// Why:
/// a corrupt file must not hide a notification,
/// so a read error gives an empty map and one warning.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function load(key?: Uint8Array): Map<number, number> { ... }
/// ```
pub(super) fn load(key: Option<[u8; 32]>) -> BTreeMap<u64, u8> {
    // What:     `key.is_none()` means no keystore secret is available.
    // Why:      without it nothing keyed is persisted or read.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // if (!key) return new Map();
    // ```
    if key.is_none() {
        return BTreeMap::new();
    }
    // What:     `let Some(path) = file()` binds the config file path or returns an empty map.
    // Why:      a platform without a config folder keeps the in-memory rule.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const path = file(); if (!path) return new Map();
    // ```
    let Some(path) = file() else {
        return BTreeMap::new();
    };
    // What:     `std::fs::read` followed by `parse_versions` reads and parses the file.
    // Why:      both failures share the one result handled below.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const loaded = try { parseVersions(readFileSync(path)); } catch (e) { e; };
    // ```
    let loaded = std::fs::read(&path).and_then(parse_versions);
    // What:     `match loaded` answers the map, the missing file or a corrupt file.
    // Why:      a missing file is a fresh profile and a corrupt one logs one warning.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // switch (loaded) { ... }
    // ```
    return match loaded {
        // What:     `Ok(versions)` gives the loaded folder map.
        // Why:      a restart suppresses the folders already told.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // return versions;
        // ```
        Ok(versions) => versions,
        // What:     `Err(error) if error.kind() == NotFound` is a fresh profile.
        // Why:      no history file yet needs no warning.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // if (error.code === "ENOENT") return new Map();
        // ```
        Err(error) if error.kind() == io::ErrorKind::NotFound => BTreeMap::new(),
        // What:     Any other error is logged once and gives an empty map.
        // Why:      a corrupt or unreadable file must not hide the notification.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // console.warn("could not load prior folder write notices");
        // return new Map();
        // ```
        Err(error) => {
            tracing::warn!(%error, "could not load prior folder write notices");
            BTreeMap::new()
        }
    };
}

/// What:
/// `save` publishes the delivered folder-situation map to the history file.
/// Why:
/// the suppression survives a restart after the service accepted a notification.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function save(versions: Map<number, number>, key?: Uint8Array): void { ... }
/// ```
pub(super) fn save(
    versions: &BTreeMap<u64, u8>,
    key: Option<[u8; 32]>,
) {
    // What:     `key.is_none()` means no keystore secret is available.
    // Why:      unkeyed hashes are not persisted,
    //           matching D122's rule for the unplayable history.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // if (!key) return;
    // ```
    if key.is_none() {
        return;
    }
    // What:     `let Some(path) = file()` binds the history path or returns early.
    // Why:      there is nowhere to save without a config folder.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const path = file(); if (!path) return;
    // ```
    let Some(path) = file() else {
        return;
    };
    // What:     `write_versions` creates the folder and replaces the file.
    // Why:      a failed save is logged without stopping the notification rule.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // try { writeVersions(path, versions); } catch (e) { warn(e); }
    // ```
    if let Err(error) = write_versions(&path, versions) {
        tracing::warn!(%error, "could not save folder write notices for the next launch");
    }
}

/// What:
/// `write_versions` creates the config folder if needed and replaces the history file atomically.
/// Why:
/// the history must be complete or stay as it was after a crash.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function writeVersions(path: string, versions: Map<number, number>): void { ... }
/// ```
fn write_versions(
    path: &Path,
    versions: &BTreeMap<u64, u8>,
) -> io::Result<()> {
    // What:     `path.parent()` gives the folder holding the history file.
    // Why:      a fresh profile must have the folder created before the write.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const parent = path.dirname(path);
    // ```
    if let Some(parent) = path.parent() {
        // What:     `create_dir_all` creates the config folder and its missing parents. `?` returns I/O errors.
        // Why:      `replace_file` needs the folder to exist.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // fs.mkdirSync(parent, { recursive: true });
        // ```
        std::fs::create_dir_all(parent)?;
    }
    // What:     `serde_json::to_vec` encodes the map as JSON bytes.
    // Why:      only fixed-width numbers reach the file.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const data = new TextEncoder().encode(JSON.stringify([...versions]));
    // ```
    let data = serde_json::to_vec(versions).map_err(io::Error::other)?;
    // What:     `replace_file` writes the bytes beside the target and renames over it. Tail expression.
    // Why:      the history is replaced atomically.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return replaceFile(path, data);
    // ```
    return replace_file(path, &data);
}
