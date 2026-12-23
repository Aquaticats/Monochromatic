//! What:
//!     Turning listening sockets and their owning process numbers into the programs waiting on ports,
//!     keeping a row whose program Windows will not name.
//! Why:
//!     Every row the port table reports is something waiting for visitors,
//!     so losing a program name must not lose the listener.

/// What:
///     `crate::listening_table::{ ListeningProtocol, RawListener }` are the parsed socket rows and their protocol.
/// Why:
///     The mapping takes rows from all four tables and keeps each port's protocol.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { ListeningProtocol, RawListener } from './listening_table.ts';
/// ```
use crate::listening_table::{
    ListeningProtocol,
    RawListener,
};
/// What:
///     `std::collections::HashMap` caches one program name and service list per process number.
///     Its sibling `BTreeMap` would add ordering the final sort already gives.
/// Why:
///     Several sockets of one process should not query Windows for the same process again.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in: `new Map()`.
/// ```
use std::collections::HashMap;

/// What:
///     `ListeningProgram` is what Windows told about the program owning a listening socket:
///     its full executable path,
///     that it is the system process with no program file,
///     or that Windows did not tell its name.
///     Its sibling is a plain `String`,
///     which would need a sentinel word for the last two cases.
/// Why:
///     A listener whose name an ordinary person may not read must stay a listener,
///     and the command must say a program waits without naming it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type ListeningProgram =
///   | { kind: 'named'; path: string }
///   | { kind: 'unnamed' }
///   | { kind: 'system' };
/// ```
#[derive(Clone, Debug, Eq, Ord, PartialEq, PartialOrd)]
pub enum ListeningProgram {
    /// Named carries the full path of the program file that owns the socket.
    Named(
        /// The full executable path Windows gave for this process.
        String,
    ),
    /// A process whose path Windows did not give,
    /// such as a process of the system account read by an ordinary person.
    Unnamed,
    /// The system process itself,
    /// which has no program file on disk.
    System,
}

/// What:
///     `ListeningPort` is one program waiting on a port:
///     the port,
///     its protocol,
///     what Windows told about the owning program,
///     whether only this computer can reach it,
///     and the Windows services running in that process.
///     Its sibling is a tuple of the same values,
///     which would not name each field at call sites.
/// Why:
///     A person opens a port for the program already waiting on it,
///     and a shared host names its Windows service when Windows tells it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type ListeningPort = {
///   port: number;
///   protocol: ListeningProtocol;
///   program: ListeningProgram;
///   thisComputerOnly: boolean;
///   services: string[];
/// };
/// ```
#[derive(Clone, Debug, Eq, Ord, PartialEq, PartialOrd)]
pub struct ListeningPort {
    /// The local port number.
    pub port: u16,
    /// Whether the port waits on TCP or UDP.
    pub protocol: ListeningProtocol,
    /// What Windows told about the program owning the socket.
    pub program: ListeningProgram,
    /// True when the socket is reachable only from this computer.
    pub this_computer_only: bool,
    /// The Windows services running in the owning process,
    /// sorted and without repeats,
    /// empty when Windows does not tell them.
    pub services: Vec<String>,
}

/// What:
///     `listening_ports_from_rows` builds one `ListeningPort` per raw socket row,
///     keeping every row even when its process cannot be named,
///     caching the program and service lookup per process number,
///     then sorting and removing duplicates.
/// Why:
///     The decision has no Windows call,
///     so Linux tests can prove unnamed and system rows are kept and service names are carried.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function listeningPortsFromRows(
///   rows: RawListener[],
///   imageForPid: (pid: number) => ListeningProgram,
///   servicesForPid: (pid: number) => string[],
/// ): ListeningPort[]
/// ```
pub fn listening_ports_from_rows(
    rows: &[RawListener],
    image_for_pid: &dyn Fn(u32) -> ListeningProgram,
    services_for_pid: &dyn Fn(u32) -> Vec<String>,
) -> Vec<ListeningPort> {
    // `HashMap::new()` starts an empty cache from process number to its program and services.
    let mut cache: HashMap<u32, (ListeningProgram, Vec<String>)> = HashMap::new();
    // `Vec::new()` starts an empty owned list of listening ports.
    let mut ports: Vec<ListeningPort> = Vec::new();
    for row in rows {
        // `match` clones the cached values for a process already looked up or asks Windows once.
        let (program, services): (ListeningProgram, Vec<String>) = match cache.get(&row.process_id)
        {
            Some(cached) => (cached.0.clone(), cached.1.clone()),
            None => {
                let found_program: ListeningProgram = image_for_pid(row.process_id);
                let mut found_services: Vec<String> = services_for_pid(row.process_id);
                found_services.sort();
                found_services.dedup();
                cache.insert(
                    row.process_id,
                    (found_program.clone(), found_services.clone()),
                );
                (found_program, found_services)
            }
        };
        // `ListeningPort { ... }` keeps the port and protocol even when `program` is unnamed.
        ports.push(ListeningPort {
            port: row.port,
            protocol: row.protocol,
            program,
            this_computer_only: row.this_computer_only,
            services,
        });
    }
    ports.sort();
    ports.dedup();
    return ports;
}

/// What:
///     `mod tests` declares `src/listening_programs_tests.rs` as this file's sidecar test module,
///     wired in only while tests are built through `#[cfg(test)]`.
/// Why:
///     Its controls map raw rows to named,
///     unnamed and system listeners and check that one process is looked up once across several ports.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // `listening_programs_tests.rs` beside `listening_programs.rs`.
/// ```
#[cfg(test)]
#[path = "listening_programs_tests.rs"]
mod tests;
