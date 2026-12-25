//! A track read into memory ahead of its decoder,
//! so its file is closed as soon as it is whole.
//! A closed file is one a card can leave without:
//! the track goes on to its end.
//! The reading is `monochromatic_file_read_ahead`,
//! the package the desktop player reads through.
//!
//! The room is the desktop's:
//! what the memory limit for track levels leaves for passing use
//! ([`cache_budget::transient_for_cap`]).
//! The playing track has the whole of it;
//! the track that follows takes what is left once the playing one is whole;
//! the tracks being measured share what remains after both,
//! and one that does not fit is read from its file as before.

/// The package that reads a file ahead on a thread of its own.
use monochromatic_file_read_ahead::{
    Drive,
    FEWEST_PIECES,
    HeldFile,
    HeldReader,
    PIECE_BYTES,
    RaiseSign,
    WeakHeldFile,
};
/// The charging job's turns:
/// what is heard holds them back,
/// and its measuring reads take them.
use crate::measuring_reads_take_turns::{
    ReadingTurns,
    TakingTurns,
    turns_of_this_thread,
};
/// The rule that turns a memory limit into room for passing use.
use truepeak_core::cache_budget;
/// Import the identity of an open file and the list that finds a held one.
/// What:
///     `FileIdentity` names a file by device,
///     inode,
///     size and time;
///     `register` lists a held file under that identity.
///     Their sibling is `WeakHeldFile`,
///     which only points at a held file.
/// Why:
///     A second descriptor on the same file finds these held bytes by the identity of the file it opened.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { FileIdentity, register } from "./read_ahead_held_file";
/// ```
use crate::read_ahead_held_file::{
    FileIdentity,
    register,
};
/// The decoder's view of where bytes come from:
/// something to read and seek in that knows its length.
use symphonia::core::io::MediaSource;
/// Rust's reading and seeking interfaces.
use std::io::{
    Read,
    Seek,
    SeekFrom,
};
/// Numbers that threads change together without a lock.
use std::sync::atomic::{
    AtomicUsize,
    Ordering,
};
/// A lock over the list of files read for what is heard.
use std::sync::{
    Mutex,
    PoisonError,
};

/// The chosen memory limit in bytes,
/// or zero while it is the automatic one.
static CHOSEN_CAP: AtomicUsize = AtomicUsize::new(0);

/// Bytes the tracks being measured hold between them.
static MEASURING: AtomicUsize = AtomicUsize::new(0);

/// The files read for what is heard or for the track that follows,
/// held weakly so a list entry never keeps a file alive.
static HEARD_HELD: Mutex<Vec<WeakHeldFile>> = Mutex::new(Vec::new());

/// Lists `file` among the files read for what is heard,
/// forgetting the ones nobody holds any more.
fn list_heard(file: &HeldFile) {
    let mut held = HEARD_HELD.lock().unwrap_or_else(PoisonError::into_inner);
    // `retain` keeps only the entries that still point at a file.
    held.retain(|weak| return weak.upgrade().is_some());
    held.push(file.downgrade());
}

/// The bytes the files read for what is heard hold now,
/// the playing one and the next one together.
fn heard_held_bytes() -> usize {
    let held = HEARD_HELD.lock().unwrap_or_else(PoisonError::into_inner);
    let mut total = 0_usize;
    for weak in held.iter() {
        if let Some(file) = weak.upgrade() {
            total = total.saturating_add(file.held_bytes());
        }
    }
    return total;
}

/// Takes note of the memory limit as it was last chosen,
/// in whole megabytes;
/// nothing means automatic.
pub(crate) fn note_memory_limit(megabytes: Option<usize>) {
    let cap = megabytes.map_or(0, cache_budget::chosen_cap);
    CHOSEN_CAP.store(cap, Ordering::Relaxed);
}

/// The bytes a held track may take now.
pub(crate) fn room_bytes() -> usize {
    let cap = match CHOSEN_CAP.load(Ordering::Relaxed) {
        0 => cache_budget::automatic_cap(),
        chosen => chosen,
    };
    return cache_budget::transient_for_cap(cap);
}

/// The decoder's side of a held file.
pub(crate) struct HeldSource {
    /// The reader whose place is read ahead of.
    reader: HeldReader,
    /// The file's length as it was when it was handed over.
    length: Option<u64>,
    /// Bytes of the measuring room this source holds,
    /// given back when it is thrown away.
    reserved: usize,
}

/// What the decoder reads of `held`,
/// leading the reading from the file's first byte.
fn source_of(
    held: HeldFile,
    length: Option<u64>,
) -> HeldSource {
    return HeldSource {
        reader: held.leading_reader(),
        length,
        reserved: 0,
    };
}

/// What a reader that is not the leading one reads of `held`,
/// from the file's first byte,
/// leaving the leading place as it was.
pub(crate) fn reader_source(
    held: &HeldFile,
    length: Option<u64>,
) -> HeldSource {
    return HeldSource {
        reader: held.reader(),
        length,
        reserved: 0,
    };
}

/// Starts reading `drive` ahead,
/// raising [`ReadingTurns`] while it reads,
/// keeping at most `room` bytes.
fn start_held(
    drive: Box<dyn Drive>,
    room: usize,
) -> HeldFile {
    let turns = ReadingTurns::shared();
    // The reading thread holds what `raise` gives for as long as it reads.
    let raise_sign: RaiseSign = Box::new(move || return Box::new(turns.raise()));
    return held_from(drive, room, raise_sign);
}

/// Reads `drive` ahead,
/// raising `raise_sign` while it reads.
fn held_from(
    drive: Box<dyn Drive>,
    room: usize,
    raise_sign: RaiseSign,
) -> HeldFile {
    // `move` hands `drive` to the reading thread, which "opens" it by taking it.
    return HeldFile::start(
        Box::new(move || return Ok(drive)),
        room,
        raise_sign,
    );
}

/// [`held_from`] for a test that gives a length the decoder is told.
#[cfg(test)]
pub(crate) fn hold_drive(
    drive: Box<dyn Drive>,
    length: Option<u64>,
    room: usize,
) -> (HeldFile, HeldSource) {
    let turns = ReadingTurns::shared();
    // The reading thread holds what `raise` gives for as long as it reads.
    let raise_sign: RaiseSign = Box::new(move || return Box::new(turns.raise()));
    let held = held_from(drive, room, raise_sign);
    let source = source_of(held.clone(), length);
    return (held, source);
}

/// One held file and the track it belongs to.
struct Kept {
    /// The token the caller knows the track by.
    token: u64,
    /// The bytes,
    /// or what it holds of them while it is still being read.
    file: HeldFile,
    /// The file's length as the decoder is told.
    length: Option<u64>,
}

/// The files the player holds:
/// the one that plays and the one that can come next.
#[derive(Default)]
pub(crate) struct ReadAhead {
    /// The one that is heard.
    playing: Option<Kept>,
    /// The one that can come next,
    /// once the playing one is whole.
    next: Option<Kept>,
    /// A room a test fixes instead of the device's memory.
    #[cfg(test)]
    room: Option<usize>,
}

/// Choosing what is held as the player moves on.
impl ReadAhead {
    /// The bytes a held file may take now.
    fn room(&self) -> usize {
        #[cfg(test)]
        if let Some(room) = self.room {
            return room;
        }
        return room_bytes();
    }

    /// Fixes the room for a test,
    /// so that what fits and what does not is the same on every machine.
    #[cfg(test)]
    pub(crate) fn set_room(
        &mut self,
        room: usize,
    ) {
        self.room = Some(room);
    }

    /// The held file of the track that is about to be heard from an open file,
    /// listed under that file's identity so a second open finds the same bytes.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// playFile(token: bigint, file: File, length: bigint | undefined): HeldSource {
    ///   const identity = FileIdentity.ofFile(file);
    ///   return this.playHeld(token, file, length, identity);
    /// }
    /// ```
    pub(crate) fn play_file(
        &mut self,
        token: u64,
        file: std::fs::File,
        length: Option<u64>,
    ) -> HeldSource {
        // What:     `FileIdentity::of_file(&file)` reads the open file's identity;
        //           `&file` lends it for the metadata call.
        // Why:      The file is about to move into the reading thread,
        //           and its identity must be kept beside the held file.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const identity = FileIdentity.ofFile(file);
        // ```
        let identity = FileIdentity::of_file(&file);
        return self.play_held(token, Box::new(file), length, identity);
    }

    /// The held file of the track that is about to be heard.
    /// It gets the whole room,
    /// and what is no longer heard stops reading ahead.
    pub(crate) fn play(
        &mut self,
        token: u64,
        drive: Box<dyn Drive>,
        length: Option<u64>,
    ) -> HeldSource {
        return self.play_held(token, drive, length, None);
    }

    /// [`ReadAhead::play`] with an open file's identity when the caller has one.
    fn play_held(
        &mut self,
        token: u64,
        drive: Box<dyn Drive>,
        length: Option<u64>,
        identity: Option<FileIdentity>,
    ) -> HeldSource {
        let room = self.room();
        let mut known: Option<Kept> = None;
        // The playing file is kept when this is the same track, as on repeat.
        if let Some(kept) = self.playing.take() {
            if token != 0 && kept.token == token && !kept.file.is_spent() {
                known = Some(kept);
            } else {
                kept.file.allow(room, false);
            }
        }
        // The next file is promoted when this is the track that was read ahead.
        if let Some(kept) = self.next.take() {
            if known.is_none() && token != 0 && kept.token == token && !kept.file.is_spent() {
                known = Some(kept);
            } else {
                kept.file.allow(room, false);
            }
        }
        let playing = match known {
            Some(known_kept) => {
                drop(drive);
                known_kept
            }
            None => {
                let held = start_held(drive, room);
                // What:     `register(identity, &held)` lists the new held file under the open file's
                //           identity; `&held` lends it for the weak pointer.
                // Why:      A second open of the same file can then take these held bytes.
                //
                // In TS you'd write (pseudocode):
                // ```ts
                // register(identity, held);
                // ```
                register(identity, &held);
                Kept {
                    token,
                    file: held,
                    length,
                }
            }
        };
        playing.file.allow(room, true);
        list_heard(&playing.file);
        let source = source_of(playing.file.clone(), playing.length);
        self.playing = Some(playing);
        return source;
    }

    /// Reads the track that plays again from its first byte,
    /// from the bytes already held for it,
    /// holding no second copy and letting a wrong next go.
    pub(crate) fn play_again(&mut self) -> Option<HeldSource> {
        let room = self.room();
        let playing = self.playing.as_ref()?;
        if playing.file.is_spent() {
            return None;
        }
        self.forget_next();
        let kept = self.playing.as_ref()?;
        kept.file.allow(room, true);
        list_heard(&kept.file);
        return Some(source_of(kept.file.clone(), kept.length));
    }

    /// Plays the next track from the whole bytes held for its token,
    /// letting the track that played before go,
    /// or answers nothing when no whole held track waits for that token.
    pub(crate) fn play_held_next(
        &mut self,
        token: u64,
    ) -> Option<HeldSource> {
        if !self.has_whole_next(token) {
            return None;
        }
        let room = self.room();
        if let Some(old) = self.playing.take() {
            old.file.allow(room, false);
        }
        let kept = self.next.take()?;
        kept.file.allow(room, true);
        list_heard(&kept.file);
        let source = source_of(kept.file.clone(), kept.length);
        self.playing = Some(kept);
        return Some(source);
    }

    /// The held file of the next track when all of it is in memory,
    /// to ask whether it can start before the playing track gives way to it.
    pub(crate) fn whole_next_file(
        &self,
        token: u64,
    ) -> Option<HeldFile> {
        if !self.has_whole_next(token) {
            return None;
        }
        return self.next.as_ref().map(|kept| return kept.file.clone());
    }

    /// Whether the whole of the next track held under `token` is in memory.
    fn has_whole_next(
        &self,
        token: u64,
    ) -> bool {
        if token == 0 {
            return false;
        }
        return self.next.as_ref().is_some_and(|kept| {
            return kept.token == token && !kept.file.is_spent() && kept.file.is_whole();
        });
    }

    /// The file of the next track from an open file,
    /// listed under that file's identity so a second open finds the same bytes.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// holdNextFile(token: bigint, file: File, length: bigint | undefined): boolean {
    ///   const identity = FileIdentity.ofFile(file);
    ///   return this.holdNextHeld(token, file, length, identity);
    /// }
    /// ```
    pub(crate) fn hold_next_file(
        &mut self,
        token: u64,
        file: std::fs::File,
        length: Option<u64>,
    ) -> bool {
        // What:     `FileIdentity::of_file(&file)` reads the open file's identity;
        //           `&file` lends it for the metadata call.
        // Why:      The file moves into the reading thread while its identity stays listed.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const identity = FileIdentity.ofFile(file);
        // ```
        let identity = FileIdentity::of_file(&file);
        return self.hold_next_held(token, Box::new(file), length, identity);
    }

    /// Takes the file of the track that can come next,
    /// once the playing file is whole.
    /// The engine starts reading it at once in the room the playing one leaves,
    /// or refuses it for want of room.
    /// Answers whether the next track is held.
    /// A track that is the playing one is held once;
    /// a new next lets the earlier one go.
    pub(crate) fn hold_next(
        &mut self,
        token: u64,
        drive: Box<dyn Drive>,
        length: Option<u64>,
    ) -> bool {
        return self.hold_next_held(token, drive, length, None);
    }

    /// [`ReadAhead::hold_next`] with an open file's identity when the caller has one.
    fn hold_next_held(
        &mut self,
        token: u64,
        drive: Box<dyn Drive>,
        length: Option<u64>,
        identity: Option<FileIdentity>,
    ) -> bool {
        // Nothing plays, or the playing file is not whole yet: nothing follows it yet.
        let (whole, playing_token, spent) = match self.playing.as_ref() {
            Some(kept) => (kept.file.is_whole(), kept.token, kept.file.is_spent()),
            None => (false, 0, true),
        };
        if token == 0 || !whole || spent {
            self.forget_next();
            drop(drive);
            return false;
        }
        // Repeat: the track that follows is the one that plays, held once.
        if playing_token == token {
            self.forget_next();
            drop(drive);
            return false;
        }
        // The same next track is already held; the new descriptor is not read.
        if self.next.as_ref().is_some_and(|kept| return kept.token == token) {
            drop(drive);
            return true;
        }
        let used = match self.playing.as_ref() {
            Some(kept) => kept.file.held_bytes(),
            None => 0,
        };
        let left = self.room().saturating_sub(used);
        // Short memory: the next track goes first so that the playing one keeps its room.
        if left < FEWEST_PIECES * PIECE_BYTES {
            self.forget_next();
            drop(drive);
            return false;
        }
        self.forget_next();
        let held = start_held(drive, left);
        // What:     `register(identity, &held)` lists the held next file under the file it came from.
        // Why:      The estimate of the next track finds its held bytes too.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // register(identity, held);
        // ```
        register(identity, &held);
        list_heard(&held);
        self.next = Some(Kept {
            token,
            file: held,
            length,
        });
        return true;
    }

    /// Lets the file of the next track go.
    pub(crate) fn forget_next(&mut self) {
        let room = self.room();
        if let Some(kept) = self.next.take() {
            kept.file.allow(room, false);
        }
    }

    /// Lets the next track go when its bytes are not whole in memory,
    /// closing its file;
    /// a whole next track holds no file and stays.
    /// Answers whether a whole next track remains held.
    pub(crate) fn let_go_of_unfinished_next(&mut self) -> bool {
        let whole = self.next.as_ref().is_some_and(|kept| return kept.file.is_whole());
        if whole {
            return true;
        }
        self.forget_next();
        return false;
    }

    /// Whether every byte of the playing file is in memory.
    pub(crate) fn playing_is_whole(&self) -> bool {
        return self.playing.as_ref().is_some_and(|kept| return kept.file.is_whole());
    }

    /// A test's drive carrying the identity of a real open file.
    #[cfg(test)]
    pub(crate) fn play_drive_with_identity(
        &mut self,
        token: u64,
        drive: Box<dyn Drive>,
        length: Option<u64>,
        identity: Option<FileIdentity>,
    ) -> HeldSource {
        return self.play_held(token, drive, length, identity);
    }

    /// The playing and the next held file,
    /// each with its token,
    /// for tests.
    #[cfg(test)]
    pub(crate) fn held(&self) -> [Option<(u64, HeldFile)>; 2] {
        return [self.playing.as_ref(), self.next.as_ref()]
            .map(|slot| return slot.map(|kept| return (kept.token, kept.file.clone())));
    }

}

/// What a track being measured is read from:
/// memory
/// when the whole file fits in the measuring room beside the others being measured,
/// else the file itself.
/// On a thread of the charging job its reads take turns behind what is heard.
pub(crate) fn for_measuring(file: std::fs::File) -> Box<dyn MediaSource> {
    let length = file.metadata().ok().and_then(|found| return usize::try_from(found.len()).ok());
    // What:     `if let Some(turns) = ...` runs the block only when there is a value, and names it.
    // Why:      only the charging job's threads have turns to take.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const turns = turnsOfThisThread(); if (turns) return measuringFrom(new TakingTurns(file, turns), length);
    // ```
    if let Some(turns) = turns_of_this_thread() {
        return measuring_from(TakingTurns::new(file, turns), length);
    }
    return measuring_from(file, length);
}

/// [`for_measuring`] for a file with or without turns.
/// `<F: Drive + MediaSource + 'static>` is any type that can be both read ahead and decoded and borrows nothing.
fn measuring_from<F: Drive + MediaSource + 'static>(
    file: F,
    size: Option<usize>,
) -> Box<dyn MediaSource> {
    let Some(length) = size else {
        return Box::new(file);
    };
    // The playing and next files come first; a measured file takes only what is left.
    let room = room_bytes().saturating_sub(heard_held_bytes());
    // `try_update` changes the shared number only when the closure gives a new one.
    let reserved = MEASURING.try_update(Ordering::AcqRel, Ordering::Acquire, |taken| {
        return taken.checked_add(length).filter(|sum| return *sum <= room);
    });
    if reserved.is_err() {
        return Box::new(file);
    }
    // A measured file is not heard, so reading it raises no sign.
    let quiet: RaiseSign = Box::new(|| return Box::new(()));
    let held = held_from(Box::new(file), room, quiet);
    let mut source = source_of(held, u64::try_from(length).ok());
    source.reserved = length;
    return Box::new(source);
}

/// Gives the measuring room back.
impl Drop for HeldSource {
    /// Returns the room this source held.
    fn drop(&mut self) {
        if self.reserved > 0 {
            MEASURING.fetch_sub(self.reserved, Ordering::AcqRel);
        }
    }
}

/// Reading passes through to the held file.
impl Read for HeldSource {
    /// Gives bytes from the held file,
    /// waiting for them when they are not in memory yet.
    fn read(
        &mut self,
        into: &mut [u8],
    ) -> std::io::Result<usize> {
        return self.reader.read(into);
    }
}

/// So does moving the place.
impl Seek for HeldSource {
    /// Moves the place in the held file.
    fn seek(
        &mut self,
        to: SeekFrom,
    ) -> std::io::Result<u64> {
        return self.reader.seek(to);
    }
}

/// What the decoder asks beside reading and seeking.
impl MediaSource for HeldSource {
    /// A held file can be jumped in,
    /// as the file itself can.
    fn is_seekable(&self) -> bool {
        return true;
    }

    /// The length the file had when it was handed over.
    fn byte_len(&self) -> Option<u64> {
        return self.length;
    }
}

/// Tests with a real file and the real list of open files.
#[cfg(test)]
#[path = "read_ahead_tests.rs"]
mod tests;
