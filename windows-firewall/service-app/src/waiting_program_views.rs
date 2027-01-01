//! What:
//!     Turning one port's listening rows into the plain values the read channel sends to a person.
//! Why:
//!     Only the port,
//!     the program and its Windows services cross the channel,
//!     and a listener whose name Windows does not tell stays a row with no program path.

/// What:
///     `wfwc_rule_core::PortProtocol` is the TCP or UDP protocol a stored port answer names.
/// Why:
///     A waiting-program read asks for the exact port and protocol a rule or command means.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { PortProtocol } from 'wfwc-rule-core';
/// ```
use wfwc_rule_core::PortProtocol;
/// What:
///     `wfwc_rule_core::WindowsPath` wraps a full Windows program path without letter-case sensitivity.
/// Why:
///     The message carries the program path as the shared path type.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { WindowsPath } from 'wfwc-rule-core';
/// ```
use wfwc_rule_core::WindowsPath;
/// What:
///     `wfwc_service_messages::WaitingProgramView` is the reply row the read channel sends.
/// Why:
///     One value shape keeps what crosses the channel to port,
///     program and service.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { WaitingProgramView } from 'wfwc-service-messages';
/// ```
use wfwc_service_messages::WaitingProgramView;
/// What:
///     `wfwc_windows_access::listening_table::ListeningProtocol` says whether a raw listener waits on TCP or UDP.
/// Why:
///     The mapper compares that protocol with the rule core's protocol value.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { ListeningProtocol } from 'wfwc-windows-access';
/// ```
use wfwc_windows_access::listening_table::ListeningProtocol;
/// What:
///     `wfwc_windows_access::{ ListeningPort, ListeningProgram }` are the listener rows with their program state.
/// Why:
///     The mapper reads Windows access values without calling Windows itself.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { ListeningPort, ListeningProgram } from 'wfwc-windows-access';
/// ```
use wfwc_windows_access::{
    ListeningPort,
    ListeningProgram,
};

/// What:
///     `listening_protocol_matches` says whether one Windows protocol value is the rule core's protocol.
/// Why:
///     Only listeners of the asked protocol are returned,
///     so a UDP socket does not answer for a TCP port.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function listeningProtocolMatches(listening: ListeningProtocol, wanted: PortProtocol): boolean
/// ```
fn listening_protocol_matches(
    listening: ListeningProtocol,
    wanted: PortProtocol,
) -> bool {
    // `match` turns each Windows listening protocol into the rule core's protocol kind.
    let found: PortProtocol = match listening {
        ListeningProtocol::Tcp => PortProtocol::Tcp,
        ListeningProtocol::Udp => PortProtocol::Udp,
    };
    // `==` compares the two protocol kinds without mapping one onto the other.
    return found == wanted;
}

/// What:
///     `waiting_program_views` keeps the listening rows of one port and protocol
///     and turns each into a reply row carrying only port,
///     program and service.
/// Why:
///     The service answers waiting programs from its own system account,
///     and an ordinary person then sees the program Windows refused to name for them.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function waitingProgramViews(listeners: ListeningPort[], port: number, protocol: PortProtocol): WaitingProgramView[]
/// ```
pub fn waiting_program_views(
    listeners: &[ListeningPort],
    port: u16,
    protocol: PortProtocol,
) -> Vec<WaitingProgramView> {
    // `Vec::new()` starts an empty owned list of reply rows.
    let mut views: Vec<WaitingProgramView> = Vec::new();
    for listener in listeners {
        if listener.port != port || !listening_protocol_matches(listener.protocol, protocol) {
            continue;
        }
        // `match` turns a named path into `Some(...)` and leaves unnamed rows without a path.
        let program: Option<WindowsPath> = match &listener.program {
            ListeningProgram::Named(path) => {
                // `disk_case_path` writes the program path with the letter case stored on disk.
                let program_text: String = wfwc_windows_access::disk_case_path(path.as_str());
                Some(WindowsPath::new(program_text.as_str()))
            }
            ListeningProgram::Unnamed | ListeningProgram::System => None,
        };
        // `WaitingProgramView { ... }` keeps only the allowed fields for this port.
        views.push(WaitingProgramView {
            port: listener.port,
            program,
            services: listener.services.clone(),
        });
    }
    return views;
}

/// What:
///     `mod tests` declares the sidecar test file `waiting_program_views_tests.rs` beside `waiting_program_views.rs`,
///     where the waiting-program mapping controls live.
/// Why:
///     The waiting-program mapping checks run on Linux against plain values without Windows,
///     and repository rule `rust/tests-in-sidecars` keeps each file's tests in a sidecar.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // `waiting_program_views_tests.rs` beside `waiting_program_views.rs`.
/// ```
#[cfg(test)]
#[path = "waiting_program_views_tests.rs"]
mod tests;
