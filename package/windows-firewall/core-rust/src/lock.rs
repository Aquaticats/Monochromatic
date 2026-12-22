//! A machine-wide lock around firewall mutations.
//!
//! # The race this closes
//!
//! Two processes can reconcile at once:
//! the service on its timer or a filesystem event,
//! and the CLI running `wfwc allow`,
//! `wfwc block` or `wfwc sync`.
//! Both read the current rule list,
//! both compute a plan,
//! and both then apply it — so an executable with no rule yet gets **two** rules,
//! with different ids,
//! because each plan was computed before the other's writes landed.
//!
//! Duplicate rules are not merely untidy here.
//! `remove_by_name` addresses rules by display name,
//! and the two duplicates have *different* names (the id differs),
//! so neither is reachable by removing the other.
//! The second becomes an orphan
//! that only `wfwc remove` will clean up.
//!
//! A named mutex is the right primitive rather than a lock file:
//! the OS releases it when the holding process dies,
//! so a crashed sweep cannot wedge the service forever the way a stale lock file would.

/// What:
///     `use std::marker::PhantomData;` imports `PhantomData` from Rust's standard marker-type module (`PhantomData`,
///     `Copy`,
///     `Send`).
/// Why:
///     This file needs `PhantomData` for its job:
///     A machine-wide lock around firewall mutations.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // TypeScript's type system has no zero-sized marker type.
/// ```
use std::marker::PhantomData;

/// What:
///     `use crate::error::{ Result, WfwcError, };` imports `Result`,
///     `WfwcError` from the sibling module `crate::error` inside this crate.
/// Why:
///     This file needs `Result`,
///     `WfwcError` for its job:
///     A machine-wide lock around firewall mutations.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { Result, WfwcError } from './error';
/// ```
use crate::error::{
    Result,
    WfwcError,
};

/// The `Global\` namespace makes this visible across sessions,
/// which matters because the service runs in session 0 and the CLI in the user's session — a
/// session-local mutex would not be seen by both.
/// Name of the lock,
/// shared by every wfwc process on the computer.
const MUTEX_NAME: &str = r"Global\wfwc-reconcile";
/// Who may use the lock:
/// the service's account and administrators,
/// fully.
const MUTEX_SDDL: &str = "D:(A;;GA;;;SY)(A;;GA;;;BA)";

/// Held for as long as a mutation is in progress.
///
/// `!Send` via `PhantomData`:
/// a Windows mutex is owned by the *thread* that acquired it,
/// and `ReleaseMutex` from a different thread fails,
/// silently leaving it held until the process exits.
#[cfg(windows)]
pub struct ReconcileLock {
    /// What:
    ///     `handle: windows::Win32::Foundation::HANDLE` holds handle as a `windows::Win32::Foundation::HANDLE` value.
    /// Why:
    ///     It records handle for `ReconcileLock`;
    ///     `windows::Win32::Foundation::HANDLE` is used because it carries the `windows::Win32::Foundation::HANDLE` data this code needs.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// windows::Win32::Foundation::HANDLE
    /// ```
    handle: windows::Win32::Foundation::HANDLE,
    /// What:
    ///     `_not_send: PhantomData<*const ()>` holds not send as a zero-sized `PhantomData<*const ()>` marker that tells the compiler to treat this type as if it held `*const ()` (its sibling is no marker at all).
    /// Why:
    ///     It records not send for `ReconcileLock`;
    ///     `PhantomData<*const ()>` is used because the marker opts the struct out of `Send` and `Sync` without storing an actual pointer.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// undefined
    /// ```
    _not_send: PhantomData<*const ()>,
}

/// What:
///     `impl ReconcileLock` adds the inherent methods and constants of `ReconcileLock`.
/// Why:
///     It gives `ReconcileLock` the operations it needs for its job in this file:
///     A machine-wide lock around firewall mutations.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Methods on `ReconcileLock`
/// ```
#[cfg(windows)]
impl ReconcileLock {
    /// Take the lock,
    /// waiting up to `timeout_ms`.
    ///
    /// Failing to acquire is not an error the caller should paper over:
    /// it means another wfwc process is mid-mutation,
    /// and proceeding anyway is exactly the race this exists to prevent.
    pub fn acquire(timeout_ms: u32) -> Result<Self> {
        /// What:
        ///     `use windows::core::HSTRING;` imports `HSTRING` from Microsoft's official `windows` crate binding for `windows::core::HSTRING`,
        ///     the same Win32 API the firewall itself uses.
        /// Why:
        ///     This file needs `HSTRING` for its job:
        ///     A machine-wide lock around firewall mutations.
        ///
        /// In TS you'd write (pseudocode):
        /// ```ts
        /// // No built-in Node module; native FFI bindings to the same Win32 functions.
        /// ```
        /// The calls that free the converted permission list.
        use windows::Win32::Foundation::{
            HLOCAL,
            LocalFree,
        };
        /// What:
        ///     `use windows::Win32::Foundation::{ WAIT_ABANDONED, WAIT_OBJECT_0, };` imports `WAIT_ABANDONED`,
        ///     `WAIT_OBJECT_0` from Microsoft's official `windows` crate binding for `windows::Win32::Foundation`,
        ///     the same Win32 API the firewall itself uses.
        /// Why:
        ///     This file needs `WAIT_ABANDONED`,
        ///     `WAIT_OBJECT_0` for its job:
        ///     A machine-wide lock around firewall mutations.
        ///
        /// In TS you'd write (pseudocode):
        /// ```ts
        /// // No built-in Node module; native FFI bindings to the same Win32 functions.
        /// ```
        use windows::Win32::Foundation::{
            WAIT_ABANDONED,
            WAIT_OBJECT_0,
        };
        /// Turns the permission text into the structure Windows reads.
        use windows::Win32::Security::Authorization::{
            ConvertStringSecurityDescriptorToSecurityDescriptorW,
            SDDL_REVISION_1,
        };
        /// The structures that carry permissions to the new lock.
        use windows::Win32::Security::{
            PSECURITY_DESCRIPTOR,
            SECURITY_ATTRIBUTES,
        };
        /// What:
        ///     `use windows::Win32::System::Threading::{ CreateMutexW, WaitForSingleObject, };` imports `CreateMutexW`,
        ///     `WaitForSingleObject` from Microsoft's official `windows` crate binding for `windows::Win32::System::Threading`,
        ///     the same Win32 API the firewall itself uses.
        /// Why:
        ///     This file needs `CreateMutexW`,
        ///     `WaitForSingleObject` for its job:
        ///     A machine-wide lock around firewall mutations.
        ///
        /// In TS you'd write (pseudocode):
        /// ```ts
        /// // No built-in Node module; native FFI bindings to the same Win32 functions.
        /// ```
        use windows::Win32::System::Threading::{
            CreateMutexW,
            WaitForSingleObject,
        };
        /// Text types the Windows calls take.
        use windows::core::{
            HSTRING,
            PCWSTR,
        };

        let name = HSTRING::from(MUTEX_NAME);

        // SAFETY: `name` outlives the call. Passing FALSE for bInitialOwner means
        // we must wait for it below rather than assuming ownership.
        // The service runs as SYSTEM and often creates this first. Without an explicit permission list,
        // administrators would get "access is denied" whenever the service holds the lock.
        let sddl = HSTRING::from(MUTEX_SDDL);
        let mut descriptor = PSECURITY_DESCRIPTOR::default();
        // SAFETY: the text is null terminated; `descriptor` receives memory freed below.
        unsafe {
            ConvertStringSecurityDescriptorToSecurityDescriptorW(
                PCWSTR(sddl.as_ptr()),
                SDDL_REVISION_1,
                &mut descriptor,
                None,
            )
        }
        .map_err(|e| {
            return WfwcError::Invalid(format!("cannot describe the lock's permissions: {e}"));
        })?;
        let attributes = SECURITY_ATTRIBUTES {
            nLength: std::mem::size_of::<SECURITY_ATTRIBUTES>() as u32,
            lpSecurityDescriptor: descriptor.0,
            bInheritHandle: false.into(),
        };
        // SAFETY: `attributes` and the name outlive the call.
        let created = unsafe { CreateMutexW(Some(&attributes), false, &name) };
        // SAFETY: frees what the conversion allocated; the mutex keeps its own copy.
        let _freed = unsafe { LocalFree(Some(HLOCAL(descriptor.0))) };
        let handle = created.map_err(|e| {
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

/// What:
///     `impl Drop for ReconcileLock` provides the `Drop` behavior for `ReconcileLock`.
/// Why:
///     It releases the resources `ReconcileLock` holds when a value of that type goes out of scope.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// class ReconcileLock implements Drop { /* methods */ }
/// ```
#[cfg(windows)]
impl Drop for ReconcileLock {
    /// What:
    ///     `fn drop(&mut self)` computes `drop` as part of this file.
    /// Why:
    ///     This file needs `drop` to drop as part of its job:
    ///     A machine-wide lock around firewall mutations.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// function drop(this): void;
    /// ```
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

/// A sensible wait for a CLI command:
/// long enough to outlast a service sweep of a large tree,
/// short enough that a wedged process is reported rather than hung behind forever.
pub const DEFAULT_TIMEOUT_MS: u32 = 30_000;
