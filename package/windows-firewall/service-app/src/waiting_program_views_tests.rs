//! Controls for turning listening rows into the read channel's waiting-program value.

/// What:
///     `super::*` brings the waiting-program mapper of `waiting_program_views.rs` into this
///     test file:
///     `listening_protocol_matches` and `waiting_program_views`,
///     private names included.
/// Why:
///     The controls turn listening rows into read-channel waiting-program rows and check
///     which protocols and rows are kept.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import * as waitingProgramViews from './waiting_program_views.ts';
/// ```
use super::*;
/// What:
///     `wfwc_windows_access::ListeningProtocol` names the protocol of one listening row.
/// Why:
///     The fixture rows carry TCP or UDP and the mapper must filter on it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { ListeningProtocol } from 'wfwc-windows-access';
/// ```
use wfwc_windows_access::listening_table::ListeningProtocol;

/// Builds one listening row for these tests.
fn listener(
    port: u16,
    protocol: ListeningProtocol,
    program: ListeningProgram,
    services: Vec<String>,
) -> ListeningPort {
    return ListeningPort {
        port,
        protocol,
        program,
        this_computer_only: false,
        services,
    };
}

/// An unnamed listener on the asked port becomes a row whose program is `None`,
/// never no row at all.
#[test]
fn unnamed_listener_is_returned_without_a_program() {
    let rows: Vec<ListeningPort> = vec![listener(
        18080,
        ListeningProtocol::Tcp,
        ListeningProgram::Unnamed,
        Vec::new(),
    )];
    let views: Vec<WaitingProgramView> =
        waiting_program_views(rows.as_slice(), 18080, PortProtocol::Tcp);
    assert_eq!(
        views,
        vec![WaitingProgramView {
            port: 18080,
            program: None,
            services: Vec::new(),
        }]
    );
}

/// A shared host keeps its full path and its Windows service names.
#[test]
fn svchost_listener_carries_path_and_service_names() {
    let path: String = r"C:\Windows\System32\svchost.exe".to_string();
    let services: Vec<String> = vec![
        "RPC Endpoint Mapper".to_string(),
        "Remote Procedure Call (RPC)".to_string(),
    ];
    let rows: Vec<ListeningPort> = vec![listener(
        135,
        ListeningProtocol::Tcp,
        ListeningProgram::Named(path.clone()),
        services.clone(),
    )];
    let views: Vec<WaitingProgramView> =
        waiting_program_views(rows.as_slice(), 135, PortProtocol::Tcp);
    assert_eq!(
        views,
        vec![WaitingProgramView {
            port: 135,
            program: Some(WindowsPath::new(path.as_str())),
            services,
        }]
    );
}

/// Other ports and the other protocol are left out.
#[test]
fn listeners_of_other_ports_and_protocols_are_left_out() {
    let rows: Vec<ListeningPort> = vec![
        listener(
            18081,
            ListeningProtocol::Tcp,
            ListeningProgram::Named(r"C:\Apps\other.exe".to_string()),
            Vec::new(),
        ),
        listener(
            18080,
            ListeningProtocol::Udp,
            ListeningProgram::Named(r"C:\Apps\udp.exe".to_string()),
            Vec::new(),
        ),
    ];
    let views: Vec<WaitingProgramView> =
        waiting_program_views(rows.as_slice(), 18080, PortProtocol::Tcp);
    assert!(views.is_empty());
}
