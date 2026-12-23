//! What:
//!     One refused connection read from Windows Security event 5157.
//! Why:
//!     The event fields are plain text and numbers,
//!     so turning them into a connection needs no Windows call and is tested on Linux.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! export type RefusedConnection = {
//!   time: string; program: string; direction: Direction;
//!   localAddress: string; localPort: number; remotePort: number;
//!   protocol: ConnectionProtocol; remoteAddress: string; filterOrigin: string | null;
//! };
//! export function refusedConnectionFromEvent(event: WindowsEvent, mappings: DeviceMapping[]): RefusedConnection | undefined
//! ```

/// What:
///     `crate::device_map::{ DeviceMapping, drive_letter_path }` turns kernel device paths into drive-letter paths.
/// Why:
///     Event 5157 names the program by device path and wfwc needs `C:\...`.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { DeviceMapping, driveLetterPath } from './device_map.ts';
/// ```
use crate::device_map::{
    DeviceMapping,
    drive_letter_path,
};
/// What:
///     `crate::event_xml::WindowsEvent` is the parsed event fields.
/// Why:
///     A refused connection is built from the event's number,
///     time and named data.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { WindowsEvent } from './event_xml.ts';
/// ```
use crate::event_xml::WindowsEvent;
/// What:
///     `wfwc_rule_core::Direction` says whether traffic leaves this PC or arrives at it.
/// Why:
///     A stored rule and a refused connection use the same direction values.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { Direction } from 'wfwc_rule_core';
/// ```
use wfwc_rule_core::Direction;

/// What:
///     `REFUSED_CONNECTION_EVENT_ID` is the Windows Security event number for a blocked connection.
///     `u32` holds event numbers without a sign;
///     its siblings `u16` and `usize` would be narrower or platform-sized.
/// Why:
///     The event parser accepts only this event number and the query asks for it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const REFUSED_CONNECTION_EVENT_ID = 5157;
/// ```
pub const REFUSED_CONNECTION_EVENT_ID: u32 = 5157;
/// What:
///     `DIRECTION_INBOUND_CODE` is Windows' event text for traffic arriving at this PC.
/// Why:
///     Event 5157 writes the direction as this unresolved message code.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const DIRECTION_INBOUND_CODE = "%%14592";
/// ```
const DIRECTION_INBOUND_CODE: &str = "%%14592";
/// What:
///     `DIRECTION_OUTBOUND_CODE` is Windows' event text for traffic leaving this PC.
/// Why:
///     Event 5157 writes the direction as this unresolved message code.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const DIRECTION_OUTBOUND_CODE = "%%14593";
/// ```
const DIRECTION_OUTBOUND_CODE: &str = "%%14593";
/// What:
///     `PROTOCOL_TCP_NUMBER` is the IP protocol number of TCP.
/// Why:
///     Event 5157 writes the protocol as a number,
///     and 6 means TCP.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const PROTOCOL_TCP_NUMBER = 6;
/// ```
const PROTOCOL_TCP_NUMBER: u8 = 6;
/// What:
///     `PROTOCOL_UDP_NUMBER` is the IP protocol number of UDP.
/// Why:
///     Event 5157 writes the protocol as a number,
///     and 17 means UDP.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const PROTOCOL_UDP_NUMBER = 17;
/// ```
const PROTOCOL_UDP_NUMBER: u8 = 17;

/// What:
///     `ConnectionProtocol` is the transport protocol of one refused connection:
///     TCP,
///     UDP,
///     or another IP protocol number Windows reported.
///     Its sibling is a bare number,
///     which would not say TCP and UDP by name.
/// Why:
///     Windows can refuse ICMP or other protocols as well as TCP and UDP.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type ConnectionProtocol = 'tcp' | 'udp' | { other: number };
/// ```
#[derive(Clone, Copy, Debug, Eq, Hash, Ord, PartialEq, PartialOrd)]
pub enum ConnectionProtocol {
    /// Transmission Control Protocol.
    Tcp,
    /// User Datagram Protocol.
    Udp,
    /// Any other IP protocol number.
    Other(
        /// The IP protocol number Windows reported.
        u8,
    ),
}

/// What:
///     `RefusedConnection` is one connection Windows refused,
///     with both addresses and ports named and the event's filter origin.
///     Its sibling is the folded summary list,
///     which would drop the separate addresses and times.
/// Why:
///     The person sees which program was refused,
///     where and when,
///     and matching rules needs both addresses and the rule origin the event names.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type RefusedConnection = {
///   time: string; program: string; direction: Direction;
///   localAddress: string; localPort: number; remotePort: number;
///   protocol: ConnectionProtocol; remoteAddress: string; filterOrigin: string | null;
/// };
/// ```
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct RefusedConnection {
    /// When the refusal happened,
    /// as Windows' ISO 8601 text.
    pub time: String,
    /// The program path with a drive letter where one is mounted.
    pub program: String,
    /// Whether the refused traffic was leaving or arriving at this PC.
    pub direction: Direction,
    /// This PC's address on the refused connection.
    /// `String` keeps the event text;
    /// its sibling `IpAddr` cannot hold an unreadable event value.
    pub local_address: String,
    /// This PC's port of the refused connection.
    pub local_port: u16,
    /// The other computer's port of the refused connection.
    pub remote_port: u16,
    /// The transport protocol Windows reported.
    pub protocol: ConnectionProtocol,
    /// The other computer's address.
    pub remote_address: String,
    /// The event's `FilterOrigin` text naming the blocking filter or rule,
    /// or `None` on a Windows version that does not write the field.
    pub filter_origin: Option<String>,
}

/// What:
///     `event_field` returns one named event data value,
///     or empty text when the event lacks it.
/// Why:
///     Several connection fields read the event data by name.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function eventField(event: WindowsEvent, name: string): string { return event.data.get(name) ?? ''; }
/// ```
fn event_field(
    event: &WindowsEvent,
    name: &str,
) -> String {
    return event.data.get(name).cloned().unwrap_or_default();
}

/// What:
///     `refused_connection_from_event` turns one parsed event into a `RefusedConnection`
///     when it is event 5157 with the fields wfwc needs.
///     `Option<RefusedConnection>` is a connection or nothing;
///     its sibling `Result` would make an unreadable other event an error.
/// Why:
///     Reading recent refusals skips other events and malformed rows without failing the list.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function refusedConnectionFromEvent(event: WindowsEvent, mappings: DeviceMapping[]): RefusedConnection | undefined
/// ```
pub fn refused_connection_from_event(
    event: &WindowsEvent,
    mappings: &[DeviceMapping],
) -> Option<RefusedConnection> {
    if event.id != REFUSED_CONNECTION_EVENT_ID {
        return None;
    }
    // `event_field` returns the named data value or empty text when the event lacks it.
    // `match` reads the direction code; unknown codes mean this event is not a connection.
    let direction: Direction = match event_field(event, "Direction").as_str() {
        DIRECTION_INBOUND_CODE => Direction::Incoming,
        DIRECTION_OUTBOUND_CODE => Direction::Outgoing,
        _ => return None,
    };
    let source_port: u16 = event_field(event, "SourcePort").parse().ok()?;
    let dest_port: u16 = event_field(event, "DestPort").parse().ok()?;
    let protocol_number: u8 = event_field(event, "Protocol").parse().ok()?;
    let protocol: ConnectionProtocol = match protocol_number {
        PROTOCOL_TCP_NUMBER => ConnectionProtocol::Tcp,
        PROTOCOL_UDP_NUMBER => ConnectionProtocol::Udp,
        other => ConnectionProtocol::Other(other),
    };
    // Inbound traffic arrives at this PC: the destination is here and the source is the other side.
    let (local_address, local_port, remote_port, remote_address) = match direction {
        Direction::Incoming => (
            event_field(event, "DestAddress"),
            dest_port,
            source_port,
            event_field(event, "SourceAddress"),
        ),
        Direction::Outgoing => (
            event_field(event, "SourceAddress"),
            source_port,
            dest_port,
            event_field(event, "DestAddress"),
        ),
    };
    let application: String = event_field(event, "Application");
    let program: String = drive_letter_path(application.as_str(), mappings);
    // `event_field` returns empty text when an older Windows event lacks FilterOrigin.
    let origin_text: String = event_field(event, "FilterOrigin").trim().to_string();
    // What: `if origin_text.is_empty()` builds `None`; otherwise `Some(...)` owns the origin text.
    // Why: Older Windows versions omit FilterOrigin and the rule matching fallback must see that.
    let filter_origin: Option<String> = if origin_text.is_empty() {
        None
    } else {
        Some(origin_text)
    };
    return Some(RefusedConnection {
        time: event.time.clone(),
        program,
        direction,
        local_address,
        local_port,
        remote_port,
        protocol,
        remote_address,
        filter_origin,
    });
}

/// What:
///     `recent_refused_query` builds the XPath filter for event 5157 within a time span.
///     `std::time::Duration` is a positive span of time from the caller.
/// Why:
///     The event log query filters by event number and age so Windows sends only recent refusals.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function recentRefusedQuery(within: Duration): string
/// ```
pub fn recent_refused_query(within: std::time::Duration) -> String {
    // `as_millis` turns the span into the milliseconds Windows' timediff compares.
    let millis: u128 = within.as_millis();
    // `format!` builds the filter string in owned text.
    return format!(
        "*[System[(EventID={REFUSED_CONNECTION_EVENT_ID}) and TimeCreated[timediff(@SystemTime) <= {millis}]]]"
    );
}

/// What:
///     `mod tests` declares `src/refused_connection_tests.rs` as this file's sidecar test module,
///     wired in only while tests are built through `#[cfg(test)]`.
/// Why:
///     Its controls turn parsed 5157 events into refused connections,
///     covering outbound and inbound direction and an unknown protocol.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // `refused_connection_tests.rs` beside `refused_connection.rs`.
/// ```
#[cfg(test)]
#[path = "refused_connection_tests.rs"]
mod tests;
