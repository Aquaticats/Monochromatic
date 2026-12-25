//! Opening the Android cache library.
//!
//! What:
//! These helpers create the encrypted cache library at one root.
//! Why:
//! keeping this setup outside `service_run.rs` keeps the actor loop under its line budget.

/// Import the std path type used by the cache root.
use std::path::Path;

/// Import shared encrypted peak-cache types from `truepeak-core`.
use truepeak_core::{
    CacheIdentity,
    PrivacyCacheLibrary,
};

/// Open the encrypted cache library at `cache_root` under the budget the service already read.
/// What:
///     `open_library` takes `cap` and `transient` from the caller,
///     which also derived the gain table's share from the same `cap`.
/// Why:
///     One budget reading covers both the library and the gain table,
/// so they cannot disagree.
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
    match PrivacyCacheLibrary::open(cache_root, identity, cap, transient) {
        Ok(lib) => {
            return Some(lib);
        }
        Err(error) => {
            tracing::warn!(path = %cache_root.display(), %error, "android encrypted cache open failed; running degraded");
            return None;
        }
    }
}
