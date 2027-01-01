//! Whether an own file still is this copy's own:
//! its position against the notes,
//! an append cut short,
//! and the shape of a failure.

/// Import the slot of one own file.
use super::opening::OwnFileSlot;
/// Import the note helpers and position verdict.
use super::state::{
    PositionNote,
    PositionVerdict,
    current_note_key,
    encode_note,
    load_note,
    pending_note_key,
    read_last_record,
    verdict,
};
/// Import the two folder traits.
use super::traits::{
    AppFolder,
    CacheFolder,
};
/// Import the shared failure type.
use super::types::WriteFailure;
/// Import the borrowed file name.
use std::ffi::OsStr;
/// Import the I/O result type and error kind.
use std::io;

/// What:
/// `fn read_position(folder: &dyn CacheFolder, name: &OsStr) -> io::Result<Option<PositionNote>>`
/// reads one existing file's length and last record,
/// or `None` when it is absent.
/// Why:
/// every write compares the file as it stands with the noted positions before changing it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function readPosition(folder, name) { try { const f = folder.openForRead(name); const l = f.len(); return { length: l, lastRecord: readLastRecord(f, l) }; } catch (e) { if (e.code === "ENOENT") return undefined; throw e; } }
/// ```
pub(crate) fn read_position(
    folder: &dyn CacheFolder,
    name: &OsStr,
) -> io::Result<Option<PositionNote>> {
    let file = match folder.open_for_read(name) {
        Ok(file) => file,
        Err(error) if error.kind() == io::ErrorKind::NotFound => return Ok(None),
        Err(error) => return Err(error),
    };
    let length: u64 = file.len()?;
    let last_record: Vec<u8> = read_last_record(file.as_ref(), length)?;
    return Ok(Some(PositionNote {
        length,
        last_record,
    }));
}

/// What:
/// `fn failure(error: io::Error, earlier: bool) -> WriteFailure` builds a failure value.
/// Why:
/// every failure carries the same earlier-write flag for the app's notice.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const makeFailure = (error, earlier) => ({ error, earlierWriteWorked: earlier });
/// ```
pub(crate) fn failure(
    error: io::Error,
    earlier_write_worked: bool,
) -> WriteFailure {
    return WriteFailure {
        error,
        earlier_write_worked,
        bytes_needed: 0,
    };
}

/// What:
/// `fn still_holds(folder: &dyn CacheFolder, name: &OsStr, note: &PositionNote) -> io::Result<bool>` says whether
/// the file still has the record `note` names,
/// ending where the note says the file ended.
/// Why:
/// only then is a longer file this copy's last position plus what it was appending.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function stillHolds(folder, name, note): boolean { ... }
/// ```
fn still_holds(
    folder: &dyn CacheFolder,
    name: &OsStr,
    note: &PositionNote,
) -> io::Result<bool> {
    let Some(start) = note.length.checked_sub(note.last_record.len() as u64) else {
        return Ok(false);
    };
    let mut held: Vec<u8> = vec![0_u8; note.last_record.len()];
    folder
        .open_for_read(name)?
        .read_exact_at(&mut held, start)?;
    return Ok(held == note.last_record);
}

/// What:
/// `fn verify_owner(...) -> Result<Option<PositionNote>, WriteFailure>` compares the on-disk file with its notes.
/// Why:
/// a changed file takes a new writer number,
/// while a killed write is recognized from the pending note.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function verifyOwner(...) { ... }
/// ```
pub(crate) fn verify_owner(
    folder: &dyn CacheFolder,
    app: &mut dyn AppFolder,
    slot: &mut OwnFileSlot,
    earlier_write_worked: bool,
) -> Result<Option<PositionNote>, WriteFailure> {
    // What:     A slot without a file has no position to compare.
    // Why:      missing files are recreated under the same writer number on the next write.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // if (!slot.exists) return undefined;
    // ```
    if !slot.exists {
        return Ok(None);
    }
    let Some(name) = slot.current_name.clone() else {
        return Ok(None);
    };
    let observed: Option<PositionNote> = match read_position(folder, name.as_os_str()) {
        Ok(Some(position)) => Some(position),
        Ok(None) => {
            slot.exists = false;
            slot.current_name = None;
            return Ok(None);
        }
        Err(error) => return Err(failure(error, earlier_write_worked)),
    };
    let position: PositionNote = match observed {
        Some(position) => position,
        None => return Ok(None),
    };
    let current_key: String = current_note_key(slot.kind);
    let current: Option<PositionNote> = match load_note(app, &current_key) {
        Ok(note) => note,
        Err(error) => return Err(failure(error, earlier_write_worked)),
    };
    match verdict(current.as_ref(), position.length, &position.last_record) {
        PositionVerdict::StillMine => return Ok(Some(position)),
        PositionVerdict::TakeNewNumber => {}
    }
    let pending_key: String = pending_note_key(slot.kind);
    let pending: Option<PositionNote> = match load_note(app, &pending_key) {
        Ok(note) => note,
        Err(error) => return Err(failure(error, earlier_write_worked)),
    };
    if let Some(note) = pending.as_ref()
        && verdict(Some(note), position.length, &position.last_record) == PositionVerdict::StillMine
    {
        // Only the pending note names this file's state, and the write that follows replaces that note:
        // the current note takes it over first, or the write does not happen.
        if let Err(error) = app.write_note(
            &current_key,
            &encode_note(position.length, &position.last_record),
        ) {
            return Err(failure(error, earlier_write_worked));
        }
        slot.length = position.length;
        slot.last_record = position.last_record;
        return Ok(Some(PositionNote {
            length: slot.length,
            last_record: slot.last_record.clone(),
        }));
    }
    // What:     A file holding part of the batch this copy was appending is this copy's own, and is rewritten.
    // Why:      records reach the file one at a time, so a kill between two of them (or within one) leaves a length
    //           that neither note names. Taking a new number there would leave the old file in the folder for good,
    //           read beside the new one at every opening.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // if (current && pending && within(position, current, pending) && stillHolds(current)) slot.forceRewrite = true;
    // ```
    if let (Some(known), Some(intended)) = (current.as_ref(), pending.as_ref())
        && position.length > known.length
        && position.length < intended.length
    {
        match still_holds(folder, name.as_os_str(), known) {
            Ok(true) => {
                tracing::info!(
                    length = position.length,
                    "an own append was cut short; the file is written anew"
                );
                slot.length = position.length;
                slot.last_record = position.last_record;
                slot.force_rewrite = true;
                return Ok(None);
            }
            Ok(false) => {}
            Err(error) => return Err(failure(error, earlier_write_worked)),
        }
    }
    // What:     Take a second writer number and treat the old file as another device's.
    // Why:      appending would mix two writers' records under one number.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // app.takeNewWriterNumber(); slot.fileNumber = 0n; slot.nextFileNumber = 1n; slot.exists = false; slot.forceRewrite = true; slot.currentName = undefined;
    // ```
    let new_number: u64 = match app.take_new_writer_number() {
        Ok(number) => number,
        Err(error) => return Err(failure(error, earlier_write_worked)),
    };
    let _ = new_number;
    slot.file_number = 0;
    slot.next_file_number = 1;
    slot.exists = false;
    slot.force_rewrite = true;
    slot.current_name = None;
    slot.protected_files.clear();
    return Ok(None);
}
