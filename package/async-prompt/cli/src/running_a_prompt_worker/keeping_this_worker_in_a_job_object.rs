//! What:
//! Makes the Windows job object that ends every process in it when its last handle closes,
//! assigns this worker to it before any child starts,
//! and holds the handle for the worker's whole life.
//! Why:
//! On Windows a worker,
//! its children and its grandchildren must all end when the worker exits or is killed,
//! as the design requires,
//! and the worker itself owns that job object.

/// Import the Win32 handle type the job object calls use.
/// What:
/// `HANDLE` is a Win32 kernel object handle represented as a raw pointer;
/// its siblings are `HMODULE` for modules and `HDC` for device contexts.
/// Why:
/// `CreateJobObjectW` returns this handle and the close,
/// set and assign calls take it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // A native handle is an opaque pointer-like value.
/// type HANDLE = unknown;
/// ```
use windows::Win32::Foundation::{
    CloseHandle,
    HANDLE,
};

/// Import the job object calls and limit flags.
/// What:
/// `CreateJobObjectW` creates an unnamed job object,
/// `SetInformationJobObject` applies its extended limits,
/// `AssignProcessToJobObject` puts a process into it,
/// `JOBOBJECT_EXTENDED_LIMIT_INFORMATION` carries the limit flags,
/// `JobObjectExtendedLimitInformation` selects that record,
/// and `JOB_OBJECT_LIMIT_KILL_ON_JOB_CLOSE` ends every process when the job's last handle closes.
/// Why:
/// Those are the exact Win32 calls that make one worker and all its descendants end together.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // No Node equivalent; a native addon would call the same Win32 functions.
/// ```
use windows::Win32::System::JobObjects::{
    AssignProcessToJobObject,
    CreateJobObjectW,
    JOB_OBJECT_LIMIT_KILL_ON_JOB_CLOSE,
    JOBOBJECT_EXTENDED_LIMIT_INFORMATION,
    JobObjectExtendedLimitInformation,
    SetInformationJobObject,
};

/// Import the call that names this process's own handle.
/// What:
/// `GetCurrentProcess` returns a pseudo-handle naming the calling process itself.
/// Why:
/// The worker assigns itself to its job object before it starts any child.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // No Node equivalent; the current process handle names the running process.
/// ```
use windows::Win32::System::Threading::GetCurrentProcess;

/// Import the nullable wide string pointer.
/// What:
/// `PCWSTR::null()` is the empty wide-string pointer for an unnamed kernel object.
/// Why:
/// `CreateJobObjectW` takes a job name,
/// and an unnamed job cannot collide with another prompt's job.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // null means an unnamed job object.
/// const name = null;
/// ```
use windows::core::PCWSTR;

/// What:
/// One worker's job object whose handle is held until the worker process ends.
/// Why:
/// The operating system closes the last handle when the worker process exits,
/// and that close ends every process still in the job,
/// so an ordinary exit and a kill both clean up.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// class WorkerJobObject {
///   private handle: HANDLE;
///   // the process exit closes the handle
/// }
/// ```
pub struct WorkerJobObject {
    /// The open job object handle;
    /// the worker process exit closes it and triggers the kill-on-close limit.
    _handle: HANDLE,
}

/// What:
/// Creates one job object that kills its processes on close and assigns this worker to it.
/// `Result<WorkerJobObject, String>` is the held guard or a message naming the failed Win32 step.
/// Why:
/// The worker calls this before starting any child so every child and grandchild is born inside the job.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function holdThisWorkerAndItsDescendantsInAJobObject(): WorkerJobObject | Error {
///   const job = CreateJobObjectW(null, null);
///   SetInformationJobObject(job, JobObjectExtendedLimitInformation, { LimitFlags: KILL_ON_JOB_CLOSE });
///   AssignProcessToJobObject(job, GetCurrentProcess());
///   return new WorkerJobObject(job);
/// }
/// ```
pub fn hold_this_worker_and_its_descendants_in_a_job_object() -> Result<WorkerJobObject, String> {
    // What:
    // `CreateJobObjectW(None, PCWSTR::null())` asks the operating system for one unnamed job object.
    // The `unsafe` is required because the Win32 call takes and returns raw handles.
    // Why:
    // Every child the worker starts must inherit this job object so closing it reaches them all.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const job = CreateJobObjectW(null, null);
    // ```
    let job_handle: HANDLE = unsafe { CreateJobObjectW(None, PCWSTR::null()) }
        .map_err(|error| return format!("cannot create the worker's job object: {error}"))?;
    // What:
    // `limits` is the extended-limit record whose basic limit flags select `KILL_ON_JOB_CLOSE`.
    // Why:
    // The flag makes the job end every remaining process when its last handle closes.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // let limits = new JOBOBJECT_EXTENDED_LIMIT_INFORMATION();
    // ```
    let mut limits: JOBOBJECT_EXTENDED_LIMIT_INFORMATION =
        JOBOBJECT_EXTENDED_LIMIT_INFORMATION::default();
    // `LimitFlags` is the field `SetInformationJobObject` reads for the kill-on-close choice.
    limits.BasicLimitInformation.LimitFlags = JOB_OBJECT_LIMIT_KILL_ON_JOB_CLOSE;
    // What:
    // `SetInformationJobObject` applies `limits` to the job and returns a Win32 result.
    // `&limits` lends the record, and `.cast()` turns its pointer into the untyped pointer the call takes.
    // Why:
    // Without this call the job object would keep processes alive after its handle closed.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const setResult = SetInformationJobObject(job, JobObjectExtendedLimitInformation, limits);
    // ```
    let set_result = unsafe {
        SetInformationJobObject(
            job_handle,
            JobObjectExtendedLimitInformation,
            (&limits as *const JOBOBJECT_EXTENDED_LIMIT_INFORMATION).cast::<core::ffi::c_void>(),
            core::mem::size_of::<JOBOBJECT_EXTENDED_LIMIT_INFORMATION>() as u32,
        )
    };
    // `match` closes the job handle before returning when the limit could not be set.
    if let Err(error) = set_result {
        // `CloseHandle` releases the job handle on this failure path so no kernel object leaks.
        let _closed: windows::core::Result<()> = unsafe { CloseHandle(job_handle) };
        return Err(format!(
            "cannot set the worker's job object to end its processes on close: {error}"
        ));
    }
    // What:
    // `AssignProcessToJobObject(job_handle, GetCurrentProcess())` puts this worker into the job.
    // Why:
    // Every child the worker starts after this inherits the job and ends when its last handle closes.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const assigned = AssignProcessToJobObject(job, GetCurrentProcess());
    // ```
    let assign_result: windows::core::Result<()> =
        unsafe { AssignProcessToJobObject(job_handle, GetCurrentProcess()) };
    // `match` closes the job handle before returning when the worker could not be assigned.
    if let Err(error) = assign_result {
        // `CloseHandle` releases the job handle on this failure path so no kernel object leaks.
        let _closed: windows::core::Result<()> = unsafe { CloseHandle(job_handle) };
        return Err(format!(
            "cannot assign the worker to its job object: {error}"
        ));
    }
    // What:
    // `Ok(WorkerJobObject { _handle: job_handle })` hands back the guard that holds the handle open.
    // Why:
    // Keeping the handle open for the worker's whole life makes the close happen when the worker process ends.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return new WorkerJobObject(job);
    // ```
    return Ok(WorkerJobObject {
        _handle: job_handle,
    });
}

/// What:
/// Closes the job object handle now,
/// ending the worker and every process still in its job.
/// `Result<(), String>` is success or a message naming the Win32 failure;
/// its sibling `()` could not say why closing failed.
/// Why:
/// When the worker's standard input reaches end of file the worker removes its folder and closes this handle,
/// so the kill-on-close limit ends Git's children and a tool's children together with the worker.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function endEveryProcessInTheJob(job: WorkerJobObject): void | Error {
///   try { CloseHandle(job.handle); } catch (error) { throw error; }
/// }
/// ```
impl WorkerJobObject {
    /// What:
    /// Closes the held job object handle once and reports a Win32 failure.
    /// Why:
    /// The kill-on-close limit ends every process in the job when this last handle closes.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// job.close();
    /// ```
    pub fn end_every_process_in_the_job(self) -> Result<(), String> {
        // What:
        // `CloseHandle(self._handle)` releases the job handle and triggers the kill-on-close limit.
        // The `unsafe` is required because the call takes a raw Win32 handle.
        // Why:
        // Closing the last handle is how Windows ends the worker and every descendant inside its job.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // CloseHandle(this.handle);
        // ```
        let close_result: windows::core::Result<()> = unsafe { CloseHandle(self._handle) };
        // What:
        // `match close_result` returns success or an owned failure message.
        // Why:
        // A failure to close leaves the job ending only at process exit and is reported plainly.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // if (closeResult.error) throw new Error(closeResult.error.message);
        // return;
        // ```
        match close_result {
            // `Ok(())` means the handle closed and the kill-on-close limit was applied.
            Ok(()) => return Ok(()),
            // `Err(error)` names why the handle could not be closed.
            Err(error) => {
                return Err(format!("cannot close the worker's job object: {error}"));
            }
        }
    }
}
