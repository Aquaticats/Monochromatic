//! What:
//!     The versioned messages wfwc programs exchange with the Windows Firewall service:
//!     read and changing requests,
//!     replies holding plain values,
//!     the frame format and its size and time limits,
//!     and the Windows client side that connects safely.
//! Why:
//!     Every program that talks to the service shares these shapes and limits.
//!
//! Files in this folder,
//! each using only files listed before it:
//!
//! - `types.rs`:
//!   the request,
//!   reply and list value types.
//! - `frame.rs`:
//!   the versioned JSON framing,
//!   size limit and time limit.
//! - `client_pipe.rs`:
//!   the timed overlapped client stream and frame reader.
//! - `client_connect.rs`:
//!   connecting and checking the pipe owner.
//! - `client.rs`:
//!   the client calls that send requests and read replies.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! export * from './types.ts';
//! export * from './frame.ts';
//! export * as client from './client.ts';
//! ```

/// What:
///     `pub mod client` declares the Windows client side of the service pipes.
/// Why:
///     Every program that talks to the service uses the same safe connection and limits.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export * as client from './client.ts';
/// ```
#[cfg(windows)]
pub mod client;
/// What:
///     `mod client_connect` declares the pipe connection and owner check helpers.
/// Why:
///     The client connection code stays under the repository line limit.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // internal module `./client_connect`
/// ```
#[cfg(windows)]
mod client_connect;
/// What:
///     `mod client_pipe` declares the timed client stream beside the connection code.
/// Why:
///     The client code stays under the repository line limit.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // internal module `./client_pipe`
/// ```
#[cfg(windows)]
mod client_pipe;
/// What:
///     `mod frame` declares the file `src/frame.rs` with the wire format and limits.
/// Why:
///     Both the service and its callers read and write frames through this module.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export * as frame from './frame.ts';
/// ```
pub mod frame;
/// What:
///     `mod types` declares the file `src/types.rs` with every message value type.
/// Why:
///     Callers import the request,
///     reply and list values from one module.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export * as types from './types.ts';
/// ```
pub mod types;

/// What:
///     `pub use client::{ ... }` passes the Windows client calls at the crate root.
/// Why:
///     Commands connect,
///     send and read replies through these names.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export { ClientError, PipeConnection, callChange, callChangeWithProgress, callRead, connectChange, connectRead } from './client.ts';
/// ```
#[cfg(windows)]
pub use client::{
    ClientError,
    PipeConnection,
    call_change,
    call_change_with_progress,
    call_read,
    connect_change,
    connect_read,
};
/// What:
///     `pub use frame::{ ... }` passes the framing functions and limits at the crate root.
/// Why:
///     Callers use the short names for the one frame format and its limits.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export { CHANGE_PIPE_NAME, FrameError, MAX_MESSAGE_BYTES, MESSAGE_TIME_LIMIT_SECONDS, PROTOCOL_VERSION, READ_PIPE_NAME, decodeClientMessage, decodeServerMessage, encodeClientMessage, encodeServerMessage, readFrame, writeFrame } from './frame.ts';
/// ```
pub use frame::{
    CHANGE_PIPE_NAME,
    FrameError,
    MAX_MESSAGE_BYTES,
    MESSAGE_TIME_LIMIT_SECONDS,
    PROTOCOL_VERSION,
    READ_PIPE_NAME,
    decode_client_message,
    decode_server_message,
    encode_client_message,
    encode_server_message,
    read_frame,
    write_frame,
};
/// What:
///     `pub use types::{ ... }` passes every message and list value at the crate root.
/// Why:
///     Callers build requests and read replies through the short names.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export { AnswerView, AnswersView, ClientMessage, DecidedBy, OtherRule, RefusalProtocol, Remaining, Reply, Request, RuleConflictNotice, SeenTarget, ServerMessage, ServiceStateView, StoppedEntry, StoppedView, UndecidedEvent } from './types.ts';
/// ```
pub use types::{
    AnswerView,
    AnswersView,
    ClientMessage,
    DecidedBy,
    LAST_START_FAILURE_VALUE,
    OtherRule,
    RECONCILE_INTERVAL_SECONDS,
    RefusalProtocol,
    Remaining,
    Reply,
    Request,
    RuleConflictNotice,
    SeenTarget,
    ServerMessage,
    ServiceStateView,
    StoppedEntry,
    StoppedView,
    UndecidedEvent,
};
