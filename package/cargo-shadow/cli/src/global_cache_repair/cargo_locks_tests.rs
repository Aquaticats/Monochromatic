//! What:
//! The unit tests of the lock-error rules that copy Cargo's `flock.rs` and `cache_lock.rs`.
//! Why:
//! Unsupported locking,
//! an NFS mount and a read-only Cargo home each let the check continue without a lock,
//! and a control for each rule keeps that behavior from being dropped silently.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // cargo-locks.unit.test.ts
//! describe('Cargo lock error rules', () => { ... });
//! ```

/// What:
/// `use super::{error_unsupported, is_nfs_filesystem_type, is_read_only_error};` imports the three rules under test.
/// Why:
/// Each rule decides whether an error or mount is one Cargo ignores.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { errorUnsupported, isNfsFilesystemType, isReadOnlyError } from './cargo-locks.ts';
/// ```
use super::{
    error_unsupported,
    is_nfs_filesystem_type,
    is_read_only_error,
};
/// What:
/// `use std::io;` imports the standard error type the rules inspect.
/// Why:
/// The controls build errors with the exact operating-system numbers Cargo checks.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Node errors carry a string code.
/// ```
use std::io;

#[test]
fn an_unsupported_lock_error_is_ignored_as_cargo_ignores_it() {
    for code in [libc::ENOTSUP, libc::EOPNOTSUPP, libc::ENOSYS] {
        let error = io::Error::from_raw_os_error(code);
        assert!(error_unsupported(&error), "{code}");
    }
    assert!(error_unsupported(&io::Error::from(
        io::ErrorKind::Unsupported
    )));
    assert!(!error_unsupported(&io::Error::from_raw_os_error(libc::EIO)));
}

#[test]
fn a_read_only_or_permission_denied_lock_error_is_not_reported() {
    assert!(is_read_only_error(&io::Error::from(
        io::ErrorKind::PermissionDenied
    )));
    assert!(is_read_only_error(&io::Error::from_raw_os_error(
        libc::EROFS
    )));
    assert!(!is_read_only_error(&io::Error::from_raw_os_error(
        libc::EIO
    )));
}

#[test]
fn the_nfs_filesystem_type_is_recognized_and_another_is_not() {
    let nfs: u64 = u64::try_from(rustix::fs::NFS_SUPER_MAGIC).expect("NFS magic fits u64");
    assert!(is_nfs_filesystem_type(nfs));
    assert!(!is_nfs_filesystem_type(0));
}
