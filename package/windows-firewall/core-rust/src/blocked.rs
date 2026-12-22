//! Connections Windows refused,
//! read from the security log.
//!
//! Windows records them only while the "Filtering Platform Connection" audit records failures;
//! `audit.rs` reads and sets that.

/// What:
///     `use crate::error::Result;` imports `Result` from the sibling module `crate::error::Result` inside this crate.
/// Why:
///     This file needs `Result` for its job:
///     Connections Windows refused,
///     read from the security log.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { Result } from './error';
/// ```
use crate::error::Result;
/// What:
///     `use crate::event_xml::WindowsEvent;` imports `WindowsEvent` from the sibling module `crate::event_xml::WindowsEvent` inside this crate.
/// Why:
///     This file needs `WindowsEvent` for its job:
///     Connections Windows refused,
///     read from the security log.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { WindowsEvent } from './event_xml';
/// ```
use crate::event_xml::WindowsEvent;
/// What:
///     `use crate::model::{ Direction, PROTOCOL_UDP, };` imports `Direction`,
///     `PROTOCOL_UDP` from the sibling module `crate::model` inside this crate.
/// Why:
///     This file needs `Direction`,
///     `PROTOCOL_UDP` for its job:
///     Connections Windows refused,
///     read from the security log.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { Direction, PROTOCOL_UDP } from './model';
/// ```
use crate::model::{
    Direction,
    PROTOCOL_UDP,
};

/// One refused connection attempt,
/// or a run of identical ones.
#[derive(Debug, Clone, PartialEq, Eq, serde::Serialize)]
pub struct Blocked {
    /// When the newest attempt happened.
    pub last: String,
    /// How many attempts were identical.
    pub times: usize,
    /// The program,
    /// as a drive-letter path where one exists.
    pub program: String,
    /// Whether the other side was calling in or this computer was calling out.
    pub direction: Direction,
    /// The other computer's address.
    pub remote_address: String,
    /// How many different addresses were involved;
    /// `remote_address` is the newest.
    pub addresses: usize,
    /// Those addresses,
    /// to count each once.
    #[serde(skip)]
    pub seen: std::collections::BTreeSet<String>,
    /// The port that identifies the service:
    /// this computer's when inbound,
    /// the other's when outbound.
    pub port: String,
    /// IP protocol number.
    pub protocol: i32,
}

/// Turn one event 5157 or 5152 into a refused connection,
/// if it describes one.
///
/// `resolve` turns the kernel path in the event into a drive-letter path.
fn read_event(
    event: &WindowsEvent,
    resolve: &dyn Fn(&str) -> String,
    is_local: &dyn Fn(&str) -> bool,
) -> Option<Blocked> {
    let value = |name: &str| return event.data.get(name).cloned().unwrap_or_default();
    let direction = match value("Direction").as_str() {
        "%%14592" => Direction::In,
        "%%14593" => Direction::Out,
        _ => return None,
    };
    // The event names the two ends "source" and "destination" from the packet's point of view.
    // Which end is this computer is decided by the addresses, not by the field names.
    let here_is_destination = is_local(&value("DestAddress"));
    let here_is_source = is_local(&value("SourceAddress"));
    // The packet's direction decides only when the addresses cannot.
    let local_is_destination = if here_is_destination == here_is_source {
        direction == Direction::In
    } else {
        here_is_destination
    };
    let (local_port, remote_address, remote_port) = if local_is_destination {
        (
            value("DestPort"),
            value("SourceAddress"),
            value("SourcePort"),
        )
    } else {
        (value("SourcePort"), value("DestAddress"), value("DestPort"))
    };
    return Some(Blocked {
        last: event.time.clone(),
        times: 1,
        program: resolve(&value("Application")),
        direction,
        addresses: 1,
        seen: std::collections::BTreeSet::from([remote_address.clone()]),
        remote_address,
        port: match direction {
            Direction::In => local_port,
            Direction::Out => remote_port,
        },
        protocol: value("Protocol").parse().unwrap_or(PROTOCOL_UDP),
    });
}

/// Fold identical attempts together,
/// keeping the newest-first order of the input.
pub fn summarize(
    events: &[WindowsEvent],
    resolve: &dyn Fn(&str) -> String,
    is_local: &dyn Fn(&str) -> bool,
) -> Vec<Blocked> {
    let mut list: Vec<Blocked> = Vec::new();
    for found in events
        .iter()
        .filter_map(|event| return read_event(event, resolve, is_local))
    {
        let same = list.iter_mut().find(|b| {
            return b.program == found.program
                && b.direction == found.direction
                && b.port == found.port
                && b.protocol == found.protocol;
        });
        match same {
            // One program trying many servers is one problem, not one per address.
            Some(existing) => {
                existing.times += 1;
                existing.seen.insert(found.remote_address);
                existing.addresses = existing.seen.len();
            }
            None => list.push(found),
        }
    }
    return list;
}

/// Refused connections newer than `within`,
/// reading at most `limit` events.
pub fn recent(
    within: std::time::Duration,
    limit: usize,
) -> Result<Vec<Blocked>> {
    let query = format!(
        "*[System[(EventID=5157) and TimeCreated[timediff(@SystemTime) <= {}]]]",
        within.as_millis()
    );
    let events = crate::event_log::newest("Security", &query, limit)?;
    return Ok(summarize(
        &events,
        &crate::system_text::drive_path,
        &is_this_computer,
    ));
}

/// What:
///     `mod tests;` declares the sidecar test module for this file.
/// Why:
///     It keeps tests in their own file and out of the shipped binary,
///     and the child module can reach private items in its parent.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // `blocked.test.ts` next to the source file; tests may import internal helpers.
/// ```
#[cfg(test)]
#[path = "blocked_tests.rs"]
mod tests;

/// Whether the address belongs to this computer:
/// only its own addresses can be bound.
fn is_this_computer(address: &str) -> bool {
    let Ok(parsed) = address.parse::<std::net::IpAddr>() else {
        return false;
    };
    return std::net::UdpSocket::bind((parsed, 0)).is_ok();
}

/// A short code for one kind of refused connection,
/// which stays the same as newer ones arrive.
pub fn code(entry: &Blocked) -> String {
    let text = format!(
        "{}|{:?}|{}|{}",
        entry.program, entry.direction, entry.port, entry.protocol
    );
    // FNV-1a: a lookup code, not a security measure.
    let mut hash: u32 = 0x811c_9dc5;
    for byte in text.bytes() {
        hash ^= u32::from(byte);
        hash = hash.wrapping_mul(0x0100_0193);
    }
    return format!("{:06x}", hash & 0x00ff_ffff);
}
