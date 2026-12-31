//! The decoder's view of a held file and the capped reader for a measured track.
//! A `HeldSource` reads through the file held ahead
//! and gives the measuring room back when it is dropped;
//! a measured track stays in memory only when the whole file fits beside the others.
//! It lives apart from `ReadAhead` so each file stays within the code-line budget.

/// What:
///      `use super::read_ahead_memory::{MEASURING, heard_held_bytes, room_bytes};`.
///  The parent module's memory accounting:
///  `MEASURING` counts the measured bytes in use,
///  `heard_held_bytes` gives what the heard files hold,
///  and `room_bytes` gives the chosen budget.
/// Why:
///      A measured source reserves room here and gives it back on drop.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { MEASURING, heardHeldBytes, roomBytes } from "./read_ahead_memory";
/// ```
use super::read_ahead_memory::{
    MEASURING,
    heard_held_bytes,
    room_bytes,
};
/// Both measuring jobs' turns:
/// what is heard holds them back,
/// and measuring reads take them.
/// What:
///      The turn types and the lookup of this thread's turns in the measuring module.
/// Why:
///      A held read takes its turn behind what is heard.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { ReadingTurns, TakingTurns, turnsOfThisThread } from "./measuring_reads_take_turns";
/// ```
use crate::measuring_reads_take_turns::{
    ReadingTurns,
    TakingTurns,
    turns_of_this_thread,
};
/// The decoder's view of where bytes come from:
/// something to read and seek in that knows its length.
/// What:
///      `use monochromatic_audio_decode::source::MediaSource;`.
///  The shared reader's interface for a stream of bytes:
///  reading,
///  seeking and reporting its length.
/// Why:
///      A held file must present that interface to the decoder.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import type { MediaSource } from "audio-decode/source";
/// ```
use monochromatic_audio_decode::source::MediaSource;
/// What:
///      `use monochromatic_file_read_ahead::{Drive, HeldFile, HeldReader, RaiseSign};`.
///  From the shared file-read-ahead crate:
///  `Drive` is the thing bytes are read from,
///  `HeldFile` is the file being read ahead,
///  `HeldReader` is a reader over its bytes,
///  and `RaiseSign` holds the sign that what is heard goes first.
///  Their siblings are `WeakHeldFile` and the piece-size constants the held-file logic uses elsewhere.
/// Why:
///      This file starts held files and hands out decoder readers over them.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import type { Drive, HeldFile, HeldReader, RaiseSign } from "file-read-ahead";
/// ```
use monochromatic_file_read_ahead::{
    Drive,
    HeldFile,
    HeldReader,
    RaiseSign,
};
/// Rust's reading and seeking interfaces.
/// What:
///      `use std::io::{Read, Seek, SeekFrom};`.
///  The standard library's reading and seeking traits plus the enum naming a seek position.
/// Why:
///      `MediaSource` is built on them and `HeldSource` forwards each call to its reader.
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
/// What:
///      `use std::sync::atomic::Ordering;`.
///  The enum that picks how strongly an atomic access synchronizes with other threads.
/// Why:
///      The measuring bytes counter is changed with an explicit ordering.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in: JS Atomics operations also take an ordering argument.
/// ```
use std::sync::atomic::Ordering;

/// The decoder's side of a held file.
pub(crate) struct HeldSource {
    /// The reader whose place is read ahead of.
    reader: HeldReader,
    /// The file's length as it was when it was handed over.
    length: Option<u64>,
    /// Bytes of the measuring room this source holds,
    /// given back when it is thrown away.
    reserved: usize,
    /// The held file,
    /// when this source reads one.
    held: Option<HeldFile>,
}

/// What the decoder reads of `held`,
/// leading the reading from the file's first byte.
pub(super) fn source_of(
    held: HeldFile,
    length: Option<u64>,
) -> HeldSource {
    return HeldSource {
        reader: held.leading_reader(),
        length,
        reserved: 0,
        held: Some(held),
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
        held: Some(held.clone()),
    };
}

/// [`reader_source`] with a reader whose wait for a missing piece can be ended.
pub(crate) fn reader_source_that_can_be_interrupted(
    held: &HeldFile,
    length: Option<u64>,
) -> HeldSource {
    return HeldSource {
        reader: held.reader_that_can_be_interrupted(),
        length,
        reserved: 0,
        held: Some(held.clone()),
    };
}

/// Operations on a held audio source.
impl HeldSource {
    /// Gives the held file of this source,
    /// or nothing for a file read from the drive.
    pub(crate) fn held_file(&self) -> Option<HeldFile> {
        return self.held.clone();
    }
}

/// Starts reading `drive` ahead,
/// keeping at most `room` bytes.
/// It holds what is heard or is heard next,
/// so both jobs' measuring reads wait while it is being read ([`ReadingTurns`]).
pub(super) fn start_held(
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
    return HeldFile::start(Box::new(move || return Ok(drive)), room, raise_sign);
}

/// [`start_held`] for a test that gives a length the decoder is told.
#[cfg(test)]
pub(crate) fn hold_drive(
    drive: Box<dyn Drive>,
    length: Option<u64>,
    room: usize,
) -> (HeldFile, HeldSource) {
    let held = start_held(drive, room);
    let source = source_of(held.clone(), length);
    return (held, source);
}

/// What a track being measured is read from:
/// memory
/// when the whole file fits in the measuring room beside the others being measured,
/// else the file itself.
/// On a measuring thread of either job its reads take turns behind what is heard.
pub(crate) fn for_measuring(file: std::fs::File) -> Box<dyn MediaSource> {
    let length = file
        .byte_len()
        .and_then(|bytes| return usize::try_from(bytes).ok());
    // What:     `if let Some(turns) = ...` runs the block only when there is a value, and names it.
    // Why:      only measuring threads have turns to take.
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
