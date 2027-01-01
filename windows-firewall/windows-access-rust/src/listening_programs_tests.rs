//! Controls for turning raw listening rows into programs waiting on ports.

/// What:
///     `use super::*;` pulls every name of `listening_programs.rs` into this test module,
///     the function `listening_ports_from_rows` and the `ListeningPort`,
///     `ListeningProgram`,
///     `RawListener` and `ListeningProtocol` types
///     and any private helper.
/// Why:
///     The controls below map raw rows through that function and read the waiting programs back.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import * as listeningPrograms from './listening_programs.ts';
/// ```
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
    // `RawListener { ... }` names every field; `u16` is the 16-bit unsigned port number
    // (its siblings `u32` and `i32` would not fit the table's port field).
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
    // What:     `&|_pid| return ...` passes a closure that ignores its parameter
    //           (the leading `_` marks it unused); `&` lends the closure to the mapping call.
    // Why:      The mapping takes its two lookups as closures so Linux tests can replace them.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // listeningPortsFromRows(rows, (_pid) => ({ kind: 'unnamed' }), (_pid) => []);
    // ```
    let rows: Vec<RawListener> = vec![row(18080, 42)];
    let ports: Vec<ListeningPort> = listening_ports_from_rows(
        rows.as_slice(),
        &|_pid| return ListeningProgram::Unnamed,
        &|_pid| return Vec::new(),
    );
    // `Vec::new()` in the expected value is an empty service list.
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
    // `process_id: 4` is Windows' kernel process, so the outgoing lookup answers `System`.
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
    // `.to_string()` copies each borrowed service name into the owned `String` the list holds.
    let raw_services: Vec<String> = vec![
        "Remote Procedure Call (RPC)".to_string(),
        "Remote Procedure Call (RPC)".to_string(),
        "RPC Endpoint Mapper".to_string(),
    ];
    let ports: Vec<ListeningPort> = listening_ports_from_rows(
        rows.as_slice(),
        // The closure body is a block because it returns the `Named` variant with an owned path text;
        // `r"..."` is a raw string so the backslashes stay literal.
        &|_pid| {
            return ListeningProgram::Named(r"C:\Windows\System32\svchost.exe".to_string());
        },
        // `.clone()` hands the mapping an owned copy of the service list each time it asks.
        &|_pid| return raw_services.clone(),
    );
    assert_eq!(ports.len(), 1);
    // The expected service list is sorted and has the repeated name removed.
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
    // `Cell::new(0)` starts a counter the closure can change through a shared reference.
    let image_calls: Cell<u32> = Cell::new(0);
    let service_calls: Cell<u32> = Cell::new(0);
    let ports: Vec<ListeningPort> = listening_ports_from_rows(
        rows.as_slice(),
        // What:     `image_calls.set(image_calls.get() + 1)` reads the counter and writes it back one higher;
        //           `Cell` allows that through a shared reference, so the closure needs no exclusive borrow.
        // Why:      The test counts how many times the mapping asks for one process's image.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // let imageCalls = { value: 0 };
        // imageCalls.value += 1;
        // ```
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
    // `.get()` reads the final count; one lookup for two sockets of one process.
    assert_eq!(image_calls.get(), 1);
    assert_eq!(service_calls.get(), 1);
}
