//! Writing one own file:
//! the note before and after,
//! append,
//! rewrite,
//! and failures.

/// Import the count of bytes one write adds.
use super::bytes_of_a_write::planned_bytes;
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
/// imports `` so writing can reach the shared types and helpers it names.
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
/// imports `super::types::WriteFailure` so writing can reach the shared types and helpers it names.
use super::types::WriteFailure;
/// Import the frame encoding and writer entry points.
use crate::appended_records::{
    FileKind,
    HEADER_LEN,
    Record,
    append_records,
    encode_frame,
    verify_read_back,
    write_new_file,
    write_new_file_unforced,
    write_new_file_without_reading_it_back,
};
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
use std::ffi::OsString;
/// Import the I/O result type and error kind.
use std::io;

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
    // What:     A folder known to take no additions gets the whole file at once.
    //           `mut` lets the call below set the flag.
    // Why:      Adding is not tried again at each write.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const wholeFile = slot.takesNoAdditions; const refused = { byFolder: false };
    // ```
    let checked_after_closing: bool = slot.takes_no_additions;
    let mut folder_refused: bool = false;
    let first = write_one_file(
        folder,
        app,
        slot,
        plan,
        earlier_write_worked,
        checked_after_closing,
        &mut folder_refused,
    );
    // What:     `let Err(..) = first else` keeps going only when the write failed.
    // Why:      A success is the answer.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // if (first.ok) return first;
    // ```
    let Err(mut failed) = first else {
        return first;
    };
    if folder_refused && !checked_after_closing && says_the_operation_is_not_possible(&failed.error)
    {
        // What:     Read the note of the intended position before the second try replaces it.
        //           `.ok().flatten()` turns "could not read" into "there is none".
        // Why:      Where the second try fails too, only this note says what a half-added file may hold,
        //           and without it the next write would take the own file for another device's.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const intended = tryOrUndefined(() => app.readNote(pendingKey));
        // ```
        let pending_key: String = pending_note_key(slot.kind);
        let intended: Option<Vec<u8>> = app.read_note(&pending_key).ok().flatten();
        match write_one_file(
            folder,
            app,
            slot,
            plan,
            earlier_write_worked,
            true,
            &mut folder_refused,
        ) {
            Ok(outcome) => {
                tracing::info!(error = ?failed.error, "the folder takes no additions; the file is written anew from now on");
                slot.takes_no_additions = true;
                return Ok(outcome);
            }
            Err(second) => {
                tracing::debug!(error = ?second.error, "writing the whole file failed too");
                if let Some(bytes) = intended
                    && let Err(error) = app.write_note(&pending_key, &bytes)
                {
                    tracing::warn!(?error, "could not put the pending write note back");
                }
            }
        }
    }
    // The first failure is the one told: it is the folder's answer to the ordinary write.
    failed.bytes_needed = planned_bytes(plan, slot);
    return Err(failed);
}

/// What:
///     `fn says_the_operation_is_not_possible(error: &io::Error) -> bool`.
///     `&io::Error` lends the error;
///     `raw_os_error` is the number the system answered with,
///     when there is one.
///     On Linux 1 is "operation not permitted",
///     5 "input/output error" and 29 "illegal seek".
/// Why:
///     A mount that takes only whole files answers an addition with one of these.
///     A full drive,
///     a drive that left or one that does not answer does not,
///     and writing the whole file there would cost more and help nothing.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const saysNotPossible = (error) => ["EPERM", "EACCES", "ENOSYS", "EOPNOTSUPP", "EIO", "ESPIPE"].includes(error.code);
/// ```
fn says_the_operation_is_not_possible(error: &io::Error) -> bool {
    // What:     `matches!` is true when the value has one of the listed shapes; `|` reads "or".
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return ["PermissionDenied", "Unsupported"].includes(error.kind) || [1, 5, 29].includes(error.errno);
    // ```
    return matches!(
        error.kind(),
        io::ErrorKind::PermissionDenied | io::ErrorKind::Unsupported
    ) || matches!(error.raw_os_error(), Some(1 | 5 | 29));
}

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
fn write_one_file(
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
