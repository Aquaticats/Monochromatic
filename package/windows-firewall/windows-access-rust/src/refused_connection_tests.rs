//! Controls for turning a parsed Security event 5157 into a refused connection.

/// What:
///     `use super::*;` pulls every name of the file `refused_connection.rs` into this test module,
///     including its private direction codes and `refused_connection_from_event`.
/// Why:
///     The controls below pass those codes as test event fields
///     and read the parser's answer directly from the same module.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import * as refusedConnection from './refused_connection.ts';
/// ```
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
    // `BTreeMap::new()` starts the field map empty; keys are sorted,
    // unlike a `HashMap` where order would vary between runs.
    let mut data: BTreeMap<String, String> = BTreeMap::new();
    for (name, value) in fields {
        // What:     `.to_string()` copies each borrowed `&str` from the test's literal list
        //           into an owned `String` the map can keep.
        // Why:      `WindowsEvent` owns its field names and values.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // data.set(name, value);
        // ```
        data.insert(name.to_string(), value.to_string());
    }
    // `return WindowsEvent { ... }` builds the event value:
    // `id` is the shorthand field, `time` is an owned timestamp text,
    // and `data` moves the map into the struct.
    return WindowsEvent {
        id,
        time: "2026-12-22T19:29:47.0878197Z".to_string(),
        data,
    };
}

/// One mapping from a device path to drive `C`.
fn mappings() -> Vec<DeviceMapping> {
    // `vec![...]` builds a heap list of one mapping,
    // and `.to_string()` copies the device path into an owned `String`.
    return vec![DeviceMapping {
        device: r"\Device\HarddiskVolume2".to_string(),
        drive_letter: 'C',
    }];
}

/// An outbound refusal names the source as local and the destination as the other side.
#[test]
fn outbound_refusal_reads_both_ports_and_remote_address() {
    // What:     `event(5157, &[...])` builds a parsed event from a fixed field list;
    //           `&` lends the list of pairs to the call instead of moving it.
    // Why:      These controls have no event log, so they feed the parser one event by hand.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const parsed = event(5157, [['Application', '...'], ['Direction', '%%14593'], ...]);
    // ```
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
    // What:     `refused_connection_from_event(&parsed, &mappings())` lends the event and the mapping list
    //           and `.expect("...")` unwraps the `Option`, panicking with that message if it is `None`.
    // Why:      A well-formed 5157 event must parse, so `None` would be a bug.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const found = refusedConnectionFromEvent(parsed, mappings())!;
    // ```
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
    // `None` is the absent `Option` variant; `assert_eq!` compares the parser's answer against it.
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
    // `ConnectionProtocol::Other(1)` is the enum variant that keeps a protocol number
    // outside `Tcp` and `Udp`, here 1 (ICMP).
    let found: RefusedConnection =
        refused_connection_from_event(&parsed, &mappings()).expect("the event is a refusal");
    assert_eq!(found.protocol, ConnectionProtocol::Other(1));
}

/// The recent query names event 5157 and the span in milliseconds.
#[test]
fn recent_query_names_event_and_milliseconds() {
    // `Duration::from_secs(3)` builds the three-second look-back span
    // that the query below turns into milliseconds.
    let query: String = recent_refused_query(std::time::Duration::from_secs(3));
    assert_eq!(
        query,
        "*[System[(EventID=5157) and TimeCreated[timediff(@SystemTime) <= 3000]]]"
    );
}

/// The event's filter origin and local address are read for matching rules.
#[test]
fn filter_origin_and_local_address_are_kept() {
    let parsed: WindowsEvent = event(
        5157,
        &[
            ("Direction", DIRECTION_OUTBOUND_CODE),
            ("SourceAddress", "10.0.2.15"),
            ("SourcePort", "50000"),
            ("DestAddress", "1.1.1.1"),
            ("DestPort", "80"),
            ("Protocol", "6"),
            ("FilterOrigin", "trial-win-block"),
        ],
    );
    let found: RefusedConnection =
        refused_connection_from_event(&parsed, &mappings()).expect("the event is a refusal");
    assert_eq!(found.local_address, "10.0.2.15");
    assert_eq!(found.filter_origin, Some("trial-win-block".to_string()));
    let old_event: WindowsEvent = event(
        5157,
        &[
            ("Direction", DIRECTION_OUTBOUND_CODE),
            ("SourceAddress", "10.0.2.15"),
            ("SourcePort", "50000"),
            ("DestAddress", "1.1.1.1"),
            ("DestPort", "80"),
            ("Protocol", "6"),
        ],
    );
    let old: RefusedConnection =
        refused_connection_from_event(&old_event, &mappings()).expect("the event is a refusal");
    assert_eq!(old.filter_origin, None);
}
