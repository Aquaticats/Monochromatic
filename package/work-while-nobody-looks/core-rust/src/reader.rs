//! What:
//!  The readers of one run's kept output:
//!  frames from a position,
//!  the end,
//!  waiting and removal.
//! Why:
//!  Any number of readers may read at their own speed without holding the writer or each other.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! const reading = read_kept_output(folder, from, wait);
//! const now = latest_position(folder);
//! remove_kept_output(folder);
//! ```

/// The shared frame and file-name constants.
use crate::format::{
    ALL_FILES,
    DATA_FILES,
    END_BYTES,
    END_MAGIC,
    FRAME_HEADER,
    KIND_DISK_FULL,
    KIND_ERROR,
    KIND_OUTPUT,
    STATE_FILE,
    parse_frame_header,
};
/// The public types this file builds and returns.
use crate::{
    KeptEnd,
    KeptItem,
    OutputStream,
    Reading,
};
/// The standard file and open-options types.
use std::fs::{
    File,
    OpenOptions,
};
/// The reading,
/// seeking and error types.
use std::io::{
    self,
    Read,
    Seek,
    SeekFrom,
};
/// The borrowed path.
use std::path::Path;
/// The clock and duration of a wait.
use std::time::{
    Duration,
    Instant,
};

/// What:
///  One frame the reader took from a data file.
/// Why:
///  Frames from the beginning and both tails are sorted by their logical offset before pieces are returned.
struct Frame {
    /// The logical position of the first returned byte.
    start: u64,
    /// The kind byte of the frame.
    kind: u8,
    /// The payload bytes from `start` to the piece's end.
    payload: Vec<u8>,
}

/// What:
///  Reads the end record and whether a writer still holds the state file.
/// Why:
///  An end record is the finished status,
///  and no lock without it means the writer went away early.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const end = readEnd(folder); // Finished, Missing or undefined while running
/// ```
///
/// # Errors
/// The system's error when the state file cannot be opened or read.
fn read_end(folder: &Path) -> io::Result<Option<KeptEnd>> {
    let mut file: File = OpenOptions::new()
        .read(true)
        .write(true)
        .open(folder.join(STATE_FILE))?;
    let writer_gone: bool = match file.try_lock_shared() {
        Ok(()) => true,
        Err(std::fs::TryLockError::WouldBlock) => false,
        Err(std::fs::TryLockError::Error(error)) => return Err(error),
    };
    let mut bytes: [u8; END_BYTES] = [0; END_BYTES];
    file.seek(SeekFrom::Start(0))?;
    let complete: bool = file.read_exact(&mut bytes).is_ok();
    if complete && bytes[0..4] == END_MAGIC {
        let status_bytes: [u8; 4] = [bytes[4], bytes[5], bytes[6], bytes[7]];
        return Ok(Some(KeptEnd::Finished(i32::from_le_bytes(status_bytes))));
    }
    if writer_gone {
        return Ok(Some(KeptEnd::Missing));
    }
    return Ok(None);
}

/// What:
///  Scans the data files for frames at or after `from`,
///  and finds the newest position.
/// Why:
///  Payload bytes before `from` are skipped by seeking,
///  so memory does not grow with the file size.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// for (const name of DATA_FILES) for (;;) { read header; if (end <= from) seek; else read payload; }
/// ```
///
/// # Errors
/// The system's error when a data file cannot be opened,
/// read or sought.
fn scan_frames(
    folder: &Path,
    from: u64,
    keep_payloads: bool,
) -> io::Result<(Vec<Frame>, u64)> {
    let mut frames: Vec<Frame> = Vec::new();
    let mut max_end: u64 = 0;
    for name in DATA_FILES {
        let mut file: File = match File::open(folder.join(name)) {
            Ok(opened) => opened,
            Err(error) if error.kind() == io::ErrorKind::NotFound => continue,
            Err(error) => return Err(error),
        };
        let file_len: u64 = file.metadata()?.len();
        let mut pos: u64 = 0;
        while pos.saturating_add(FRAME_HEADER as u64) <= file_len {
            file.seek(SeekFrom::Start(pos))?;
            let mut header_bytes: [u8; FRAME_HEADER] = [0; FRAME_HEADER];
            if file.read_exact(&mut header_bytes).is_err() {
                break;
            }
            let Some(header) = parse_frame_header(&header_bytes) else {
                break;
            };
            let payload_len: u64 = u64::from(header.len);
            let payload_start: u64 = pos.saturating_add(FRAME_HEADER as u64);
            let payload_end: u64 = payload_start.saturating_add(payload_len);
            if payload_end > file_len {
                break;
            }
            let end: u64 = header.offset.saturating_add(payload_len);
            if end > max_end {
                max_end = end;
            }
            let keep: bool = keep_payloads
                && if header.kind == KIND_DISK_FULL {
                    header.offset >= from
                } else {
                    end > from
                };
            if keep {
                let mut payload: Vec<u8> = Vec::new();
                let mut start: u64 = header.offset;
                if header.kind != KIND_DISK_FULL {
                    let skip: u64 = from.saturating_sub(header.offset).min(payload_len);
                    let read_len: u64 = payload_len.saturating_sub(skip);
                    start = header.offset.saturating_add(skip);
                    file.seek(SeekFrom::Start(payload_start.saturating_add(skip)))?;
                    payload.resize(read_len as usize, 0);
                    if file.read_exact(&mut payload).is_err() {
                        break;
                    }
                }
                frames.push(Frame {
                    start,
                    kind: header.kind,
                    payload,
                });
            }
            pos = payload_end;
        }
    }
    frames.sort_by_key(|frame| {
        let order: u8 = if frame.kind == KIND_DISK_FULL { 0 } else { 1 };
        return (frame.start, order);
    });
    return Ok((frames, max_end));
}

/// What:
///  Turns scanned frames into the items of one reading,
///  with skipped bytes at their place.
/// Why:
///  A reader that lagged sees how many middle bytes it missed before the pieces that remain.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// let cursor = from; for (const frame of frames) { if (frame.start > cursor) items.push({ skipped: frame.start - cursor }); items.push(piece); }
/// ```
fn reading_from(
    frames: Vec<Frame>,
    from: u64,
    end: Option<KeptEnd>,
) -> Reading {
    let mut items: Vec<KeptItem> = Vec::new();
    let mut cursor: u64 = from;
    for frame in frames {
        if frame.kind == KIND_DISK_FULL {
            if frame.start < cursor {
                continue;
            }
            if frame.start > cursor {
                items.push(KeptItem::Skipped {
                    skipped: frame.start - cursor,
                });
                cursor = frame.start;
            }
            items.push(KeptItem::DiskFull);
            continue;
        }
        let end_pos: u64 = frame.start.saturating_add(frame.payload.len() as u64);
        if end_pos <= cursor {
            continue;
        }
        if frame.start > cursor {
            items.push(KeptItem::Skipped {
                skipped: frame.start - cursor,
            });
            cursor = frame.start;
        }
        items.push(piece_of(frame.kind, frame.payload));
        cursor = end_pos;
    }
    return Reading {
        items,
        next: cursor,
        end,
    };
}

/// What:
///  Builds one piece item from its kind and bytes.
/// Why:
///  The kind byte maps back to the stream the piece came from.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const pieceOf = (kind, bytes) => ({ stream: kind === KIND_OUTPUT ? 'stdout' : 'stderr', bytes });
/// ```
fn piece_of(
    kind: u8,
    bytes: Vec<u8>,
) -> KeptItem {
    let stream: OutputStream = if kind == KIND_OUTPUT {
        OutputStream::StandardOutput
    } else {
        OutputStream::StandardError
    };
    return KeptItem::Piece {
        stream,
        bytes,
    };
}

/// What:
///  Reads from `from`,
///  waiting by sleeping until pieces,
///  the end,
///  or `wait` elapses.
/// Why:
///  A reader waits without spending a processor while the writer is slow.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// while (true) { const reading = tryRead(); if (items.length || end || elapsed >= wait) return reading; sleep(5); }
/// ```
///
/// # Errors
/// The system's error when a file of the kept output cannot be read.
pub(crate) fn read_kept_output(
    folder: &Path,
    from: u64,
    wait: Duration,
) -> io::Result<Reading> {
    let started: Instant = Instant::now();
    loop {
        let end: Option<KeptEnd> = read_end(folder)?;
        let (frames, _): (Vec<Frame>, u64) = scan_frames(folder, from, true)?;
        let reading: Reading = reading_from(frames, from, end);
        let elapsed: Duration = started.elapsed();
        if !reading.items.is_empty() || reading.end.is_some() || elapsed >= wait {
            return Ok(reading);
        }
        let remaining: Duration = wait.saturating_sub(elapsed);
        let pause: Duration = remaining.min(Duration::from_millis(5));
        std::thread::sleep(pause);
    }
}

/// What:
///  Reads every frame header to find the position after the newest byte.
/// Why:
///  A reader starting now asks for this position and gets only what comes from now on.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// return scanFrames(folder, Infinity, false).maxEnd;
/// ```
///
/// # Errors
/// The system's error when a data file cannot be read.
pub(crate) fn latest_position(folder: &Path) -> io::Result<u64> {
    let (_, max_end): (Vec<Frame>, u64) = scan_frames(folder, u64::MAX, false)?;
    return Ok(max_end);
}

/// What:
///  Removes the files of one kept output,
///  ignoring files already gone.
/// Why:
///  Who removes the kept output and when is the caller's business.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// for (const name of ALL_FILES) rm(folder + name, { force: true });
/// ```
///
/// # Errors
/// The system's error when a file exists and cannot be removed.
pub(crate) fn remove_kept_output(folder: &Path) -> io::Result<()> {
    for name in ALL_FILES {
        match std::fs::remove_file(folder.join(name)) {
            Ok(()) => {}
            Err(error) if error.kind() == io::ErrorKind::NotFound => {}
            Err(error) => return Err(error),
        }
    }
    return Ok(());
}

/// Declares the reader's sidecar tests.
#[cfg(test)]
#[path = "reader_tests.rs"]
mod tests;
