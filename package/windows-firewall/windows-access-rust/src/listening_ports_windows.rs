//! What:
//!     Listing the programs waiting on TCP and UDP ports.
//! Why:
//!     A person trying to open or allow a port needs the program already waiting on it.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! export type ListeningPort = { port: number; protocol: ListeningProtocol; program: ListeningProgram; thisComputerOnly: boolean; services: string[] };
//! export function listeningPorts(): ListeningPort[]
//! ```

/// What:
///     `crate::com::win32_error` turns a Win32 error number into this crate's error value.
/// Why:
///     The IP Helper table calls return a Win32 error number instead of a result.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { win32Error } from './com.ts';
/// ```
use crate::com::win32_error;
/// What:
///     `crate::error::AccessError` is this crate's one error value.
/// Why:
///     A failed table fetch is returned with the operation and Windows' message.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { AccessError } from './error.ts';
/// ```
use crate::error::AccessError;
/// What:
///     `crate::listening_programs::listening_ports_from_rows` maps raw rows to listeners without Windows calls.
/// Why:
///     The mapping keeps unnamed processes and reads services once per process.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { listeningPortsFromRows } from './listening_programs.ts';
/// ```
use crate::listening_programs::listening_ports_from_rows;
/// What:
///     `crate::listening_programs::{ ListeningPort, ListeningProgram }`
///     are the plain listener values and program states.
/// Why:
///     Callers of this Windows module import the listener types from here.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export { ListeningPort, ListeningProgram } from './listening_programs.ts';
/// ```
pub use crate::listening_programs::{
    ListeningPort,
    ListeningProgram,
};
/// What:
///     `crate::listening_table::{ RawListener, parse_tcp4_listeners, parse_tcp6_listeners, parse_udp4_listeners, parse_udp6_listeners }`
///     parse the four raw tables into ports and process numbers.
/// Why:
///     The byte parsing has no Windows call and is tested on Linux.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { RawListener, parseTcp4Listeners, parseTcp6Listeners, parseUdp4Listeners, parseUdp6Listeners } from './listening_table.ts';
/// ```
use crate::listening_table::{
    RawListener,
    parse_tcp4_listeners,
    parse_tcp6_listeners,
    parse_udp4_listeners,
    parse_udp6_listeners,
};
/// What:
///     `crate::process_windows::process_image` turns a process number into its program path or unknown state.
/// Why:
///     A port listener is named by the program owning its process,
///     and Windows may refuse to name one of its system processes.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { processImage } from './process_windows.ts';
/// ```
use crate::process_windows::process_image;
/// What:
///     `crate::services_windows::services_by_process` lists the Windows services running in each process.
/// Why:
///     A listening `svchost.exe` tells the person which Windows service it is when Windows says.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { servicesByProcess } from './services_windows.ts';
/// ```
use crate::services_windows::services_by_process;
/// What:
///     `windows::Win32::Foundation::NO_ERROR` is the success value of a Win32 error-returning call.
/// Why:
///     The table calls report success as zero.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const NO_ERROR = 0;
/// ```
use windows::Win32::Foundation::NO_ERROR;
/// What:
///     `windows::Win32::NetworkManagement::IpHelper::{ GetExtendedTcpTable, GetExtendedUdpTable, TCP_TABLE_OWNER_PID_LISTENER, UDP_TABLE_OWNER_PID }`
///     fetch the listening TCP and bound UDP tables with owning process numbers.
/// Why:
///     These APIs report ports and their process numbers without parsing netstat text.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Native FFI bindings to the IP Helper table APIs.
/// ```
use windows::Win32::NetworkManagement::IpHelper::{
    GetExtendedTcpTable,
    GetExtendedUdpTable,
    TCP_TABLE_OWNER_PID_LISTENER,
    UDP_TABLE_OWNER_PID,
};
/// What:
///     `windows::Win32::Networking::WinSock::{ AF_INET, AF_INET6 }` choose the IPv4 or IPv6 table.
/// Why:
///     Windows returns IPv4 and IPv6 listeners in separate tables.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Native FFI address-family constants.
/// ```
use windows::Win32::Networking::WinSock::{
    AF_INET,
    AF_INET6,
};

/// What:
///     `TABLE_MARGIN_BYTES` is extra room added after asking Windows for the table size.
/// Why:
///     A table can grow between the size probe and the fetching call.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const TABLE_MARGIN_BYTES = 4096;
/// ```
const TABLE_MARGIN_BYTES: u32 = 4096;

/// What:
///     `listening_ports` returns every listening TCP port and bound UDP port,
///     sorted and without duplicates,
///     keeping rows whose program Windows will not name.
/// Why:
///     Opening a port needs the program already waiting on it,
///     and dropping an unnamed listener would tell the person nothing waits.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function listeningPorts(): ListeningPort[]
/// ```
pub fn listening_ports() -> Result<Vec<ListeningPort>, AccessError> {
    // `Vec::new()` starts an empty list of raw table rows.
    let mut raw: Vec<RawListener> = Vec::new();
    raw.extend(parse_tcp4_listeners(
        tcp_table(AF_INET.0.into())?.as_slice(),
    ));
    raw.extend(parse_tcp6_listeners(
        tcp_table(AF_INET6.0.into())?.as_slice(),
    ));
    raw.extend(parse_udp4_listeners(
        udp_table(AF_INET.0.into())?.as_slice(),
    ));
    raw.extend(parse_udp6_listeners(
        udp_table(AF_INET6.0.into())?.as_slice(),
    ));
    // `services_by_process` reads all active services once for every listener row.
    let services = services_by_process();
    // `listening_ports_from_rows` keeps unnamed rows and caches one lookup per process number.
    let ports: Vec<ListeningPort> =
        listening_ports_from_rows(raw.as_slice(), &|pid| return process_image(pid), &|pid| {
            return match services.get(&pid) {
                Some(names) => names.clone(),
                None => Vec::new(),
            };
        });
    return Ok(ports);
}

/// What:
///     `tcp_table` fetches one IPv4 or IPv6 listening TCP table.
/// Why:
///     The TCP listener table is read in two address families.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function tcpTable(family: number): Uint8Array
/// ```
fn tcp_table(family: u32) -> Result<Vec<u8>, AccessError> {
    // `0` starts the byte count the size probe reports.
    let mut size: u32 = 0;
    // SAFETY: a first call with no buffer only reports the size needed.
    let _probe: u32 = unsafe {
        GetExtendedTcpTable(
            None,
            &mut size,
            false,
            family,
            TCP_TABLE_OWNER_PID_LISTENER,
            0,
        )
    };
    // `saturating_add` leaves room for a table that grew between the two calls.
    let capacity: u32 = size.saturating_add(TABLE_MARGIN_BYTES);
    // `vec![0u8; ...]` allocates the buffer the second call fills.
    let mut buffer: Vec<u8> = vec![0u8; capacity as usize];
    // SAFETY: the buffer holds `capacity` bytes and `size` receives the used count.
    let code: u32 = unsafe {
        GetExtendedTcpTable(
            Some(buffer.as_mut_ptr().cast()),
            &mut size,
            false,
            family,
            TCP_TABLE_OWNER_PID_LISTENER,
            0,
        )
    };
    if code != NO_ERROR.0 {
        return Err(win32_error("GetExtendedTcpTable", code));
    }
    buffer.truncate(size as usize);
    return Ok(buffer);
}

/// What:
///     `udp_table` fetches one IPv4 or IPv6 bound UDP table.
/// Why:
///     Programs bound to UDP ports are read in two address families too.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function udpTable(family: number): Uint8Array
/// ```
fn udp_table(family: u32) -> Result<Vec<u8>, AccessError> {
    // `0` starts the byte count the size probe reports.
    let mut size: u32 = 0;
    // SAFETY: a first call with no buffer only reports the size needed.
    let _probe: u32 =
        unsafe { GetExtendedUdpTable(None, &mut size, false, family, UDP_TABLE_OWNER_PID, 0) };
    // `saturating_add` leaves room for a table that grew between the two calls.
    let capacity: u32 = size.saturating_add(TABLE_MARGIN_BYTES);
    // `vec![0u8; ...]` allocates the buffer the second call fills.
    let mut buffer: Vec<u8> = vec![0u8; capacity as usize];
    // SAFETY: the buffer holds `capacity` bytes and `size` receives the used count.
    let code: u32 = unsafe {
        GetExtendedUdpTable(
            Some(buffer.as_mut_ptr().cast()),
            &mut size,
            false,
            family,
            UDP_TABLE_OWNER_PID,
            0,
        )
    };
    if code != NO_ERROR.0 {
        return Err(win32_error("GetExtendedUdpTable", code));
    }
    buffer.truncate(size as usize);
    return Ok(buffer);
}

/// What:
///     `mod tests` declares `src/listening_ports_windows_tests.rs` as this file's sidecar test module,
///     wired in only while tests are built through `#[cfg(test)]`.
/// Why:
///     Its controls bind real sockets and list this process's listeners,
///     and read a Windows service listener.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // `listening_ports_windows_tests.rs` beside `listening_ports_windows.rs`.
/// ```
#[cfg(test)]
#[path = "listening_ports_windows_tests.rs"]
mod tests;
