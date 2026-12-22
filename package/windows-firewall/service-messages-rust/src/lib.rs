//! What:
//!     The versioned messages wfwc programs exchange with the Windows Firewall service:
//!     read and changing requests,
//!     replies holding plain values,
//!     the frame format and its size and time limits.
//! Why:
//!     Every program that talks to the service shares these shapes and limits without any Windows call inside.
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
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! export * from './types.ts';
//! export * from './frame.ts';
//! ```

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
/// export { AnswerView, AnswersView, ClientMessage, OtherRule, RefusalProtocol, Remaining, Reply, Request, SeenTarget, ServerMessage, ServiceStateView, StoppedEntry, StoppedView, UndecidedEvent } from './types.ts';
/// ```
pub use types::{
    AnswerView,
    AnswersView,
    ClientMessage,
    OtherRule,
    RefusalProtocol,
    Remaining,
    Reply,
    Request,
    SeenTarget,
    ServerMessage,
    ServiceStateView,
    StoppedEntry,
    StoppedView,
    UndecidedEvent,
};
