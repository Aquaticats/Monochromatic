//! Controls for turning raw listening rows into programs waiting on ports.

/// Everything in the file under test,
/// its private names included.
use super::*;
/// What:
///     `std::cell::Cell` counts calls without needing exclusive access in a shared closure.
/// Why:
///     The cache test proves one process is looked up once across several ports.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// let calls = { value: 0 };
/// ```
use std::cell::Cell;

/// One raw row builder keeps these tests about the row mapping instead of table bytes.
fn row(
    port: u16,
    process_id: u32,
) -> RawListener {
    return RawListener {
        port,
        protocol: ListeningProtocol::Tcp,
        process_id,
        this_computer_only: false,
    };
}

/// A row whose process image Windows refuses to name stays in the list as unnamed.
#[test]
fn unnamed_process_listener_is_kept() {
    let rows: Vec<RawListener> = vec![row(18080, 42)];
    let ports: Vec<ListeningPort> = listening_ports_from_rows(
        rows.as_slice(),
        &|_pid| return ListeningProgram::Unnamed,
        &|_pid| return Vec::new(),
    );
    assert_eq!(
        ports,
        vec![ListeningPort {
            port: 18080,
            protocol: ListeningProtocol::Tcp,
            program: ListeningProgram::Unnamed,
            this_computer_only: false,
            services: Vec::new(),
        }]
    );
}

/// The system process maps to its own kind so no caller mistakes it for a program file.
#[test]
fn system_process_maps_to_system() {
    let rows: Vec<RawListener> = vec![row(445, 4)];
    let ports: Vec<ListeningPort> = listening_ports_from_rows(
        rows.as_slice(),
        &|_pid| return ListeningProgram::System,
        &|_pid| return Vec::new(),
    );
    assert_eq!(ports.len(), 1);
    assert_eq!(ports[0].program, ListeningProgram::System);
}

/// Service names arrive sorted and without repeats,
/// so the same process prints the same words each time.
#[test]
fn service_names_are_sorted_and_distinct() {
    let rows: Vec<RawListener> = vec![row(135, 900)];
    let raw_services: Vec<String> = vec![
        "Remote Procedure Call (RPC)".to_string(),
        "Remote Procedure Call (RPC)".to_string(),
        "RPC Endpoint Mapper".to_string(),
    ];
    let ports: Vec<ListeningPort> = listening_ports_from_rows(
        rows.as_slice(),
        &|_pid| {
            return ListeningProgram::Named(r"C:\Windows\System32\svchost.exe".to_string());
        },
        &|_pid| return raw_services.clone(),
    );
    assert_eq!(ports.len(), 1);
    assert_eq!(
        ports[0].services,
        vec![
            "RPC Endpoint Mapper".to_string(),
            "Remote Procedure Call (RPC)".to_string()
        ]
    );
}

/// Several sockets of one process ask for its program and services only once.
#[test]
fn one_process_is_looked_up_once_for_several_ports() {
    let rows: Vec<RawListener> = vec![row(135, 900), row(445, 900)];
    let image_calls: Cell<u32> = Cell::new(0);
    let service_calls: Cell<u32> = Cell::new(0);
    let ports: Vec<ListeningPort> = listening_ports_from_rows(
        rows.as_slice(),
        &|_pid| {
            image_calls.set(image_calls.get() + 1);
            return ListeningProgram::Named(r"C:\Windows\System32\svchost.exe".to_string());
        },
        &|_pid| {
            service_calls.set(service_calls.get() + 1);
            return vec!["Remote Procedure Call (RPC)".to_string()];
        },
    );
    assert_eq!(ports.len(), 2);
    assert_eq!(image_calls.get(), 1);
    assert_eq!(service_calls.get(), 1);
}
