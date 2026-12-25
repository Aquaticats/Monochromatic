//! The steps of one own-file write and the position note it leaves.
//!
//! What:
//! `write_one_file` verifies ownership,
//! appends or rewrites the own file,
//! reads back a new file,
//! deletes the older one,
//! and records the written position note.
//! Why:
//! the single-file write path lives apart from the rewrite fallback so each file stays under the code-line budget.

/// Import the slot and filename helpers.
use super::opening::{
    OwnFileSlot,
    name_of,
};
/// Import the check that the file on disk is still this copy's own.
use super::ownership::{
    failure,
    read_position,
    verify_owner,
};
/// What:
/// imports `` so this file can reach the shared types and helpers it names.
use super::rewrite_files::{
    delete_older,
    next_unused_number,
};
/// Import the note helpers and position verdict.
use super::state::{
    PositionNote,
    current_note_key,
    encode_note,
    pending_note_key,
    read_last_record,
};
/// Import the two folder traits and the failure shape.
use super::traits::{
    AppFolder,
    CacheFolder,
};
/// What:
/// imports `super::types::WriteFailure` so this file can reach the shared types and helpers it names.
use super::types::WriteFailure;
/// Import the write plan and outcome shapes from the sibling module.
use super::write_plan::{
    WriteOutcome,
    WritePlan,
};
/// Import the frame encoding and writer entry points.
use crate::appended_records::{
    FileKind,
    HEADER_LEN,
    append_records,
    encode_frame,
    verify_read_back,
    write_new_file,
    write_new_file_unforced,
    write_new_file_without_reading_it_back,
};
/// Import the borrowed and owned file-name types.
use std::ffi::OsString;
/// Import the I/O result type and error kind.
use std::io;

/// Record the written position and drop the note of the intended one.
/// The pending note stays when the current one was not written:
/// it is then the only note that names the file as it is now.
fn note_the_written_position(
    app: &dyn AppFolder,
    current_key: &str,
    pending_key: &str,
    current_bytes: &[u8],
) {
    if let Err(error) = app.write_note(current_key, current_bytes) {
        tracing::warn!(?error, "could not update the own write position note");
        return;
    }
    if let Err(error) = app.delete_note(pending_key) {
        tracing::warn!(?error, "could not clear the pending write note");
    }
}

/// The steps of one write,
/// without the size a failure reports.
pub(super) fn write_one_file(
    folder: &dyn CacheFolder,
    app: &mut dyn AppFolder,
    slot: &mut OwnFileSlot,
    plan: &WritePlan<'_>,
    earlier_write_worked: bool,
    checked_after_closing: bool,
    folder_refused: &mut bool,
) -> Result<WriteOutcome, WriteFailure> {
    let base: Option<PositionNote> = verify_owner(folder, app, slot, earlier_write_worked)?;
    let installation: u64 = app.writer_number();
    let use_new: bool = !slot.exists
        || slot.force_rewrite
        || plan.rewrite_due
        || checked_after_closing
        || plan.append.is_empty();
    let pending_key: String = pending_note_key(slot.kind);
    let current_key: String = current_note_key(slot.kind);
    if !use_new {
        let Some(current_name) = slot.current_name.clone() else {
            return Err(failure(
                io::Error::new(io::ErrorKind::NotFound, "own cache file has no name"),
                earlier_write_worked,
            ));
        };
        let base_position: PositionNote = match base {
            Some(position) => position,
            None => PositionNote {
                length: slot.length,
                last_record: slot.last_record.clone(),
            },
        };
        let frames: Result<Vec<Vec<u8>>, io::Error> = plan
            .append
            .iter()
            .map(|record| return encode_frame(record))
            .collect();
        let encoded_frames = match frames {
            Ok(encoded) => encoded,
            Err(error) => return Err(failure(error, earlier_write_worked)),
        };
        let added: u64 = encoded_frames
            .iter()
            .map(|frame| return frame.len() as u64)
            .sum();
        let target_length: u64 = base_position.length + added;
        let target_last: Vec<u8> = match encoded_frames.last() {
            Some(frame) => frame.clone(),
            None => base_position.last_record.clone(),
        };
        let pending_bytes: Vec<u8> = encode_note(target_length, &target_last);
        if let Err(error) = app.write_note(&pending_key, &pending_bytes) {
            return Err(failure(error, earlier_write_worked));
        }
        // From here on the folder is asked: a failure may be its refusal of an addition.
        *folder_refused = true;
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
        *folder_refused = false;
        slot.length = length;
        slot.last_record = last_record.clone();
        slot.record_count += plan.append.len() as u64;
        let current_bytes: Vec<u8> = encode_note(length, &last_record);
        note_the_written_position(app, &current_key, &pending_key, &current_bytes);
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
    let kind: FileKind = slot.kind;
    let writer = match kind {
        FileKind::Facts => write_new_file,
        FileKind::ListeningState => write_new_file_unforced,
    };
    let write_result = folder.create_new_file(final_name.as_os_str(), &mut |file| {
        // `&` reads through the box to the list it holds.
        // What:     `if checked_after_closing` picks the writer that reads nothing back.
        // Why:      Such a folder reads the file only once it is closed.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // if (checkedAfterClosing) { writeNewFileWithoutReadingItBack(file, all, kind === "facts"); return; }
        // ```
        if checked_after_closing {
            return write_new_file_without_reading_it_back(
                file,
                &plan.all,
                kind == FileKind::Facts,
            )
            .map_err(|error| {
                closure_error = Some(error);
                return io::Error::other("write failed");
            });
        }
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
        // A folder that takes no additions cannot read the file it is writing either;
        // a refusal to make or rename the file is not helped by a second try.
        *folder_refused = closure_error.is_some();
        let returned = match closure_error {
            Some(inner) => inner,
            None => error,
        };
        return Err(failure(returned, earlier_write_worked));
    }
    // The older file goes only when the new one reads back whole; one that does not is taken away again.
    if checked_after_closing
        && let Err(error) = folder
            .open_for_read(final_name.as_os_str())
            .and_then(|file| return verify_read_back(file.as_ref(), &plan.all))
    {
        if let Err(left) = folder.delete(final_name.as_os_str()) {
            tracing::warn!(
                ?left,
                "could not delete a new cache file that did not read back"
            );
        }
        return Err(failure(error, earlier_write_worked));
    }
    let (length, last_record): (u64, Vec<u8>) = match observed {
        Some(pair) => pair,
        None => match read_position(folder, final_name.as_os_str()) {
            Ok(Some(position)) => (position.length, position.last_record),
            Ok(None) => {
                return Err(failure(
                    io::Error::new(
                        io::ErrorKind::NotFound,
                        "new cache file vanished after rename",
                    ),
                    earlier_write_worked,
                ));
            }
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
    note_the_written_position(app, &current_key, &pending_key, &current_bytes);
    return Ok(WriteOutcome {
        file_number: final_number,
    });
}
