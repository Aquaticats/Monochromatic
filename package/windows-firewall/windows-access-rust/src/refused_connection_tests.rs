//! Controls for turning a parsed Security event 5157 into a refused connection.

/// Everything in the file under test,
/// its private names included.
use super::*;

/// What:
///     `BTreeMap` holds the named event fields of a test event.
/// Why:
///     The tests build `WindowsEvent` values by hand without XML.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in: `new Map([["Name", "value"]])`.
/// ```
use std::collections::BTreeMap;

/// Build one event with the given number and fields.
fn event(
    id: u32,
    fields: &[(&str, &str)],
) -> WindowsEvent {
    let mut data: BTreeMap<String, String> = BTreeMap::new();
    for (name, value) in fields {
        data.insert(name.to_string(), value.to_string());
    }
    return WindowsEvent {
        id,
        time: "2026-12-22T19:29:47.0878197Z".to_string(),
        data,
    };
}

/// One mapping from a device path to drive `C`.
fn mappings() -> Vec<DeviceMapping> {
    return vec![DeviceMapping {
        device: r"\Device\HarddiskVolume2".to_string(),
        drive_letter: 'C',
    }];
}

/// An outbound refusal names the source as local and the destination as the other side.
#[test]
fn outbound_refusal_reads_both_ports_and_remote_address() {
    let parsed: WindowsEvent = event(
        5157,
        &[
            (
                "Application",
                r"\device\harddiskvolume2\windows\system32\cmd.exe",
            ),
            ("Direction", DIRECTION_OUTBOUND_CODE),
            ("SourceAddress", "10.0.2.15"),
            ("SourcePort", "49790"),
            ("DestAddress", "192.0.2.1"),
            ("DestPort", "81"),
            ("Protocol", "6"),
        ],
    );
    let found: RefusedConnection =
        refused_connection_from_event(&parsed, &mappings()).expect("the event is a refusal");
    assert_eq!(found.program, r"C:\windows\system32\cmd.exe");
    assert_eq!(found.direction, Direction::Outgoing);
    assert_eq!(found.local_port, 49790);
    assert_eq!(found.remote_port, 81);
    assert_eq!(found.remote_address, "192.0.2.1");
    assert_eq!(found.protocol, ConnectionProtocol::Tcp);
    assert_eq!(found.time, parsed.time);
}

/// An inbound refusal names the destination as local and the source as the other side.
#[test]
fn inbound_refusal_swaps_local_and_remote_sides() {
    let parsed: WindowsEvent = event(
        5157,
        &[
            ("Application", r"\device\harddiskvolume2\server.exe"),
            ("Direction", DIRECTION_INBOUND_CODE),
            ("SourceAddress", "192.0.2.9"),
            ("SourcePort", "50000"),
            ("DestAddress", "10.0.2.15"),
            ("DestPort", "25565"),
            ("Protocol", "17"),
        ],
    );
    let found: RefusedConnection =
        refused_connection_from_event(&parsed, &mappings()).expect("the event is a refusal");
    assert_eq!(found.direction, Direction::Incoming);
    assert_eq!(found.local_port, 25565);
    assert_eq!(found.remote_port, 50000);
    assert_eq!(found.remote_address, "192.0.2.9");
    assert_eq!(found.protocol, ConnectionProtocol::Udp);
}

/// Another event number,
/// another direction code or a bad port yields no connection.
#[test]
fn other_events_and_bad_fields_are_ignored() {
    let other_id: WindowsEvent = event(5152, &[("Direction", DIRECTION_OUTBOUND_CODE)]);
    assert_eq!(refused_connection_from_event(&other_id, &mappings()), None);
    let other_direction: WindowsEvent = event(5157, &[("Direction", "%%1")]);
    assert_eq!(
        refused_connection_from_event(&other_direction, &mappings()),
        None
    );
    let bad_port: WindowsEvent = event(
        5157,
        &[
            ("Direction", DIRECTION_OUTBOUND_CODE),
            ("SourcePort", "not-a-port"),
            ("DestPort", "81"),
            ("Protocol", "6"),
        ],
    );
    assert_eq!(refused_connection_from_event(&bad_port, &mappings()), None);
}

/// An unknown protocol number is kept as `Other`.
#[test]
fn unknown_protocol_is_kept() {
    let parsed: WindowsEvent = event(
        5157,
        &[
            ("Direction", DIRECTION_OUTBOUND_CODE),
            ("SourcePort", "1"),
            ("DestPort", "2"),
            ("Protocol", "1"),
        ],
    );
    let found: RefusedConnection =
        refused_connection_from_event(&parsed, &mappings()).expect("the event is a refusal");
    assert_eq!(found.protocol, ConnectionProtocol::Other(1));
}

/// The recent query names event 5157 and the span in milliseconds.
#[test]
fn recent_query_names_event_and_milliseconds() {
    let query: String = recent_refused_query(std::time::Duration::from_secs(3));
    assert_eq!(
        query,
        "*[System[(EventID=5157) and TimeCreated[timediff(@SystemTime) <= 3000]]]"
    );
}
