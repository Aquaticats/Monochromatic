//! Streaming reader for the appended-record file with bounded memory and linear resynchronization.

/// Import the cross-platform positioned read helper from the cache store.
/// What:
///     `read_exact_at` fills a byte slice from a file offset without moving the file cursor.
/// Why:
///     Reading through an already-open file works even after its path is gone,
///     and one shared helper covers Unix `pread` and Windows `seek_read`.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { readExactAt } from "../cache_store";
/// ```
use crate::cache_store::read_exact_at;
/// Import the file type the reader works on.
/// What:
///     `std::fs::File` is an open operating-system file handle.
/// Why:
///     The module reads and writes only through an open file,
///     never through a path.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import type { FileHandle } from "node:fs/promises";
/// ```
use std::fs::File;
/// Import the standard I/O result type.
/// What:
///     `io::Result` carries operating-system read errors.
/// Why:
///     Every read propagates a real input/output failure to the caller.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type Result<T> = { ok: true; value: T } | { ok: false; error: Error };
/// ```
use std::io;
/// Import the standard hasher trait.
/// What:
///     `std::hash::Hasher` provides `write` and `finish` on the XXH3-64 hasher.
/// Why:
///     The checksum is computed while bytes stream through the scanner.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Streaming hasher interface.
/// ```
use std::hash::Hasher;
/// Import the XXH3-64 hasher type.
/// What:
///     `XxHash3_64` is the 64-bit XXH3 hash used for every record checksum.
/// Why:
///     The writer and reader must use the same hash and default seed.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { XxHash3_64 } from "twox-hash";
/// ```
use twox_hash::XxHash3_64;

/// Import frame constants and decoders from the encoding module.
/// What:
///     These names are the frame widths,
///     mark,
///     version status,
///     unescape helper,
///     and payload limit.
/// Why:
///     One encoding module owns the layout so reader and writer cannot drift.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { CHECKSUM_LEN, HEADER_LEN, ... } from "./encoding";
/// ```
use super::encoding::{
    CHECKSUM_LEN,
    HEADER_LEN,
    LENGTH_LEN,
    MARK,
    MARK_LEN,
    MARK_START,
    MAX_ENCODED_PAYLOAD_BYTES,
    StartStatus,
    parse_header,
    unstuff,
};
/// Import the verified-payload decoder from the decoding module.
/// What:
///     `decode_payload` turns unstuffed bytes into a plain `Record`.
/// Why:
///     The reader calls it only after a checksum holds.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { decodePayload } from "./decoding";
/// ```
use super::decoding::decode_payload;
/// Import the record and read-stat types.
/// What:
///     `ReadOutcome`,
/// `ReadStats`,
/// and `Record` are the reader's public results.
/// Why:
///     The callback receives one decoded `Record` at a time and the outcome carries counters.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import type { ReadOutcome, ReadStats, Record } from "./types";
/// ```
use super::types::{
    ReadOutcome,
    ReadStats,
    Record,
};

/// Size of the sliding read window in bytes.
/// What:
///     `64 KiB` is one bounded window the scanner refills as its cursor moves forward.
/// Why:
///     The reader never loads a whole file into memory,
///     and each file byte is read once on an ordinary forward scan.
const WINDOW_BYTES: usize = 64 * 1024;

/// What:
///     `pub(super) fn start_status(file: &File) -> io::Result<StartStatus>` reads only the file start.
/// Why:
///     The append guard needs the version check without scanning records.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function startStatus(file: FileHandle): StartStatus { ... }
/// ```
pub(super) fn start_status(file: &File) -> io::Result<StartStatus> {
    // What:     `let file_len = file.metadata()?.len()`. The open file's length.
    // Why:      A shorter file cannot hold the twelve-byte header.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const fileLen = (await file.stat()).size;
    // ```
    let file_len = file.metadata()?.len();
    if file_len < HEADER_LEN as u64 {
        return Ok(StartStatus::Unrecognized);
    }
    // What:     `let mut header = [0_u8; HEADER_LEN]`. The owner of this file writes it.
    // Why:      `parse_header` classifies exactly these twelve bytes.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const header = new Uint8Array(HEADER_LEN);
    // ```
    let mut header: [u8; HEADER_LEN] = [0_u8; HEADER_LEN];
    // What:     `read_exact_at(file, &mut header, 0)?`. Fill the header from offset zero.
    // Why:      Positioned reading leaves the caller's file cursor alone.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // await readExactAt(file, header, 0);
    // ```
    read_exact_at(file, &mut header, 0)?;
    // What:     `Ok(parse_header(&header))`. Tail -> return.
    // Why:      Report current,
    //           newer,
    //           or unrecognized exactly as the header says.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return parseHeader(header);
    // ```
    return Ok(parse_header(&header));
}

/// What:
///     `pub fn read_records<F>(file: &File, on_record: F) -> io::Result<ReadOutcome>`
///     streams every valid record through a callback.
/// Why:
///     Callers build their own maps or state without the module holding a whole file in memory,
///     and a newer version is reported without reading records or treating the file as damaged.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function readRecords(file: FileHandle, onRecord: (record: Record) => void): ReadOutcome { ... }
/// ```
pub fn read_records<F>(
    file: &File,
    mut on_record: F,
) -> io::Result<ReadOutcome>
where
    F: FnMut(Record),
{
    // What:     `let file_len = file.metadata()?.len()`. The length every bound check uses.
    // Why:      Positioned reads beyond this length are rejected before reading.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const fileLen = (await file.stat()).size;
    // ```
    let file_len = file.metadata()?.len();
    // What:     `let mut scanner = Scanner::new(file, file_len)`. The bounded sliding-window reader.
    // Why:      Every byte read and hashed is counted in its statistics.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const scanner = new Scanner(file, fileLen);
    // ```
    let mut scanner = Scanner::new(file, file_len);
    // What:     Read the header through the scanner so its bytes are counted.
    // Why:      The stats should reflect the whole file read.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const header = scanner.readExact(0, HEADER_LEN);
    // ```
    let mut header: [u8; HEADER_LEN] = [0_u8; HEADER_LEN];
    if file_len < HEADER_LEN as u64 || !scanner.copy_exact(0, &mut header)? {
        return Ok(ReadOutcome::Unrecognized);
    }
    // What:     `match parse_header(&header)`. Classify the start before any record scan.
    // Why:      A newer version is a normal answer and must stop the read at once.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // switch (parseHeader(header).kind) { ... }
    // ```
    match parse_header(&header) {
        StartStatus::Newer {
            found,
        } => return Ok(ReadOutcome::NewerVersion {
            found,
        }),
        StartStatus::Unrecognized => return Ok(ReadOutcome::Unrecognized),
        StartStatus::Current => {}
    }
    // What:     `let mut position = HEADER_LEN as u64`. The next byte offset to inspect.
    // Why:      Records begin directly after the header.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // let position = BigInt(HEADER_LEN);
    // ```
    let mut position: u64 = HEADER_LEN as u64;
    // What:     `let mut mark_bytes = [0_u8; MARK_LEN]`. A fixed buffer for one mark check.
    // Why:      Reusing it avoids allocating per candidate.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const markBytes = new Uint8Array(MARK_LEN);
    // ```
    let mut mark_bytes: [u8; MARK_LEN] = [0_u8; MARK_LEN];
    // What:     `let mut length_bytes = [0_u8; LENGTH_LEN]`. A fixed length-field buffer.
    // Why:      The four bytes decode to the encoded payload length.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const lengthBytes = new Uint8Array(LENGTH_LEN);
    // ```
    let mut length_bytes: [u8; LENGTH_LEN] = [0_u8; LENGTH_LEN];
    // What:     `let mut checksum_bytes = [0_u8; CHECKSUM_LEN]`. A fixed checksum buffer.
    // Why:      The stored checksum is compared with the streamed hash.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const checksumBytes = new Uint8Array(CHECKSUM_LEN);
    // ```
    let mut checksum_bytes: [u8; CHECKSUM_LEN] = [0_u8; CHECKSUM_LEN];
    // What:     `let mut payload_bytes: Vec<u8> = Vec::new()`. A reusable encoded-payload buffer.
    // Why:      Its length never exceeds `MAX_ENCODED_PAYLOAD_BYTES`,
    //           so memory stays bounded.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const payloadBytes: number[] = [];
    // ```
    let mut payload_bytes: Vec<u8> = Vec::new();
    loop {
        // What:     `let Some(candidate) = scanner.find_next_ff(position)? else { break; }`.
        //           Find the next `0xFF` byte at or after `position`.
        // Why:      Every record mark starts with `0xFF`,
        //           and scanning bytes once keeps resynchronization linear.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const candidate = scanner.findNextFf(position);
        // if (candidate === undefined) break;
        // ```
        let Some(candidate) = scanner.find_next_ff(position)? else {
            break;
        };
        // What:     Copy eight bytes at the candidate and compare them with `MARK`.
        // Why:      A lone `0xFF` is not a record start.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // if (!scanner.copyExact(candidate, markBytes) || !equal(markBytes, MARK)) { position = candidate + 1n; continue; }
        // ```
        if !scanner.copy_exact(candidate, &mut mark_bytes)? || mark_bytes != MARK {
            // What:     Advance one byte when the full mark does not match.
            // Why:      A later mark may still begin inside a damaged byte run.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // position = candidate + 1n;
            // ```
            position = candidate + 1;
            continue;
        }
        let length_offset = candidate + MARK_LEN as u64;
        if !scanner.copy_exact(length_offset, &mut length_bytes)? {
            position = candidate + 1;
            continue;
        }
        let encoded_len = u32::from_le_bytes(length_bytes) as usize;
        // What:     Reject a length above the greatest encoded payload before any read.
        // Why:      An absurd length costs no payload read or hash and keeps work linear.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // if (encodedLen > MAX_ENCODED_PAYLOAD_BYTES) { position = candidate + 1n; continue; }
        // ```
        if encoded_len > MAX_ENCODED_PAYLOAD_BYTES {
            position = candidate + 1;
            continue;
        }
        let payload_start = length_offset + LENGTH_LEN as u64;
        // What:     `let checksum_start = payload_start + encoded_len as u64`.
        // Why:      The checksum sits directly after the escaped payload.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const checksumStart = payloadStart + BigInt(encodedLen);
        // ```
        let checksum_start = payload_start + encoded_len as u64;
        // What:     `let record_end = checksum_start + CHECKSUM_LEN as u64`.
        // Why:      A record that runs past the file is a cut-short record.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const recordEnd = checksumStart + BigInt(CHECKSUM_LEN);
        // ```
        let record_end = checksum_start + CHECKSUM_LEN as u64;
        // What:     Reject a record that extends past the file end.
        // Why:      The last unfinished append costs only its own bytes.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // if (recordEnd > fileLen) { position = candidate + 1n; continue; }
        // ```
        if record_end > file_len {
            position = candidate + 1;
            continue;
        }
        // What:     `payload_bytes.clear()` before collecting this candidate's payload.
        // Why:      Reuse one bounded buffer instead of allocating per candidate.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // payloadBytes.length = 0;
        // ```
        payload_bytes.clear();
        // What:     `let mut hasher = XxHash3_64::new()`. A fresh streaming checksum state.
        // Why:      The checksum covers this record's mark,
        //           length,
        //           and payload.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const hasher = XxHash3_64.new();
        // ```
        let mut hasher = XxHash3_64::new();
        // What:     `let mut header_hashed = false`. Lazily feed the twelve header bytes.
        // Why:      Candidates rejected by an early `0xFF` in the payload hash nothing.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // let headerHashed = false;
        // ```
        let mut header_hashed: bool = false;
        // What:     `let mut remaining = encoded_len`. Payload bytes left to inspect.
        // Why:      The loop ends when the whole escaped payload was scanned.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // let remaining = encodedLen;
        // ```
        let mut remaining: usize = encoded_len;
        // What:     `let mut offset = payload_start`. Current payload byte offset.
        // Why:      Each chunk advances this offset.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // let offset = payloadStart;
        // ```
        let mut offset: u64 = payload_start;
        // What:     `let mut found_mark_byte = false`. Say whether a `0xFF` appeared in the payload.
        // Why:      A valid escaped payload never contains it,
        //           so such a candidate is abandoned before hashing the rest.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // let foundMarkByte = false;
        // ```
        let mut found_mark_byte: bool = false;
        // What:     `let mut candidate_hashed = 0u64`. Bytes hashed for this candidate.
        // Why:      Accumulating locally avoids borrowing the scanner while its window slice is held.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // let candidateHashed = 0n;
        // ```
        let mut candidate_hashed: u64 = 0;
        while remaining > 0 {
            let slice = scanner.ensure(offset)?;
            if slice.is_empty() {
                break;
            }
            let take = remaining.min(slice.len());
            let chunk = &slice[..take];
            // What:     `if let Some(index) = chunk.iter().position(...)` finds a `0xFF`.
            // Why:      The next mark starts at that byte,
            //           so the scanner resumes there and skips the rest of this false span.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // const index = chunk.indexOf(0xff);
            // if (index !== -1) { position = offset + BigInt(index); foundMarkByte = true; break; }
            // ```
            if let Some(index) = chunk.iter().position(|byte| return *byte == MARK_START) {
                position = offset + index as u64;
                found_mark_byte = true;
                break;
            }
            if !header_hashed {
                // What:     Feed mark and length bytes into the checksum once per candidate.
                // Why:      The checksum covers those twelve bytes too.
                //
                // In TS you'd write (pseudocode):
                // ```ts
                // hasher.write(markBytes); hasher.write(lengthBytes); headerHashed = true;
                // ```
                hasher.write(&mark_bytes);
                hasher.write(&length_bytes);
                candidate_hashed += (MARK_LEN + LENGTH_LEN) as u64;
                header_hashed = true;
            }
            // What:     Feed this payload chunk into the checksum.
            // Why:      Damage anywhere in the payload changes the final digest.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // hasher.write(chunk);
            // ```
            hasher.write(chunk);
            candidate_hashed += take as u64;
            // What:     Keep a copy of the escaped payload for decoding after verification.
            // Why:      The file is not read backward once the checksum holds.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // payloadBytes.push(...chunk);
            // ```
            payload_bytes.extend_from_slice(chunk);
            remaining -= take;
            offset += take as u64;
        }
        scanner.stats.bytes_hashed += candidate_hashed;
        // What:     Abandon a candidate whose payload contained a `0xFF`,
        //           or whose payload ended early.
        // Why:      It cannot be a valid escaped record,
        //           and `position` already points at the next candidate byte.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // if (foundMarkByte || remaining > 0) { if (remaining > 0 && !foundMarkByte) position = candidate + 1n; continue; }
        // ```
        if found_mark_byte {
            continue;
        }
        if remaining > 0 {
            position = candidate + 1;
            continue;
        }
        if !header_hashed {
            // What:     Hash the header for an empty payload record.
            // Why:      The checksum still covers mark and length bytes.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // hasher.write(markBytes); hasher.write(lengthBytes);
            // ```
            hasher.write(&mark_bytes);
            hasher.write(&length_bytes);
            scanner.stats.bytes_hashed += (MARK_LEN + LENGTH_LEN) as u64;
        }
        // What:     `let computed = hasher.finish()`. Finish the streamed XXH3-64 hash.
        // Why:      Compare it with the stored trailing checksum.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const computed = hasher.finish();
        // ```
        let computed = hasher.finish();
        if !scanner.copy_exact(checksum_start, &mut checksum_bytes)? {
            position = candidate + 1;
            continue;
        }
        let stored = u64::from_le_bytes(checksum_bytes);
        // What:     Reject a record whose checksum differs.
        // Why:      A damaged byte costs this record and the scan resumes after its mark.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // if (computed !== stored) { position = candidate + 1n; continue; }
        // ```
        if computed != stored {
            position = candidate + 1;
            continue;
        }
        // What:     `let Some(decoded) = unstuff(&payload_bytes) else { position = record_end; continue; }`.
        //           Reverse the byte stuffing.
        // Why:      Escape errors make the payload invalid without losing the next record.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const decoded = unstuff(payloadBytes);
        // if (decoded === undefined) { position = recordEnd; continue; }
        // ```
        let Some(decoded) = unstuff(&payload_bytes) else {
            position = record_end;
            continue;
        };
        // What:     `let Some(record) = decode_payload(&decoded) else { position = record_end; continue; }`.
        //           Decode the verified payload.
        // Why:      An unknown tag or malformed field costs only this record.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const record = decodePayload(decoded);
        // if (record === undefined) { position = recordEnd; continue; }
        // ```
        let Some(record) = decode_payload(&decoded) else {
            position = record_end;
            continue;
        };
        // What:     Count the valid record and deliver it.
        // Why:      The caller receives records one at a time with no whole-file buffer.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // scanner.stats.records += 1n; onRecord(record);
        // ```
        scanner.stats.records += 1;
        on_record(record);
        // What:     `position = record_end`. Advance past the verified record.
        // Why:      Marks inside a verified record are payload bytes, not record starts.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // position = recordEnd;
        // ```
        position = record_end;
    }
    // What:     `Ok(ReadOutcome::Records(scanner.stats))`. Tail -> return.
    // Why:      Hand the caller the record count and byte counters.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return { kind: "records", stats: scanner.stats };
    // ```
    return Ok(ReadOutcome::Records(scanner.stats));
}

/// A sliding read window over one open file with byte counters.
/// What:
///     `Scanner` holds a bounded window of file bytes,
///     the window's start offset,
///     the filled length,
///     and the read statistics.
/// Why:
///     Reusing bytes already in the window avoids re-reading and keeps hostile scans bounded.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// class Scanner {
///   bytes = new Uint8Array(WINDOW_BYTES); start = 0n; filled = 0;
///   stats = { records: 0n, bytesRead: 0n, bytesHashed: 0n };
/// }
/// ```
struct Scanner<'a> {
    /// The open file being scanned.
    file: &'a File,
    /// Total length of the open file in bytes.
    file_len: u64,
    /// Reusable window storage.
    buffer: Vec<u8>,
    /// File offset of the window's first byte.
    start: u64,
    /// Number of valid bytes in `buffer`.
    filled: usize,
    /// Counters reported with the read outcome.
    stats: ReadStats,
}

/// Sliding-window operations for one scan.
impl<'a> Scanner<'a> {
    /// What:
    ///     `fn new(file: &'a File, file_len: u64) -> Scanner<'a>` builds an empty window.
    /// Why:
    ///     The first `ensure` call fills the window from the requested offset.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// new Scanner(file, fileLen) { return { file, fileLen, buffer: [], start: 0n, filled: 0, stats: ... }; }
    /// ```
    fn new(
        file: &'a File,
        file_len: u64,
    ) -> Scanner<'a> {
        return Scanner {
            file,
            file_len,
            buffer: Vec::with_capacity(WINDOW_BYTES),
            start: 0,
            filled: 0,
            stats: ReadStats::default(),
        };
    }

    /// What:
    ///     `fn ensure(&mut self, offset: u64) -> io::Result<&[u8]>` returns bytes starting at `offset`.
    /// Why:
    ///     Callers read chunks out of one bounded window;
    ///     a moving cursor fills it only when the requested offset leaves it.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// ensure(offset: bigint): Uint8Array { ... }
    /// ```
    fn ensure(
        &mut self,
        offset: u64,
    ) -> io::Result<&[u8]> {
        let end = self.start + self.filled as u64;
        // What:     Refill when `offset` is outside the current window.
        // Why:      Either the scan moved past the window or a failed record stepped back.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // if (offset < this.start || offset >= this.start + BigInt(this.filled)) { this.refill(offset); }
        // ```
        if offset < self.start || offset >= end {
            if offset >= self.file_len {
                self.start = offset;
                self.filled = 0;
                return Ok(&self.buffer[..0]);
            }
            let remaining = self.file_len - offset;
            // What:     `let want = remaining.min(WINDOW_BYTES as u64) as usize`.
            // Why:      The window never extends beyond the file and never exceeds its cap.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // const want = Number(min(remaining, BigInt(WINDOW_BYTES)));
            // ```
            let want = remaining.min(WINDOW_BYTES as u64) as usize;
            self.buffer.resize(want, 0);
            // What:     `read_exact_at(self.file, &mut self.buffer[..want], offset)?`.
            // Why:      Fill the window from the requested file offset without a cursor.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // readExactAt(this.file, this.buffer.subarray(0, want), offset);
            // ```
            read_exact_at(self.file, &mut self.buffer[..want], offset)?;
            self.start = offset;
            self.filled = want;
            self.stats.bytes_read += want as u64;
        }
        let relative = (offset - self.start) as usize;
        // What:     `&self.buffer[relative..self.filled]`. Tail -> return.
        // Why:      Hand back only bytes already read starting at `offset`.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // return this.buffer.subarray(relative, this.filled);
        // ```
        return Ok(&self.buffer[relative..self.filled]);
    }

    /// What:
    ///     `fn find_next_ff(&mut self, from: u64) -> io::Result<Option<u64>>` finds the next mark-start byte.
    /// Why:
    ///     Scanning each window once in a loop keeps total work linear.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// findNextFf(from: bigint): bigint | undefined { ... }
    /// ```
    fn find_next_ff(
        &mut self,
        from: u64,
    ) -> io::Result<Option<u64>> {
        // What:     `let mut cursor = from`. The next offset to inspect.
        // Why:      Each iteration either finds `0xFF` or moves past one window slice.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // let cursor = from;
        // ```
        let mut cursor: u64 = from;
        loop {
            let slice = self.ensure(cursor)?;
            if slice.is_empty() {
                return Ok(None);
            }
            if let Some(index) = slice.iter().position(|byte| return *byte == MARK_START) {
                return Ok(Some(cursor + index as u64));
            }
            cursor += slice.len() as u64;
        }
    }

    /// What:
    ///     `fn copy_exact(&mut self, offset: u64, dest: &mut [u8]) -> io::Result<bool>`
    ///     copies bytes into a fixed buffer.
    /// Why:
    ///     Header fields and a mark can cross a window boundary and still copy completely.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// copyExact(offset: bigint, dest: Uint8Array): boolean { ... }
    /// ```
    fn copy_exact(
        &mut self,
        offset: u64,
        dest: &mut [u8],
    ) -> io::Result<bool> {
        // What:     `let mut filled = 0usize`. Bytes copied into `dest` so far.
        // Why:      A chunk loop fills the whole buffer across window refills.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // let filled = 0;
        // ```
        let mut filled: usize = 0;
        // What:     `let mut cursor = offset`. Current file offset being copied.
        // Why:      Each take advances both the file cursor and destination index.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // let cursor = offset;
        // ```
        let mut cursor: u64 = offset;
        while filled < dest.len() {
            let slice = self.ensure(cursor)?;
            if slice.is_empty() {
                return Ok(false);
            }
            let take = (dest.len() - filled).min(slice.len());
            dest[filled..filled + take].copy_from_slice(&slice[..take]);
            filled += take;
            cursor += take as u64;
        }
        return Ok(true);
    }
}
