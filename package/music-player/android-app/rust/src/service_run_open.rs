//! Opening the Android cache library and deleting legacy plain files.
//!
//! What:
//! These helpers create the encrypted cache library at one root and remove the old plain cache and duration files.
//! Why:
//! keeping this setup outside `service_run.rs` keeps the actor loop under its line budget.

/// Import the std path type used by the cache root and legacy file cleanup.
use std::path::Path;

/// Import shared encrypted peak-cache types from `truepeak-core`.
use truepeak_core::{
    CacheIdentity,
    PRIVACY_CACHE_DEFAULT_READ_SIZE,
    PrivacyCacheLibrary,
};

/// Delete legacy unencrypted SQLite and plain duration files ("delete and re-measure").
fn cleanup_legacy_plain_files(files_dir: &Path) {
    let legacy = [
        "decisions.db",
        "decisions.db-wal",
        "decisions.db-shm",
        "track-durations.tsv",
        "track-durations.tsv.tmp",
        "track-durations-v2.tsv",
        "track-durations-v2.tsv.tmp",
    ];
    for name in legacy {
        let candidate = files_dir.join(name);
        if candidate.exists() {
            match std::fs::remove_file(&candidate) {
                Ok(()) => tracing::info!(path = %candidate.display(), "deleted legacy plain cache file"),
                Err(error) => tracing::warn!(path = %candidate.display(), %error, "failed to delete legacy plain cache file"),
            }
        }
    }
}

/// Open the encrypted cache library at `cache_root` under the budget the service already read.
/// What:
///     `open_library` takes `cap` and `transient` from the caller,
///     which also derived the gain table's share from the same `cap`.
/// Why:
///     One budget reading covers both the library and the gain table, so they cannot disagree.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function openLibrary(cacheRoot: Path, identity: CacheIdentity, cap: number, transient: number): Library | null { ... }
/// ```
pub(crate) fn open_library(
    cache_root: &Path,
    identity: CacheIdentity,
    cap: usize,
    transient: usize,
) -> Option<PrivacyCacheLibrary> {
    if let Some(files_dir) = cache_root.parent() {
        cleanup_legacy_plain_files(files_dir);
    }
    match PrivacyCacheLibrary::open(cache_root, identity, cap, transient) {
        Ok(mut lib) => {
            lib.set_read_size(PRIVACY_CACHE_DEFAULT_READ_SIZE);
            return Some(lib);
        }
        Err(error) => {
            tracing::warn!(path = %cache_root.display(), %error, "android encrypted cache open failed; running degraded");
            return None;
        }
    }
}
