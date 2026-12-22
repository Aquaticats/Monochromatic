//! A machine-wide lock around firewall mutations.
//!
//! # The race this closes
//!
//! Two processes can reconcile at once:
//! the service on its timer or a filesystem
//! event,
//! and the CLI running `watch add` or `watch sync`.
//! Both read the current
//! rule list,
//! both compute a plan,
//! and both then apply it — so an executable with
//! no rule yet gets **two** rules,
//! with different ids,
//! because each plan was
//! computed before the other's writes landed.
//!
//! Duplicate rules are not merely untidy here.
//! `remove_by_name` addresses rules
//! by display name,
//! and the two duplicates have *different* names (the id differs),
//! so neither is reachable by removing the other.
//! The second becomes an orphan
//! that only `wfwc rule prune` will clean up.
//!
//! A named mutex is the right primitive rather than a lock file:
//! the OS releases
//! it when the holding process dies,
//! so a crashed sweep cannot wedge the service
//! forever the way a stale lock file would.

use std::marker::PhantomData;

use crate::error::{
    Result,
    WfwcError,
};

/// The `Global\` namespace makes this visible across sessions,
/// which matters because the service runs in session 0 and the CLI in the user's session — a
/// session-local mutex would not be seen by both.
const MUTEX_NAME: &str = r"Global\wfwc-reconcile";

/// Held for as long as a mutation is in progress.
///
/// `!Send` via `PhantomData`:
/// a Windows mutex is owned by the *thread* that
/// acquired it,
/// and `ReleaseMutex` from a different thread fails,
/// silently leaving it held until the process exits.
#[cfg(windows)]
pub struct ReconcileLock {
    handle: windows::Win32::Foundation::HANDLE,
    _not_send: PhantomData<*const ()>,
}

#[cfg(windows)]
impl ReconcileLock {
    /// Take the lock,
    /// waiting up to `timeout_ms`.
    ///
    /// Failing to acquire is not an error the caller should paper over:
    /// it means another wfwc process is mid-mutation,
    /// and proceeding anyway is exactly the
    /// race this exists to prevent.
    pub fn acquire(timeout_ms: u32) -> Result<Self> {
        use windows::Win32::Foundation::{
            WAIT_ABANDONED,
            WAIT_OBJECT_0,
        };
        use windows::Win32::System::Threading::{
            CreateMutexW,
            WaitForSingleObject,
        };
        use windows::core::HSTRING;

        let name = HSTRING::from(MUTEX_NAME);

        // SAFETY: `name` outlives the call. Passing FALSE for bInitialOwner means
        // we must wait for it below rather than assuming ownership.
        let handle = unsafe { CreateMutexW(None, false, &name) }.map_err(|e| {
            return WfwcError::Invalid(format!("cannot create the reconcile lock: {e}"));
        })?;

        // SAFETY: `handle` is valid until CloseHandle in Drop.
        let wait = unsafe { WaitForSingleObject(handle, timeout_ms) };

        if wait == WAIT_OBJECT_0 {
            return Ok(Self {
                handle,
                _not_send: PhantomData,
            });
        }

        // WAIT_ABANDONED means the previous owner died while holding it. The lock
        // is ours, and the state it protected — the firewall — is self-describing,
        // so the next reconcile converges regardless of how far the dead process
        // got. Taking it is correct; ignoring the distinction would not be.
        if wait == WAIT_ABANDONED {
            return Ok(Self {
                handle,
                _not_send: PhantomData,
            });
        }

        // SAFETY: closing a handle we own and are about to discard.
        unsafe {
            let _ = windows::Win32::Foundation::CloseHandle(handle);
        }

        return Err(WfwcError::Invalid(format!(
            "another wfwc process is applying changes (waited {timeout_ms}ms)\n\
             hint: the service reconciles on a timer; try again in a moment"
        )));
    }
}

#[cfg(windows)]
impl Drop for ReconcileLock {
    fn drop(&mut self) {
        // SAFETY: released on the same thread that acquired it, which the !Send
        // marker guarantees. Errors are ignored: the OS releases the mutex when
        // the process exits regardless.
        unsafe {
            let _ = windows::Win32::System::Threading::ReleaseMutex(self.handle);
            let _ = windows::Win32::Foundation::CloseHandle(self.handle);
        }
    }
}

/// Non-Windows builds have no firewall to race over;
/// the lock is a no-op so the
/// pure logic still compiles and tests on any host.
#[cfg(not(windows))]
pub struct ReconcileLock {
    _not_send: PhantomData<*const ()>,
}

#[cfg(not(windows))]
impl ReconcileLock {
    pub fn acquire(_timeout_ms: u32) -> Result<Self> {
        Ok(Self {
            _not_send: PhantomData,
        })
    }
}

/// A sensible wait for a CLI command:
/// long enough to outlast a service sweep of
/// a large tree,
/// short enough that a wedged process is reported rather than hung
/// behind forever.
pub const DEFAULT_TIMEOUT_MS: u32 = 30_000;
