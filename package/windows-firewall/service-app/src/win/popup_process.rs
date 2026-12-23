//! What:
//!     Starting the pop-up window for one question,
//!     exchanging the one JSON question and answer line over pipes,
//!     and returning the worker's result to the runtime thread.
//! Why:
//!     The window runs as the system account in the person's session and the service keeps only its handle.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! function startPopupWindow(request: StartPopupRequest, sender: Sender): ActivePopup // throws Error
//! ```

/// What:
///     `std::fs::File` wraps the pipe handles so reads and writes use standard I/O.
/// Why:
///     The worker writes one question line and reads one bounded answer line.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import fs from 'node:fs';
/// ```
use std::fs::File;
/// What:
///     `std::io::{ Read, Write }` read and write the pipe files.
/// Why:
///     The question is written whole and closed and stdout is read up to the size limit.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Readable and writable stream methods.
/// ```
use std::io::{
    Read,
    Write,
};
/// What:
///     `std::os::windows::io::FromRawHandle` turns a Win32 pipe handle into an owned file.
/// Why:
///     Dropping the file closes the pipe end exactly once.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in: handles passed to `fs.createReadStream` are owned by the stream.
/// ```
use std::os::windows::io::FromRawHandle;
/// What:
///     `std::sync::mpsc::Sender` sends the worker's one result back to the runtime.
/// Why:
///     The runtime stays the single owner of service state while the window runs.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Message channel sender to the main event loop.
/// ```
use std::sync::mpsc::Sender;
/// What:
///     `std::thread` runs the blocking answer read off the runtime thread.
/// Why:
///     The runtime loop keeps handling expiries and other requests while the window stands.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { Worker } from 'node:worker_threads';
/// ```
use std::thread;

/// What:
///     `windows::core::HANDLE` is re-used through the Foundation import in this file.
/// Why:
///     The pipe helpers take and return Win32 handles.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Same handle type as above.
/// ```
/// What:
///     `crate::popup_answer::MAX_POPUP_ANSWER_BYTES` bounds how much stdout the worker reads.
/// Why:
///     A misbehaving window cannot send an unbounded answer.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { MAX_POPUP_ANSWER_BYTES } from '../popup_answer';
/// ```
use crate::popup_answer::MAX_POPUP_ANSWER_BYTES;
/// What:
///     `crate::popup_types::{ PopupFileStamp, UndecidedEvent }` are the question's checked values.
/// Why:
///     The runtime event carries the question number and its checked file stamp.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { PopupFileStamp } from '../popup_types';
/// ```
use crate::popup_types::PopupFileStamp;
/// What:
///     `crate::win::popup_launch::{ inheritable_pipe_attributes, start_process_in_session }` start the process with named handles.
/// Why:
///     Only the three pipe ends pass to the window.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { inheritablePipeAttributes, startProcessInSession } from './popup_launch';
/// ```
use crate::win::popup_launch::{
    duplicate_process_for_worker,
    inheritable_pipe_attributes,
    start_process_in_session,
};
/// What:
///     `crate::win::popup_token::system_token_for_session` moves the system token into the person's session.
/// Why:
///     The window runs as the system account on that person's desktop.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { systemTokenForSession } from './popup_token';
/// ```
use crate::win::popup_token::system_token_for_session;
/// What:
///     `crate::win::runtime::{ ActivePopup, RuntimeEvent }` are the runtime's popup state and event values.
/// Why:
///     The worker sends one finished event back and the caller stores the active popup.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { ActivePopup, RuntimeEvent } from './runtime';
/// ```
use crate::win::runtime::{
    ActivePopup,
    RuntimeEvent,
};
/// What:
///     `windows::Win32::Foundation::{ CloseHandle, DUPLICATE_HANDLE_OPTIONS, DuplicateHandle, HANDLE, SetHandleInformation }`
///     duplicate and close process handles and clear inheritance on parent pipe ends.
/// Why:
///     The worker waits on its own process handle and the parent pipe ends never reach the child.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Native Win32 handle calls.
/// ```
use windows::Win32::Foundation::{
    CloseHandle,
    HANDLE,
    HANDLE_FLAG_INHERIT,
    HANDLE_FLAGS,
    SetHandleInformation,
};
/// What:
///     `windows::Win32::System::Pipes::CreatePipe` creates the three anonymous pipe pairs.
/// Why:
///     Standard input and output carry the one question and answer line and stderr carries failures.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Native anonymous pipe creation.
/// ```
use windows::Win32::System::Pipes::CreatePipe;
/// What:
///     `windows::Win32::System::Threading::{ GetCurrentProcess, GetExitCodeProcess, PROCESS_ALL_ACCESS, PROCESS_QUERY_LIMITED_INFORMATION, PROCESS_SYNCHRONIZE, TerminateProcess, WaitForSingleObject }`
///     duplicate the process handle and wait for or end the window.
/// Why:
///     The worker waits for the exit code and the runtime can end a window that outlived its question.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Native Win32 process calls.
/// ```
use windows::Win32::System::Threading::{
    GetExitCodeProcess,
    TerminateProcess,
    WaitForSingleObject,
};

/// What:
///     `POPUP_EXIT_WAIT_MILLIS` is how long the worker waits for the window process to exit.
/// Why:
///     A window that wrote its answer but did not exit is ended rather than left running.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const POPUP_EXIT_WAIT_MILLIS = 5000;
/// ```
const POPUP_EXIT_WAIT_MILLIS: u32 = 5_000;
/// What:
///     `MAX_STDERR_BYTES` bounds the failure text read from the window's stderr pipe.
/// Why:
///     Only a short error line is informative and the pipe must not grow unbounded.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const MAX_STDERR_BYTES = 1024;
/// ```
const MAX_STDERR_BYTES: usize = 1024;

/// What:
///     `StartPopupRequest` holds every plain value needed to start one window.
/// Why:
///     The runtime passes the checked question and program paths as one value.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type StartPopupRequest = { number: number; event: UndecidedEvent; signer: string | null;
///   stamp: PopupFileStamp; sessionId: number; questionLine: string; popupPath: string;
///   workingDirectory: string; nowUnixSeconds: number; deadlineUnixSeconds: number };
/// ```
pub(crate) struct StartPopupRequest {
    /// The question number assigned when the refusal was queued.
    pub number: u64,
    /// The refused event the question asks about.
    pub event: wfwc_service_messages::UndecidedEvent,
    /// The checked signer shown in the window.
    pub signer: Option<String>,
    /// The file stamp the service observed for the asked file.
    pub stamp: PopupFileStamp,
    /// The session that shows the window.
    pub session_id: u32,
    /// The one JSON question line ending in a newline.
    pub question_line: String,
    /// The full path of `wfwc-popup.exe` in the service's own program folder.
    pub popup_path: String,
    /// The service's program folder used as the working directory.
    pub working_directory: String,
    /// The Unix time in seconds after which the window is ended.
    pub deadline_unix_seconds: i64,
}

/// What:
///     `clear_inherit` removes the inherit flag from a parent pipe end.
/// Why:
///     Only the child's three pipe ends pass into the new process.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function clearInherit(handle: HANDLE): void
/// ```
fn clear_inherit(handle: HANDLE) -> Result<(), String> {
    // SAFETY: the handle is a valid pipe end created for this process.
    return unsafe { SetHandleInformation(handle, HANDLE_FLAG_INHERIT.0, HANDLE_FLAGS(0)) }
        .map_err(|error| return format!("cannot clear pipe inheritance: {error}"));
}

/// What:
///     `read_bounded_line` reads from one pipe file up to the answer size limit.
/// Why:
///     A window that writes too much or never closes is refused without unbounded memory.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function readBoundedLine(file: File, limit: number): Uint8Array | null
/// ```
fn read_bounded_line(
    file: &mut File,
    limit: usize,
) -> Result<Vec<u8>, String> {
    let mut collected: Vec<u8> = Vec::new();
    let mut chunk: [u8; 512] = [0u8; 512];
    loop {
        // `read` returns bytes read or zero at end of pipe.
        let read: usize = match file.read(&mut chunk) {
            Ok(count) => count,
            Err(error) => return Err(format!("cannot read the window answer: {error}")),
        };
        if read == 0 {
            break;
        }
        for byte in &chunk[..read] {
            if *byte == b'\n' {
                collected.push(*byte);
                return Ok(collected);
            }
            collected.push(*byte);
            if collected.len() > limit {
                return Err("the answer line is larger than the size limit".to_string());
            }
        }
    }
    return Ok(collected);
}

/// What:
///     `run_popup_worker` writes the question and reads one answer line from the window.
/// Why:
///     The blocking pipe exchange lives on its own thread while the runtime stays free.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function runPopupWorker(number, questionLine, stdinHandle, stdoutHandle, stderrHandle, processHandle, sender): void
/// ```
#[allow(clippy::too_many_arguments)]
fn run_popup_worker(
    number: u64,
    question_line: String,
    stdin_handle: usize,
    stdout_handle: usize,
    stderr_handle: usize,
    process_raw: usize,
    sender: Sender<RuntimeEvent>,
) {
    // SAFETY: the worker's duplicated process handle is stored as a number to cross the thread boundary.
    let process: HANDLE = HANDLE(process_raw as *mut std::ffi::c_void);
    // SAFETY: each raw handle is an owned parent pipe end and becomes one File closed on drop.
    let mut stdin_file: File = unsafe { File::from_raw_handle(stdin_handle as _) };
    // SAFETY: the stdout read end is owned by this worker from here on.
    let mut stdout_file: File = unsafe { File::from_raw_handle(stdout_handle as _) };
    // SAFETY: the stderr read end is owned by this worker from here on.
    let mut stderr_file: File = unsafe { File::from_raw_handle(stderr_handle as _) };
    let written = stdin_file
        .write_all(question_line.as_bytes())
        .and_then(|_| return stdin_file.flush());
    drop(stdin_file);
    let result: Result<String, String> = match written {
        Err(error) => Err(format!("cannot send the question to the window: {error}")),
        Ok(()) => match read_bounded_line(&mut stdout_file, MAX_POPUP_ANSWER_BYTES) {
            Err(message) => Err(message),
            Ok(bytes) => {
                drop(stdout_file);
                // SAFETY: the duplicated process handle is valid and belongs to this worker.
                let waited = unsafe { WaitForSingleObject(process, POPUP_EXIT_WAIT_MILLIS) };
                if waited != windows::Win32::Foundation::WAIT_OBJECT_0 {
                    // SAFETY: ending this child the worker started is permitted.
                    let _ = unsafe { TerminateProcess(process, 1) };
                    Err("the window did not end after writing its answer".to_string())
                } else {
                    let mut exit_code: u32 = 0;
                    // SAFETY: the process handle is valid and the exit code buffer is writable.
                    let exit_read = unsafe { GetExitCodeProcess(process, &raw mut exit_code) };
                    let mut error_text: Vec<u8> = Vec::new();
                    let mut error_chunk: [u8; 256] = [0u8; 256];
                    while error_text.len() < MAX_STDERR_BYTES {
                        match stderr_file.read(&mut error_chunk) {
                            Ok(0) | Err(_) => break,
                            Ok(count) => {
                                for byte in &error_chunk[..count] {
                                    if error_text.len() >= MAX_STDERR_BYTES {
                                        break;
                                    }
                                    error_text.push(*byte);
                                }
                            }
                        }
                    }
                    let detail: String = String::from_utf8_lossy(error_text.as_slice())
                        .trim()
                        .to_string();
                    if exit_read.is_err() || exit_code != 0 {
                        Err(format!(
                            "the window ended with exit code {exit_code}: {detail}"
                        ))
                    } else if bytes.is_empty() {
                        Err("the window ended without an answer".to_string())
                    } else {
                        Ok(String::from_utf8_lossy(bytes.as_slice()).into_owned())
                    }
                }
            }
        },
    };
    // SAFETY: the worker's duplicated process handle is closed once.
    let _ = unsafe { CloseHandle(process) };
    let _ = sender.send(RuntimeEvent::PopupFinished {
        number,
        result,
    });
}

/// What:
///     `start_popup_window` creates the pipes and process and starts the worker.
/// Why:
///     The runtime calls one function to put a question on the person's screen.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function startPopupWindow(request: StartPopupRequest, sender: Sender): ActivePopup
/// ```
pub(crate) fn start_popup_window(
    request: StartPopupRequest,
    sender: Sender<RuntimeEvent>,
) -> Result<ActivePopup, String> {
    let attributes = inheritable_pipe_attributes();
    let mut stdin_read: HANDLE = HANDLE::default();
    let mut stdin_write: HANDLE = HANDLE::default();
    let mut stdout_read: HANDLE = HANDLE::default();
    let mut stdout_write: HANDLE = HANDLE::default();
    let mut stderr_read: HANDLE = HANDLE::default();
    let mut stderr_write: HANDLE = HANDLE::default();
    // SAFETY: all out handles are writable and attributes outlive the call.
    unsafe {
        CreatePipe(
            &raw mut stdin_read,
            &raw mut stdin_write,
            Some(&attributes),
            0,
        )
    }
    .map_err(|error| return format!("cannot create the window input pipe: {error}"))?;
    // SAFETY: all out handles are writable and attributes outlive the call.
    if let Err(error) = unsafe {
        CreatePipe(
            &raw mut stdout_read,
            &raw mut stdout_write,
            Some(&attributes),
            0,
        )
    } {
        // SAFETY: the input pipe handles created above are closed once.
        unsafe {
            let _ = CloseHandle(stdin_read);
            let _ = CloseHandle(stdin_write);
        }
        return Err(format!("cannot create the window output pipe: {error}"));
    }
    // SAFETY: all out handles are writable and attributes outlive the call.
    if let Err(error) = unsafe {
        CreatePipe(
            &raw mut stderr_read,
            &raw mut stderr_write,
            Some(&attributes),
            0,
        )
    } {
        // SAFETY: the pipes created above are closed once.
        unsafe {
            let _ = CloseHandle(stdin_read);
            let _ = CloseHandle(stdin_write);
            let _ = CloseHandle(stdout_read);
            let _ = CloseHandle(stdout_write);
        }
        return Err(format!("cannot create the window error pipe: {error}"));
    }
    let parent_ends: [HANDLE; 3] = [stdin_write, stdout_read, stderr_read];
    let mut parent_error: Option<String> = None;
    for handle in parent_ends {
        if let Err(message) = clear_inherit(handle)
            && parent_error.is_none()
        {
            parent_error = Some(message);
        }
    }
    if let Some(message) = parent_error {
        close_six([
            stdin_read,
            stdin_write,
            stdout_read,
            stdout_write,
            stderr_read,
            stderr_write,
        ]);
        return Err(message);
    }
    let token: HANDLE = match system_token_for_session(request.session_id) {
        Ok(token) => token,
        Err(message) => {
            close_six([
                stdin_read,
                stdin_write,
                stdout_read,
                stdout_write,
                stderr_read,
                stderr_write,
            ]);
            return Err(message);
        }
    };
    let command_line: String = format!("\"{}\"", request.popup_path);
    let created = start_process_in_session(
        token,
        request.popup_path.as_str(),
        command_line.as_str(),
        request.working_directory.as_str(),
        Some([stdin_read, stdout_write, stderr_write]),
    );
    // SAFETY: the session token was created for this one start and is closed once.
    let _ = unsafe { CloseHandle(token) };
    let process_info = match created {
        Ok(info) => info,
        Err(message) => {
            close_six([
                stdin_read,
                stdin_write,
                stdout_read,
                stdout_write,
                stderr_read,
                stderr_write,
            ]);
            return Err(message);
        }
    };
    // SAFETY: the child-side pipe ends are now held by the child and closed once here.
    unsafe {
        let _ = CloseHandle(stdin_read);
        let _ = CloseHandle(stdout_write);
        let _ = CloseHandle(stderr_write);
    }
    let worker_process: HANDLE = match duplicate_process_for_worker(process_info.hProcess) {
        Ok(handle) => handle,
        Err(message) => {
            // SAFETY: the process and parent pipe ends created above are closed once.
            unsafe {
                let _ = CloseHandle(process_info.hProcess);
                let _ = CloseHandle(stdin_write);
                let _ = CloseHandle(stdout_read);
                let _ = CloseHandle(stderr_read);
            }
            return Err(message);
        }
    };
    let number: u64 = request.number;
    let question_line: String = request.question_line;
    let stdin_value: usize = stdin_write.0 as usize;
    let stdout_value: usize = stdout_read.0 as usize;
    let stderr_value: usize = stderr_read.0 as usize;
    let process_value: usize = worker_process.0 as usize;
    let _worker = thread::spawn(move || {
        run_popup_worker(
            number,
            question_line,
            stdin_value,
            stdout_value,
            stderr_value,
            process_value,
            sender,
        );
    });
    return Ok(ActivePopup {
        number,
        event: request.event,
        signer: request.signer,
        stamp: request.stamp,
        deadline_unix_seconds: request.deadline_unix_seconds,
        process: process_info.hProcess.0 as usize,
        session_id: request.session_id,
    });
}

/// What:
///     `close_six` closes up to six pipe handles on a failed start.
/// Why:
///     Every failure path leaves no pipe handle open in the service.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function closeSix(handles: HANDLE[]): void { handles.forEach(h => closeHandle(h)); }
/// ```
fn close_six(handles: [HANDLE; 6]) {
    for handle in handles {
        if !handle.0.is_null() {
            // SAFETY: each handle came from CreatePipe above and is closed once.
            let _ = unsafe { CloseHandle(handle) };
        }
    }
}
