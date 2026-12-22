//! Which program is waiting for connections on each port,
//! without `netstat`.

/// What:
///     `use windows::Win32::Foundation::{ CloseHandle, NO_ERROR, };` imports `CloseHandle`,
///     `NO_ERROR` from Microsoft's official `windows` crate binding for `windows::Win32::Foundation`,
///     the same Win32 API the firewall itself uses.
/// Why:
///     This file needs `CloseHandle`,
///     `NO_ERROR` for its job:
///     Which program is waiting for connections on each port,
///     without `netstat`.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // No built-in Node module; native FFI bindings to the same Win32 functions.
/// ```
use windows::Win32::Foundation::{
    CloseHandle,
    NO_ERROR,
};
/// What:
///     `use windows::Win32::NetworkManagement::IpHelper::{ GetExtendedTcpTable, GetExtendedUdpTable, TCP_TABLE_OWNER_PID_LISTENER, UDP_TABLE_OWNER_PID, };` imports `GetExtendedTcpTable`,
///     `GetExtendedUdpTable`,
///     `TCP_TABLE_OWNER_PID_LISTENER`,
///     `UDP_TABLE_OWNER_PID` from Microsoft's official `windows` crate binding for `windows::Win32::NetworkManagement::IpHelper`,
///     the same Win32 API the firewall itself uses.
/// Why:
///     This file needs `GetExtendedTcpTable`,
///     `GetExtendedUdpTable`,
///     `TCP_TABLE_OWNER_PID_LISTENER`,
///     `UDP_TABLE_OWNER_PID` for its job:
///     Which program is waiting for connections on each port,
///     without `netstat`.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // No built-in Node module; native FFI bindings to the same Win32 functions.
/// ```
use windows::Win32::NetworkManagement::IpHelper::{
    GetExtendedTcpTable,
    GetExtendedUdpTable,
    TCP_TABLE_OWNER_PID_LISTENER,
    UDP_TABLE_OWNER_PID,
};
/// What:
///     `use windows::Win32::Networking::WinSock::{ AF_INET, AF_INET6, };` imports `AF_INET`,
///     `AF_INET6` from Microsoft's official `windows` crate binding for `windows::Win32::Networking::WinSock`,
///     the same Win32 API the firewall itself uses.
/// Why:
///     This file needs `AF_INET`,
///     `AF_INET6` for its job:
///     Which program is waiting for connections on each port,
///     without `netstat`.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // No built-in Node module; native FFI bindings to the same Win32 functions.
/// ```
use windows::Win32::Networking::WinSock::{
    AF_INET,
    AF_INET6,
};
/// What:
///     `use windows::Win32::System::Threading::{ OpenProcess, PROCESS_NAME_WIN32, PROCESS_QUERY_LIMITED_INFORMATION, QueryFullProcessImageNameW, };` imports `OpenProcess`,
///     `PROCESS_NAME_WIN32`,
///     `PROCESS_QUERY_LIMITED_INFORMATION`,
///     `QueryFullProcessImageNameW` from Microsoft's official `windows` crate binding for `windows::Win32::System::Threading`,
///     the same Win32 API the firewall itself uses.
/// Why:
///     This file needs `OpenProcess`,
///     `PROCESS_NAME_WIN32`,
///     `PROCESS_QUERY_LIMITED_INFORMATION`,
///     `QueryFullProcessImageNameW` for its job:
///     Which program is waiting for connections on each port,
///     without `netstat`.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // No built-in Node module; native FFI bindings to the same Win32 functions.
/// ```
use windows::Win32::System::Threading::{
    OpenProcess,
    PROCESS_NAME_WIN32,
    PROCESS_QUERY_LIMITED_INFORMATION,
    QueryFullProcessImageNameW,
};
/// What:
///     `use windows::core::PWSTR;` imports `PWSTR` from Microsoft's official `windows` crate binding for `windows::core::PWSTR`,
///     the same Win32 API the firewall itself uses.
/// Why:
///     This file needs `PWSTR` for its job:
///     Which program is waiting for connections on each port,
///     without `netstat`.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // No built-in Node module; native FFI bindings to the same Win32 functions.
/// ```
use windows::core::PWSTR;

/// What:
///     `use crate::model::{ PROTOCOL_TCP, PROTOCOL_UDP, };` imports `PROTOCOL_TCP`,
///     `PROTOCOL_UDP` from the sibling module `crate::model` inside this crate.
/// Why:
///     This file needs `PROTOCOL_TCP`,
///     `PROTOCOL_UDP` for its job:
///     Which program is waiting for connections on each port,
///     without `netstat`.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { PROTOCOL_TCP, PROTOCOL_UDP } from './model';
/// ```
use crate::model::{
    PROTOCOL_TCP,
    PROTOCOL_UDP,
};

/// One port a program is waiting on.
#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord, serde::Serialize)]
pub struct Listener {
    /// Port number.
    pub port: u16,
    /// IP protocol number.
    pub protocol: i32,
    /// Path of the program,
    /// or `System` when Windows itself holds the port.
    pub program: String,
    /// True when only programs on this computer can reach it.
    pub this_computer_only: bool,
    /// Windows services running in the process.
    pub services: Vec<String>,
}

/// Where the port and process id sit in each table's rows,
/// and how long a row is.
struct Layout {
    /// Bytes per row.
    row: usize,
    /// Offset of the local address.
    address: usize,
    /// Offset of the local port,
    /// held in network byte order.
    port: usize,
    /// Offset of the owning process id.
    process: usize,
    /// Whether the address is IPv6.
    six: bool,
}

/// Row layouts from the `MIB_*ROW_OWNER_PID` structures.
const TCP4: Layout = Layout {
    row: 24,
    address: 4,
    port: 8,
    process: 20,
    six: false,
};
/// IPv6 TCP rows.
const TCP6: Layout = Layout {
    row: 56,
    address: 0,
    port: 20,
    process: 52,
    six: true,
};
/// IPv4 UDP rows.
const UDP4: Layout = Layout {
    row: 12,
    address: 0,
    port: 4,
    process: 8,
    six: false,
};
/// IPv6 UDP rows.
const UDP6: Layout = Layout {
    row: 28,
    address: 0,
    port: 20,
    process: 24,
    six: true,
};

/// Call a table function twice:
/// once for the size,
/// once for the rows.
fn table(fill: &dyn Fn(Option<*mut core::ffi::c_void>, *mut u32) -> u32) -> Vec<u8> {
    let mut size = 0u32;
    let _needed = fill(None, &mut size);
    // The table can grow between the two calls, so ask with room to spare.
    size = size.saturating_add(4096);
    let mut buffer = vec![0u8; size as usize];
    if fill(Some(buffer.as_mut_ptr().cast()), &mut size) != NO_ERROR.0 {
        return Vec::new();
    }
    return buffer;
}

/// Read the rows of one table into listeners.
fn rows(
    buffer: &[u8],
    layout: &Layout,
    protocol: i32,
    services: &std::collections::HashMap<u32, Vec<String>>,
    out: &mut Vec<Listener>,
) {
    let Some(count) = word(buffer, 0) else {
        return;
    };
    for index in 0..count as usize {
        let start = 4 + index * layout.row;
        let Some(row) = buffer.get(start..start + layout.row) else {
            break;
        };
        let (Some(port), Some(process)) = (word(row, layout.port), word(row, layout.process))
        else {
            break;
        };
        let address = &row[layout.address..layout.address + if layout.six { 16 } else { 4 }];
        let loopback = if layout.six {
            address[..15].iter().all(|byte| return *byte == 0) && address[15] == 1
        } else {
            address[0] == 127
        };
        let bytes = port.to_le_bytes();
        out.push(Listener {
            port: u16::from_be_bytes([bytes[0], bytes[1]]),
            protocol,
            program: program_of(process),
            this_computer_only: loopback,
            services: services.get(&process).cloned().unwrap_or_default(),
        });
    }
}

/// The four bytes at `offset` as a number,
/// if the buffer reaches that far.
fn word(
    buffer: &[u8],
    offset: usize,
) -> Option<u32> {
    let bytes = buffer.get(offset..offset + 4)?;
    return Some(u32::from_le_bytes(bytes.try_into().ok()?));
}

/// The program file of a process.
fn program_of(process: u32) -> String {
    // The System process has no program file.
    if process <= 4 {
        return "System".to_string();
    }
    // SAFETY: opening for limited query; a failure is reported, not dereferenced.
    let Ok(handle) = (unsafe { OpenProcess(PROCESS_QUERY_LIMITED_INFORMATION, false, process) })
    else {
        return format!("process {process}");
    };
    let mut buffer = [0u16; 1024];
    let mut length = buffer.len() as u32;
    // SAFETY: the buffer's capacity is passed in `length`, which receives the used size.
    let named = unsafe {
        QueryFullProcessImageNameW(
            handle,
            PROCESS_NAME_WIN32,
            PWSTR(buffer.as_mut_ptr()),
            &mut length,
        )
    };
    // SAFETY: closes the handle opened above, once. A failed close needs no action.
    let _closed = unsafe { CloseHandle(handle) };
    if named.is_err() {
        return format!("process {process}");
    }
    return String::from_utf16_lossy(&buffer[..length as usize]);
}

/// Every listening TCP port and open UDP port,
/// sorted by port.
pub fn all() -> Vec<Listener> {
    let mut out = Vec::new();
    let services = crate::services::by_process();
    for (address_family, tcp, udp) in [(AF_INET, &TCP4, &UDP4), (AF_INET6, &TCP6, &UDP6)] {
        let family = u32::from(address_family.0);
        // SAFETY (both): the buffer and its size come from `table`.
        let connections = table(&|buffer, size| unsafe {
            return GetExtendedTcpTable(
                buffer,
                size,
                false,
                family,
                TCP_TABLE_OWNER_PID_LISTENER,
                0,
            );
        });
        rows(&connections, tcp, PROTOCOL_TCP, &services, &mut out);
        let sockets = table(&|buffer, size| unsafe {
            return GetExtendedUdpTable(buffer, size, false, family, UDP_TABLE_OWNER_PID, 0);
        });
        rows(&sockets, udp, PROTOCOL_UDP, &services, &mut out);
    }
    out.sort();
    out.dedup();
    return out;
}
