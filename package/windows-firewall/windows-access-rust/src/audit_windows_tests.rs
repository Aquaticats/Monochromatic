//! Controls for reading and changing whether refused connections are recorded.

/// What:
///     `use super::*;` pulls every name of `audit_windows.rs` into this test module,
///     including the functions `refused_connections_recorded` and `set_refused_connections_recorded`,
///     and any private helper.
/// Why:
///     The control below reads and switches the real Filtering Platform audit policy through them.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import * as auditWindows from './audit_windows.ts';
/// ```
use super::*;

/// The system tests serialise their audit changes through this lock.
fn system_lock() -> std::sync::MutexGuard<'static, ()> {
    // What:     `crate::SYSTEM_TEST_LOCK` is the crate's shared mutex;
    //           `.lock()` blocks until no other test holds it and returns a guard,
    //           and `.unwrap_or_else(|poisoned| return poisoned.into_inner())` recovers the guard
    //           if an earlier test panicked while holding it.
    // Why:      Two tests toggling the system audit setting at once would see each other's change.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const guard = systemTestLock.lock();
    // ```
    return crate::SYSTEM_TEST_LOCK
        .lock()
        .unwrap_or_else(|poisoned| return poisoned.into_inner());
}

/// Restores the original recording state when the test ends or panics.
struct AuditRestore {
    /// Whether refusals were recorded before the test changed the policy.
    original: bool,
}

impl Drop for AuditRestore {
    fn drop(&mut self) {
        // The test ends after its assertions; a restore failure cannot be
        // returned from Drop, so the result is held and ignored.
        // `self.original` copies the stored `bool` out of the guard.
        let _result = set_refused_connections_recorded(self.original);
    }
}

/// Setting the flag off and on is visible in the next read,
/// and restoring works.
#[test]
fn recorded_flag_can_be_switched_and_read_back() {
    // `_guard` keeps the lock held until the end of the test;
    // the leading `_` marks it as unused but still bound.
    let _guard = system_lock();
    // `.expect("...")` unwraps each `Result`, panicking with the message on failure.
    let original = refused_connections_recorded().expect("reading the original audit flag");
    // `AuditRestore { original }` moves the read value into the drop guard,
    // so the original state returns when this test ends or panics.
    let _restore = AuditRestore {
        original,
    };
    // `false` switches recording off, `true` switches it on,
    // and each `.expect(...)` requires the write to succeed.
    set_refused_connections_recorded(false).expect("switching refusal recording off");
    assert!(!refused_connections_recorded().expect("reading the off flag"));
    set_refused_connections_recorded(true).expect("switching refusal recording on");
    assert!(refused_connections_recorded().expect("reading the on flag"));
}
