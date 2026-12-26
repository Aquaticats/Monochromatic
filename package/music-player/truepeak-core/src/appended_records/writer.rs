//! Appending records,
//! writing a new file with read-back verification,
//! and its guards.

/// Import the standard I/O result and error types.
/// What:
///     `io::Result` and `io::Error` report encoding,
///     write,
///     sync,
///     and read-back failures.
/// Why:
///     A caller deletes the older file only after the new one returns success.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type Result<T> = { ok: true; value: T } | { ok: false; error: Error };
/// ```
use std::io;

/// Import the encoded-header and frame builders.
/// What:
///     `StartStatus`,
/// `encode_frame`,
/// and `encode_header` produce the bytes this writer stores.
/// Why:
///     One encoding module owns the layout the reader mirrors.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { encodeFrame, encodeHeader, StartStatus } from "./encoding";
/// ```
use super::encoding::{
    HEADER_LEN,
    StartStatus,
    encode_frame,
    encode_header,
};
/// Import the header check and read-back functions.
/// What:
///     `start_status` checks the existing version,
///     and `read_records` streams the written file back for verification.
/// Why:
///     A newer version must not be appended to,
///     and writing anew succeeds only after the whole file was read back.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { readRecords, startStatus } from "./reader";
/// ```
use super::reader::{
    read_records,
    start_status,
};
/// Import the positioned-file trait the writer writes through.
/// What:
///     `RecordFile` is the small trait whose `write_all_at`,
/// `set_len`,
/// `sync_all` and `len` write and verify one open file.
/// Why:
///     appending and writing anew take any open file behind this trait,
/// so the writer needs no path of its own.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import type { RecordFile } from "./record_file";
/// ```
use super::record_file::RecordFile;
/// Import the result shapes the writer returns and compares.
/// What:
///     `ReadOutcome` classifies the read-back start and `Record` is written or compared.
/// Why:
///     Verification needs both to prove every record came back exactly.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import type { ReadOutcome, Record } from "./types";
/// ```
use super::types::{
    ReadOutcome,
    Record,
};

/// How many bytes are gathered before they are written.
/// What:
///     One mebibyte,
///     the most one write request of Linux carries to a file system that runs as a program
///     (`fuse_max_pages_limit` in `fs/fuse/inode.c`,
///     256 pages of 4 KiB).
/// Why:
///     Android's shared storage,
///     many USB sticks and network mounts are such file systems.
///     A record has some 150 bytes,
///     so written one by one,
///     32,768 waiting levels asked such a drive 32,768 times where five times do.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const BYTES_IN_ONE_WRITE = 1024 * 1024;
/// ```
pub(crate) const BYTES_IN_ONE_WRITE: usize = 1024 * 1024;

/// Write frames one behind the other and say where the last one ends.
/// What:
///     `frames: impl Iterator<Item = io::Result<Vec<u8>>>` hands out one encoded record after the other,
///     or the error that encoding it met.
///     They are gathered in one buffer,
///     which is written whenever it holds [`BYTES_IN_ONE_WRITE`].
/// Why:
///     Appending and writing anew both need it,
///     and the buffer keeps a new file of a million songs from standing in memory whole.
///     A write that breaks off leaves whole records and at most one unfinished one,
///     as before.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function writeFrames(file: RecordFile, frames: Iterable<Uint8Array>, start: number): number { ... }
/// ```
fn write_frames(
    file: &dyn RecordFile,
    frames: impl Iterator<Item = io::Result<Vec<u8>>>,
    start: u64,
) -> io::Result<u64> {
    let mut offset: u64 = start;
    let mut waiting: Vec<u8> = Vec::new();
    for frame in frames {
        // What:     `extend_from_slice` copies the frame's bytes to the end of the buffer; `?` passes an error on.
        // Why:      The buffer keeps its room between two writes, so nothing is asked of the allocator again.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // waiting.push(...frame);
        // ```
        waiting.extend_from_slice(&frame?);
        if waiting.len() >= BYTES_IN_ONE_WRITE {
            file.write_all_at(&waiting, offset)?;
            offset += waiting.len() as u64;
            waiting.clear();
        }
    }
    if !waiting.is_empty() {
        file.write_all_at(&waiting, offset)?;
        offset += waiting.len() as u64;
    }
    return Ok(offset);
}

/// What:
///     `pub fn append_records(file: &File, records: &[Record]) -> io::Result<()>`
///     adds records at the end of an open file.
/// Why:
///     Android gives only an open file,
///     and a crash mid-write loses only the last unfinished record.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function appendRecords(file: FileHandle, records: Record[]): void { ... }
/// ```
pub fn append_records(
    file: &dyn RecordFile,
    records: &[Record],
) -> io::Result<()> {
    // What:     Check the start before appending.
    // Why:      Appending to a newer version's file would corrupt a format this crate does not know.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const status = startStatus(file);
    // if (status.kind === "newer") throw new Error(`file has newer format version ${status.found}`);
    // if (status.kind !== "current") throw new Error("file start is not this format");
    // ```
    match start_status(file)? {
        StartStatus::Current => {}
        StartStatus::Newer {
            found,
        } => {
            return Err(io::Error::new(
                io::ErrorKind::InvalidData,
                format!("refusing to append to newer format version {found}"),
            ));
        }
        StartStatus::Unrecognized => {
            return Err(io::Error::new(
                io::ErrorKind::InvalidData,
                "refusing to append to a file with an unrecognized start",
            ));
        }
    }
    // What:     Encode every record before writing any of them.
    // Why:      An overlong record fails the call without leaving half a batch behind.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const frames = records.map(r => encodeFrame(r));
    // ```
    let mut frames: Vec<Vec<u8>> = Vec::with_capacity(records.len());
    for record in records {
        frames.push(encode_frame(record)?);
    }
    // What:     `frames.into_iter().map(Ok)` hands the frames over one by one, each marked as encoded without error.
    // Why:      Appended records go directly behind all existing bytes, where `file.len()` says the file ends.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const offset = writeFrames(file, frames, (await file.stat()).size);
    // ```
    let offset = write_frames(file, frames.into_iter().map(Ok), file.len()?)?;
    // What:     Log the append entry result without any path bytes.
    // Why:      Logs reconstruct calls while keeping names private.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // log.debug({ count: records.length, endOffset: offset }, "appended records");
    // ```
    tracing::debug!(
        record_count = records.len(),
        end_offset = offset,
        "appended records to the record file"
    );
    return Ok(());
}

/// What:
///     `pub fn write_new_file(file: &File, records: &[Record]) -> io::Result<()>` writes a complete new file,
///     forces it to disk,
///     and reads it back whole before returning success.
/// Why:
///     The caller may delete the older file only after this returns `Ok`,
///     and success proves every written record read back intact.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// async function writeNewFile(file: FileHandle, records: Record[]): Promise<void> {
///   await file.truncate(0);
///   await writeAllAt(file, encodeHeader(), 0);
///   let offset = HEADER_LEN;
///   for (const record of records) { const frame = encodeFrame(record); await writeAllAt(file, frame, offset); offset += frame.length; }
///   await file.sync();
///   verifyReadBack(file, records);
/// }
/// ```
pub fn write_new_file(
    file: &dyn RecordFile,
    records: &[Record],
) -> io::Result<()> {
    // What:     Hand over to the shared writer, asking it to force the file to disk.
    // Why:      This is the writer for facts, whose older file is deleted next.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // await writeWhole(file, records, true);
    // ```
    return write_whole(file, records, true, true);
}

/// What:
///     `pub fn write_new_file_unforced(..)` writes and reads back a complete new file
///     without forcing it to the disk.
///     `&dyn RecordFile` is a borrowed handle of whatever type implements the trait (not an owned `Box`),
///     and `&[Record]` a borrowed list (not an owned `Vec`).
/// Why:
///     For the listening state:
///     a power loss then costs the last track and position in this file,
///     which the app keeps in its own folder too.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const writeNewFileUnforced = (file, records) => writeWhole(file, records, false);
/// ```
pub fn write_new_file_unforced(
    file: &dyn RecordFile,
    records: &[Record],
) -> io::Result<()> {
    return write_whole(file, records, false, true);
}

/// What:
///     `pub fn write_new_file_without_reading_it_back(..)` writes a complete new file
///     and reads nothing through the handle it writes by.
/// Why:
///     A drive that only takes whole files (an rclone mount with its defaults)
///     cannot read a file that is open for writing.
///     The caller reads it back once it is closed,
///     before the older file goes.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const writeNewFileWithoutReadingItBack = (file, records, forceToDisk) => writeWhole(file, records, forceToDisk, false);
/// ```
pub fn write_new_file_without_reading_it_back(
    file: &dyn RecordFile,
    records: &[Record],
    force_to_disk: bool,
) -> io::Result<()> {
    return write_whole(file, records, force_to_disk, false);
}

/// What:
///     `fn write_whole(..)` is both writers;
///     `force_to_disk: bool` says whether to flush before reading back.
/// Why:
///     The two differ in that one step.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function writeWhole(file, records, forceToDisk) { /* truncate, header, records, sync?, verify */ }
/// ```
fn write_whole(
    file: &dyn RecordFile,
    records: &[Record],
    force_to_disk: bool,
    read_back: bool,
) -> io::Result<()> {
    // What:     `file.set_len(0)?`. Empty the new file before writing its header.
    // Why:      A reused descriptor cannot leave old trailing bytes after the new content.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // await file.truncate(0);
    // ```
    file.set_len(0)?;
    // What:     `let header = encode_header()`. Build the current-version header.
    // Why:      Every new file starts with magic and format version.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const header = encodeHeader();
    // ```
    let header = encode_header();
    // What:     Write the header at offset zero.
    // Why:      The header is the first twelve bytes of the new file.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // await writeAllAt(file, header, 0);
    // ```
    file.write_all_at(&header, 0)?;
    // What:     `records.iter().map(encode_frame)` encodes each record only when its turn comes.
    // Why:      The new file holds the records in order with their checksums, behind the header, and is never in
    //           memory whole.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const offset = writeFrames(file, records.map(encodeFrame), HEADER_LEN);
    // ```
    let offset = write_frames(file, records.iter().map(encode_frame), HEADER_LEN as u64)?;
    // What:     `file.sync_all()?`. Force file data and metadata to disk, when asked to.
    // Why:      The older file is deleted next. Without this a power loss could leave the new one empty
    //           and the old one gone, which is hours of measuring. Android also reports a full card only here.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // if (forceToDisk) await file.sync();
    // ```
    if force_to_disk {
        file.sync_all()?;
    }
    // What:     `verify_read_back(file, records)?`. Re-read the whole new file and compare.
    // Why:      Success is the module's statement that the older file may go.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // verifyReadBack(file, records);
    // ```
    if read_back {
        verify_read_back(file, records)?;
    }
    tracing::debug!(
        record_count = records.len(),
        end_offset = offset,
        "wrote a new record file"
    );
    return Ok(());
}

/// What:
///     `pub fn verify_read_back(file: &File, expected: &[Record]) -> io::Result<()>`
///     streams the file back and requires every expected record in order.
/// Why:
///     A short,
///     damaged,
///     or different new file must fail before the caller deletes the older file.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function verifyReadBack(file: FileHandle, expected: Record[]): void { ... }
/// ```
pub fn verify_read_back(
    file: &dyn RecordFile,
    expected: &[Record],
) -> io::Result<()> {
    // What:     `let mut index = 0usize`. Next expected record index.
    // Why:      The callback compares each delivered record with this position.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // let index = 0;
    // ```
    let mut index: usize = 0;
    // What:     `let mut mismatch: Option<String> = None`. First mismatch message.
    // Why:      The callback cannot return an error into `read_records`,
    //           so it records the first difference.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // let mismatch: string | undefined;
    // ```
    let mut mismatch: Option<String> = None;
    // What:     Stream the file back through the normal reader.
    // Why:      Verification uses the same checksum and framing checks a later launch uses.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const outcome = readRecords(file, record => { ... });
    // ```
    let outcome = read_records(file, |record| {
        if mismatch.is_some() {
            return;
        }
        let Some(expected_record) = expected.get(index) else {
            mismatch = Some(format!("read back has an extra record at index {index}"));
            return;
        };
        // What:     Compare the record content with the expected one.
        // Why:      A valid record with different content still fails read-back.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // if (!recordsEqual(expectedRecord, record)) { mismatch = `record ${index} differs`; return; }
        // ```
        if expected_record != &record {
            mismatch = Some(format!(
                "read back record {index} differs from what was written"
            ));
            return;
        }
        index += 1;
    })?;
    // What:     Return the first content mismatch as an error.
    // Why:      A different record means the new file is not what was asked for.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // if (mismatch !== undefined) throw new Error(mismatch);
    // ```
    if let Some(message) = mismatch {
        return Err(io::Error::new(io::ErrorKind::InvalidData, message));
    }
    // What:     Require a current-version read with exactly the expected record count.
    // Why:      A short file or a newer-version start fails read-back even when no mismatch was seen.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // if (outcome.kind !== "records" || outcome.stats.records !== BigInt(expected.length)) throw new Error("read back count differs");
    // ```
    match outcome {
        ReadOutcome::Records(stats) => {
            if stats.records != expected.len() as u64 || index != expected.len() {
                return Err(io::Error::new(
                    io::ErrorKind::InvalidData,
                    format!(
                        "read back delivered {} of {} records",
                        stats.records,
                        expected.len()
                    ),
                ));
            }
        }
        other => {
            return Err(io::Error::new(
                io::ErrorKind::InvalidData,
                format!("read back did not find the current file start: {other:?}"),
            ));
        }
    }
    return Ok(());
}
