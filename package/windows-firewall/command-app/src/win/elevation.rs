//! What:
//!     Running the raised part of a change:
//!     one permission window,
//!     one private local pipe whose name the console made,
//!     the confirmed action sent as framed data,
//!     and the raised answer read back.
//!     After setup the same raised part waits on the pipe for the change confirmed next.
//! Why:
//!     No confirmed action or result sits in a folder another program can write,
//!     and no text the person typed becomes a command line.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! export function isElevated(): boolean
//! export function launchElevated(action: ElevatedAction): Result<ElevatedResult, RaisedError>
//! export function launchSetupSession(steps: SetupStep[]): SetupSessionStart
//! export function sendChange(session: RaisedSetup, change: ConfirmedChange): Result<ElevatedResult, RaisedError>
//! export function stop(session: RaisedSetup): void
//! ```

/// What:
///     `crate::confirmed_check::{ ElevatedAction, ElevatedResult, encode_elevated_action }`
///     are the data shapes and encoders.
/// Why:
///     The console sends one encoded action and reads one encoded result.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { ElevatedAction, ElevatedResult, encodeElevatedAction } from './confirmed_check.ts';
/// ```
use crate::confirmed_check::{
    ElevatedAction,
    ElevatedResult,
    encode_elevated_action,
};
/// What:
///     `crate::environment::{ ChangeAnswer, ConfirmedChange }` are the command-side change values.
/// Why:
///     The raised part converts the confirmed change into service requests and back.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { ChangeAnswer, ConfirmedChange } from './environment.ts';
/// ```
use crate::environment::{
    ChangeAnswer,
    ConfirmedChange,
};
/// What:
///     `crate::raised_copy_answer_wait::ANSWER_WAIT_LIMIT` is how long one answer frame may take.
/// Why:
///     The answer read and the wait for the raised process to end use one bound.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { ANSWER_WAIT_LIMIT } from '../raised_copy_answer_wait.ts';
/// ```
use crate::raised_copy_answer_wait::ANSWER_WAIT_LIMIT;
/// What:
///     `crate::raised_copy_answer_wait::RaisedError` is why talking to the raised copy stopped.
/// Why:
///     The setup session and the change path share this raised ending value.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { RaisedError } from '../raised_copy_answer_wait.ts';
/// ```
pub use crate::raised_copy_answer_wait::RaisedError;
/// What:
///     `crate::raised_copy_answer_wait::change_answer_from_raised_error` maps one raised ending
///     to the command's change answer.
/// Why:
///     The answer wait and its outcome mapping are plain decisions tested on Linux.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { changeAnswerFromRaisedError } from '../raised_copy_answer_wait.ts';
/// ```
use crate::raised_copy_answer_wait::change_answer_from_raised_error;
/// What:
///     `crate::win::elevation_apply::apply_confirmed_change` turns a change into service requests.
/// Why:
///     The raised part and an already raised prompt share one request sender.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export { applyConfirmedChange } from './elevation_apply.ts';
/// ```
pub use crate::win::elevation_apply::apply_confirmed_change;
/// What:
///     `LaunchProcessFailure` is why opening the raised copy stopped.
/// Why:
///     The typed cancellation and failure travel to the caller without message text checks.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { LaunchProcessFailure } from './elevation_launch.ts';
/// ```
use crate::win::elevation_launch::LaunchProcessFailure;
/// What:
///     `crate::win::elevation_pipe::{ accept_client, create_server_pipe, random_pipe_name, wait_for_process_exit }`
///     create the private pipe and accept only the raised process.
/// Why:
///     One pipe replaces every writable data file in the pending folder.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { acceptClient, createServerPipe, randomPipeName, waitForProcessExit } from './elevation_pipe.ts';
/// ```
use crate::win::elevation_pipe::{
    accept_client,
    create_server_pipe,
    random_pipe_name,
    wait_for_process_exit,
};
/// What:
///     `ConnectFailure` is why waiting for the raised copy stopped.
/// Why:
///     Opening the raised part maps a lost raised process to no answer without reading error words.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { ConnectFailure } from './elevation_pipe_io.ts';
/// ```
use crate::win::elevation_pipe_io::ConnectFailure;
/// What:
///     `crate::win::elevation_pipe_io::{ DeadlineReader, PipeStream }` are the connected stream
///     and its bounded answer reader.
/// Why:
///     Frames are written over the stream and each answer waits through the deadline reader.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { DeadlineReader, PipeStream } from './elevation_pipe_io.ts';
/// ```
use crate::win::elevation_pipe_io::{
    DeadlineReader,
    PipeStream,
};
/// What:
///     `crate::win::elevation_setup_session::{ SetupSessionStart, launch_setup_session }`
///     start setup and read its progress frames.
/// Why:
///     Callers keep importing these from the elevation module while the reading lives in a sibling file.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export { SetupSessionStart, launchSetupSession } from './elevation_setup_session.ts';
/// ```
pub use crate::win::elevation_setup_session::{
    SetupSessionStart,
    launch_setup_session,
};
/// What:
///     `std::time::Instant` is one point on the monotonic clock.
/// Why:
///     Each answer frame sets its deadline from the current instant.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in: a `performance.now()` timestamp.
/// ```
use std::time::Instant;
/// What:
///     `wfwc_service_messages::write_frame` is the shared frame writer.
/// Why:
///     The raised answer is written with the same length-prefixed frame format.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { writeFrame } from 'wfwc-service-messages';
/// ```
use wfwc_service_messages::write_frame;
/// What:
///     `windows::Win32::Foundation::{ CloseHandle, HANDLE }` own handles.
/// Why:
///     The parent closes the raised process handle once.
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
///     `windows::Win32::Security::{ GetTokenInformation, TOKEN_ELEVATION, TOKEN_QUERY, TokenElevation }`
///     read whether this process already has raised rights.
/// Why:
///     In a prompt that is already raised no permission window opens.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Native FFI binding to Win32 Win32 Security.
/// ```
use windows::Win32::Security::{
    GetTokenInformation,
    TOKEN_ELEVATION,
    TOKEN_QUERY,
    TokenElevation,
};
/// What:
///     `windows::Win32::System::Threading::{ GetCurrentProcess, OpenProcessToken }` open this process token.
/// Why:
///     Elevation is checked from this process's token.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Native FFI binding to Win32 Win32 System Threading.
/// ```
use windows::Win32::System::Threading::{
    GetCurrentProcess,
    OpenProcessToken,
};

/// What:
///     `is_elevated` reports whether this process token has raised administrator rights.
/// Why:
///     A prompt already raised sends changes straight to the service without another window.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function isElevated(): boolean
/// ```
pub fn is_elevated() -> bool {
    let mut token: HANDLE = HANDLE::default();
    // SAFETY: Opens this process's token with query rights and closes it below.
    let opened = unsafe { OpenProcessToken(GetCurrentProcess(), TOKEN_QUERY, &mut token) };
    if opened.is_err() {
        return false;
    }
    let mut elevation: TOKEN_ELEVATION = TOKEN_ELEVATION::default();
    let mut returned: u32 = 0;
    // SAFETY: The buffer is one TOKEN_ELEVATION and the token is valid.
    let read = unsafe {
        GetTokenInformation(
            token,
            TokenElevation,
            Some((&raw mut elevation).cast()),
            std::mem::size_of::<TOKEN_ELEVATION>() as u32,
            &mut returned,
        )
    };
    // SAFETY: The token came from OpenProcessToken and is closed once.
    unsafe {
        let _ = CloseHandle(token);
    }
    return read.is_ok() && elevation.TokenIsElevated != 0;
}

/// What:
///     `RaisedSetup` is the raised part still connected after setup,
///     waiting for the change the person confirms next.
/// Why:
///     The first command on a new PC opens one window for setup and its own change.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// class RaisedSetup { stream: PipeStream; process: HANDLE }
/// ```
pub struct RaisedSetup {
    /// The connected pipe the raised part reads its next request from.
    pub(super) stream: PipeStream,
    /// The raised process handle,
    /// waited on when the session ends.
    pub(super) process: HANDLE,
}

/// What:
///     `OpenStart` is what creating the pipe and window produced:
///     an open raised part,
///     a cancelled window,
///     or a launch failure.
/// Why:
///     One place opens the pipe and sends the action,
///     while callers read the answer or progress frames in their own way.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type OpenStart = { kind: 'opened'; session: RaisedSetup } | { kind: 'cancelled' } | { kind: 'no_answer' } | { kind: 'failed'; message: string };
/// ```
pub(super) enum OpenStart {
    /// The raised part connected and the action was sent.
    Opened(
        /// The connected raised part held open for its answer.
        RaisedSetup,
    ),
    /// Windows' permission window was answered No.
    Cancelled,
    /// The raised part ended before it answered on the pipe.
    NoAnswer,
    /// The pipe or the raised part failed before the action went out.
    Failed(
        /// What failed.
        String,
    ),
}

/// What:
///     `write_message` sends one action as one framed JSON message.
/// Why:
///     The raised part reads whole messages only.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function writeMessage(stream: PipeStream, action: ElevatedAction): Result<void, string>
/// ```
fn write_message(
    stream: &mut PipeStream,
    action: &ElevatedAction,
) -> Result<(), String> {
    let text: String = encode_elevated_action(action)?;
    return write_frame(stream, text.as_bytes()).map_err(|error| {
        return format!("cannot hand the confirmed action to the raised part: {error}");
    });
}

/// What:
///     `read_message` reads one framed answer from the raised part under the answer bound.
/// Why:
///     A passed deadline is silence,
///     while a closed pipe or a broken frame stays a plain missing answer.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function readMessage(stream: PipeStream): Result<ElevatedResult, RaisedError>
/// ```
pub(super) fn read_message(stream: &mut PipeStream) -> Result<ElevatedResult, RaisedError> {
    // `deadline` limits this one frame's prefix and body together.
    let deadline: Instant = Instant::now() + ANSWER_WAIT_LIMIT;
    // `reader` reads through the shared pipe with that deadline.
    let mut reader: DeadlineReader<'_> = DeadlineReader::new(stream, deadline);
    return crate::raised_copy_answer_wait::read_message(&mut reader);
}

/// What:
///     `read_answer` reads frames until one is not a heartbeat.
/// Why:
///     A long change or removal sends heartbeats that show the raised copy is alive,
///     while each frame still has its own silence bound.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function readAnswer(stream: PipeStream): Result<ElevatedResult, RaisedError>
/// ```
pub(super) fn read_answer(stream: &mut PipeStream) -> Result<ElevatedResult, RaisedError> {
    // `loop` reads again after each heartbeat until an answer arrives or the bound passes.
    loop {
        // `match` skips one heartbeat and hands every other frame to the caller.
        match read_message(stream)? {
            ElevatedResult::Heartbeat => continue,
            answer => return Ok(answer),
        }
    }
}

/// What:
///     `close_process` closes one raised process handle once.
/// Why:
///     Every path that holds the handle releases it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function closeProcess(process: HANDLE): void
/// ```
fn close_process(process: HANDLE) {
    if !process.is_invalid() {
        // SAFETY: the process handle came from ShellExecuteEx and is closed once.
        let _ = unsafe { CloseHandle(process) };
    }
}

/// What:
///     `finish_session` closes the pipe,
///     waits a bounded time for the raised part to end and closes its handle.
/// Why:
///     A raised part waiting on the pipe or writing an answer sees the pipe close and ends at once,
///     so a normal exchange waits only a moment;
///     a raised part stuck elsewhere is not killed,
///     and the command stops waiting for it after the same bound so it always ends.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function finishSession(session: RaisedSetup): void
/// ```
pub(super) fn finish_session(session: RaisedSetup) {
    let RaisedSetup {
        stream,
        process,
    } = session;
    // `drop(stream)` closes the console's pipe end, so the raised copy's next read or write fails.
    drop(stream);
    // `wait_millis` narrows the answer bound to the millisecond count Win32 waits take.
    let wait_millis: u32 = u32::try_from(ANSWER_WAIT_LIMIT.as_millis()).unwrap_or(u32::MAX);
    wait_for_process_exit(process, wait_millis);
    close_process(process);
}

/// What:
///     `open_raised` creates the pipe and the window,
///     starts the raised copy and sends the first action.
/// Why:
///     Callers then read either one answer or a run of progress frames before the answer.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function openRaised(action: ElevatedAction): OpenStart
/// ```
pub(super) fn open_raised(action: &ElevatedAction) -> OpenStart {
    let name: String = match random_pipe_name() {
        Ok(value) => value,
        Err(message) => return OpenStart::Failed(message),
    };
    let server: HANDLE = match create_server_pipe(name.as_str()) {
        Ok(value) => value,
        Err(message) => return OpenStart::Failed(message),
    };
    let process: HANDLE = match crate::win::elevation_launch::launch_process(name.as_str(), server)
    {
        Ok(value) => value,
        Err(LaunchProcessFailure::Cancelled) => return OpenStart::Cancelled,
        Err(LaunchProcessFailure::Failed(message)) => return OpenStart::Failed(message),
    };
    let stream: PipeStream = match accept_client(server, process) {
        Ok(value) => value,
        Err(ConnectFailure::NoAnswer) => {
            close_process(process);
            return OpenStart::NoAnswer;
        }
        Err(ConnectFailure::Failed(message)) => {
            close_process(process);
            return OpenStart::Failed(message);
        }
    };
    let mut session: RaisedSetup = RaisedSetup {
        stream,
        process,
    };
    if let Err(message) = write_message(&mut session.stream, action) {
        finish_session(session);
        return OpenStart::Failed(message);
    }
    // `OpenStart::Opened` hands the connected raised part to the caller for reading.
    return OpenStart::Opened(session);
}

/// What:
///     `send_change` hands one confirmed change to the waiting raised part and waits for its answer.
/// Why:
///     The person confirmed this change in the console,
///     and the raised part checks it again.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function sendChange(session: RaisedSetup, change: ConfirmedChange): Result<ElevatedResult, RaisedError>
/// ```
pub fn send_change(
    mut session: RaisedSetup,
    change: &ConfirmedChange,
) -> Result<ElevatedResult, RaisedError> {
    let action: ElevatedAction = ElevatedAction::Change {
        change: Box::new(change.clone()),
    };
    if let Err(message) = write_message(&mut session.stream, &action) {
        finish_session(session);
        return Err(RaisedError::Failed(message));
    }
    let answer: Result<ElevatedResult, RaisedError> = read_answer(&mut session.stream);
    finish_session(session);
    return answer;
}

/// What:
///     `stop` closes a waiting raised part with no further change.
/// Why:
///     A command that ends without a change leaves no raised process behind.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function stop(session: RaisedSetup): void
/// ```
pub fn stop(mut session: RaisedSetup) {
    let action: ElevatedAction = ElevatedAction::Stop;
    let _ = write_message(&mut session.stream, &action);
    finish_session(session);
}

/// What:
///     `launch_elevated` starts one raised part for a change,
///     waits for its answer and closes the exchange.
/// Why:
///     Changes after setup open one permission window for that change alone.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function launchElevated(action: ElevatedAction): Result<ElevatedResult, RaisedError>
/// ```
pub fn launch_elevated(action: &ElevatedAction) -> Result<ElevatedResult, RaisedError> {
    // `match` connects and reads one answer, closing the session on every path.
    return match open_raised(action) {
        OpenStart::Opened(mut session) => {
            // `read_answer` skips heartbeats and reads the one answer for a change or uninstall.
            let result: Result<ElevatedResult, RaisedError> = read_answer(&mut session.stream);
            finish_session(session);
            return result;
        }
        OpenStart::Cancelled => Err(RaisedError::Cancelled),
        OpenStart::NoAnswer => Err(RaisedError::NoAnswer),
        OpenStart::Failed(message) => Err(RaisedError::Failed(message)),
    };
}

/// What:
///     `launch_uninstall` starts one raised copy for removing wfwc.
/// Why:
///     One permission window covers the whole removal of the service,
///     rules,
///     registry entries and programs.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function launchUninstall(keepDecisions: boolean): Result<ElevatedResult, RaisedError>
/// ```
pub fn launch_uninstall(keep_decisions: bool) -> Result<ElevatedResult, RaisedError> {
    let action: ElevatedAction = ElevatedAction::Uninstall {
        keep_decisions,
    };
    return launch_elevated(&action);
}

/// What:
///     `launch_for_change` maps a launch outcome to one change answer.
/// Why:
///     Cancellation becomes permission denied and a missing answer becomes no answer.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function launchForChange(change: ConfirmedChange): ChangeAnswer
/// ```
pub fn launch_for_change(change: &ConfirmedChange) -> ChangeAnswer {
    let action: ElevatedAction = ElevatedAction::Change {
        change: Box::new(change.clone()),
    };
    // `match` turns launch success or failure into a change answer.
    match launch_elevated(&action) {
        Ok(ElevatedResult::Change {
            answer,
        }) => return answer,
        Ok(_) => {
            return ChangeAnswer::Refused {
                reason: "the raised part gave an answer for another action".to_string(),
            };
        }
        Err(error) => return change_answer_from_raised_error(error),
    }
}
