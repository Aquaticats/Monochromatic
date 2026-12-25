//! The desktop player's held files:
//! the one that plays and the one that can come next.
//!
//! The reading itself is `monochromatic_file_read_ahead`,
//! which both apps can use.
//! This module gives its reader to the decoders,
//! keeps the room,
//! and lets a background measurement find the bytes of a file that is already held.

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
/// Import symphonia's interface for a stream of bytes.
/// What:
///     `MediaSource` is what symphonia demands of anything it decodes from:
///     reading,
/// seeking,
/// and saying how long it is.
/// Why:
///     A held file has to be decodable like a file.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import type { MediaSource } from "symphonia/io";
/// ```
use symphonia::core::io::MediaSource;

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
///     Rust allows giving symphonia's interface only to a type this crate declares.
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

/// What symphonia asks of a stream beyond reading and seeking.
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
            return Ok(Box::new(file) as Box<dyn Drive>);
        }),
        room,
        // The function itself is handed over; the reading thread calls it.
        Box::new(raise_the_sign_of_what_is_heard),
    );
}

/// Whether `held` still is what the drive has under `path`.
/// A drive that does not answer leaves what is held as good as it was.
fn fresh(
    held: &HeldFile,
    path: &Path,
) -> bool {
    if held.is_spent() {
        return false;
    }
    // `let ... else` leaves early when the pattern does not fit.
    let Some(stamp) = held.stamp() else {
        return true;
    };
    return match std::fs::metadata(path) {
        Ok(now) => Stamp::of(&now) == stamp,
        Err(_) => true,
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

/// One held file and where it is.
struct Kept {
    /// The path it was opened by.
    path: PathBuf,
    /// The bytes.
    file: HeldFile,
}

/// The files the player holds.
/// `Default` gives the empty one.
#[derive(Default)]
pub(crate) struct ReadAhead {
    /// The one that is heard.
    playing: Option<Kept>,
    /// The one that can come next.
    next: Option<Kept>,
}

/// Choosing what is held as the player moves on.
impl ReadAhead {
    /// Whether the bytes of `path` are held for playing or for what follows.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// holds(path: string): boolean
    /// ```
    pub(crate) fn holds(
        &self,
        path: &Path,
    ) -> bool {
        // What:     `[&self.playing, &self.next]` is a list of borrows of the two slots;
        //           `.iter().flatten()` walks only those that are filled.
        // Why:      Either slot will do; a spent file has given its memory back.
        // In TS you'd write (pseudocode):
        // ```ts
        // return [this.playing, this.next].some((kept) => kept?.path === path && !kept.file.isSpent());
        // ```
        for kept in [&self.playing, &self.next].into_iter().flatten() {
            if kept.path == path && !kept.file.is_spent() {
                return true;
            }
        }
        return false;
    }

    /// The held file of the track that is about to be heard.
    /// It gets the whole room,
    /// and what is no longer heard stops reading ahead.
    pub(crate) fn play(
        &mut self,
        path: &Path,
    ) -> HeldFile {
        let room = room_bytes();
        // `take()` moves the value out and leaves `None`.
        let mut known = None;
        if let Some(kept) = self.playing.take() {
            if kept.path == path && fresh(&kept.file, path) {
                known = Some(kept.file);
            } else {
                kept.file.allow(room, false);
            }
        }
        if known.is_none()
            && let Some(kept) = self.next.take()
        {
            if kept.path == path && fresh(&kept.file, path) {
                known = Some(kept.file);
            } else {
                kept.file.allow(room, false);
            }
        }
        // `match` takes the value, or starts one when there is none.
        let file = match known {
            Some(file) => file,
            None => start(path, room),
        };
        file.allow(room, true);
        list(path, &file);
        self.playing = Some(Kept {
            path: path.to_path_buf(),
            file: file.clone(),
        });
        return file;
    }

    /// The held file of the track that follows,
    /// in the room the playing one leaves.
    pub(crate) fn keep_next(
        &mut self,
        path: &Path,
    ) -> HeldFile {
        // On repeat the track that follows is the one that plays: it is held once.
        // A second copy would read the drive again, take memory beside the first and be listed in its place.
        if let Some(playing) = self.playing.as_ref()
            && playing.path == path
            && fresh(&playing.file, path)
        {
            let file = playing.file.clone();
            if let Some(old) = self.next.take() {
                old.file.allow(room_bytes(), false);
            }
            return file;
        }
        // `match` with `if` takes the branch only when the extra test holds too.
        match self.next.as_ref() {
            Some(kept) if kept.path == path && fresh(&kept.file, path) => return kept.file.clone(),
            _ => {}
        }
        let taken = match self.playing.as_ref() {
            Some(kept) => kept.file.held_bytes(),
            None => 0,
        };
        let room = room_bytes().saturating_sub(taken);
        if let Some(old) = self.next.take() {
            old.file.allow(room, false);
        }
        let file = start(path, room);
        list(path, &file);
        self.next = Some(Kept {
            path: path.to_path_buf(),
            file: file.clone(),
        });
        return file;
    }

    /// Fetches `path`,
    /// the track that can come next,
    /// once the playing file is in memory whole.
    /// Cheap to call on every turn of the player's loop.
    pub(crate) fn fetch_next(
        &mut self,
        path: &Path,
    ) {
        let Some(playing) = self.playing.as_ref() else {
            return;
        };
        if playing.path == path {
            return;
        }
        if let Some(next) = self.next.as_ref()
            && next.path == path
        {
            return;
        }
        if !playing.file.is_whole() {
            return;
        }
        if room_bytes().saturating_sub(playing.file.held_bytes()) < FEWEST_PIECES * PIECE_BYTES {
            return;
        }
        // The held file stays in `self.next`; this copy of the pointer is not needed.
        drop(self.keep_next(path));
    }

    /// Lets every held file go.
    /// Put a file that never gets whole in the place of the playing one,
    /// read as a slow drive gives it.
    #[cfg(test)]
    pub(crate) fn play_from_a_slow_drive(
        &mut self,
        path: &Path,
    ) {
        let file = HeldFile::start(
            Box::new(|| {
                return Ok(
                    Box::new(crate::files_on_the_drive::Counted::new(SlowDrive)) as Box<dyn Drive>
                );
            }),
            PIECE_BYTES * FEWEST_PIECES,
            Box::new(raise_the_sign_of_what_is_heard),
        );
        self.playing = Some(Kept {
            path: path.to_path_buf(),
            file,
        });
    }

    /// Keep a real file as the playing one with too little room to ever be whole.
    #[cfg(test)]
    // Its one caller reads the Linux list of open files.
    #[cfg(target_os = "linux")]
    pub(crate) fn play_without_room(
        &mut self,
        path: &Path,
        large: &Path,
    ) {
        let file = start(large, PIECE_BYTES * FEWEST_PIECES);
        self.playing = Some(Kept {
            path: path.to_path_buf(),
            file,
        });
    }

    /// Whether all of `path` is in memory for the playing or the next track.
    pub(crate) fn holds_whole(
        &self,
        path: &Path,
    ) -> bool {
        for kept in [&self.playing, &self.next].into_iter().flatten() {
            if kept.path == path && kept.file.is_whole() {
                return true;
            }
        }
        return false;
    }

    /// Stop reading every file that is not yet whole,
    /// also one another decoder holds,
    /// so that its file on the drive is closed.
    pub(crate) fn let_go_of_unfinished(&mut self) {
        for slot in [&mut self.playing, &mut self.next] {
            // What: `if let ... && let` looks only when the slot holds a file.
            if let Some(kept) = slot.as_ref()
                && !kept.file.is_whole()
            {
                *slot = None;
            }
        }
        let held = HELD.lock().unwrap_or_else(PoisonError::into_inner);
        // What: `(_, weak)` takes the pair apart; `upgrade` gives the file while someone still holds it.
        for (_, weak) in held.iter() {
            if let Some(file) = weak.upgrade()
                && !file.is_whole()
            {
                file.let_go();
            }
        }
    }

    /// Drop both files.
    pub(crate) fn clear(&mut self) {
        self.playing = None;
        self.next = None;
    }

    /// The playing and the next held file,
    /// for tests.
    #[cfg(test)]
    pub(crate) fn held(&self) -> [Option<(PathBuf, HeldFile)>; 2] {
        // `map` turns `Some(kept)` into `Some(pair)` and leaves `None`.
        return [&self.playing, &self.next].map(|slot| {
            return slot
                .as_ref()
                .map(|kept| return (kept.path.clone(), kept.file.clone()));
        });
    }
}

/// Tests of the held files with the fixtures.
/// A drive that gives a large file slowly.
#[cfg(test)]
struct SlowDrive;

/// Reading it.
#[cfg(test)]
impl monochromatic_file_read_ahead::Drive for crate::files_on_the_drive::Counted<SlowDrive> {
    /// A file far larger than is ever read in a test.
    fn stamp(&mut self) -> std::io::Result<Stamp> {
        return Ok(Stamp {
            size: u64::from(u32::MAX),
            modified_nanos: 0,
        });
    }

    /// Some bytes after a while.
    fn read_at(
        &mut self,
        _offset: u64,
        into: &mut [u8],
    ) -> std::io::Result<usize> {
        std::thread::sleep(std::time::Duration::from_millis(20));
        into.fill(0);
        return Ok(into.len());
    }
}

/// The tests of reading ahead.
#[cfg(test)]
#[path = "read_ahead_tests.rs"]
mod tests;
