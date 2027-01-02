//! The bytes a later start sends through the named pipe and the order gathered paths take.
//!
//! Every path crosses as its exact UTF-16 code units,
//! so long paths and names with lone surrogates arrive unchanged.
//! The request is a little-endian list:
//! a count of paths,
//! then for each path its count of UTF-16 units and those units.

/// Imports the ordering answer of a path comparison.
/// What:
///     `Ordering` says whether one value is less than,
///     equal to or greater than another.
/// Why:
///     Sorting gathered paths returns this from each comparison.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type Ordering = -1 | 0 | 1;
/// ```
use std::cmp::Ordering;
/// Imports the owned operating-system string type.
/// What:
///     `OsString` is an owned operating-system string,
///     the sibling of the borrowed `OsStr` and of `String`.
/// Why:
///     `OsString::from_wide` rebuilds a path from the raw UTF-16 units without replacing lone surrogates.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type OsString = string;
/// ```
use std::ffi::OsString;
/// Imports the UTF-16 reader and builder extensions of an operating-system string on Windows.
/// What:
///     `OsStrExt::encode_wide` yields the exact `u16` units of a path;
///     `OsStringExt::from_wide` builds an owned `OsString` from those units.
/// Why:
///     The pipe carries exact UTF-16 code units,
/// so paths are neither lossy-converted nor limited to Unicode scalars.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // In Node: Buffer.from(osString, 'utf16le') and osString from a Uint16Array.
/// ```
use std::os::windows::ffi::{
    OsStrExt,
    OsStringExt,
};
/// Imports the owned path type.
/// What:
///     `PathBuf` is an owned file path,
///     the sibling of the borrowed `Path`.
/// Why:
///     A request carries paths and decodes them into owned paths.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type PathBuf = string;
/// ```
use std::path::{
    Path,
    PathBuf,
};

/// Imports the named-pipe handle and event types.
/// What:
///     `HANDLE` names one Win32 kernel handle;
///     `OwnedHandle` and `OwnedEvent` close their handle on drop.
/// Why:
///     The reader and writer take the pipe handle and event their overlapped calls wait on.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Native Win32 handle and event wrappers.
/// ```
use super::pipe_io::OwnedEvent;
/// Imports the bounded reader and writer of the pipe.
/// What:
///     `read_exact_pipe` fills a buffer before a deadline;
///     `write_all_pipe` sends every byte before it;
///     `PipeFailure` is why either stopped.
/// Why:
///     The request reader and writer share the overlapped deadline logic with the rest of the pipe code.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { readExactPipe, writeAllPipe, PipeFailure } from './pipe_io';
/// ```
use super::pipe_io::{
    PipeFailure,
    read_exact_pipe,
    write_all_pipe,
};
/// Imports the Win32 handle type the pipe calls take.
/// What:
///     `HANDLE` is Win32's opaque pointer type for a kernel object.
/// Why:
///     The pipe function signatures name it directly.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type HANDLE = number;
/// ```
use windows::Win32::Foundation::HANDLE;

/// What:
///     `MAX_PATH_CODE_UNITS` is Windows' longest path in UTF-16 code units,
///     the extended-length limit the system documents for `\\?\` paths.
/// Why:
///     A corrupt length field must not make the decoder allocate an unbounded buffer.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const MAX_PATH_CODE_UNITS = 32767;
/// ```
const MAX_PATH_CODE_UNITS: u32 = 32767;

/// What:
///     `ACCEPTED_BYTE` is the one-byte answer a running player sends when it took a later start's paths.
/// Why:
///     The later start reads one byte and ends only when it means yes.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const ACCEPTED_BYTE = 1;
/// ```
pub(crate) const ACCEPTED_BYTE: u8 = 1;

/// What:
///     `BUSY_BYTE` is the zero byte a running player sends when it refused a request
///     or has no free worker to serve one.
/// Why:
///     The later start stops at once and goes on as its own program instead of waiting.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const BUSY_BYTE = 0;
/// ```
pub(crate) const BUSY_BYTE: u8 = 0;

/// What:
///     `Request` is one later start's paths,
///     whether it asked to start playing at once,
///     and whether it is one complete list that must be delivered at once in its own order.
/// Why:
///     The owner receives them together and turns them into an `Opened`.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type Request = { paths: string[]; startPlaying: boolean; complete: boolean };
/// ```
pub(crate) struct Request {
    /// The paths the later start named.
    pub(crate) paths: Vec<PathBuf>,
    /// Whether the later start named `--start-playing`.
    pub(crate) start_playing: bool,
    /// Whether the paths are one already-complete dropped list that skips the gather and sort.
    pub(crate) complete: bool,
}

/// What:
///     `encode_request` turns `paths`,
///     `start_playing` and `complete` into the little-endian bytes of one request.
///     `&[PathBuf]` is a borrowed slice of owned paths.
/// Why:
///     A later start sends the named paths and the owner decodes the same bytes into paths.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function encodeRequest(paths: string[], startPlaying: boolean, complete: boolean): Uint8Array
/// ```
pub(crate) fn encode_request(
    paths: &[PathBuf],
    start_playing: bool,
    complete: bool,
) -> Vec<u8> {
    // What:     `bytes` is the growable output byte list.
    // Why:      Every field is appended as little-endian bytes.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const bytes: number[] = [];
    // ```
    let mut bytes: Vec<u8> = Vec::new();
    // What:     `flags` is one byte with bit 0 for `--start-playing` and bit 1 for a complete list.
    // Why:      The owner needs both flags with the paths, also when no paths were named.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // bytes.push((startPlaying ? 1 : 0) | (complete ? 2 : 0));
    // ```
    let mut flags: u8 = 0;
    if start_playing {
        flags |= 1;
    }
    if complete {
        flags |= 2;
    }
    bytes.push(flags);
    // What:     `count` is the path count narrowed to the 32-bit field width.
    // Why:      The request header starts with this count.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const count = paths.length;
    // ```
    let count: u32 = u32::try_from(paths.len()).unwrap_or(u32::MAX);
    // What:     `extend_from_slice(&count.to_le_bytes())` appends the four-byte little-endian count.
    // Why:      The decoder reads the same four bytes first.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // bytes.push(...littleEndian32(count));
    // ```
    bytes.extend_from_slice(&count.to_le_bytes());
    // What:     `for path in paths` borrows each path in order.
    // Why:      Each path becomes one length head and its UTF-16 units.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // for (const path of paths) { ... }
    // ```
    for path in paths {
        // What:     `units` collects the path's exact UTF-16 code units, lone surrogates included.
        // Why:      The pipe carries the same units Windows gave the path.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const units: number[] = Array.from(path, (c) => c.charCodeAt(0) & 0xffff);
        // ```
        let units: Vec<u16> = path.as_os_str().encode_wide().collect();
        // What:     `unit_count` is the unit count narrowed to a 32-bit field.
        // Why:      The decoder needs to know how many units follow.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const unitCount = units.length;
        // ```
        let unit_count: u32 = u32::try_from(units.len()).unwrap_or(u32::MAX);
        // What:     `extend_from_slice(&unit_count.to_le_bytes())` writes the path's unit count.
        // Why:      Each path is self-delimiting.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // bytes.push(...littleEndian32(unitCount));
        // ```
        bytes.extend_from_slice(&unit_count.to_le_bytes());
        // What:     `for unit in units` visits every UTF-16 unit.
        // Why:      Every unit is written as two little-endian bytes.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // for (const unit of units) { ... }
        // ```
        for unit in units {
            // What:     Appends this unit's two little-endian bytes.
            // Why:      The decoder reads them back into the same `u16`.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // bytes.push(unit & 0xff, unit >> 8);
            // ```
            bytes.extend_from_slice(&unit.to_le_bytes());
        }
    }
    // What:     `bytes` is the complete request buffer.
    // Why:      The caller writes it through the pipe.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return bytes;
    // ```
    return bytes;
}

/// What:
///     `take_u32` reads one little-endian 32-bit field from `bytes` at `cursor` and advances it.
/// Why:
///     The decoder reads every header and length through one bounds-checked step.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function takeU32(bytes: Uint8Array, cursor: { at: number }): number
/// ```
fn take_u32(
    bytes: &[u8],
    cursor: &mut usize,
) -> Result<u32, String> {
    // What:     `end = cursor + 4` is where this field ends.
    // Why:      A short buffer is refused before reading.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const end = cursor.at + 4;
    // ```
    let end: usize = matched_add(*cursor, 4)?;
    // What:     `if end > bytes.len()` checks that four bytes remain.
    // Why:      A truncated request must be refused, never panic.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // if (end > bytes.length) throw new Error('truncated request');
    // ```
    if end > bytes.len() {
        // What:     Returns the truncation message.
        // Why:      The caller refuses the request.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // throw new Error('truncated request');
        // ```
        return Err("the request ended inside a number".to_string());
    }
    // What:     `field` holds the sliced four bytes as an array reference.
    // Why:      `u32::from_le_bytes` takes exactly four bytes.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const field = bytes.slice(cursor.at, end);
    // ```
    let field: [u8; 4] = [
        bytes[*cursor],
        bytes[*cursor + 1],
        bytes[*cursor + 2],
        bytes[*cursor + 3],
    ];
    // What:     Advances the cursor past the field.
    // Why:      The next read starts after it.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // cursor.at = end;
    // ```
    *cursor = end;
    // What:     `u32::from_le_bytes(field)` decodes the little-endian number.
    // Why:      The encoder wrote it the same way.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return field[0] | (field[1] << 8) | (field[2] << 16) | (field[3] << 24);
    // ```
    return Ok(u32::from_le_bytes(field));
}

/// What:
///     `matched_add` adds a small length to a cursor without overflow.
/// Why:
///     A corrupt 32-bit length cannot wrap the cursor into a shorter region.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function checkedAdd(a: number, b: number): number
/// ```
fn matched_add(
    left: usize,
    right: usize,
) -> Result<usize, String> {
    // What:     `left.checked_add(right)` is the sum or nothing on overflow.
    // Why:      The decoder refuses a length that cannot fit.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const sum = left + right;
    // if (!Number.isSafeInteger(sum)) throw new Error('overflow');
    // ```
    return left
        .checked_add(right)
        .ok_or_else(|| return "the request length overflows".to_string());
}

/// What:
///     `decode_request` turns request bytes back into their exact paths and start-playing flag.
/// Why:
///     The owner needs the same paths the later start named,
///     long and surrogate-bearing names included,
///     and whether it asked to play at once.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function decodeRequest(bytes: Uint8Array): Request
/// ```
pub(crate) fn decode_request(bytes: &[u8]) -> Result<Request, String> {
    // What:     `if bytes.is_empty()` refuses a request without its flags byte.
    // Why:      The flags byte is the first byte of every request.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // if (bytes.length < 1) throw new Error('truncated request');
    // ```
    if bytes.is_empty() {
        return Err("the request has no flags byte".to_string());
    }
    // What:     `start_playing` is true when bit 0 of the first byte is set.
    // Why:      That bit carries the later start's `--start-playing`.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const startPlaying = (bytes[0] & 1) !== 0;
    // ```
    let start_playing: bool = bytes[0] & 1 != 0;
    // What:     `complete` is true when bit 1 of the first byte is set.
    // Why:      That bit marks one dropped list that skips the gather and sort.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const complete = (bytes[0] & 2) !== 0;
    // ```
    let complete: bool = bytes[0] & 2 != 0;
    // What:     `cursor` is the byte offset of the next unread field, starting after the flags byte.
    // Why:      The count field starts at byte 1 and every field read advances it.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // let cursor = 1;
    // ```
    let mut cursor: usize = 1;
    // What:     `count` is the number of paths the header names.
    // Why:      The loop reads exactly that many path fields.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const count = readU32(bytes, cursor);
    // ```
    let count: u32 = take_u32(bytes, &mut cursor)?;
    // What:     `paths` is the growable list of decoded owned paths.
    // Why:      The owner receives them all as one list.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const paths: string[] = [];
    // ```
    let mut paths: Vec<PathBuf> = Vec::new();
    // What:     `for _ in 0..count` repeats the path read count times.
    // Why:      Each path has its own length head and units.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // for (let i = 0; i < count; i += 1) { ... }
    // ```
    for _ in 0..count {
        // What:     `unit_count` is how many UTF-16 units this path holds.
        // Why:      It decides how many bytes to read.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const unitCount = readU32(bytes, cursor);
        // ```
        let unit_count: u32 = take_u32(bytes, &mut cursor)?;
        // What:     `if unit_count > MAX_PATH_CODE_UNITS` refuses an impossible path length.
        // Why:      Windows has no path longer than the decoder's limit,
        //           so a larger number is corrupt input.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // if (unitCount > MAX_PATH_CODE_UNITS) throw new Error('path too long');
        // ```
        if unit_count > MAX_PATH_CODE_UNITS {
            // What:     Returns the refusal message.
            // Why:      The request is not trusted further.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // throw new Error('path too long');
            // ```
            return Err("a path in the request is longer than Windows allows".to_string());
        }
        // What:     `byte_count` is the path's UTF-16 bytes lengthened to `usize`
        //           from the 32-bit count; the sibling types are `u32` and `u64`.
        // Why:      A byte slice needs a host-sized count, and a valid path fits either width.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const byteCount = unitCount * 2;
        // ```
        let byte_count: usize = usize::try_from(unit_count)
            .unwrap_or(usize::MAX)
            .saturating_mul(2);
        // What:     `end` is where this path's bytes end.
        // Why:      The slice below reads exactly those bytes.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const end = cursor + byteCount;
        // ```
        let end: usize = matched_add(cursor, byte_count)?;
        // What:     `if end > bytes.len()` refuses a truncated path.
        // Why:      The decoder never reads past the buffer.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // if (end > bytes.length) throw new Error('truncated path');
        // ```
        if end > bytes.len() {
            // What:     Returns the truncation message.
            // Why:      The request is incomplete.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // throw new Error('truncated path');
            // ```
            return Err("the request ended inside a path".to_string());
        }
        // What:     `units` collects each two-byte little-endian pair into one `u16`.
        // Why:      `OsString::from_wide` consumes the exact UTF-16 units.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const units: number[] = [];
        // ```
        let mut units: Vec<u16> = Vec::new();
        // What:     `for pair in bytes[cursor..end].chunks_exact(2)` visits each byte pair.
        // Why:      UTF-16 units are two bytes each.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // for (let at = cursor; at < end; at += 2) { ... }
        // ```
        for pair in bytes[cursor..end].as_chunks::<2>().0 {
            // What:     Appends this little-endian unit.
            // Why:      The path is rebuilt from the same units the encoder wrote.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // units.push(pair[0] | (pair[1] << 8));
            // ```
            units.push(u16::from_le_bytes(*pair));
        }
        // What:     `path` is the owned path rebuilt from those units.
        // Why:      The owner opens the exact path Windows knows, lone surrogates included.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const path = String.fromCharCode(...units);
        // ```
        let path: PathBuf = OsString::from_wide(&units).into();
        // What:     `paths.push(path)` adds the decoded path to the list.
        // Why:      It stays in the order the later start named it.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // paths.push(path);
        // ```
        paths.push(path);
        // What:     Advances the cursor past this path's bytes.
        // Why:      The next path starts at `end`.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // cursor = end;
        // ```
        cursor = end;
    }
    // What:     `if cursor != bytes.len()` refuses trailing bytes after the listed paths.
    // Why:      A request has exactly one shape and no ignored tail.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // if (cursor !== bytes.length) throw new Error('trailing bytes');
    // ```
    if cursor != bytes.len() {
        // What:     Returns the trailing-bytes message.
        // Why:      The request is not the one this version sends.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // throw new Error('trailing bytes');
        // ```
        return Err("the request has bytes after its paths".to_string());
    }
    // What:     `Ok(Request { paths, start_playing })` wraps the decoded request as success.
    // Why:      The server receives every path and the start-playing flag.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return { paths, startPlaying };
    // ```
    return Ok(Request {
        paths,
        start_playing,
        complete,
    });
}

/// What:
///     `read_request` reads one whole request from `handle` before `deadline`
///     and decodes its paths.
///     `stop_event` is the event that asks the server to end if the owner quits while a client sends.
/// Why:
///     The owner's pipe thread calls this for each later start that connects.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function readRequest(handle: HANDLE, event: HANDLE, deadline: Instant, stopEvent: HANDLE): string[]
/// ```
pub(crate) fn read_request(
    handle: HANDLE,
    event: &OwnedEvent,
    deadline: std::time::Instant,
    stop_event: HANDLE,
) -> Result<Request, PipeFailure> {
    // What:     `flags` receives the one-byte start-playing flag.
    // Why:      The decoder expects it as the first byte of the request.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const flags = new Uint8Array(1);
    // ```
    let mut flags: [u8; 1] = [0u8; 1];
    read_exact_pipe(handle, event.raw(), &mut flags, deadline, Some(stop_event))?;
    // What:     `header` receives the four-byte path count.
    // Why:      The decoder needs the rest of the request after it.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const header = new Uint8Array(4);
    // ```
    let mut header: [u8; 4] = [0u8; 4];
    // What:     `read_exact_pipe(...)` fills the header or reports a timeout, close or failure.
    // Why:      The count must arrive whole before the body is sized.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // await readExactPipe(pipe, header, deadline, stopEvent);
    // ```
    read_exact_pipe(handle, event.raw(), &mut header, deadline, Some(stop_event))?;
    // What:     `bytes` starts as the flags byte and then the header's bytes.
    // Why:      The decoder receives one contiguous request buffer.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const bytes: number[] = [...flags, ...header];
    // ```
    let mut bytes: Vec<u8> = flags.to_vec();
    bytes.extend_from_slice(&header);
    // What:     `count` is the header's path count.
    // Why:      The loop reads that many path length heads and unit bodies.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const count = header[0] | (header[1] << 8) | (header[2] << 16) | (header[3] << 24);
    // ```
    let count: u32 = u32::from_le_bytes(header);
    // What:     `for _ in 0..count` reads each path field in turn.
    // Why:      Each path has a four-byte length followed by its units.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // for (let i = 0; i < count; i += 1) { ... }
    // ```
    for _ in 0..count {
        // What:     `length` receives this path's four-byte unit count.
        // Why:      It says how many bytes follow for the path.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const length = new Uint8Array(4);
        // ```
        let mut length: [u8; 4] = [0u8; 4];
        // What:     Reads the four-byte length field before the deadline.
        // Why:      A stalled owner or client cannot hold the thread past it.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // await readExactPipe(pipe, length, deadline, stopEvent);
        // ```
        read_exact_pipe(handle, event.raw(), &mut length, deadline, Some(stop_event))?;
        // What:     `unit_count` is the decoded little-endian length.
        // Why:      It bounds the body read.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const unitCount = littleEndian32(length);
        // ```
        let unit_count: u32 = u32::from_le_bytes(length);
        // What:     Refuses an impossible path length before allocating.
        // Why:      A corrupt length must not request an unbounded buffer.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // if (unitCount > MAX_PATH_CODE_UNITS) throw new Error('path too long');
        // ```
        if unit_count > MAX_PATH_CODE_UNITS {
            // What:     Reports the refusal as a pipe failure.
            // Why:      The server answers refusal and disconnects.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // return { kind: 'failed', reason: 'path too long' };
            // ```
            return Err(PipeFailure::Failed(
                "a path in the request is longer than Windows allows".to_string(),
            ));
        }
        // What:     `byte_count` widens the unit count to a byte count.
        // Why:      The body read takes a `usize` slice length.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const byteCount = unitCount * 2;
        // ```
        let byte_count: usize = usize::try_from(unit_count)
            .unwrap_or(usize::MAX)
            .saturating_mul(2);
        // What:     `body` receives the path's UTF-16 bytes.
        // Why:      It is appended after the length field for the decoder.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const body = new Uint8Array(byteCount);
        // ```
        let mut body: Vec<u8> = vec![0u8; byte_count];
        // What:     Reads the path's units before the deadline.
        // Why:      A partial path is not delivered.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // await readExactPipe(pipe, body, deadline, stopEvent);
        // ```
        read_exact_pipe(handle, event.raw(), &mut body, deadline, Some(stop_event))?;
        // What:     Appends the length field and its body to the request buffer.
        // Why:      `decode_request` parses one whole request.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // bytes.push(...length, ...body);
        // ```
        bytes.extend_from_slice(&length);
        bytes.extend_from_slice(&body);
    }
    // What:     `decode_request(&bytes)` rebuilds the paths or returns a message.
    // Why:      The server receives the exact paths the later start sent.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return decodeRequest(new Uint8Array(bytes));
    // ```
    return decode_request(&bytes).map_err(|reason| return PipeFailure::Failed(reason));
}

/// What:
///     `write_request` sends every named path as one request before `deadline`.
/// Why:
///     A later start calls this once on the running player's pipe.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function writeRequest(pipe: Pipe, paths: string[], deadline: Instant): void
/// ```
pub(crate) fn write_request(
    handle: HANDLE,
    event: &OwnedEvent,
    paths: &[PathBuf],
    start_playing: bool,
    complete: bool,
    deadline: std::time::Instant,
    stop_event: Option<HANDLE>,
) -> Result<(), PipeFailure> {
    // What:     `bytes` is the encoded request for `paths`, `start_playing` and `complete`.
    // Why:      One buffer reaches `write_all_pipe`.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const bytes = encodeRequest(paths, startPlaying, complete);
    // ```
    let bytes: Vec<u8> = encode_request(paths, start_playing, complete);
    // What:     Sends every byte of the request before the deadline.
    // Why:      The owner reads the whole request before it answers.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // writeAllPipe(handle, event, bytes, deadline, stopEvent);
    // ```
    return write_all_pipe(handle, event.raw(), &bytes, deadline, stop_event);
}

/// What:
///     `sort_paths` orders gathered paths by their exact UTF-16 units,
///     ignoring ASCII case,
///     so one folder's songs stand in a stable order whatever order their processes connected.
/// Why:
///     Explorer starts one process for each selected song;
///     the combined visit's list must not follow the race between process starts.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function sortPaths(paths: string[]): void { paths.sort(comparePaths); }
/// ```
pub(crate) fn sort_paths(paths: &mut [PathBuf]) {
    // What:     `sort_by` orders the list using `compare_paths` on each pair.
    // Why:      A deterministic order makes the same selection open as one readable list.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // paths.sort((a, b) => comparePaths(a, b));
    // ```
    paths.sort_by(|left, right| return compare_paths(left.as_path(), right.as_path()));
}

/// What:
///     `compare_paths` compares two paths' UTF-16 units,
///     folding ASCII `A` to `Z` to lowercase.
/// Why:
///     Windows names ignore case for the person;
///     `Song 2` and `song 10` stand in one folder in that order.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function comparePaths(left: string, right: string): number
/// ```
fn compare_paths(
    left: &Path,
    right: &Path,
) -> Ordering {
    // What:     `left_units` iterates the left path's exact UTF-16 code units lazily.
    // Why:      Comparing iterators allocates no temporary path copies.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const leftUnits = left[Symbol.iterator]();
    // ```
    let mut left_units = left.as_os_str().encode_wide();
    // What:     `right_units` iterates the right path's exact UTF-16 code units.
    // Why:      Both sides advance in lockstep.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const rightUnits = right[Symbol.iterator]();
    // ```
    let mut right_units = right.as_os_str().encode_wide();
    // What:     `loop` compares one unit pair per turn until a difference or both ends.
    // Why:      The comparison has no bound on path length.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // while (true) { ... }
    // ```
    loop {
        // What:     `pair` takes the next unit of both paths.
        // Why:      The match below decides the ordering.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const pair = [leftUnits.next(), rightUnits.next()];
        // ```
        match (left_units.next(), right_units.next()) {
            // What:     Both paths ended together, so they are equal.
            // Why:      Equal paths keep their arrival order in the stable sort.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // return 0;
            // ```
            (None, None) => return Ordering::Equal,
            // What:     The left path ended first, so it sorts before the right.
            // Why:      A prefix sorts before a longer path.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // return -1;
            // ```
            (None, Some(_)) => return Ordering::Less,
            // What:     The right path ended first, so it sorts after the left.
            // Why:      A longer path sorts after its prefix.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // return 1;
            // ```
            (Some(_), None) => return Ordering::Greater,
            // What:     Both paths have a unit; compare their case-folded values.
            // Why:      The first differing unit decides the order.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // if (lower(l) !== lower(r)) return lower(l) - lower(r);
            // ```
            (Some(left_unit), Some(right_unit)) => {
                // What:     `folded_left` is the left ASCII letter lowered or unchanged.
                // Why:      Case-insensitive ordering matches how Windows shows names.
                //
                // In TS you'd write (pseudocode):
                // ```ts
                // const foldedLeft = asciiLower(leftUnit);
                // ```
                let folded_left: u16 = ascii_lower(left_unit);
                // What:     `folded_right` is the right ASCII letter lowered or unchanged.
                // Why:      Both sides fold the same way.
                //
                // In TS you'd write (pseudocode):
                // ```ts
                // const foldedRight = asciiLower(rightUnit);
                // ```
                let folded_right: u16 = ascii_lower(right_unit);
                // What:     `if folded_left != folded_right` returns their order.
                // Why:      The first differing unit ends the comparison.
                //
                // In TS you'd write (pseudocode):
                // ```ts
                // if (foldedLeft !== foldedRight) return foldedLeft < foldedRight ? -1 : 1;
                // ```
                if folded_left != folded_right {
                    // What:     Returns the ordering of the two folded units.
                    // Why:      The caller learns which path sorts first.
                    //
                    // In TS you'd write (pseudocode):
                    // ```ts
                    // return foldedLeft < foldedRight ? -1 : 1;
                    // ```
                    return folded_left.cmp(&folded_right);
                }
            }
        }
    }
}

/// What:
///     `ascii_lower` lowers one ASCII capital letter `u16` by adding the case gap.
/// Why:
///     Path comparison should ignore the case of English letters without decoding UTF-16 scalars.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function asciiLower(unit: number): number { return unit >= 65 && unit <= 90 ? unit + 32 : unit; }
/// ```
fn ascii_lower(unit: u16) -> u16 {
    // What:     `if unit is between 'A' and 'Z'` checks the capital ASCII range.
    // Why:      Only those units have an ASCII lowercase partner.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // if (unit >= 0x41 && unit <= 0x5a) return unit + 0x20;
    // ```
    if (u16::from(b'A')..=u16::from(b'Z')).contains(&unit) {
        // What:     Returns the lowercase unit.
        // Why:      Matching capitals and lowercase letters compare equal.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // return unit + 0x20;
        // ```
        return unit + 32;
    }
    // What:     Returns any other unit unchanged.
    // Why:      Non-ASCII units keep their exact order and surrogates stay intact.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return unit;
    // ```
    return unit;
}
