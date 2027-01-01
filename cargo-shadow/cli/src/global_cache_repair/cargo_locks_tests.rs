//! What:
//! The unit tests of the Cargo lock opening and error rules.
//! Why:
//! Unsupported locking,
//! an NFS mount and a read-only Cargo home each let the check continue without a lock,
//! and a control for each call site keeps that behavior from being dropped silently.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // cargo-locks.unit.test.ts
//! describe('Cargo lock error rules', () => { ... });
//! ```

/// What:
/// `use super::{CargoLocks, LockRefusal, LockSkip, error_unsupported, is_nfs_filesystem_type,\n/// is_read_only_error, open_lock_file, take_cargo_lock_with};` imports the lock code and predicates under test.
/// Why:
/// The injected call sites let a control simulate NFS,
/// unsupported locking and read-only errors without a mount or a fault-injection library.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import * as locks from './cargo-locks.ts';
/// ```
use super::{
    CargoLocks,
    LockRefusal,
    LockSkip,
    error_unsupported,
    is_nfs_filesystem_type,
    is_read_only_error,
    open_lock_file,
    take_cargo_lock_with,
};
/// What:
/// `use crate::global_cache_repair::PACKAGE_CACHE_LOCK_FILE_NAME;` imports Cargo's lock file name.
/// Why:
/// The FIFO control puts a named pipe at that exact name.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { PACKAGE_CACHE_LOCK_FILE_NAME } from './constants.ts';
/// ```
use crate::global_cache_repair::PACKAGE_CACHE_LOCK_FILE_NAME;
/// What:
/// `use crate::lean_test_support::{make_pipe, within};` imports the FIFO maker and bounded-call helper.
/// Why:
/// A named pipe at the lock file must be refused without waiting.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { makePipe, within } from './lean-test-support.ts';
/// ```
use crate::lean_test_support::{
    make_pipe,
    within,
};
/// What:
/// `use crate::test_scratch::scratch;` imports one empty scratch folder removed when the test ends.
/// Why:
/// No lock control may write in the real Cargo home or the system temporary directory.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { scratch } from './test-scratch.ts';
/// ```
use crate::test_scratch::scratch;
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

#[test]
fn an_nfs_mount_skips_the_lock_call_site() {
    let root = scratch();
    let outcome = take_cargo_lock_with(
        root.path(),
        open_lock_file,
        |_| {
            return true;
        },
        |_| {
            return Ok(());
        },
    );
    assert!(
        matches!(
            outcome,
            Ok(CargoLocks::Skipped(LockSkip::NetworkFileSystem))
        ),
        "the NFS branch did not skip the lock"
    );
}

#[test]
fn an_open_error_that_cargo_ignores_skips_the_lock_call_site() {
    for (code, expected) in [
        (libc::ENOTSUP, LockSkip::Unsupported),
        (libc::EACCES, LockSkip::ReadOnly),
    ] {
        let root = scratch();
        let outcome = take_cargo_lock_with(
            root.path(),
            |_| {
                return Err(io::Error::from_raw_os_error(code));
            },
            |_| {
                return false;
            },
            |_| {
                return Ok(());
            },
        );
        match outcome {
            Ok(CargoLocks::Skipped(skip)) => {
                assert_eq!(
                    std::mem::discriminant(&skip),
                    std::mem::discriminant(&expected),
                    "{code}"
                );
            }
            _ => panic!("an ignored open error {code} did not skip the lock"),
        }
    }
}

#[test]
fn a_flock_error_that_cargo_ignores_skips_the_lock_call_site() {
    for (code, expected) in [
        (libc::EOPNOTSUPP, LockSkip::Unsupported),
        (libc::EROFS, LockSkip::ReadOnly),
    ] {
        let root = scratch();
        let outcome = take_cargo_lock_with(
            root.path(),
            open_lock_file,
            |_| {
                return false;
            },
            |_| {
                return Err(io::Error::from_raw_os_error(code));
            },
        );
        match outcome {
            Ok(CargoLocks::Skipped(skip)) => {
                assert_eq!(
                    std::mem::discriminant(&skip),
                    std::mem::discriminant(&expected),
                    "{code}"
                );
            }
            _ => panic!("an ignored flock error {code} did not skip the lock"),
        }
    }
}

#[test]
fn other_open_and_lock_errors_are_reported_and_a_held_lock_is_silent() {
    let root = scratch();
    let open_failed = take_cargo_lock_with(
        root.path(),
        |_| {
            return Err(io::Error::from_raw_os_error(libc::EIO));
        },
        |_| {
            return false;
        },
        |_| {
            return Ok(());
        },
    );
    assert!(matches!(open_failed, Err(LockRefusal::Failed { .. })));

    let locked = take_cargo_lock_with(
        root.path(),
        open_lock_file,
        |_| {
            return false;
        },
        |_| {
            return Err(io::Error::from_raw_os_error(libc::EWOULDBLOCK));
        },
    );
    assert!(matches!(locked, Err(LockRefusal::Held)));

    let lock_failed = take_cargo_lock_with(
        root.path(),
        open_lock_file,
        |_| {
            return false;
        },
        |_| {
            return Err(io::Error::from_raw_os_error(libc::EIO));
        },
    );
    assert!(matches!(lock_failed, Err(LockRefusal::Failed { .. })));
}

#[test]
fn a_named_pipe_at_the_lock_file_is_refused_without_waiting() {
    let root = scratch();
    let lock_path = root.path().join(PACKAGE_CACHE_LOCK_FILE_NAME);
    make_pipe(&lock_path);
    let home = root.path().to_path_buf();
    let outcome = within(move || {
        return take_cargo_lock_with(
            &home,
            open_lock_file,
            |_| {
                return false;
            },
            |_| {
                return Ok(());
            },
        );
    });
    match outcome {
        Err(LockRefusal::Failed {
            reason,
            ..
        }) => {
            assert!(reason.contains("not a regular file"), "{reason}");
        }
        _ => panic!("a named pipe at the lock file was not refused"),
    }
}
