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
    // What:     `match` reads the length from the file's metadata, or nothing when the read failed.
    // Why:      The decoder and the read-ahead thread only need a length when the system gives one.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // let length: bigint | undefined;
    // try { length = fs.fstatSync(file.fd).size; } catch { length = undefined; }
    // return holdDrive(file, length, room);
    // ```
    let length: Option<u64> = match file.metadata() {
        Ok(found) => Some(found.len()),
        Err(_) => None,
    };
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
    // What:     `move || ...` is handed to `held_from`, whose generic parameter requires `'static` and captures the turns.
    // Why:      The sign survives the reading thread and keeps its turn for as long as a read lasts.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return heldFrom(drive, length, room, () => turns.raise());
    // ```
    return held_from(drive, length, room, move || -> Box<dyn Send> { return Box::new(turns.raise()); });
}

/// Reads `drive` ahead,
/// raising `raise_sign` while it reads.
/// What:
///     `R` is any callable that gives the sign raised while a read lasts,
///     and that borrows nothing short-lived.
/// Why:
///     Taking the callable as a generic parameter lets a caller pass a named function or a closure,
///     and `held_from` boxes it as the `RaiseSign` the reading package wants.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function heldFrom<R extends () => Disposable>(drive, length, room, raiseSign: R) { ... }
/// ```
fn held_from<R>(
    drive: Box<dyn Drive>,
    length: Option<u64>,
    room: usize,
    raise_sign: R,
) -> (HeldFile, HeldSource)
where
    R: Fn() -> Box<dyn Send> + Send + 'static,
{
    // What:     `boxed_raise` puts the raise sign behind the boxed callable type the reading package takes.
    // Why:      `HeldFile::start` keeps the sign for the life of the reading thread.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const boxedRaise: RaiseSign = raiseSign;
    // ```
    let boxed_raise: RaiseSign = Box::new(raise_sign);
    let held = HeldFile::start(
        // `move` hands `drive` to the reading thread, which "opens" it by taking it.
        Box::new(move || return Ok(drive)),
        room,
        boxed_raise,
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
    // What:     `match` reads the length and fits it into `usize`, or leaves nothing when either step fails.
    // Why:      The measuring room is a `usize`, and a file larger than one is measured from its file.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const length = file.metadata() ? Number(file.metadata().size) : undefined;
    // ```
    let length: Option<usize> = match file.metadata() {
        Ok(found) => usize::try_from(found.len()).ok(),
        Err(_) => None,
    };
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

/// What:
///     `fn no_sign() -> Box<dyn Send>` builds the empty sign a measured file raises while it is read.
/// Why:
///     A measured file is not heard,
///     so its reads take no turn;
///     `held_from` takes this named function.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const noSign = (): Disposable => ({});
/// ```
fn no_sign() -> Box<dyn Send> {
    return Box::new(());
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
    let room = room_bytes();
    // What:     `compare_exchange_weak` adds the length to the shared number only while the sum fits the room.
    // Why:      The shared number is changed only by one owner at a time, with no lock and no closure.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // let taken = Atomics.load(measuring, 0);
    // for (;;) { const sum = taken + length; if (sum > room) return file; if (Atomics.compareExchange(measuring, 0, taken, sum) === taken) break; }
    // ```
    let mut taken: usize = MEASURING.load(Ordering::Acquire);
    loop {
        let Some(sum) = taken.checked_add(length) else {
            return Box::new(file);
        };
        if sum > room {
            return Box::new(file);
        }
        match MEASURING.compare_exchange_weak(taken, sum, Ordering::AcqRel, Ordering::Acquire) {
            Ok(_) => break,
            Err(actual) => taken = actual,
        }
    }
    // A measured file is not heard, so reading it raises no sign.
    let (_held, mut source) = held_from(Box::new(file), u64::try_from(length).ok(), room, no_sign);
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
