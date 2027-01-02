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
//! - `stopped_connection.rs`:
//!   the rule that stopped a connection and the end of it on this PC.
//! - `decisions_in_the_list.rs`:
//!   the list of decisions with what is left of each and how much it covers.
//! - `types.rs`:
//!   the request,
//!   reply and list value types.
//! - `rule_choice_from_other.rs`:
//!   turning another program's rule into the plain description screens read.
//! - `pipe_create.rs`:
//!   creating one local byte-mode overlapped pipe with an SDDL permission list.
//! - `pipe_io.rs`:
//!   the shared overlapped local named-pipe stream and connect wait.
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

/// Gives this test binary an empty home before main.
#[cfg(test)]
use monochromatic_empty_home as _;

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
///     `mod client_connect` declares the pipe connection helper and the pipe owner check.
/// Why:
///     Both service channels connect through one path that refuses a pipe owned by any
///     account other than the system account or administrators.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // internal module `./client_connect`
/// ```
#[cfg(windows)]
mod client_connect;
/// What:
///     `mod client_pipe` declares the timed overlapped stream and frame reader of a client connection.
/// Why:
///     A client request and its replies all pass through this one time-limited stream.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // internal module `./client_pipe`
/// ```
#[cfg(windows)]
mod client_pipe;
/// What:
///     `mod decisions_in_the_list` declares the file `src/decisions_in_the_list.rs`
///     with the list of decisions the service hands out.
/// Why:
///     It is what `wfwc rules` shows,
///     apart from the messages that carry it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // internal module `./decisions_in_the_list`
/// ```
mod decisions_in_the_list;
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
///     `mod other_rule` declares the file `src/other_rule.rs` with the plain shape of another program's rule.
/// Why:
///     Keeping that long value beside the message types lets the types file stay under the line limit.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // internal module `./other_rule`
/// ```
mod other_rule;
/// What:
///     `mod pipe_create` declares the shared local pipe creation helper.
/// Why:
///     The service pipes and the console's raised pipe share one creation path.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // internal module `./pipe_create`
/// ```
#[cfg(windows)]
mod pipe_create;
/// What:
///     `pub mod pipe_io` declares the shared Windows overlapped pipe stream.
/// Why:
///     The service and every command use one pipe creation and timed I/O implementation.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export * as pipe_io from './pipe_io.ts';
/// ```
#[cfg(windows)]
pub mod pipe_io;
/// What:
///     `mod rule_choice_from_other` declares the file with another rule's screen description.
/// Why:
///     Commands and the service describe a rule of another program the same way.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export * as rule_choice_from_other from './rule_choice_from_other.ts';
/// ```
pub mod rule_choice_from_other;
/// What:
///     `mod stopped_connection` declares the file `src/stopped_connection.rs` with the parts of a stopped connection.
/// Why:
///     Two message types carry them,
///     and the file with all message types is long already.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // internal module `./stopped_connection`
/// ```
mod stopped_connection;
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
///     `mod values_wfwc_and_its_service_agree_on` declares the file with the waiting time,
///     registry name,
///     command word and exit codes both programs use.
/// Why:
///     They are no messages,
///     so they stand apart from the message types.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export * from './values_wfwc_and_its_service_agree_on.ts';
/// ```
mod values_wfwc_and_its_service_agree_on;

/// What:
///     `pub use client::{ ... }` passes the Windows client calls at the crate root.
/// Why:
///     Commands import `connect_read`,
///     `connect_change`,
///     `call_read`,
///     `call_change` and the failure type from the crate root instead of naming the `client` module.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export { ClientError, PipeConnection, callChange, callChangeWithProgress, callRead, callReadWithStillWorking, connectChange, connectRead } from './client.ts';
/// ```
#[cfg(windows)]
pub use client::{
    ClientError,
    PipeConnection,
    call_change,
    call_change_with_progress,
    call_read,
    call_read_with_still_working,
    connect_change,
    connect_read,
};
/// What:
///     `pub use decisions_in_the_list::{ ... }` passes the list of decisions and its parts on.
/// Why:
///     The service fills the list in and the commands show it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export { AnswerView, AnswersView, DecidedBy, Remaining } from './decisions_in_the_list.ts';
/// ```
pub use decisions_in_the_list::{
    AnswerView,
    AnswersView,
    DecidedBy,
    Remaining,
};
/// What:
///     `pub use frame::{ ... }` passes the framing functions and limits at the crate root.
/// Why:
///     The service,
///     the commands and the pop-up import the pipe names,
///     limits and frame helpers from the crate root
///     so every caller uses one set of values.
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
///     `pub use rule_choice_from_other::{ ... }` passes another rule's description at the crate root.
/// Why:
///     Commands and the service describe another program's rule through these names.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export { isWindowsBuiltinOther, ruleChoiceFromOther } from './rule_choice_from_other.ts';
/// ```
pub use rule_choice_from_other::{
    is_windows_builtin_other,
    rule_choice_from_other,
};
/// What:
///     `pub use stopped_connection::{ ConnectionEnd, StoppingRule }` passes both parts on.
/// Why:
///     The service fills them in and the commands read them.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export { ConnectionEnd, StoppingRule } from './stopped_connection.ts';
/// ```
pub use stopped_connection::{
    ConnectionEnd,
    StoppingRule,
};
/// What:
///     `pub use types::{ ... }` passes every message and list value at the crate root.
/// Why:
///     Callers build requests and read replies through the short names.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export { ClientMessage, KeptFolderView, KeptRuleView, OtherRule, RefusalProtocol, Reply, Request, RuleConflictNotice, SeenTarget, ServerMessage, ServiceStateView, StoppedEntry, StoppedView, TakeoverKeptView, UndecidedEvent } from './types.ts';
/// ```
pub use types::{
    ClientMessage,
    KeptFolderView,
    KeptRuleView,
    LastChangeView,
    OtherRule,
    RefusalProtocol,
    Reply,
    Request,
    RuleConflictNotice,
    SeenTarget,
    ServerMessage,
    ServiceStateView,
    StoppedEntry,
    StoppedView,
    TakeoverKeptView,
    UndecidedEvent,
    WaitingProgramView,
};
/// What:
///     The values `wfwc.exe` and its service have to use alike are passed on at the crate root.
/// Why:
///     The command,
///     the service and the pop-up import the reconcile interval,
///     the last-failure registry name,
///     the confirm flag and the three exit codes from the crate root.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export * from './values_wfwc_and_its_service_agree_on.ts';
/// ```
pub use values_wfwc_and_its_service_agree_on::{
    CONFIRM_POPUP_QUESTION_FLAG,
    LAST_START_FAILURE_VALUE,
    PERMISSION_EXIT_ANSWERED,
    PERMISSION_EXIT_DECLINED,
    PERMISSION_EXIT_FAILED,
    RECONCILE_INTERVAL_SECONDS,
};
