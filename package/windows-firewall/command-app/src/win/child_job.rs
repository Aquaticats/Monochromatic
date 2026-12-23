//! What:
//!     A job object that ends the raised part's child program when the raised part dies.
//! Why:
//!     A killed raised part must not leave a second takeover running while the next wfwc takes it up.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! export class ChildJob { static create(): ChildJob | undefined; assign(child: ChildProcess): void }
//! ```

/// What:
///     `std::ffi::c_void` is the untyped pointer type `SetInformationJobObject` takes.
/// Why:
///     The job information structure crosses the call as one opaque buffer pointer.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Native pointer type.
/// ```
use std::ffi::c_void;
/// What:
///     `std::os::windows::io::AsRawHandle` reads a child process's Win32 handle.
/// Why:
///     `AssignProcessToJobObject` takes that handle to put the child in the job.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Native handle helper.
/// ```
use std::os::windows::io::AsRawHandle;
/// What:
///     `std::process::Child` is the spawned service program process.
/// Why:
///     The job is assigned the process immediately after spawning it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { ChildProcess } from 'node:child_process';
/// ```
use std::process::Child;

/// What:
///     `windows::Win32::Foundation::{ CloseHandle, HANDLE }` own the job handle and close it when dropped.
/// Why:
///     Closing the last job handle is what ends every process in the job.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Native FFI binding to Win32 Win32 Foundation.
/// ```
use windows::Win32::Foundation::{
    CloseHandle,
    HANDLE,
};
/// What:
///     `windows::Win32::System::JobObjects::{ AssignProcessToJobObject, CreateJobObjectW, JOB_OBJECT_LIMIT_KILL_ON_JOB_CLOSE, JOBOBJECT_EXTENDED_LIMIT_INFORMATION, JobObjectExtendedLimitInformation, SetInformationJobObject }`
///     create the kill-on-close job and put the child in it.
/// Why:
///     The raised part can then die at any instant without leaving its child behind.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Native FFI binding to Win32 Win32 System JobObjects.
/// ```
use windows::Win32::System::JobObjects::{
    AssignProcessToJobObject,
    CreateJobObjectW,
    JOB_OBJECT_LIMIT_KILL_ON_JOB_CLOSE,
    JOBOBJECT_EXTENDED_LIMIT_INFORMATION,
    JobObjectExtendedLimitInformation,
    SetInformationJobObject,
};
/// What:
///     `windows::core::PCWSTR` lends a null name to `CreateJobObjectW`.
/// Why:
///     An unnamed job needs no sharing across processes.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Native FFI binding to Win32 core.
/// ```
use windows::core::PCWSTR;

/// What:
///     `ChildJob` owns one Win32 job whose closing kills every process inside it.
///     Its sibling is `Child::kill`,
///     which only kills when the parent is still alive to call it.
/// Why:
///     A raised part killed in the middle closes the job handle as Windows cleans up the process.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// class ChildJob { handle: number; assign(child: ChildProcess): boolean }
/// ```
pub struct ChildJob {
    /// The owned job handle whose close kills its processes.
    handle: HANDLE,
}

/// What:
///     `ChildJob::create` builds a kill-on-close job best effort.
/// Why:
///     Some sandboxes refuse job objects,
///     and the takeover record still lets the next wfwc take up what was left.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// static create(): ChildJob | undefined { try { ... } catch { return undefined; } }
/// ```
impl ChildJob {
    /// What:
    ///     `create` makes one unnamed job with the kill-on-close limit set.
    /// Why:
    ///     The limit makes Windows end the child if the raised part vanishes.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// static create(): ChildJob | undefined
    /// ```
    pub fn create() -> Option<Self> {
        // SAFETY: a null name creates an unnamed job and the handle is owned on success.
        let handle: HANDLE = match unsafe { CreateJobObjectW(None, PCWSTR::null()) } {
            Ok(value) => value,
            Err(_) => return None,
        };
        // `JOBOBJECT_EXTENDED_LIMIT_INFORMATION::default()` starts with no limits set.
        let mut info: JOBOBJECT_EXTENDED_LIMIT_INFORMATION =
            JOBOBJECT_EXTENDED_LIMIT_INFORMATION::default();
        info.BasicLimitInformation.LimitFlags = JOB_OBJECT_LIMIT_KILL_ON_JOB_CLOSE;
        // SAFETY: the info value lives through the call and the job handle is valid.
        let set = unsafe {
            SetInformationJobObject(
                handle,
                JobObjectExtendedLimitInformation,
                &raw const info as *const c_void,
                std::mem::size_of::<JOBOBJECT_EXTENDED_LIMIT_INFORMATION>() as u32,
            )
        };
        if set.is_err() {
            // SAFETY: the job handle is owned here and closed once on this error path.
            let _ = unsafe { CloseHandle(handle) };
            return None;
        }
        // `Some(Self { handle })` owns the configured job handle.
        return Some(Self {
            handle,
        });
    }

    /// What:
    ///     `assign` puts one spawned child process into this job.
    /// Why:
    ///     Any process in the job dies when the raised part's job handle closes.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// assign(child: ChildProcess): boolean {
    ///   return assignProcessToJobObject(this.handle, child.pidHandle) === 0;
    /// }
    /// ```
    pub fn assign(
        &self,
        child: &Child,
    ) -> bool {
        // `.as_raw_handle()` borrows the child's process handle without taking ownership.
        let process: HANDLE = HANDLE(child.as_raw_handle() as *mut c_void);
        // SAFETY: both handles are valid for the duration of the call.
        return unsafe { AssignProcessToJobObject(self.handle, process) }.is_ok();
    }
}

/// What:
///     `Drop for ChildJob` closes the job handle.
/// Why:
///     Closing the last handle ends every process still in the job.
impl Drop for ChildJob {
    /// What:
    ///     `drop` closes this job's handle once.
    /// Why:
    ///     A finished or abandoned takeover leaves no child program running.
    fn drop(&mut self) {
        // SAFETY: the job handle is owned by this value and closed once.
        let _ = unsafe { CloseHandle(self.handle) };
    }
}
