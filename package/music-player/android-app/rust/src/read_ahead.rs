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
//! the tracks being measured share
//! as much between them,
//! and one that does not fit is read from its file as before.

/// The package that reads a file ahead on a thread of its own.
use monochromatic_file_read_ahead::{
    Drive,
    HeldFile,
    HeldReader,
    RaiseSign,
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

/// The chosen memory limit in bytes,
/// or zero while it is the automatic one.
static CHOSEN_CAP: AtomicUsize = AtomicUsize::new(0);

/// Bytes the tracks being measured hold between them.
static MEASURING: AtomicUsize = AtomicUsize::new(0);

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

/// Starts reading `file` into at most `room` bytes and returns at once:
/// the held file,
/// to ask whether it is whole,
/// and what the decoder reads.
pub(crate) fn hold(
    file: std::fs::File,
    room: usize,
) -> (HeldFile, HeldSource) {
    let length = file.metadata().ok().map(|found| return found.len());
    return hold_drive(Box::new(file), length, room);
}

/// [`hold`] for anything that is read like a drive,
/// with the length the decoder is told,
/// so that a test can give one that fails.
/// It holds what is heard,
/// so the charging job's measuring reads wait while it is being read.
pub(crate) fn hold_drive(
    drive: Box<dyn Drive>,
    length: Option<u64>,
    room: usize,
) -> (HeldFile, HeldSource) {
    let turns = ReadingTurns::shared();
    // The reading thread holds what `raise` gives for as long as it reads.
    let raise_sign: RaiseSign = Box::new(move || return Box::new(turns.raise()));
    return held_from(drive, length, room, raise_sign);
}

/// Reads `drive` ahead,
/// raising `raise_sign` while it reads.
fn held_from(
    drive: Box<dyn Drive>,
    length: Option<u64>,
    room: usize,
    raise_sign: RaiseSign,
) -> (HeldFile, HeldSource) {
    let held = HeldFile::start(
        // `move` hands `drive` to the reading thread, which "opens" it by taking it.
        Box::new(move || return Ok(drive)),
        room,
        raise_sign,
    );
    let source = HeldSource {
        reader: held.leading_reader(),
        length,
        reserved: 0,
    };
    return (held, source);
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
    length: Option<usize>,
) -> Box<dyn MediaSource> {
    let Some(length) = length else {
        return Box::new(file);
    };
    let room = room_bytes();
    // `try_update` changes the shared number only when the closure gives a new one.
    let reserved = MEASURING.try_update(Ordering::AcqRel, Ordering::Acquire, |taken| {
        return taken.checked_add(length).filter(|sum| return *sum <= room);
    });
    if reserved.is_err() {
        return Box::new(file);
    }
    // A measured file is not heard, so reading it raises no sign.
    let quiet: RaiseSign = Box::new(|| return Box::new(()));
    let (_held, mut source) = held_from(Box::new(file), u64::try_from(length).ok(), room, quiet);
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
