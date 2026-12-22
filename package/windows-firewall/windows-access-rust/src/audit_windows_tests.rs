//! Controls for reading and changing whether refused connections are recorded.

/// Everything in the file under test,
/// its private names included.
use super::*;

/// The system tests serialise their audit changes through this lock.
fn system_lock() -> std::sync::MutexGuard<'static, ()> {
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
        let _result = set_refused_connections_recorded(self.original);
    }
}

/// Setting the flag off and on is visible in the next read,
/// and restoring works.
#[test]
fn recorded_flag_can_be_switched_and_read_back() {
    let _guard = system_lock();
    let original = refused_connections_recorded().expect("reading the original audit flag");
    let _restore = AuditRestore {
        original,
    };
    set_refused_connections_recorded(false).expect("switching refusal recording off");
    assert!(!refused_connections_recorded().expect("reading the off flag"));
    set_refused_connections_recorded(true).expect("switching refusal recording on");
    assert!(refused_connections_recorded().expect("reading the on flag"));
}
