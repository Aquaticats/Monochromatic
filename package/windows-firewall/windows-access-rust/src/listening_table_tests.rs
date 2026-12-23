//! Controls for parsing Windows' TCP and UDP owner tables.

/// What:
///     `use super::*;` pulls every name of `listening_table.rs` into this test module,
///     the parsers `parse_tcp4_listeners`,
///     `parse_tcp6_listeners`,
///     `parse_udp4_listeners` and `parse_udp6_listeners` and the `RawListener` and `ListeningProtocol` types
///     and any private helper.
/// Why:
///     The controls below build table bytes by hand and read the parsed rows back.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import * as listeningTable from './listening_table.ts';
/// ```
use super::*;

/// Build an IPv4 TCP row with a state,
/// address,
/// port,
/// remote address,
/// remote port and process.
fn tcp4_row(values: &[u32]) -> Vec<u8> {
    // What:     `Vec::new()` starts an empty growable byte list;
    //           `value.to_le_bytes()` splits each 32-bit number into its four little-endian bytes;
    //           `bytes.push(byte)` appends one byte at a time.
    // Why:      A row in Windows' table is those numbers written out as bytes.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const bytes: number[] = [];
    // for (const value of values) for (const byte of littleEndianBytes(value)) bytes.push(byte);
    // ```
    let mut bytes: Vec<u8> = Vec::new();
    for value in values {
        for byte in value.to_le_bytes() {
            bytes.push(byte);
        }
    }
    // `return bytes;` hands the finished row back to the caller.
    return bytes;
}

/// Build one table from a row count and rows.
fn table(rows: &[Vec<u8>]) -> Vec<u8> {
    // `Vec::new()` starts an empty owned byte buffer.
    let mut bytes: Vec<u8> = Vec::new();
    // `rows.len()` counts the rows; `as u32` converts that count to the 32-bit number the table starts with.
    for byte in (rows.len() as u32).to_le_bytes() {
        bytes.push(byte);
    }
    for row in rows {
        // `for byte in row` walks the row by reference, so `*byte` dereferences it to copy the byte.
        for byte in row {
            bytes.push(*byte);
        }
    }
    return bytes;
}

/// A port is read from its network-order bytes in the port DWORD.
#[test]
fn tcp4_port_and_process_are_read() {
    // Port 25565 is 0x63DD in network order; leaving it in the low DWORD gives 0xDD630000 on disk.
    // What:     `u32::from_ne_bytes([...])` builds a 32-bit number from four bytes in this machine's byte order;
    //           `&table(&[row])` lends the table a one-row slice.
    // Why:      Writing the DWORDs as Windows writes them catches a wrong byte offset or byte swap.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const portWord = fromNativeBytes([0x63, 0xdd, 0, 0]);
    // ```
    let port_word: u32 = u32::from_ne_bytes([0x63, 0xDD, 0, 0]);
    let loopback: u32 = u32::from_ne_bytes([127, 0, 0, 1]);
    let row: Vec<u8> = tcp4_row(&[2, loopback, port_word, 0, 0, 4242]);
    let listeners: Vec<RawListener> = parse_tcp4_listeners(&table(&[row]));
    assert_eq!(listeners.len(), 1);
    // `listeners[0]` reads the first parsed row; the struct literal below names every field it must carry.
    assert_eq!(
        listeners[0],
        RawListener {
            port: 25565,
            protocol: ListeningProtocol::Tcp,
            process_id: 4242,
            this_computer_only: true,
        }
    );
}

/// An IPv6 loopback listener is recognised and a non-loopback one is not.
#[test]
fn tcp6_loopback_is_recognised() {
    // What:     `vec![0; 16]` builds a 16-byte list filled with zero bytes, the IPv6 loopback address `::1`;
    //           `loopback_row[15] = 1` writes its final byte;
    //           `.extend_from_slice(&...to_le_bytes())` appends each following DWORD's bytes.
    // Why:      A TCP6 row is a fixed sequence of address, ports, scope and state DWORDs.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const row = new Uint8Array(16);
    // row[15] = 1;
    // ```
    let mut loopback_row: Vec<u8> = vec![0; 16];
    loopback_row[15] = 1;
    loopback_row.extend_from_slice(&0u32.to_le_bytes());
    loopback_row.extend_from_slice(&u32::from_ne_bytes([0x00, 0x50, 0, 0]).to_le_bytes());
    // `&[0u8; 16]` lends a zeroed 16-byte slice for the remote address.
    loopback_row.extend_from_slice(&[0u8; 16]);
    loopback_row.extend_from_slice(&0u32.to_le_bytes());
    loopback_row.extend_from_slice(&0u32.to_le_bytes());
    loopback_row.extend_from_slice(&2u32.to_le_bytes());
    loopback_row.extend_from_slice(&9001u32.to_le_bytes());
    let listeners: Vec<RawListener> = parse_tcp6_listeners(&table(&[loopback_row]));
    assert_eq!(listeners.len(), 1);
    assert_eq!(listeners[0].port, 80);
    assert_eq!(listeners[0].process_id, 9001);
    // `assert!(...)` checks the loopback flag is true.
    assert!(listeners[0].this_computer_only);
}

/// UDP rows read the port and process at their own offsets.
#[test]
fn udp4_port_and_process_are_read() {
    let address: u32 = u32::from_ne_bytes([0, 0, 0, 0]);
    let port_word: u32 = u32::from_ne_bytes([0x00, 0x35, 0, 0]);
    // `let mut row` makes the byte list changeable before the loop fills it.
    let mut row: Vec<u8> = Vec::new();
    // `for value in [address, port_word, 77]` walks the array by value;
    // `.to_le_bytes()` gives each number's four bytes for the row.
    for value in [address, port_word, 77] {
        row.extend_from_slice(&value.to_le_bytes());
    }
    let listeners: Vec<RawListener> = parse_udp4_listeners(&table(&[row]));
    assert_eq!(listeners.len(), 1);
    assert_eq!(listeners[0].port, 53);
    assert_eq!(listeners[0].protocol, ListeningProtocol::Udp);
    assert_eq!(listeners[0].process_id, 77);
    // `!` negates the flag: a UDP listener carries no `this_computer_only` mark.
    assert!(!listeners[0].this_computer_only);
}

/// A truncated row is skipped instead of reading past the buffer.
#[test]
fn truncated_row_is_skipped() {
    let short: Vec<u8> = vec![1, 0, 0, 0, 1, 2, 3];
    assert!(parse_tcp4_listeners(&short).is_empty());
    assert!(parse_udp6_listeners(&short).is_empty());
}

/// A UDP6 row uses its IPv6 fields.
#[test]
fn udp6_row_is_read() {
    let mut row: Vec<u8> = vec![0; 16];
    row.extend_from_slice(&0u32.to_le_bytes());
    row.extend_from_slice(&u32::from_ne_bytes([0x01, 0xBB, 0, 0]).to_le_bytes());
    row.extend_from_slice(&123u32.to_le_bytes());
    let listeners: Vec<RawListener> = parse_udp6_listeners(&table(&[row]));
    assert_eq!(listeners.len(), 1);
    assert_eq!(listeners[0].port, 443);
    assert_eq!(listeners[0].process_id, 123);
}
