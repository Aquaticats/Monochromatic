//! Writing one own file:
//! the note before and after,
//! append,
//! rewrite,
//! and failures.

/// Import the frame encoding and writer entry points.
use crate::appended_records::{
    HEADER_LEN,
    Record,
    append_records,
    encode_frame,
    write_new_file,
    write_new_file_unforced,
    FileKind,
};
/// Import the I/O result type and error kind.
use std::io;
/// What:
///     `LazyCell<T, F>` is a box for a value made by the function `F` the first time someone reads it,
///     and kept from then on (its sibling `OnceCell` is filled from outside,
///     `LazyLock` works across threads).
/// Why:
///     The list of every live record is as long as the library,
///     and only a write that makes the file anew reads it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// let value: T | undefined; const get = () => value ??= make();
/// ```
use std::cell::LazyCell;
/// Import the borrowed and owned file-name types.
use std::ffi::{
    OsStr,
    OsString,
};
/// Import the two folder traits and the failure shape.
use super::traits::{
    AppFolder,
    CacheFolder,
};
/// What:
/// imports `super::types::WriteFailure` so writing can reach the shared types and helpers it names.
use super::types::WriteFailure;
/// Import the note helpers and position verdict.
use super::state::{
    PositionNote,
    PositionVerdict,
    current_note_key,
    load_note,
    encode_note,
    pending_note_key,
    read_last_record,
    verdict,
};
/// Import the count of bytes one write adds.
use super::bytes_of_a_write::planned_bytes;
/// Import the slot and filename helpers.
use super::opening::{
    OwnFileSlot,
    name_of,
};
/// What:
/// imports `` so writing can reach the shared types and helpers it names.
use super::rewrite_files::{
    delete_older,
    next_unused_number,
};

/// What:
/// `WritePlan` says which records to append and which complete set to write anew.
/// Why:
/// the same writer either adds a batch or writes the whole file under the next number.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type WritePlan = { append: Record[]; all: () => Record[]; rewriteDue: boolean };
/// ```
pub(crate) struct WritePlan<'a> {
    /// Records added by this write when appending.
    pub(crate) append: &'a [Record],
    /// Every live record when the file is written anew,
    /// collected only when such a write reads it,
    /// so that adding a batch costs the batch and not the library.
    /// `Box<dyn FnOnce() -> ...>` is any function that can be called once.
    pub(crate) all: LazyCell<Vec<Record>, Box<dyn FnOnce() -> Vec<Record> + 'a>>,
    /// Whether the more-than-half rewrite rule is due.
    pub(crate) rewrite_due: bool,
}

/// What:
/// `WriteOutcome` reports the file position after a successful write.
/// Why:
/// the caller updates its in-memory record counts and result lists from it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type WriteOutcome = { fileNumber: bigint; recordsWritten: bigint };
/// ```
pub(crate) struct WriteOutcome {
    /// Number of the file that now holds the written records.
    pub(crate) file_number: u64,
}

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
fn failure(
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
    folder.open_for_read(name)?.read_exact_at(&mut held, start)?;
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
    match verdict(
        current.as_ref(),
        position.length,
        &position.last_record,
    ) {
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
                tracing::info!(length = position.length, "an own append was cut short; the file is written anew");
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

/// What:
/// `pub(crate) fn perform_write(...) -> Result<WriteOutcome, WriteFailure>` runs one planned facts or listening write.
/// Why:
/// both files share verification,
/// the pending note before the write,
/// the forced sync,
/// the read-back of a new file,
/// and the older-file deletion.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function performWrite(folder, app, slot, plan, earlier): WriteOutcome { ... }
/// ```
pub(crate) fn perform_write(
    folder: &dyn CacheFolder,
    app: &mut dyn AppFolder,
    slot: &mut OwnFileSlot,
    plan: &WritePlan<'_>,
    earlier_write_worked: bool,
) -> Result<WriteOutcome, WriteFailure> {
    // What:     Run the write and, only when it failed, note how much room it needed.
    //           The slot is read after the write, so a taken new number counts as writing anew.
    // Why:      every failing step reports the same figure.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // try { return write(...); } catch (failure) { failure.bytesNeeded = plannedBytes(plan, slot); throw failure; }
    // ```
    return write_one_file(folder, app, slot, plan, earlier_write_worked).map_err(|mut failed| {
        failed.bytes_needed = planned_bytes(plan, slot);
        return failed;
    });
}

/// The steps of one write,
/// without the size a failure reports.
fn write_one_file(
    folder: &dyn CacheFolder,
    app: &mut dyn AppFolder,
    slot: &mut OwnFileSlot,
    plan: &WritePlan<'_>,
    earlier_write_worked: bool,
) -> Result<WriteOutcome, WriteFailure> {
    let base: Option<PositionNote> = verify_owner(folder, app, slot, earlier_write_worked)?;
    let installation: u64 = app.writer_number();
    let use_new: bool = !slot.exists
        || slot.force_rewrite
        || plan.rewrite_due
        || plan.append.is_empty();
    let pending_key: String = pending_note_key(slot.kind);
    let current_key: String = current_note_key(slot.kind);
    if !use_new {
        let Some(current_name) = slot.current_name.clone() else {
            return Err(failure(io::Error::new(io::ErrorKind::NotFound, "own cache file has no name"), earlier_write_worked));
        };
        let base_position: PositionNote = match base {
            Some(position) => position,
            None => PositionNote {
                length: slot.length,
                last_record: slot.last_record.clone(),
            },
        };
        let frames: Result<Vec<Vec<u8>>, io::Error> = plan.append.iter().map(|record| return encode_frame(record)).collect();
        let encoded_frames = match frames {
            Ok(encoded) => encoded,
            Err(error) => return Err(failure(error, earlier_write_worked)),
        };
        let added: u64 = encoded_frames.iter().map(|frame| return frame.len() as u64).sum();
        let target_length: u64 = base_position.length + added;
        let target_last: Vec<u8> = match encoded_frames.last() {
            Some(frame) => frame.clone(),
            None => base_position.last_record.clone(),
        };
        let pending_bytes: Vec<u8> = encode_note(target_length, &target_last);
        if let Err(error) = app.write_note(&pending_key, &pending_bytes) {
            return Err(failure(error, earlier_write_worked));
        }
        let file = match folder.open_for_append(current_name.as_os_str()) {
            Ok(file) => file,
            Err(error) => return Err(failure(error, earlier_write_worked)),
        };
        if let Err(error) = append_records(file.as_ref(), plan.append) {
            return Err(failure(error, earlier_write_worked));
        }
        // What:     Only an added batch of facts is forced to disk.
        // Why:      A full card (Android) or a full network share (desktop) can take every write
        //           and report only here; unreported, hours of levels would be dropped instead of
        //           kept in the private cache. A listening state that does not arrive is one
        //           position, which the app's own folder holds too.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // if (slot.kind === "facts") await file.sync();
        // ```
        if slot.kind == FileKind::Facts
            && let Err(error) = file.sync_all()
        {
            return Err(failure(error, earlier_write_worked));
        }
        let length: u64 = match file.len() {
            Ok(length) => length,
            Err(error) => return Err(failure(error, earlier_write_worked)),
        };
        let last_record: Vec<u8> = match read_last_record(file.as_ref(), length) {
            Ok(last) => last,
            Err(error) => return Err(failure(error, earlier_write_worked)),
        };
        drop(file);
        slot.length = length;
        slot.last_record = last_record.clone();
        slot.record_count += plan.append.len() as u64;
        let current_bytes: Vec<u8> = encode_note(length, &last_record);
        if let Err(error) = app.write_note(&current_key, &current_bytes) {
            tracing::warn!(?error, "could not update the own write position note");
        }
        if let Err(error) = app.delete_note(&pending_key) {
            tracing::warn!(?error, "could not clear the pending write note");
        }
        return Ok(WriteOutcome {
            file_number: slot.file_number,
        });
    }
    let final_number: u64 = match next_unused_number(folder, slot, installation) {
        Ok(number) => number,
        Err(error) => return Err(failure(error, earlier_write_worked)),
    };
    let mut target_length: u64 = HEADER_LEN as u64;
    let mut target_last: Vec<u8> = Vec::new();
    for record in plan.all.iter() {
        let frame = match encode_frame(record) {
            Ok(frame) => frame,
            Err(error) => return Err(failure(error, earlier_write_worked)),
        };
        target_length += frame.len() as u64;
        target_last = frame;
    }
    let pending_bytes: Vec<u8> = encode_note(target_length, &target_last);
    if let Err(error) = app.write_note(&pending_key, &pending_bytes) {
        return Err(failure(error, earlier_write_worked));
    }
    let final_name: OsString = name_of(slot.kind, installation, final_number);
    let mut observed: Option<(u64, Vec<u8>)> = None;
    let mut closure_error: Option<io::Error> = None;
    // What:     `match` picks the writer by the kind of file.
    // Why:      A facts file must be on disk before its older one goes; a listening state need not.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const writer = slot.kind === "facts" ? writeNewFile : writeNewFileUnforced;
    // ```
    let writer = match slot.kind {
        FileKind::Facts => write_new_file,
        FileKind::ListeningState => write_new_file_unforced,
    };
    let write_result = folder.create_new_file(final_name.as_os_str(), &mut |file| {
        // `&` reads through the box to the list it holds.
        if let Err(error) = writer(file, &plan.all) {
            closure_error = Some(error);
            return Err(io::Error::other("write failed"));
        }
        let length = file.len()?;
        let last = read_last_record(file, length)?;
        observed = Some((length, last));
        return Ok(());
    });
    if let Err(error) = write_result {
        let returned = match closure_error {
            Some(inner) => inner,
            None => error,
        };
        return Err(failure(returned, earlier_write_worked));
    }
    let (length, last_record): (u64, Vec<u8>) = match observed {
        Some(pair) => pair,
        None => match read_position(folder, final_name.as_os_str()) {
            Ok(Some(position)) => (position.length, position.last_record),
            Ok(None) => return Err(failure(io::Error::new(io::ErrorKind::NotFound, "new cache file vanished after rename"), earlier_write_worked)),
            Err(error) => return Err(failure(error, earlier_write_worked)),
        },
    };
    slot.file_number = final_number;
    slot.next_file_number = final_number + 1;
    slot.length = length;
    slot.last_record = last_record.clone();
    slot.exists = true;
    slot.force_rewrite = false;
    slot.current_name = Some(final_name);
    slot.record_count = plan.all.len() as u64;
    delete_older(folder, slot, installation, final_number);
    let current_bytes: Vec<u8> = encode_note(length, &last_record);
    if let Err(error) = app.write_note(&current_key, &current_bytes) {
        tracing::warn!(?error, "could not update the own write position note");
    }
    if let Err(error) = app.delete_note(&pending_key) {
        tracing::warn!(?error, "could not clear the pending write note");
    }
    return Ok(WriteOutcome {
        file_number: final_number,
    });
}
