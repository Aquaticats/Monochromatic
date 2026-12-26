//! Version history for desktop decode warnings.
//! This file is separate from session.json so a background notification cannot race a playback or preferences save.
//! Entries are keyed with the OS-keystore peak-cache secret so offline readers cannot
//! test guessed filenames against the stored hashes.
//! When no secret is available in production,
//! deduplication stays in memory.

/// Map from a file's keyed opaque identifier to the version last announced.
use std::collections::BTreeMap;
/// Standard I/O error type used by the record reader and writer.
use std::io;
/// Borrowed and owned path types for the history file.
use std::path::{
    Path,
    PathBuf,
};

/// Atomic file replacement used to publish the history snapshot.
use crate::session::replace_file;

/// File name under `config_dir` holding keyed notice versions.
const HISTORY_FILE: &str = "unplayable-notices.json";

/// Join the history file name under one config directory.
fn history_file_in(dir: PathBuf) -> PathBuf {
    return dir.join(HISTORY_FILE);
}

/// Decode one persisted history file into its version map.
fn parse_versions(data: Vec<u8>) -> io::Result<BTreeMap<u64, u64>> {
    return serde_json::from_slice(&data).map_err(io::Error::other);
}

/// A failed or unavailable config directory leaves the in-memory reporting rules intact.
fn file() -> Option<PathBuf> {
    return crate::identity::config_dir().map(history_file_in);
}

/// Whether a persisted notice history file exists on disk.
/// Why:
/// recovery and forget read the list only when one may lie there.
pub(super) fn exists() -> bool {
    return file().as_deref().is_some_and(std::path::Path::exists);
}

/// Resolve the 32-byte key used to domain-separate persisted notice entry IDs.
/// Tests use a deterministic key so restart tests never touch the host keyring.
#[cfg(not(test))]
pub(super) fn entry_key() -> Option<[u8; 32]> {
    return match crate::peakcache::keystore::load_quiet() {
        truepeak_core::KeystoreAnswer::Opened(secret) => Some(secret),
        _ => None,
    };
}

/// Deterministic test-only key so restart tests stay isolated from the host keyring.
#[cfg(test)]
pub(super) fn entry_key() -> Option<[u8; 32]> {
    return Some([0x42_u8; 32]);
}

/// The last successfully announced version of each file.
/// A corrupt record must not hide a failure.
pub(super) fn load(key: Option<[u8; 32]>) -> BTreeMap<u64, u64> {
    let Some(path) = file() else {
        return BTreeMap::new();
    };
    if key.is_none() {
        return BTreeMap::new();
    }
    let loaded = std::fs::read(&path).and_then(parse_versions);
    return match loaded {
        Ok(versions) => versions,
        Err(error) if error.kind() == io::ErrorKind::NotFound => BTreeMap::new(),
        Err(error) => {
            tracing::warn!(%error, "could not load prior unplayable notices");
            BTreeMap::new()
        }
    };
}

/// The notification worker is the sole writer.
/// Publish a complete snapshot after a delivery or recovery when keyed by the OS keystore.
pub(super) fn save(
    versions: &BTreeMap<u64, u64>,
    key: Option<[u8; 32]>,
) {
    let Some(path) = file() else { return };
    if key.is_none() {
        return;
    }
    if let Err(error) = write_versions(&path, versions) {
        tracing::warn!(%error, "could not save unplayable notices for the next launch");
    }
}

/// Create the parent on a fresh install,
/// even when no session or peak cache has been written yet.
fn write_versions(
    path: &Path,
    versions: &BTreeMap<u64, u64>,
) -> io::Result<()> {
    if let Some(parent) = path.parent() {
        std::fs::create_dir_all(parent)?;
    }
    let data = serde_json::to_vec(versions).map_err(io::Error::other)?;
    return replace_file(path, &data);
}
