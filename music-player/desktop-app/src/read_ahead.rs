//! The desktop player's held files:
//! the one that plays and the one that can come next.
//!
//! The reading itself is `monochromatic_file_read_ahead`,
//! which both apps can use.
//! This module gives its reader to the decoders,
//! keeps the registry and the room,
//! and lets a background measurement find the bytes of a file that is already held.
//! Choosing and keeping the playing and next held file lives in `read_ahead_files.rs`.

/// Import the shared decoder's interface for a stream of bytes.
/// What:
///     `MediaSource` is the interface the shared decoder needs from a source,
///     reading,
/// seeking,
/// and saying how long it is.
/// Why:
///     A held file has to be decodable like a file.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import type { MediaSource } from "monochromatic-audio-decode/source";
/// ```
use monochromatic_audio_decode::source::MediaSource;
/// Import the shared held file.
/// What:
///     The held file,
/// its reader,
/// its non-owning pointer,
/// the stamp and the piece sizes.
/// Why:
///     This module only arranges them.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { HeldFile, HeldReader, WeakHeldFile } from "file-read-ahead";
/// ```
use monochromatic_file_read_ahead::{
    Drive,
    FEWEST_PIECES,
    HeldFile,
    HeldReader,
    PIECE_BYTES,
    Stamp,
    WeakHeldFile,
};
/// Import the standard library's reading and seeking interfaces.
/// What:
///     `Read`,
/// `Seek` and `SeekFrom`:
/// take bytes,
/// move the place,
/// say from where.
/// Why:
///     `MediaSource` is built on them.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import type { Readable } from "node:stream";
/// ```
use std::io::{
    Read,
    Seek,
    SeekFrom,
};
/// Import the two kinds of path.
/// What:
///     `Path` is a borrowed path and `PathBuf` an owned one.
/// Why:
///     Held files are found by their path.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type Path = string;
/// ```
use std::path::{
    Path,
    PathBuf,
};
/// Import a lock and the answer of a lock whose holder died.
/// What:
///     `Mutex<T>` lets one thread at a time at a `T`.
/// Why:
///     The lists of held files and the memory setting are shared by threads.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in: one thread
/// ```
use std::sync::{
    Mutex,
    PoisonError,
};

/// What:
///     `static` is one value for the whole program.
///     `Vec<(PathBuf, WeakHeldFile)>` is a list of pairs;
///     the pointer does not keep the file held.
/// Why:
///     The estimate and the whole measurement run on other threads and find the bytes here.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const HELD: Array<[string, WeakRef<HeldFile>]> = [];
/// ```
static HELD: Mutex<Vec<(PathBuf, WeakHeldFile)>> = Mutex::new(Vec::new());

/// The memory setting as it was last chosen;
/// the outer `None` means it was not read yet.
static CHOSEN_MEGABYTES: Mutex<Option<Option<usize>>> = Mutex::new(None);

/// Takes note of a newly chosen memory setting.
pub(crate) fn note_memory_setting(chosen: Option<usize>) {
    // `*guard = value` writes through the lock; `Some(chosen)` marks the setting as known.
    *CHOSEN_MEGABYTES
        .lock()
        .unwrap_or_else(PoisonError::into_inner) = Some(chosen);
}

/// The bytes the held files may take:
/// the same rule that bounds the passing memory of the level cache,
/// the larger of a quarter of the chosen limit and a quarter of the memory that is free now.
fn room_bytes() -> usize {
    let mut known = CHOSEN_MEGABYTES
        .lock()
        .unwrap_or_else(PoisonError::into_inner);
    // `get_or_insert_with` fills the empty slot by calling the function, once.
    let chosen = *known.get_or_insert_with(crate::session::Session::load_memory_limit);
    return truepeak_core::cache_budget::transient_for_cap(crate::memory_limit::cap_bytes(chosen));
}

/// What:
///     `struct HeldMedia(HeldReader)` is a wrapper with one unnamed field.
/// Why:
///     Rust allows giving the shared decoder's interface only to a type this crate declares.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// class HeldMedia implements MediaSource { constructor(private reader: HeldReader) {} }
/// ```
pub(crate) struct HeldMedia(
    /// The reader that does the work.
    pub(crate) HeldReader,
);

/// Reading is handed to the reader (`self.0` is the unnamed field).
impl Read for HeldMedia {
    /// Bytes at the place.
    fn read(
        &mut self,
        into: &mut [u8],
    ) -> std::io::Result<usize> {
        // Why: a reading ended by the eject must not be kept.
        let read: std::io::Result<usize> = self.0.read(into);
        if read.is_err() && crate::sweep_gate::SweepGate::shared().is_drive_leaving() {
            crate::files_on_the_drive::note_a_refusal();
        }
        return read;
    }
}

/// Seeking is handed to the reader.
impl Seek for HeldMedia {
    /// Moves the place.
    fn seek(
        &mut self,
        to: SeekFrom,
    ) -> std::io::Result<u64> {
        return self.0.seek(to);
    }
}

/// What the shared decoder asks of a stream beyond reading and seeking.
impl MediaSource for HeldMedia {
    /// A file in memory can be jumped in.
    fn is_seekable(&self) -> bool {
        return true;
    }

    /// Its length,
    /// known once it is open.
    fn byte_len(&self) -> Option<u64> {
        // `.ok()` turns success into `Some` and failure into `None`.
        return self.0.size().ok();
    }
}

/// Raises the sign that what is heard goes first.
/// While what it gives back is held,
/// no measuring thread asks the drive for its next piece.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const raiseTheSignOfWhatIsHeard = (): Disposable => HeardFirst.shared().raise();
/// ```
fn raise_the_sign_of_what_is_heard() -> Box<dyn Send> {
    return Box::new(crate::what_is_heard_goes_first::HeardFirst::shared().raise());
}

/// Starts to read the file at `path` ahead;
/// returns before the file is open.
fn start(
    path: &Path,
    room: usize,
) -> HeldFile {
    let owned = path.to_path_buf();
    // `Box::new(move || ...)` is a function on the heap that owns `owned`.
    return HeldFile::start(
        Box::new(move || {
            // What:     `Counted::open` counts the file, refuses while its drive is leaving, and then opens it;
            //           `?` hands the error on; `as Box<dyn Drive>` forgets that it is a `File`.
            // Why:      An eject waits for the count, so a file being opened right then must already be in it.
            let file = crate::files_on_the_drive::Counted::<std::fs::File>::open(&owned)?;
            #[cfg(test)]
            if let Some(state) = crate::hung_file_reads::state_of(&owned) {
                return Ok(
                    Box::new(crate::hung_file_reads::HungReadDrive::new(file, state))
                        as Box<dyn Drive>,
                );
            }
            return Ok(Box::new(file) as Box<dyn Drive>);
        }),
        room,
        // The function itself is handed over; the reading thread calls it.
        Box::new(raise_the_sign_of_what_is_heard),
    );
}

/// How an already held file compares with the drive now.
pub(super) enum Freshness {
    /// The held bytes are still the file's.
    Fresh,
    /// The file changed,
    /// so its held bytes cannot be used.
    Changed,
    /// A newer command ended the wait for the drive's answer.
    WaitEnded,
}

/// Whether `held` still is what the drive has under `path`.
/// A drive that does not answer leaves what is held as good as it was.
fn fresh(
    held: &HeldFile,
    path: &Path,
) -> bool {
    return matches!(fresh_for(held, path, None), Freshness::Fresh);
}

/// Compare `held` with the drive,
/// letting an engine wait end the drive's answer.
pub(super) fn fresh_for(
    held: &HeldFile,
    path: &Path,
    waiter: Option<(&crate::drive_wait::DriveWait, crate::drive_wait::WaitTicket)>,
) -> Freshness {
    if held.is_spent() {
        return Freshness::Changed;
    }
    // What: treat a held file as no longer fresh once a quit was asked for.
    // Why: the metadata question below is a drive read, and no new read starts after the quit.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // if (SweepGate.shared().isQuitting()) return false;
    // ```
    if crate::sweep_gate::SweepGate::shared().is_quitting() {
        return Freshness::Changed;
    }
    // `let ... else` leaves early when the pattern does not fit.
    let Some(stamp) = held.stamp() else {
        return Freshness::Fresh;
    };
    let now: Option<Stamp> = match waiter {
        Some((wait, ticket)) => {
            let owned = path.to_path_buf();
            // What:     `wait.drive_call(ticket, closure)` runs the closure on the drive-answer thread;
            //           the closure calls `metadata_while_the_drive_stays` and returns `Option<Metadata>`.
            // Why:      the helper counts the metadata look as open and refuses it while the drive is leaving.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // match (wait.driveCall(ticket, () => metadataWhileTheDriveStays(owned))) {
            //   case { some: { some: metadata } }: return Stamp.of(metadata);
            //   case { some: { none: {} } }: return undefined;
            //   case undefined: return Freshness.WaitEnded;
            // }
            // ```
            match wait.drive_call(ticket, move || {
                return crate::peakcache::metadata_while_the_drive_stays(&owned);
            }) {
                Some(Some(metadata)) => Some(Stamp::of(&metadata)),
                Some(None) => None,
                None => return Freshness::WaitEnded,
            }
        }
        // What: `metadata_while_the_drive_stays(path)` returns the file's metadata or `None`.
        // Why: the helper counts the look as open and refuses a leaving drive.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const metadata = metadataWhileTheDriveStays(path);
        // return metadata === undefined ? undefined : Stamp.of(metadata);
        // ```
        // `.as_ref()` lends what the option holds, so `Stamp::of` can look at it.
        None => crate::peakcache::metadata_while_the_drive_stays(path)
            .as_ref()
            .map(Stamp::of),
    };
    return match now {
        Some(current) if current == stamp => Freshness::Fresh,
        Some(_) => Freshness::Changed,
        None => Freshness::Fresh,
    };
}

/// The held file of `path`,
/// when somebody holds it and it is still what the drive has.
pub(crate) fn join(path: &Path) -> Option<HeldFile> {
    let mut found = None;
    {
        let held = HELD.lock().unwrap_or_else(PoisonError::into_inner);
        // `.iter().rev()` walks the list from its end, so the newest wins.
        for (known, weak) in held.iter().rev() {
            if known == path {
                found = weak.upgrade();
                break;
            }
        }
    }
    // `?` returns `None` early when nothing was found.
    let file = found?;
    if !fresh(&file, path) {
        return None;
    }
    return Some(file);
}

/// Lists `file` under `path` and forgets what nobody holds any more.
fn list(
    path: &Path,
    file: &HeldFile,
) {
    let mut held = HELD.lock().unwrap_or_else(PoisonError::into_inner);
    // Walked from the end, so that removing an entry moves none that is still to be looked at.
    for position in (0..held.len()).rev() {
        // `held[position].1` is the pointer of the pair, `.0` its path.
        if held[position].0 == path || held[position].1.upgrade().is_none() {
            held.remove(position);
        }
    }
    held.push((path.to_path_buf(), file.downgrade()));
}

/// The held files of the playing and next track (`read_ahead_files.rs`).
#[path = "read_ahead_files.rs"]
mod files;
/// Pass the held-file owner on under this module's path.
pub(crate) use files::ReadAhead;

/// The tests of reading ahead.
#[cfg(test)]
#[path = "read_ahead_tests.rs"]
mod tests;
