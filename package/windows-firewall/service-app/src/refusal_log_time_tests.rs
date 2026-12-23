//! Controls for keeping only log refusals older than the live watch began.

/// What:
///     `crate::refusal_log_time::{ iso_time_to_unix_seconds, log_connections_before }` are the tested rules.
/// Why:
///     A refusal before and one after the watch must be counted once each.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { isoTimeToUnixSeconds, logConnectionsBefore } from './refusal_log_time.ts';
/// ```
use crate::refusal_log_time::{
    iso_time_to_unix_seconds,
    log_connections_before,
};
/// What:
///     `wfwc_rule_core::Direction` and `wfwc_windows_access::{ ConnectionProtocol, RefusedConnection }` build rows.
/// Why:
///     The controls make one refusal before and one after the watch moment.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { Direction } from 'wfwc_rule_core';
/// import { ConnectionProtocol, RefusedConnection } from 'wfwc-windows-access';
/// ```
use wfwc_rule_core::Direction;
use wfwc_windows_access::{
    ConnectionProtocol,
    RefusedConnection,
};

fn refused(time: &str) -> RefusedConnection {
    return RefusedConnection {
        time: time.to_string(),
        program: r"C:\wfwc-demo\folders\f49\prog01.exe".to_string(),
        direction: Direction::Outgoing,
        local_address: "127.0.0.1".to_string(),
        local_port: 50000,
        remote_port: 443,
        protocol: ConnectionProtocol::Tcp,
        remote_address: "1.1.1.1".to_string(),
        filter_origin: None,
    };
}

/// Windows event times compare as Unix seconds,
/// including the measured fraction text.
#[test]
fn iso_time_parses_windows_event_text() {
    assert_eq!(
        iso_time_to_unix_seconds("2026-12-22T19:29:47.0878197Z"),
        Some(1_797_967_787)
    );
}

/// One refusal before the watch stays in the log set and one after does not.
#[test]
fn log_keeps_only_refusals_older_than_the_watch() {
    let watch_start: i64 = 1_800_000_000;
    let before: RefusedConnection = refused("2027-01-15T07:59:59Z");
    let after: RefusedConnection = refused("2027-01-15T08:00:01Z");
    let rows: Vec<RefusedConnection> = Vec::from([before.clone(), after]);
    let kept: Vec<RefusedConnection> = log_connections_before(rows.as_slice(), watch_start);
    assert_eq!(kept, Vec::from([before]));
}
