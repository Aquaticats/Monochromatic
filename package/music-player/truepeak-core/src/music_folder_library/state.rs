//! Small persisted positions and file-name helpers of the music-folder library.

/// Import the app folder the notes are read from.
use super::traits::AppFolder;
/// Import the record file trait for positioned tail reads.
use crate::appended_records::RecordFile;
/// Import the frame mark and maximum frame width used to find the last record.
use crate::appended_records::{
    MARK,
    MAX_FRAME_BYTES,
};
/// Import the file kind for named files.
use crate::appended_records::FileKind;
/// Import the standard I/O result type.
use std::io;

/// What:
/// `PositionNote` is a file length and the raw bytes of its last record.
/// Why:
/// before and after a write the app notes these two values,
/// so the next launch recognizes its own file even when killed between the steps.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type PositionNote = { length: bigint; lastRecord: Uint8Array };
/// ```
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct PositionNote {
    /// Byte length of the file.
    pub(crate) length: u64,
    /// Raw encoded bytes of the last record,
    /// or empty for a file without records.
    pub(crate) last_record: Vec<u8>,
}

/// What:
/// `PositionVerdict` says whether a file matches a noted position.
/// Why:
/// a matching file is still this installation's own and may be appended to.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type PositionVerdict = "still-mine" | "take-new-number";
/// ```
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum PositionVerdict {
    /// The observed file matches the noted position.
    StillMine,
    /// The observed file belongs to another writer.
    TakeNewNumber,
}

/// What:
/// `fn verdict(recorded: Option<&PositionNote>, file_length: u64, last_record: &[u8]) -> PositionVerdict`
/// compares one noted position with a file as it stands.
/// Why:
/// length and last record together catch a copied or synced file changed by another writer.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function verdict(recorded, fileLength, lastRecord) {
///   if (recorded !== undefined) return recorded.length === fileLength && equal(recorded.lastRecord, lastRecord) ? "still-mine" : "take-new-number";
///   return fileLength === 0 && lastRecord.length === 0 ? "still-mine" : "take-new-number";
/// }
/// ```
pub(crate) fn verdict(
    recorded: Option<&PositionNote>,
    file_length: u64,
    last_record: &[u8],
) -> PositionVerdict {
    return match recorded {
        // What:     A recorded position matches only when both length and last record agree.
        // Why:      a same-length changed record is another writer's file.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // recorded.length === fileLength && bytesEqual(recorded.lastRecord, lastRecord)
        // ```
        Some(note) if note.length == file_length && note.last_record.as_slice() == last_record => {
            PositionVerdict::StillMine
        }
        // Another recorded position differs, so a new number is due.
        Some(_) => PositionVerdict::TakeNewNumber,
        // An absent note accepts only an empty file as a first write.
        None if file_length == 0 && last_record.is_empty() => PositionVerdict::StillMine,
        // An absent note with a nonempty file belongs to someone else.
        None => PositionVerdict::TakeNewNumber,
    };
}

/// What:
/// `fn encode_note(length: u64, last_record: &[u8]) -> Vec<u8>` serializes one noted position.
/// Why:
/// the app-folder trait stores opaque bytes;
/// this compact form carries the length and last record together.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function encodeNote(length: bigint, lastRecord: Uint8Array): Uint8Array {
///   return concat("MFLP1", u64le(length), u32le(lastRecord.length), lastRecord);
/// }
/// ```
pub(crate) fn encode_note(
    length: u64,
    last_record: &[u8],
) -> Vec<u8> {
    // What:     Allocate a buffer holding the five-byte mark, the length, the record length and the bytes.
    // Why:      one allocation and one write make the note easy to replace atomically.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const out = new Uint8Array(5 + 8 + 4 + lastRecord.length);
    // ```
    let mut out: Vec<u8> = Vec::with_capacity(5 + 8 + 4 + last_record.len());
    out.extend_from_slice(b"MFLP1");
    out.extend_from_slice(&length.to_le_bytes());
    out.extend_from_slice(&(last_record.len() as u32).to_le_bytes());
    out.extend_from_slice(last_record);
    return out;
}

/// What:
/// `fn decode_note(bytes: &[u8]) -> Option<PositionNote>` parses a note written by `encode_note`.
/// Why:
/// a damaged or foreign note is ignored as if absent,
/// so a writer never trusts bytes it cannot parse.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function decodeNote(bytes: Uint8Array): PositionNote | undefined { ... }
/// ```
pub(crate) fn decode_note(bytes: &[u8]) -> Option<PositionNote> {
    // What:     Refuse a buffer shorter than the fixed header or with another mark.
    // Why:      only our exact format carries a length and record safely.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // if (bytes.length < 17 || !startsWith(bytes, "MFLP1")) return undefined;
    // ```
    if bytes.len() < 5 + 8 + 4 || &bytes[..5] != b"MFLP1" {
        return None;
    }
    // What:     Read the big fields and require the record length to match the remaining bytes.
    // Why:      a truncated note cannot describe a complete position.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const length = readU64LE(bytes, 5); const recordLen = readU32LE(bytes, 13);
    // if (bytes.length !== 17 + recordLen) return undefined;
    // ```
    let length: u64 = u64::from_le_bytes(bytes[5..13].try_into().ok()?);
    let record_len: usize = u32::from_le_bytes(bytes[13..17].try_into().ok()?) as usize;
    if bytes.len() != 17 + record_len {
        return None;
    }
    return Some(PositionNote {
        length,
        last_record: bytes[17..].to_vec(),
    });
}

/// What:
/// `fn read_last_record(file: &dyn RecordFile, file_length: u64) -> io::Result<Vec<u8>>`
/// reads the raw bytes of the last complete frame's start region from the file end.
/// Why:
/// the last record is compared before every write,
/// and reading at most one greatest frame keeps that check bounded.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function readLastRecord(file, length) {
///   if (length === 0) return new Uint8Array();
///   const want = Number(min(length, MAX_FRAME_BYTES));
///   const buf = new Uint8Array(want);
///   file.readExactAt(buf, length - want);
///   const at = lastIndexOf(buf, MARK);
///   return at === -1 ? new Uint8Array() : buf.subarray(at);
/// }
/// ```
pub(crate) fn read_last_record(
    file: &dyn RecordFile,
    file_length: u64,
) -> io::Result<Vec<u8>> {
    // What:     Return empty bytes for an empty file without reading.
    // Why:      there is no last record to compare.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // if (fileLength === 0n) return new Uint8Array();
    // ```
    if file_length == 0 {
        return Ok(Vec::new());
    }
    // What:     Read the smaller of the file length and the greatest frame width from the end.
    // Why:      the final frame begins within that window and no larger read is needed.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const want = Number(min(fileLength, BigInt(MAX_FRAME_BYTES)));
    // ```
    let want: usize = file_length.min(MAX_FRAME_BYTES as u64) as usize;
    let mut tail: Vec<u8> = vec![0_u8; want];
    file.read_exact_at(&mut tail, file_length - want as u64)?;
    // What:     Find the last occurrence of the eight-byte mark in the window.
    // Why:      encoded payloads never contain the mark's first byte,
    //           so the last match is the last record's start.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // let found = -1;
    // for (let i = 0; i + MARK.length <= tail.length; i += 1) if (equal(tail.subarray(i, i + MARK.length), MARK)) found = i;
    // ```
    let mut found: Option<usize> = None;
    if tail.len() >= MARK.len() {
        for index in 0..=tail.len() - MARK.len() {
            if tail[index..index + MARK.len()] == MARK {
                found = Some(index);
            }
        }
    }
    // What:     Return the bytes from the last mark to the end, or empty for a header-only file.
    // Why:      the recorded last record is exactly this raw frame slice.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return found === undefined ? new Uint8Array() : tail.subarray(found);
    // ```
    return match found {
        Some(index) => Ok(tail[index..].to_vec()),
        None => Ok(Vec::new()),
    };
}

/// What:
/// `fn kind_label(kind: FileKind) -> &'static str` names a kind in app-folder note keys.
/// Why:
/// facts and listening state keep separate positions and pending notes.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const kindLabel = (kind) => kind === "facts" ? "facts" : "listening";
/// ```
pub(crate) fn kind_label(kind: FileKind) -> &'static str {
    return match kind {
        FileKind::Facts => "facts",
        FileKind::ListeningState => "listening",
    };
}

/// What:
/// `fn current_note_key(kind: FileKind) -> String` names the last confirmed position note.
/// Why:
/// the key is stable across file numbers so a rewrite keeps one library's position.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const currentNoteKey = (kind) => `library-${kindLabel(kind)}-current`;
/// ```
pub(crate) fn current_note_key(kind: FileKind) -> String {
    return format!("library-{}-current", kind_label(kind));
}

/// What:
/// `fn pending_note_key(kind: FileKind) -> String` names the position noted before a write.
/// Why:
/// a killed process finds the target position and recognizes its completed write.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const pendingNoteKey = (kind) => `library-${kindLabel(kind)}-pending`;
/// ```
pub(crate) fn pending_note_key(kind: FileKind) -> String {
    return format!("library-{}-pending", kind_label(kind));
}

/// What:
/// `fn load_note(app: &dyn AppFolder, key: &str) -> io::Result<Option<PositionNote>>` reads one position note.
/// Why:
/// damaged note bytes are treated as no note so a stale note never blocks writing.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function loadNote(app, key) { const bytes = app.readNote(key); return bytes === undefined ? undefined : decodeNote(bytes); }
/// ```
pub(crate) fn load_note(
    app: &dyn AppFolder,
    key: &str,
) -> io::Result<Option<PositionNote>> {
    let bytes: Option<Vec<u8>> = app.read_note(key)?;
    return Ok(bytes.and_then(|raw| return decode_note(&raw)));
}
