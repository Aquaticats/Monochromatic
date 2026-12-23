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
//! export function launchElevated(action: ElevatedAction): Result<ElevatedResult, string>
//! export function launchSetupSession(steps: SetupStep[]): SetupSessionStart
//! export function sendChange(session: RaisedSetup, change: ConfirmedChange): Result<ElevatedResult, string>
//! export function stop(session: RaisedSetup): void
//! ```

/// What:
///     `crate::confirmed_check::{ ElevatedAction, ElevatedResult, encode_elevated_action, decode_elevated_result }`
///     are the data shapes and encoders.
/// Why:
///     The console sends one encoded action and reads one encoded result.
use crate::confirmed_check::{
    ElevatedAction,
    ElevatedResult,
    decode_elevated_result,
    encode_elevated_action,
};
/// What:
///     `crate::environment::{ ChangeAnswer, ConfirmedChange }` are the command-side change values.
/// Why:
///     The raised part converts the confirmed change into service requests and back.
use crate::environment::{
    ChangeAnswer,
    ConfirmedChange,
};
/// What:
///     `crate::win::elevation_apply::apply_confirmed_change` turns a change into service requests.
/// Why:
///     The raised part and an already raised prompt share one request sender.
pub use crate::win::elevation_apply::apply_confirmed_change;
/// What:
///     `crate::win::elevation_pipe::{ accept_client, create_server_pipe, random_pipe_name, wait_for_process_exit }`
///     create the private pipe and accept only the raised process.
/// Why:
///     One pipe replaces every writable data file in the pending folder.
use crate::win::elevation_pipe::{
    accept_client,
    create_server_pipe,
    random_pipe_name,
    wait_for_process_exit,
};
/// What:
///     `crate::win::elevation_pipe_io::PipeStream` is the connected stream both ends read and write.
/// Why:
///     The shared frame reader and writer work over this stream.
use crate::win::elevation_pipe_io::PipeStream;
/// What:
///     `wfwc_service_messages::{ read_frame, write_frame }` are the shared framed message helpers and size limit.
/// Why:
///     Partial reads and oversized messages are already handled once in the shared crate.
use wfwc_service_messages::{
    read_frame,
    write_frame,
};
/// What:
///     `windows::Win32::Foundation::{ CloseHandle, HANDLE }` own handles.
/// Why:
///     The parent closes the raised process handle once.
use windows::Win32::Foundation::{
    CloseHandle,
    HANDLE,
};
/// What:
///     `windows::Win32::Security::{ GetTokenInformation, TOKEN_ELEVATION, TOKEN_QUERY, TokenElevation }`
///     read whether this process already has raised rights.
/// Why:
///     In a prompt that is already raised no permission window opens.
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
    stream: PipeStream,
    /// The raised process handle,
    /// waited on when the session ends.
    process: HANDLE,
}

/// What:
///     `begin_exchange` creates the pipe and permission window,
///     waits for the raised process to connect,
///     sends one action and reads its answer.
/// Why:
///     Every raised start shares the one pipe setup and the one exchange.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type ExchangeStart = { kind: 'done'; session: RaisedSetup; result: ElevatedResult } | { kind: 'cancelled' } | { kind: 'failed'; message: string };
/// ```
enum ExchangeStart {
    /// The raised part connected and answered.
    Done {
        /// The connected raised part.
        session: RaisedSetup,
        /// The answer to the first action.
        result: ElevatedResult,
    },
    /// Windows' permission window was answered No.
    Cancelled,
    /// The pipe or the raised part failed.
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
///     `read_message` reads one framed answer from the raised part.
/// Why:
///     A closed pipe or a broken frame becomes a plain missing answer.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function readMessage(stream: PipeStream): Result<ElevatedResult, string>
/// ```
fn read_message(stream: &mut PipeStream) -> Result<ElevatedResult, String> {
    let bytes: Vec<u8> =
        read_frame(stream).map_err(|_| return "the raised part did not answer".to_string())?;
    let text: String = String::from_utf8(bytes).map_err(|_| {
        return "the raised part sent an answer this command cannot read".to_string();
    })?;
    return decode_elevated_result(text.as_str()).ok_or_else(|| {
        return "the raised part sent an answer this command cannot read".to_string();
    });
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
///     waits for the raised part to end and closes its handle.
/// Why:
///     No raised process or handle stays after the command ends.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function finishSession(session: RaisedSetup): void
/// ```
fn finish_session(session: RaisedSetup) {
    let RaisedSetup {
        stream,
        process,
    } = session;
    drop(stream);
    wait_for_process_exit(process);
    close_process(process);
}

/// What:
///     `start_raised` creates the pipe and the window,
///     starts the raised copy and exchanges the first action and answer.
/// Why:
///     One launch path covers a direct change and the setup that keeps the raised part.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function startRaised(action: ElevatedAction): ExchangeStart
/// ```
fn start_raised(action: &ElevatedAction) -> ExchangeStart {
    let name: String = match random_pipe_name() {
        Ok(value) => value,
        Err(message) => return ExchangeStart::Failed(message),
    };
    let server: HANDLE = match create_server_pipe(name.as_str()) {
        Ok(value) => value,
        Err(message) => return ExchangeStart::Failed(message),
    };
    let process: HANDLE = match crate::win::elevation_launch::launch_process(name.as_str(), server)
    {
        Ok(value) => value,
        Err(message) => {
            if message == "cancelled" {
                return ExchangeStart::Cancelled;
            }
            return ExchangeStart::Failed(message);
        }
    };
    let stream: PipeStream = match accept_client(server, process) {
        Ok(value) => value,
        Err(message) => {
            close_process(process);
            return ExchangeStart::Failed(message);
        }
    };
    let mut session: RaisedSetup = RaisedSetup {
        stream,
        process,
    };
    if let Err(message) = write_message(&mut session.stream, action) {
        finish_session(session);
        return ExchangeStart::Failed(message);
    }
    let result: Result<ElevatedResult, String> = read_message(&mut session.stream);
    // `match` returns the live session or closes it and reports the failure.
    match result {
        Ok(value) => {
            return ExchangeStart::Done {
                session,
                result: value,
            };
        }
        Err(message) => {
            finish_session(session);
            return ExchangeStart::Failed(message);
        }
    }
}

/// What:
///     `send_change` hands one confirmed change to the waiting raised part and waits for its answer.
/// Why:
///     The person confirmed this change in the console,
///     and the raised part checks it again.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function sendChange(session: RaisedSetup, change: ConfirmedChange): Result<ElevatedResult, string>
/// ```
pub fn send_change(
    mut session: RaisedSetup,
    change: &ConfirmedChange,
) -> Result<ElevatedResult, String> {
    let action: ElevatedAction = ElevatedAction::Change {
        change: Box::new(change.clone()),
    };
    if let Err(message) = write_message(&mut session.stream, &action) {
        finish_session(session);
        return Err(message);
    }
    let answer: Result<ElevatedResult, String> = read_message(&mut session.stream);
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
/// function launchElevated(action: ElevatedAction): Result<ElevatedResult, string>
/// ```
pub fn launch_elevated(action: &ElevatedAction) -> Result<ElevatedResult, String> {
    // `match` closes the session on success or maps a cancelled or failed start.
    return match start_raised(action) {
        ExchangeStart::Done {
            session,
            result,
        } => {
            finish_session(session);
            Ok(result)
        }
        ExchangeStart::Cancelled => Err("cancelled".to_string()),
        ExchangeStart::Failed(message) => Err(message),
    };
}

/// What:
///     `SetupSessionStart` is what starting setup through the permission window produced:
///     the raised part waiting after setup,
///     the permission window answered No,
///     or a plain launch error.
/// Why:
///     Setup reports a refused window separately from a step that failed.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type SetupSessionStart = { kind: 'started'; session: RaisedSetup; result: ElevatedResult } | { kind: 'cancelled' } | { kind: 'failed'; message: string };
/// ```
pub enum SetupSessionStart {
    /// The raised part ran setup and waits for the next confirmed change.
    Started {
        /// The raised part waiting after setup.
        session: RaisedSetup,
        /// What setup reported.
        result: ElevatedResult,
    },
    /// Windows' permission window was answered No.
    Cancelled,
    /// Windows did not open the window or the raised part did not answer.
    Failed(
        /// What failed.
        String,
    ),
}

/// What:
///     `launch_setup_session` opens the one window for the confirmed setup steps,
///     reads what setup reported and keeps the raised part for the next change.
/// Why:
///     A first command on a new PC sets up and then changes in one raised part.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function launchSetupSession(steps: SetupStep[]): SetupSessionStart
/// ```
pub fn launch_setup_session(steps: &[wfwc_rule_core::screen::SetupStep]) -> SetupSessionStart {
    let action: ElevatedAction = ElevatedAction::Setup {
        steps: steps.to_vec(),
    };
    // `match` keeps the session only when setup reported what holds.
    return match start_raised(&action) {
        ExchangeStart::Cancelled => SetupSessionStart::Cancelled,
        ExchangeStart::Failed(message) => SetupSessionStart::Failed(message),
        ExchangeStart::Done {
            session,
            result,
        } => {
            // `match` reads the setup result or closes the session on a setup error.
            match result {
                ElevatedResult::Setup {
                    holds,
                    error,
                } => match holds {
                    Some(_) => SetupSessionStart::Started {
                        session,
                        result: ElevatedResult::Setup {
                            holds,
                            error,
                        },
                    },
                    None => {
                        finish_session(session);
                        let message: String = error.unwrap_or_else(|| {
                            return "setup did not report what holds".to_string();
                        });
                        SetupSessionStart::Failed(message)
                    }
                },
                _ => {
                    finish_session(session);
                    SetupSessionStart::Failed(
                        "the raised part gave an answer for another action".to_string(),
                    )
                }
            }
        }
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
/// function launchUninstall(keepDecisions: boolean): Result<ElevatedResult, string>
/// ```
pub fn launch_uninstall(keep_decisions: bool) -> Result<ElevatedResult, String> {
    let person_folder: Option<String> = person_wfwc_folder();
    let action: ElevatedAction = ElevatedAction::Uninstall {
        keep_decisions,
        person_folder,
    };
    return launch_elevated(&action);
}

/// What:
///     `person_wfwc_folder` returns this person's own wfwc folder under LocalAppData.
/// Why:
///     An elevated copy runs as another account and needs the path to delete the invoking person's folder.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function personWfwcFolder(): string | undefined
/// ```
fn person_wfwc_folder() -> Option<String> {
    let base: std::ffi::OsString = std::env::var_os("LOCALAPPDATA")?;
    return Some(
        std::path::PathBuf::from(base)
            .join("wfwc")
            .to_string_lossy()
            .into_owned(),
    );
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
        Err(message) => {
            if message == "cancelled" {
                return ChangeAnswer::PermissionDenied;
            }
            if message.contains("did not answer") {
                return ChangeAnswer::NoAnswer;
            }
            return ChangeAnswer::Refused {
                reason: message,
            };
        }
    }
}
