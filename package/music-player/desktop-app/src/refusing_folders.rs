//! The folders that refused a write,
//! kept across launches.
//!
//! What:
//! `refused` asks whether a folder's last write failed,
//! and `remember` records it or takes it back.
//! Why:
//! a folder that cannot be written keeps its levels and its place in the private cache.
//! Knowing that at the start lets the cache start awake,
//! so the list and the saved track show while the folder is still walked.

/// Import the sorted set the record is kept as.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in: `new Set<string>()`.
/// ```
use std::collections::BTreeSet;
/// Import the path types of a folder.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import path from 'node:path';
/// ```
use std::path::{
    Path,
    PathBuf,
};

/// What:
///     The record's file name,
///     in the app's own folder.
/// Why:
///     The music folder itself takes no writes.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const RECORD_FILE = 'folders-that-refused-writes.json';
/// ```
const RECORD_FILE: &str = "folders-that-refused-writes.json";

/// What:
///     `key_of` turns a folder's path into a number.
///     `[u8; 8]` is eight bytes,
///     which `from_le_bytes` reads as one `u64`.
/// Why:
///     The record need not spell out any folder's name.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const keyOf = (folder: string): bigint => hash(folder);
/// ```
fn key_of(folder: &Path) -> u64 {
    return u64::from_le_bytes(truepeak_core::track_gain_key_from_bytes(
        folder.as_os_str().as_encoded_bytes(),
    ));
}

/// What:
///     `load` reads the record,
///     empty when there is none or it cannot be read.
///     `Option<(PathBuf, BTreeSet<u64>)>` is `[string, Set<bigint>] | undefined`.
/// Why:
///     A lost record only means one launch that learns the refusal again.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function load(): [string, Set<bigint>] | undefined
/// ```
fn load() -> Option<(PathBuf, BTreeSet<u64>)> {
    // `?` returns early with nothing when the value is absent.
    let file: PathBuf = crate::identity::config_dir()?.join(RECORD_FILE);
    let keys: BTreeSet<u64> = match std::fs::read(&file) {
        Ok(bytes) => serde_json::from_slice(&bytes).unwrap_or_default(),
        Err(_) => BTreeSet::new(),
    };
    return Some((file, keys));
}

/// What:
///     `refused` says whether the last write to `folder` failed.
/// Why:
///     The controller asks when a folder is opened.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function refused(folder: string): boolean
/// ```
pub(crate) fn refused(folder: &Path) -> bool {
    return match load() {
        Some((_, keys)) => keys.contains(&key_of(folder)),
        None => false,
    };
}

/// What:
///     `remember` records that `folder` refused a write,
///     or takes that back.
///     The file is written only when the record changes.
/// Why:
///     A folder that takes a write again is one whose levels stand in it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function remember(folder: string, hasRefused: boolean): void
/// ```
pub(crate) fn remember(
    folder: &Path,
    has_refused: bool,
) {
    let Some((file, mut keys)) = load() else {
        return;
    };
    let key: u64 = key_of(folder);
    let changed: bool = if has_refused {
        keys.insert(key)
    } else {
        keys.remove(&key)
    };
    if !changed {
        return;
    }
    if let Err(error) = write_keys(&file, &keys) {
        tracing::warn!(%error, "could not remember whether the folder takes writes");
    }
}

/// What:
///     `write_keys` replaces the record's file.
///     `std::io::Result<()>` is nothing on success and the error otherwise,
///     and `?` returns early with it.
/// Why:
///     A record cut off half way would read as empty.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function writeKeys(file: string, keys: Set<bigint>): void
/// ```
fn write_keys(
    file: &Path,
    keys: &BTreeSet<u64>,
) -> std::io::Result<()> {
    let data: Vec<u8> = serde_json::to_vec(keys).map_err(std::io::Error::other)?;
    if let Some(parent) = file.parent() {
        std::fs::create_dir_all(parent)?;
    }
    return crate::session::replace_file(file, &data);
}
