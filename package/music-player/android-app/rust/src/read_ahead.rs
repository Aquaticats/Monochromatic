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
/// The package that reads a file ahead on a thread of its own.
use monochromatic_file_read_ahead::{
    Drive,
    FEWEST_PIECES,
    HeldFile,
    PIECE_BYTES,
};
/// Import the prober hint.
use symphonia::core::formats::probe::Hint;
/// What:
///     `#[path = "read_ahead_memory.rs"] mod read_ahead_memory;` declares the child module that keeps the memory cap,
///     the room for passing use and the list of files read for what is heard.
/// Why:
///     The held-file code and the capped measuring reads share that accounting,
///     and its own file keeps each file within the code-line budget.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import * as readAheadMemory from "./read_ahead_memory";
/// ```
#[path = "read_ahead_memory.rs"]
mod read_ahead_memory;
/// What:
///     `#[path = "read_ahead_source.rs"] mod read_ahead_source;` declares the child module that wraps a held file for the decoder
///     and keeps a measured track in memory when it fits.
/// Why:
///     Both the held source type and the measuring reader belong to the reading of bytes,
///     and putting them in their own file keeps each file within the code-line budget.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import * as readAheadSource from "./read_ahead_source";
/// ```
#[path = "read_ahead_source.rs"]
mod read_ahead_source;
/// What:
///     `pub(crate) use self::read_ahead_memory::note_memory_limit;`
///     brings the memory-limit setter back into this module.
/// Why:
///     The JNI entry still calls `crate::read_ahead::note_memory_limit`.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export { noteMemoryLimit } from "./read_ahead_memory";
/// ```
pub(crate) use self::read_ahead_memory::note_memory_limit;
/// What:
///     `use self::read_ahead_memory::{list_heard, room_bytes};`
///     brings the memory room and the heard-file list into the held-file code here.
/// Why:
///     `ReadAhead` asks how much room there is and records each file read for what is heard.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { listHeard, roomBytes } from "./read_ahead_memory";
/// ```
use self::read_ahead_memory::{
    list_heard,
    room_bytes,
};
/// What:
///     `#[cfg(test)] pub(crate) use self::read_ahead_source::hold_drive;`
///     makes the test helper reachable at `crate::read_ahead::hold_drive` during tests.
/// Why:
///     The measuring tests build held files through it under the same path.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export { holdDrive } from "./read_ahead_source"; // test only
/// ```
#[cfg(test)]
pub(crate) use self::read_ahead_source::hold_drive;
/// What:
///     `pub(crate) use self::read_ahead_source::{HeldSource, for_measuring, reader_source};`
///     brings the decoder's view and the measuring reader back into this module.
/// Why:
///     Other modules still name them through `crate::read_ahead::...`.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export { HeldSource, forMeasuring, readerSource } from "./read_ahead_source";
/// ```
pub(crate) use self::read_ahead_source::{
    HeldSource,
    for_measuring,
    reader_source,
    reader_source_that_can_be_interrupted,
};
/// What:
///     `use self::read_ahead_source::{source_of, start_held};`
///     brings the held-file starting and decoder-view helpers into this module.
/// Why:
///     `ReadAhead` starts held files and hands their decoder views to the engine.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { sourceOf, startHeld } from "./read_ahead_source";
/// ```
use self::read_ahead_source::{
    source_of,
    start_held,
};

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
        return self.play_held(token, Box::new(file), length, identity, true);
    }

    /// The held file of the track that is about to be heard.
    /// It gets the whole room,
    /// and what is no longer heard stops reading ahead.
    #[cfg(test)]
    pub(crate) fn play(
        &mut self,
        token: u64,
        drive: Box<dyn Drive>,
        length: Option<u64>,
    ) -> HeldSource {
        return self.play_held(token, drive, length, None, false);
    }

    /// [`ReadAhead::play`] with an open file's identity when the caller has one.
    fn play_held(
        &mut self,
        token: u64,
        drive: Box<dyn Drive>,
        length: Option<u64>,
        identity: Option<FileIdentity>,
        start_bounded: bool,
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
                kept.file.interrupt_waiting_readers();
            }
        }
        let playing = match known {
            Some(known_kept) => {
                drop(drive);
                known_kept
            }
            None => {
                let _ = start_bounded;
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
        playing.file.set_full_room_bytes(room);
        let kept_room = playing.file.room_bytes();
        playing.file.allow(kept_room, true);
        list_heard(&playing.file);
        let source = source_of(playing.file.clone(), playing.length);
        self.playing = Some(playing);
        return source;
    }

    /// Reads the track that plays again from its first byte,
    /// from the bytes already held for it,
    /// holding no second copy.
    /// The track held next stays:
    /// it is the one that a press on Next reaches while this one repeats.
    pub(crate) fn play_again(&mut self) -> Option<HeldSource> {
        let room = self.room();
        let playing = self.playing.as_ref()?;
        if playing.file.is_spent() {
            return None;
        }
        playing.file.set_full_room_bytes(room);
        let kept_room = playing.file.room_bytes();
        playing.file.allow(kept_room, true);
        list_heard(&playing.file);
        return Some(source_of(playing.file.clone(), playing.length));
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
        kept.file.set_full_room_bytes(room);
        let kept_room = kept.file.room_bytes();
        kept.file.allow(kept_room, true);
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
    #[cfg(test)]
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
        if self
            .next
            .as_ref()
            .is_some_and(|kept| return kept.token == token)
        {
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
        held.set_full_room_bytes(left);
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
            file: held.clone(),
            length,
        });
        let probe_length = length;
        if let Err(error) = std::thread::Builder::new()
            .name("next track picture probe".to_owned())
            .spawn(move || {
                limit_picture_room_of_held(&held, probe_length);
            })
        {
            tracing::warn!(error = %error, "could not start the next track's picture probe");
        }
        return true;
    }

    /// Lets the file of the next track go.
    pub(crate) fn forget_next(&mut self) {
        let room = self.room();
        if let Some(kept) = self.next.take() {
            kept.file.allow(room, false);
            kept.file.interrupt_waiting_readers();
        }
    }

    /// Lets the next track go when its bytes are not whole in memory,
    /// closing its file;
    /// a whole next track holds no file and stays.
    /// Answers whether a whole next track remains held.
    pub(crate) fn let_go_of_unfinished_next(&mut self) -> bool {
        let whole = self
            .next
            .as_ref()
            .is_some_and(|kept| return kept.file.is_whole());
        if whole {
            return true;
        }
        self.forget_next();
        return false;
    }

    /// Whether every byte of the playing file is in memory.
    pub(crate) fn playing_is_whole(&self) -> bool {
        return self
            .playing
            .as_ref()
            .is_some_and(|kept| return kept.file.is_whole());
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
        return self.play_held(token, drive, length, identity, false);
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

/// Tests with a real file and the real list of open files.
#[cfg(test)]
#[path = "read_ahead_tests.rs"]
mod tests;

/// Reads only the header of a held file,
/// and gives it the stretch room when it has a moving picture.
pub(crate) fn limit_picture_room_of_held(
    held: &monochromatic_file_read_ahead::HeldFile,
    length: Option<u64>,
) {
    let source = crate::read_ahead::reader_source_that_can_be_interrupted(held, length);
    truepeak_core::held_container::limit_picture_room_of_held(held, Hint::new(), Box::new(source));
}
