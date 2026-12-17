//! Streams one file's bytes through the rule sets in bounded chunks.
//! The first 8 KiB is always read before the binary-tail decision,
//! and a NUL-free file is then scanned one chunk of complete lines at a time so a large text file never stays whole in memory.
//!
//! Memory held per worker is the probe,
//! one chunk of complete lines,
//! one read buffer,
//! and at most one unfinished line;
//! a file with ordinary newlines therefore stays bounded regardless of its size.

/// Imports the file handle type for opening and reading one candidate path.
use std::fs::File;
/// Imports the read trait and the error type the file open and read operations return.
use std::io::{
    Error as IoError,
    Read,
};
/// Imports the borrowed path type of one candidate file.
use std::path::Path;

/// Imports the compiled rule sets every chunk is scanned with.
use crate::frx_load::LoadedRules;
/// Imports the whole-buffer renderer for the small/binary probe case and the streaming-capable chunk renderer.
use crate::frx_scan::{
    scan_file,
    scan_file_from_line,
};
/// Imports the probe length shared with the binary-tail contract.
use crate::BIN_PROBE_SIZE;

/// How many bytes one read call asks the file for.
///
/// Equal to one probe:
/// eight reads fill one scan chunk,
/// and the stack buffer costs the same 8 KiB every file already paid for its probe.
const STREAM_READ_BYTES: usize = BIN_PROBE_SIZE;

/// How much complete-line data one scan batch holds before it is scanned and dropped.
///
/// Eight read buffers:
/// 64 KiB keeps a full batch for the line-batched engine while a worker's resident memory stays bounded;
/// measured 2026-12-16 on a 16 MiB text fixture,
/// the streaming scan peaked at 11,876 KiB resident against 19,740 KiB for the whole-file read (PERF.md records the measurement).
const SCAN_CHUNK_BYTES: usize = 8 * BIN_PROBE_SIZE;

/// What:
///     Appends freshly read bytes to the pending line buffer and scans whole lines once a batch is large enough.
/// Why:
///     A chunk must end on a newline so no rule's line-anchored or bounded match sees a split line,
///     and scanning at line boundaries is what lets the file be dropped chunk by chunk.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function feedStreamBytes(bytes: Uint8Array, state: StreamState): void {
///   state.chunk.push(...bytes);
///   const nl = bytes.lastIndexOf(0x0A);
///   if (nl !== -1) state.completeEnd = state.start + nl + 1;
///   if (state.chunk.length >= SCAN_CHUNK_BYTES && state.completeEnd > 0) flush();
/// }
/// ```
fn feed_stream_bytes(
    bytes: &[u8],
    chunk: &mut Vec<u8>,
    complete_end: &mut usize,
    next_line: &mut usize,
    display: &str,
    loaded: &LoadedRules,
    findings: &mut Vec<String>,
) {
    // What: remember where the new bytes begin so a newline position can name its chunk offset.
    // Why: complete_end is an absolute offset into chunk.
    let start: usize = chunk.len();
    // What: append the fresh bytes to the pending chunk.
    // Why: complete lines may span several read calls.
    chunk.extend_from_slice(bytes,);
    // What: find the last newline in the fresh bytes and mark the complete-line prefix through it.
    // Why: only bytes up to a newline form whole lines the matcher may see.
    if let Some(last_newline) = memchr::memrchr(b'\n', bytes) {
        *complete_end = start + last_newline + 1;
    }
    // What: scan and drop the complete-line prefix once the pending data reaches a batch.
    // Why: bounding the chunk is the whole point of streaming the read.
    if (chunk.len() >= SCAN_CHUNK_BYTES) && (*complete_end > 0) {
        // What: render findings for the complete lines; slice borrows the chunk read-only during the call.
        // Why: scan_file_from_line takes absolute line numbers so line counts stay file-wide across chunks.
        findings.extend(scan_file_from_line(
            display,
            &chunk[..*complete_end],
            loaded,
            *next_line,
        ),);
        // What: count the physical lines in the complete prefix, one newline per line including empty lines.
        // Why: the next chunk's first line number advances by exactly those lines.
        *next_line += memchr::memchr_iter(b'\n', &chunk[..*complete_end],).count();
        // What: drop the scanned prefix, keeping the unfinished line as the new chunk start.
        // Why: its match cannot be decided until the rest of that line arrives.
        chunk.drain(..*complete_end,);
        // What: the remaining bytes end at the last newline, so they hold no complete line yet.
        // Why: a later feed must find the new prefix's next newline itself.
        *complete_end = 0;
    }
}

/// What:
///     Opens one candidate path,
///     applies the binary-probe policy,
///     and streams a NUL-free file through the rule sets in bounded chunks.
/// Why:
///     The whole file used to be held in one Vec per rayon worker,
///     so a multi-gigabyte tracked text file could exhaust memory during --all;
///     streaming keeps each worker's resident bytes independent of file size apart from its longest line.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function scanPathWithBinaryCheck(path: string, display: string, loaded: LoadedRules): string[] {
///   const file = open(path);
///   const probe = readUpTo(file, BIN_PROBE_SIZE);
///   if (probe.length < BIN_PROBE_SIZE || probe.includes(0)) return scanFile(display, probe, loaded);
///   return streamCompleteLinesAndTail(file, probe, display, loaded);
/// }
/// ```
pub(crate) fn scan_path_with_binary_check(
    path: &Path,
    display: &str,
    loaded: &LoadedRules,
) -> Result<Vec<String>, IoError> {
    // What: open the candidate file read-only.
    // Why: a missing or unreadable path propagates as the caller's read-error finding.
    let mut file: File = File::open(path,)?;
    // What: allocate exactly the probe window and read up to its length.
    // Why: the first 8 KiB decides whether the file is binary and is always scanned.
    let mut probe: Vec<u8> = Vec::with_capacity(BIN_PROBE_SIZE,);
    (&mut file)
        .take(BIN_PROBE_SIZE as u64,)
        .read_to_end(&mut probe,)?;
    // What: scan the probe alone when the file ended inside it or the probe holds a NUL byte.
    // Why: preserves the binary-tail cap and the smaller-than-probe whole-file scan.
    if (probe.len() < BIN_PROBE_SIZE) || memchr::memchr(0, &probe,).is_some() {
        return Ok(scan_file(display, &probe, loaded,),);
    }
    // What: pending complete-line buffer, absolute complete-prefix end, and next chunk's first line number.
    // Why: these carry the streaming state across read calls.
    let mut chunk: Vec<u8> = Vec::with_capacity(SCAN_CHUNK_BYTES,);
    let mut complete_end: usize = 0;
    let mut next_line: usize = 1;
    let mut findings: Vec<String> = Vec::new();
    // What: feed the already-read probe through the same line-chunk state machine as the tail.
    // Why: a line may start in the probe and finish in the next read.
    feed_stream_bytes(
        &probe,
        &mut chunk,
        &mut complete_end,
        &mut next_line,
        display,
        loaded,
        &mut findings,
    );
    // What: a reusable stack buffer for every subsequent read.
    // Why: it bounds each read call to STREAM_READ_BYTES and allocates nothing per iteration.
    let mut read_buffer: [u8; STREAM_READ_BYTES] = [0; STREAM_READ_BYTES];
    // What: read the rest of the file, feeding each slice into the chunk state machine until EOF.
    // Why: the file is never materialized whole after this point.
    loop {
        let read: usize = file.read(&mut read_buffer,)?;
        if read == 0 {
            break;
        }
        feed_stream_bytes(
            &read_buffer[..read],
            &mut chunk,
            &mut complete_end,
            &mut next_line,
            display,
            loaded,
            &mut findings,
        );
    }
    // What: scan whatever remains after EOF, which is either complete lines under a batch or the final unterminated line.
    // Why: the tail holds the last line's matches and must still be scanned in full.
    if !chunk.is_empty() {
        findings.extend(scan_file_from_line(
            display,
            &chunk,
            loaded,
            next_line,
        ),);
    }
    // What: return every rendered finding in this file's chunk order.
    // Why: the caller merges them with pathname findings and labels them.
    return Ok(findings,);
}
