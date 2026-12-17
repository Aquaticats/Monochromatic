//! Version history for desktop decode warnings. This file is separate from session.json so a
//! background notification cannot race a playback or preferences save. Only hashes go to disk.

use std::collections::BTreeMap;
use std::io;
use std::path::{Path, PathBuf};

use file_replacement::replace_file;

/// A failed or unavailable config directory leaves the in-memory reporting rules intact.
fn file() -> Option<PathBuf> {
    return crate::identity::config_dir().map(|dir| return dir.join("unplayable-notices.json"));
}

/// The last successfully announced version of each file. A corrupt record must not hide a failure.
pub(super) fn load() -> BTreeMap<u64, u64> {
    let Some(path) = file() else { return BTreeMap::new() };
    let loaded = std::fs::read(&path).and_then(|data| {
        return serde_json::from_slice(&data).map_err(io::Error::other);
    });
    return match loaded {
        Ok(versions) => versions,
        Err(error) if error.kind() == io::ErrorKind::NotFound => BTreeMap::new(),
        Err(error) => {
            tracing::warn!(%error, "could not load prior unplayable notices");
            BTreeMap::new()
        }
    };
}

/// The notification worker is the sole writer. Publish a complete snapshot after a delivery or recovery.
pub(super) fn save(versions: &BTreeMap<u64, u64>) {
    let Some(path) = file() else { return };
    if let Err(error) = write_versions(&path, versions) {
        tracing::warn!(%error, "could not save unplayable notices for the next launch");
    }
}

/// Create the parent on a fresh install, even when no session or peak cache has been written yet.
fn write_versions(path: &Path, versions: &BTreeMap<u64, u64>) -> io::Result<()> {
    if let Some(parent) = path.parent() {
        std::fs::create_dir_all(parent)?;
    }
    let data = serde_json::to_vec(versions).map_err(io::Error::other)?;
    return replace_file(path, &data);
}
