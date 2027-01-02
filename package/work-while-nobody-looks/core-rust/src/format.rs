//! What:
//!  The file names,
//!  frame header and end-record bytes shared by the writer and the reader.
//! Why:
//!  Both sides must agree on every byte of the format,
//!  and one file keeps them from drifting apart.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! const header = frameHeader(kind, offset, length);
//! const parsed = parseFrameHeader(bytes);
//! ```

/// What:
///  The names of the files in one kept output folder.
///  The siblings are the folder's own name (owned by the caller) and the state file.
/// Why:
///  The beginning,
///  the two tails that take turns and the state file are removed together.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const DATA_FILES = ['begin', 'tail-0', 'tail-1'];
/// const ALL_FILES = ['begin', 'tail-0', 'tail-1', 'state'];
/// ```
pub(crate) const DATA_FILES: [&str; 3] = ["begin", "tail-0", "tail-1"];
/// The state file that the writer locks and later holds the end record.
pub(crate) const STATE_FILE: &str = "state";
/// Every file one kept output folder holds.
pub(crate) const ALL_FILES: [&str; 4] = ["begin", "tail-0", "tail-1", "state"];

/// What:
///  The integer kind of a piece from standard output.
/// Why:
///  The header holds one byte,
///  and the reader maps it back to `OutputStream`.
pub(crate) const KIND_OUTPUT: u8 = 0;
/// The integer kind of a piece from standard error.
pub(crate) const KIND_ERROR: u8 = 1;
/// The integer kind of the disk-full notice.
pub(crate) const KIND_DISK_FULL: u8 = 2;

/// What:
///  The bytes at the start of every frame.
/// Why:
///  A torn or stale frame whose magic does not match is refused by the reader.
pub(crate) const FRAME_MAGIC: [u8; 4] = *b"KWNO";
/// What:
///  How many header bytes precede every payload.
///  `usize` is the whole number type for a byte count (not `u32` or `u64`).
/// Why:
///  One length is added and subtracted in memory,
///  while the header stores its numbers in fixed bytes.
pub(crate) const FRAME_HEADER: usize = 17;

/// What:
///  The bytes at the start of the end record in the state file.
/// Why:
///  A partial end record is not an end,
///  and the magic separates it from an empty file.
pub(crate) const END_MAGIC: [u8; 4] = *b"KEND";
/// How many bytes the end record holds:
/// magic and status.
pub(crate) const END_BYTES: usize = 8;

/// What:
///  Builds the 17-byte header of one frame.
///  `kind` is one of the three KIND constants,
///  `offset` the logical byte position,
///  and `len` the payload's length.
/// Why:
///  Both the writer and the reader's tests build headers the same way.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const header = new Uint8Array(17); header.set(MAGIC); header.set(u64(offset), 4); header[12] = kind; header.set(u32(len), 13);
/// ```
pub(crate) fn frame_header(
    kind: u8,
    offset: u64,
    len: u32,
) -> [u8; FRAME_HEADER] {
    let mut header: [u8; FRAME_HEADER] = [0; FRAME_HEADER];
    header[0..4].copy_from_slice(&FRAME_MAGIC);
    header[4..12].copy_from_slice(&offset.to_le_bytes());
    header[12] = kind;
    header[13..17].copy_from_slice(&len.to_le_bytes());
    return header;
}

/// What:
///  One parsed frame header.
///  `Option` is Rust's "a value or nothing".
/// Why:
///  A header with the wrong magic or an unknown kind stops the reader at the last whole frame.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type Header = { kind: number; offset: number; len: number };
/// ```
pub(crate) struct FrameHeader {
    /// The stream or notice kind.
    pub kind: u8,
    /// The logical byte position where the payload begins.
    pub offset: u64,
    /// How many payload bytes follow the header.
    pub len: u32,
}

/// What:
///  Reads one frame header,
///  refusing the wrong magic or an unknown kind.
/// Why:
///  The reader stops before a torn trailing frame instead of exposing it as a piece.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const header = parseFrameHeader(bytes); // undefined when torn or unknown
/// ```
pub(crate) fn parse_frame_header(bytes: &[u8; FRAME_HEADER]) -> Option<FrameHeader> {
    if bytes[0..4] != FRAME_MAGIC {
        return None;
    }
    let kind: u8 = bytes[12];
    if kind != KIND_OUTPUT && kind != KIND_ERROR && kind != KIND_DISK_FULL {
        return None;
    }
    let offset: u64 = u64::from_le_bytes([
        bytes[4], bytes[5], bytes[6], bytes[7], bytes[8], bytes[9], bytes[10], bytes[11],
    ]);
    let len: u32 = u32::from_le_bytes([bytes[13], bytes[14], bytes[15], bytes[16]]);
    return Some(FrameHeader {
        kind,
        offset,
        len,
    });
}
