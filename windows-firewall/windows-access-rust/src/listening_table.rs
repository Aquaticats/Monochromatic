//! What:
//!     Reading the tables Windows fills with the processes waiting on TCP and UDP ports.
//! Why:
//!     The row parsing is byte arithmetic with no Windows call,
//!     so it is tested on Linux with made-up rows.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! export type ListeningProtocol = 'tcp' | 'udp';
//! export type RawListener = { port: number; protocol: ListeningProtocol; processId: number; thisComputerOnly: boolean };
//! export function parseTcp4Listeners(table: Uint8Array): RawListener[]
//! export function parseTcp6Listeners(table: Uint8Array): RawListener[]
//! export function parseUdp4Listeners(table: Uint8Array): RawListener[]
//! export function parseUdp6Listeners(table: Uint8Array): RawListener[]
//! ```

/// What:
///     `ListeningProtocol` is the transport protocol of a port Windows reports:
///     TCP or UDP.
///     Its sibling is a string,
///     which could hold a protocol Windows never reports here.
/// Why:
///     A port number means nothing without whether it waits on TCP or UDP.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type ListeningProtocol = 'tcp' | 'udp';
/// ```
#[derive(Clone, Copy, Debug, Eq, Hash, Ord, PartialEq, PartialOrd)]
pub enum ListeningProtocol {
    /// Transmission Control Protocol.
    Tcp,
    /// User Datagram Protocol.
    Udp,
}

/// What:
///     `RawListener` is one parsed table row:
///     the port,
///     its protocol,
///     the owning process number,
///     and whether Windows bound it on the loopback address only.
///     Its sibling is a tuple of the same values,
///     which would not name any field at a call site.
/// Why:
///     The Windows module turns each row's process number into a program path.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type RawListener = { port: number; protocol: ListeningProtocol; processId: number; thisComputerOnly: boolean };
/// ```
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct RawListener {
    /// The local port number in host byte order.
    pub port: u16,
    /// Whether this row is TCP or UDP.
    pub protocol: ListeningProtocol,
    /// The Windows process number that owns the socket.
    pub process_id: u32,
    /// True when the socket is bound only on the loopback address.
    pub this_computer_only: bool,
}

/// What:
///     `Layout` says where the address,
///     port and process number sit in one table's row bytes,
///     how long each row is,
///     and whether its address is IPv6.
///     Its sibling is one hard-coded parser per table,
///     which would repeat the same byte arithmetic four times.
/// Why:
///     Windows' four tables differ only in these offsets.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type Layout = { row: number; address: number; port: number; process: number; six: boolean };
/// ```
#[derive(Clone, Copy)]
struct Layout {
    /// Bytes per row.
    row: usize,
    /// Offset of the local address bytes.
    address: usize,
    /// Offset of the port number,
    /// whose lower two bytes are in network order.
    port: usize,
    /// Offset of the owning process number.
    process: usize,
    /// Whether the local address is sixteen bytes rather than four.
    six: bool,
}

/// What:
///     `TCP4` describes one IPv4 TCP row of `MIB_TCPROW_OWNER_PID`.
///     Its siblings `TCP6`,
///     `UDP4` and `UDP6` describe the other three table row shapes.
/// Why:
///     The parser reads the port and process number at these measured offsets.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const TCP4: Layout = { row: 24, address: 4, port: 8, process: 20, six: false };
/// ```
const TCP4: Layout = Layout {
    row: 24,
    address: 4,
    port: 8,
    process: 20,
    six: false,
};

/// What:
///     `TCP6` describes one IPv6 TCP row of `MIB_TCP6ROW_OWNER_PID`.
/// Why:
///     IPv6 TCP listeners appear in their own table with 56-byte rows.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const TCP6: Layout = { row: 56, address: 0, port: 20, process: 52, six: true };
/// ```
const TCP6: Layout = Layout {
    row: 56,
    address: 0,
    port: 20,
    process: 52,
    six: true,
};

/// What:
///     `UDP4` describes one IPv4 UDP row of `MIB_UDPROW_OWNER_PID`.
/// Why:
///     IPv4 UDP sockets appear in their own twelve-byte-row table.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const UDP4: Layout = { row: 12, address: 0, port: 4, process: 8, six: false };
/// ```
const UDP4: Layout = Layout {
    row: 12,
    address: 0,
    port: 4,
    process: 8,
    six: false,
};

/// What:
///     `UDP6` describes one IPv6 UDP row of `MIB_UDP6ROW_OWNER_PID`.
/// Why:
///     IPv6 UDP sockets appear in their own twenty-eight-byte-row table.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const UDP6: Layout = { row: 28, address: 0, port: 20, process: 24, six: true };
/// ```
const UDP6: Layout = Layout {
    row: 28,
    address: 0,
    port: 20,
    process: 24,
    six: true,
};

/// What:
///     `parse_tcp4_listeners` reads the IPv4 TCP table Windows returns from `GetExtendedTcpTable`.
/// Why:
///     TCP listeners are one of the two kinds of port a program waits on.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function parseTcp4Listeners(table: Uint8Array): RawListener[]
/// ```
pub fn parse_tcp4_listeners(table: &[u8]) -> Vec<RawListener> {
    return parse_table(table, TCP4, ListeningProtocol::Tcp);
}

/// What:
///     `parse_tcp6_listeners` reads the IPv6 TCP table Windows returns.
/// Why:
///     A program waiting on an IPv6 port must be listed beside IPv4 listeners.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function parseTcp6Listeners(table: Uint8Array): RawListener[]
/// ```
pub fn parse_tcp6_listeners(table: &[u8]) -> Vec<RawListener> {
    return parse_table(table, TCP6, ListeningProtocol::Tcp);
}

/// What:
///     `parse_udp4_listeners` reads the IPv4 UDP table Windows returns.
/// Why:
///     A program bound to a UDP port is waiting on that port too.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function parseUdp4Listeners(table: Uint8Array): RawListener[]
/// ```
pub fn parse_udp4_listeners(table: &[u8]) -> Vec<RawListener> {
    return parse_table(table, UDP4, ListeningProtocol::Udp);
}

/// What:
///     `parse_udp6_listeners` reads the IPv6 UDP table Windows returns.
/// Why:
///     IPv6 UDP sockets must be listed beside IPv4 ones.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function parseUdp6Listeners(table: Uint8Array): RawListener[]
/// ```
pub fn parse_udp6_listeners(table: &[u8]) -> Vec<RawListener> {
    return parse_table(table, UDP6, ListeningProtocol::Udp);
}

/// What:
///     `parse_table` walks the four-byte row count and then each fixed-size row,
///     stopping at a truncated row instead of failing.
/// Why:
///     All four tables share this shape and a short buffer must not read past its end.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function parseTable(table: Uint8Array, layout: Layout, protocol: ListeningProtocol): RawListener[]
/// ```
fn parse_table(
    table: &[u8],
    layout: Layout,
    protocol: ListeningProtocol,
) -> Vec<RawListener> {
    // `Vec::new()` starts an empty owned list of parsed listeners.
    let mut listeners: Vec<RawListener> = Vec::new();
    // `word_at` returns nothing when the table has no four-byte count.
    let Some(count) = word_at(table, 0) else {
        return listeners;
    };
    for index in 0..count as usize {
        // `checked_mul` and `checked_add` refuse an index large enough to overflow.
        let Some(offset) = index.checked_mul(layout.row) else {
            break;
        };
        let Some(start) = offset.checked_add(4) else {
            break;
        };
        let Some(end) = start.checked_add(layout.row) else {
            break;
        };
        let Some(row) = table.get(start..end) else {
            break;
        };
        // `word_at` returns nothing when this row stops before the port or process number.
        let (Some(port_word), Some(process_id)) =
            (word_at(row, layout.port), word_at(row, layout.process))
        else {
            break;
        };
        // The lower two bytes of the port DWORD hold the port in network byte order.
        let port_bytes: [u8; 4] = port_word.to_le_bytes();
        let port: u16 = u16::from_be_bytes([port_bytes[0], port_bytes[1]]);
        let this_computer_only: bool = is_loopback(row, layout);
        listeners.push(RawListener {
            port,
            protocol,
            process_id,
            this_computer_only,
        });
    }
    return listeners;
}

/// What:
///     `word_at` reads four little-endian bytes at `offset`,
///     returning `None` when the buffer does not reach them.
///     `Option<u32>` is a number or nothing;
///     its sibling `u32` would need a sentinel.
/// Why:
///     Row offsets are checked once here instead of at each field.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function wordAt(buffer: Uint8Array, offset: number): number | undefined
/// ```
fn word_at(
    buffer: &[u8],
    offset: usize,
) -> Option<u32> {
    // `checked_add` refuses an offset that would wrap; `get` returns nothing past the end.
    let end: usize = offset.checked_add(4)?;
    let bytes: &[u8] = buffer.get(offset..end)?;
    // `try_into` converts the four-byte slice into a fixed array for `from_le_bytes`.
    let array: [u8; 4] = bytes.try_into().ok()?;
    return Some(u32::from_le_bytes(array));
}

/// What:
///     `all_bytes_zero` says whether every byte in a slice is zero.
/// Why:
///     An IPv6 loopback address needs fifteen zero bytes before its final one.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function allBytesZero(bytes: Uint8Array): boolean { return bytes.every((b) => b === 0); }
/// ```
fn all_bytes_zero(bytes: &[u8]) -> bool {
    for byte in bytes {
        if *byte != 0 {
            return false;
        }
    }
    return true;
}

/// What:
///     `is_loopback` says whether the row's local address is the IPv4 `127.0.0.0/8` range
///     or the IPv6 `::1` address.
/// Why:
///     A socket bound only on loopback is reachable only from this computer.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function isLoopback(row: Uint8Array, layout: Layout): boolean
/// ```
fn is_loopback(
    row: &[u8],
    layout: Layout,
) -> bool {
    let length: usize = if layout.six { 16 } else { 4 };
    // `checked_add` refuses an offset that would wrap; `get` returns nothing past the row.
    let end: usize = layout.address.checked_add(length).unwrap_or(row.len());
    let Some(address) = row.get(layout.address..end) else {
        return false;
    };
    if layout.six {
        let prefix_is_zero: bool = address.get(..15).is_some_and(all_bytes_zero);
        return prefix_is_zero && address.get(15) == Some(&1);
    }
    return address.first() == Some(&127);
}

/// What:
///     `mod tests` declares `src/listening_table_tests.rs` as this file's sidecar test module,
///     wired in only while tests are built through `#[cfg(test)]`.
/// Why:
///     Its controls build TCP and UDP table bytes by hand and check ports,
///     processes,
///     truncated rows and IPv6 rows.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // `listening_table_tests.rs` beside `listening_table.rs`.
/// ```
#[cfg(test)]
#[path = "listening_table_tests.rs"]
mod tests;
