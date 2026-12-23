//! What:
//!     The command's connection stream to its raised copy,
//!     built on the shared overlapped local pipe stream.
//! Why:
//!     The console and its raised copy use one untimed pipe implementation shared with the service.

/// What:
///     `wfwc_service_messages::pipe_io::PipeStream` is the shared overlapped local pipe stream.
/// Why:
///     The console and its raised copy read and write frames through the same stream code.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export { PipeStream } from 'wfwc-service-messages';
/// ```
pub use wfwc_service_messages::pipe_io::PipeStream;
/// What:
///     `wfwc_service_messages::pipe_io::{ ConnectWait, connect_overlapped_or_event }`
///     wait for the raised copy or notice it ending.
/// Why:
///     A cancelled permission window or a crashed raised copy must not hang the console.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { ConnectWait, connectOverlappedOrEvent } from 'wfwc-service-messages';
/// ```
use wfwc_service_messages::pipe_io::{
    ConnectWait,
    connect_overlapped_or_event,
};
/// What:
///     `windows::Win32::Foundation::HANDLE` is one live pipe,
///     event or process handle.
/// Why:
///     The connect wait takes the server handle,
///     its event and the raised process handle.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Native Win32 handle type.
/// ```
use windows::Win32::Foundation::HANDLE;

/// What:
///     `ConnectFailure` is why waiting for the raised copy to connect stopped:
///     it ended without connecting or the wait failed.
/// Why:
///     Callers choose no-answer from this value instead of reading error words.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type ConnectFailure =
///   | { kind: 'no_answer' }
///   | { kind: 'failed'; message: string };
/// ```
#[derive(Clone, Debug, Eq, PartialEq)]
pub enum ConnectFailure {
    /// The raised process ended before connecting to the console pipe.
    NoAnswer,
    /// Creating or waiting on the pipe failed.
    Failed(
        /// What failed.
        String,
    ),
}

/// What:
///     `connect_overlapped` waits for the raised copy to connect,
///     or gives up when the raised process ends first.
/// Why:
///     A cancelled permission window or a crashed raised copy leaves no client,
///     so the console never hangs on an empty pipe.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function connectOverlapped(handle: HANDLE, event: HANDLE, process: HANDLE): Result<void, ConnectFailure>
/// ```
pub fn connect_overlapped(
    handle: HANDLE,
    event: HANDLE,
    process: HANDLE,
) -> Result<(), ConnectFailure> {
    let outcome: ConnectWait =
        connect_overlapped_or_event(handle, event, process).map_err(ConnectFailure::Failed)?;
    // `match` maps the shared wait result to this caller's answer.
    match outcome {
        ConnectWait::Connected => {
            // `Ok(())` says the raised copy connected.
            return Ok(());
        }
        ConnectWait::Other => {
            // `NoAnswer` reports that the raised process ended before connecting.
            return Err(ConnectFailure::NoAnswer);
        }
    }
}
