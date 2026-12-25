//! KConfig's lock of one configuration file,
//! so that writing an entry never loses what another writer of the file writes,
//! Linux only.
//! Not written yet:
//! it locks nothing,
//! and the tests of it fail.

/// Imports the path of the locked file and the moment the wait ends.
use std::path::Path;
use std::time::Instant;

/// The lock,
/// held while the value lives.
pub(crate) struct ConfigLock;

impl ConfigLock {
    /// Takes the lock of `file`,
    /// waiting no later than `deadline`.
    pub(crate) fn take(
        _file: &Path,
        _deadline: Instant,
    ) -> std::io::Result<ConfigLock> {
        return Ok(ConfigLock);
    }
}
