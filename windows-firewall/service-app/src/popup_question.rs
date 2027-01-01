//! What:
//!     Building the one JSON question line the pop-up window reads from standard input.
//! Why:
//!     The service owns the program,
//!     its checked signer and the refused connection,
//!     and the window refuses any other shape.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! type PopupQuestion = { name: string; path: string; signer: string | null; connection: PopupConnection };
//! function buildQuestion(event: UndecidedEvent, signer: string | null): PopupQuestion
//! ```

/// What:
///     `serde::Serialize` turns the question value into one JSON line.
/// Why:
///     The window's parser reads the exact field names from this one serialization.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // `JSON.stringify` with these field names.
/// ```
use serde::Serialize;

/// What:
///     `crate::refusals::is_never_asked_about` checks the programs that never get a question,
///     `svchost.exe` and `System`.
/// Why:
///     A queued event must never become a window question for either of them.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { isNeverAskedAbout } from './refusals';
/// ```
use crate::refusals::is_never_asked_about;
/// What:
///     `wfwc_rule_core::Direction` says whether traffic leaves or arrives at this PC.
/// Why:
///     Only an outgoing refusal becomes a window question.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { Direction } from 'wfwc_rule_core';
/// ```
use wfwc_rule_core::Direction;
/// What:
///     `wfwc_rule_core::WindowsPath` is the case-insensitive Windows path text.
/// Why:
///     The file name shown in the heading comes from the refused program path.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { WindowsPath } from 'wfwc_rule_core';
/// ```
use wfwc_rule_core::WindowsPath;
/// What:
///     `wfwc_service_messages::{ RefusalProtocol, UndecidedEvent }` are the refused event values.
/// Why:
///     The builder reads the connection protocol,
///     port and address from the event.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { RefusalProtocol, UndecidedEvent } from 'wfwc_service_messages';
/// ```
use wfwc_service_messages::{
    RefusalProtocol,
    UndecidedEvent,
};

/// What:
///     `PopupProtocol` names the transport protocol in the question and answer JSON:
///     TCP or UDP.
///     Its sibling is the question's other IP protocol numbers,
///     which the window form cannot show or limit.
/// Why:
///     The window serializes and reads exactly `tcp` and `udp`.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type PopupProtocol = 'tcp' | 'udp';
/// ```
#[derive(Clone, Copy, Debug, Eq, PartialEq, Serialize, serde::Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum PopupProtocol {
    /// Transmission Control Protocol.
    Tcp,
    /// User Datagram Protocol.
    Udp,
}

/// What:
///     `PopupConnection` is the refused connection the window shows and offers scopes for.
/// Why:
///     The sentence,
///     the port choice and the address choice all read these three fields.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type PopupConnection = { protocol: PopupProtocol; port: number; address: string };
/// ```
#[derive(Clone, Debug, Eq, PartialEq, Serialize)]
pub struct PopupConnection {
    /// The transport protocol of the refused attempt.
    pub protocol: PopupProtocol,
    /// The other side's port the program tried to reach.
    pub port: u16,
    /// The other side's address the program tried to reach.
    pub address: String,
}

/// What:
///     `PopupQuestion` is exactly the JSON object the pop-up reads on standard input.
/// Why:
///     One typed value builds the line instead of several loose strings that could drift apart.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type PopupQuestion = { name: string; path: string; signer: string | null; connection: PopupConnection };
/// ```
#[derive(Clone, Debug, Eq, PartialEq, Serialize)]
pub struct PopupQuestion {
    /// The file name shown in the heading.
    pub name: String,
    /// The full path of the refused program.
    pub path: String,
    /// The signer the service checked,
    /// or `None` when the file has no valid signature.
    pub signer: Option<String>,
    /// The refused connection the person answers for.
    pub connection: PopupConnection,
}

/// What:
///     `protocol_for_popup` maps a refused protocol to the window's two protocol values.
/// Why:
///     A refusal over another IP protocol cannot be shown as a port or address choice,
///     so it has no pop-up question.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function protocolForPopup(protocol: RefusalProtocol): PopupProtocol | undefined
/// ```
pub fn protocol_for_popup(protocol: RefusalProtocol) -> Option<PopupProtocol> {
    return match protocol {
        RefusalProtocol::Tcp => Some(PopupProtocol::Tcp),
        RefusalProtocol::Udp => Some(PopupProtocol::Udp),
        RefusalProtocol::Other(_) => None,
    };
}

/// What:
///     `build_question` turns one undecided refusal and its checked signer into the window's question.
/// Why:
///     The service rejects anything the window would refuse before it starts a window.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function buildQuestion(event: UndecidedEvent, signer: string | null): PopupQuestion // throws Error
/// ```
pub fn build_question(
    event: &UndecidedEvent,
    signer: Option<String>,
) -> Result<PopupQuestion, String> {
    // `match` reads the direction without copying the event.
    if event.direction != Direction::Outgoing {
        return Err("only an outgoing refusal can ask in the pop-up".to_string());
    }
    // `disk_case_path` shows the path as Windows writes it on disk and keeps the known path when gone.
    let path_text: String = wfwc_windows_access::disk_case_path(event.program.as_str());
    if path_text.is_empty() {
        return Err("the refused program has no path".to_string());
    }
    if is_never_asked_about(path_text.as_str()) {
        return Err("Windows itself never gets a pop-up question".to_string());
    }
    // `file_name()` lends the last path part, or `None` for an empty path.
    let name: String = match WindowsPath::new(path_text.as_str()).file_name() {
        Some(part) => part.to_string(),
        None => path_text.clone(),
    };
    if name.is_empty() {
        return Err("the refused program has no name".to_string());
    }
    let Some(protocol): Option<PopupProtocol> = protocol_for_popup(event.protocol) else {
        return Err("the refused protocol has no pop-up form".to_string());
    };
    if event.port == 0 {
        return Err("the refused connection has no port".to_string());
    }
    if event.remote_address.is_empty() {
        return Err("the refused connection has no address".to_string());
    }
    return Ok(PopupQuestion {
        name,
        path: path_text,
        signer,
        connection: PopupConnection {
            protocol,
            port: event.port,
            address: event.remote_address.clone(),
        },
    });
}

/// What:
///     `to_json_line` writes the question as one compact JSON line ending in a newline.
/// Why:
///     The window reads exactly one line from standard input.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function toJsonLine(question: PopupQuestion): string { return JSON.stringify(question) + '\n'; }
/// ```
pub fn to_json_line(question: &PopupQuestion) -> Result<String, String> {
    let mut text: String = match serde_json::to_string(question) {
        Ok(text) => text,
        Err(error) => return Err(error.to_string()),
    };
    text.push('\n');
    return Ok(text);
}

/// What:
///     `mod tests` declares the sidecar test file `popup_question_tests.rs` beside `popup_question.rs`,
///     where the question controls live.
/// Why:
///     The question checks run on Linux against plain values without Windows,
///     and repository rule `rust/tests-in-sidecars` keeps each file's tests in a sidecar.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // `popup_question_tests.rs` beside `popup_question.rs`.
/// ```
#[cfg(test)]
#[path = "popup_question_tests.rs"]
mod tests;
