//! A file read into memory ahead of whoever reads it,
//! so a slow or silent drive does not stall the program while bytes are already here.
//!
//! One thread per held file reads it from the drive in pieces and keeps them.
//! Every reader has a place of its own
//! and waits only for the piece it needs.
//! One of them can be the leading one:
//! the thread reads ahead of its place.
//!
//! The files of this crate,
//! each using only those listed before it:
//! `drive.rs` (what is read from),
//! `runs_of_held_pieces.rs` (which pieces are held,
//! as runs of neighbours),
//! `held_pieces.rs` (what is held and what to read next),
//! `making_room.rs` (which held pieces go when the room is full),
//! `reading_thread.rs` (the thread that reads),
//! this file (the handle and the reader).

/// Import the thing that is read from.
/// What:
///     `mod drive;` declares a child module that lives in `drive.rs`,
///     and `pub use` hands names of it on to users of this module.
/// Why:
///     A caller says what to hold by giving a `Drive`.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export { Drive, Stamp, Opener, RaiseSign } from "./drive";
/// ```
mod drive;
/// What the module hands on.
pub use drive::{
    Drive,
    Opener,
    RaiseSign,
    Stamp,
};

/// Which pieces are held,
/// as runs of neighbours.
mod runs_of_held_pieces;

/// What is held,
/// and the choice of what to read next.
mod held_pieces;
/// What the module hands on.
pub use held_pieces::{
    FEWEST_PIECES,
    PIECE_BYTES,
    Readiness,
};

/// Which held pieces go when the room is full.
mod making_room;

/// How much room a file with a moving picture gets ahead of its place.
mod picture_ahead;
/// What the module hands on.
pub use picture_ahead::{
    PICTURE_AHEAD_SECONDS,
    picture_room,
};

/// The thread that reads.
mod reading_thread;

/// Import the standard library's reading and seeking interfaces and its error type.
/// What:
///     `Read` and `Seek` are traits,
/// what TS calls interfaces;
///     `SeekFrom` says from where a seek counts.
/// Why:
///     Parsers of file formats take anything that reads and seeks.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import type { Readable } from "node:stream";
/// ```
use std::io::{
    Error,
    ErrorKind,
    Read,
    Seek,
    SeekFrom,
};
/// Import the shared pointer and its non-owning sibling.
/// What:
///     `Arc<T>` is a reference-counted pointer that threads can share;
///     `Weak<T>` points at the same value without keeping it alive.
///     The single-thread siblings are `Rc` and `rc::Weak`.
/// Why:
///     The reading thread and the readers share one record across threads.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in: object references, and WeakRef
/// ```
use std::sync::{
    Arc,
    Weak,
};
/// Import the handle of a running thread.
/// What:
///     `Thread` can wake a thread that sleeps (`unpark`).
/// Why:
///     A caller's thread can sleep while it waits for bytes.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Closest: a callback that resolves a sleeping promise
/// ```
use std::thread::Thread;

/// What:
///     `struct Handle` owns one reference to the shared record;
///     its `Drop` (a destructor) runs when the last `HeldFile` goes.
/// Why:
///     The reading thread holds the record too,
///     so it needs to be told that nobody wants the file any more.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type Handle = { shared: Shared }; // with a FinalizationRegistry calling stop
/// ```
struct Handle {
    /// The record the reading thread fills.
    shared: Arc<held_pieces::Shared>,
}

/// What:
///     `impl Drop for Handle` is the code run when a `Handle` is thrown away.
/// Why:
///     A file nobody holds must stop being read.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// registry.register(handle, () => stop(handle.shared));
/// ```
impl Drop for Handle {
    /// Tells the reading thread to end.
    fn drop(&mut self) {
        // `lock()` takes the record for this thread alone until the variable goes out of scope.
        let mut held = self.shared.lock();
        held.stop = true;
        // Wakes the reading thread if it sleeps.
        self.shared.moved.notify_all();
    }
}

/// What:
///     `HeldFile` is one file in memory.
///     `Clone` copies the pointer,
///     not the bytes.
/// Why:
///     Every user of the same file keeps a copy of the pointer,
///     so the file is read from the drive once for all of them.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// class HeldFile { private handle: Handle; }
/// ```
#[derive(Clone)]
pub struct HeldFile {
    /// Shared by every copy.
    handle: Arc<Handle>,
}

/// What:
///     A `HeldFile` that does not keep the file alive.
/// Why:
///     A list of what is held must not be the reason it stays held.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type WeakHeldFile = WeakRef<HeldFile>;
/// ```
pub struct WeakHeldFile {
    /// Points at the handle without owning it.
    handle: Weak<Handle>,
}

/// The one thing a non-owning pointer can do.
impl WeakHeldFile {
    /// The file,
    /// if somebody still holds it.
    #[must_use]
    pub fn upgrade(&self) -> Option<HeldFile> {
        // `upgrade()` gives `None` once the last owner is gone; `?` returns that `None` early.
        let handle = self.handle.upgrade()?;
        // `Some(...)` is the "there is one" variant of `Option`.
        return Some(HeldFile {
            handle,
        });
    }
}

/// What an owner of a held file can do.
impl HeldFile {
    /// Starts to read what `opener` opens,
    /// keeping at most `room_bytes` of it.
    /// `raise_sign` is called before the file is opened and each time the reading goes on,
    /// and what it gave is dropped when there is nothing to read.
    /// Returns at once:
    /// the file is opened on the reading thread.
    #[must_use]
    pub fn start(
        opener: Opener,
        room_bytes: usize,
        raise_sign: RaiseSign,
    ) -> Self {
        // `Arc::new(...)` moves the record to the heap behind a counted pointer.
        let shared = Arc::new(held_pieces::Shared::new(room_bytes));
        // `Arc::clone(&shared)` copies the pointer for the thread; `&` lends, it does not give away.
        reading_thread::spawn(Arc::clone(&shared), opener, raise_sign);
        return HeldFile {
            handle: Arc::new(Handle {
                shared,
            }),
        };
    }

    /// A pointer that does not keep the file held.
    #[must_use]
    pub fn downgrade(&self) -> WeakHeldFile {
        return WeakHeldFile {
            handle: Arc::downgrade(&self.handle),
        };
    }

    /// A reader with a place of its own,
    /// starting at the first byte.
    /// It waits for what it needs and does not move what is read ahead.
    #[must_use]
    pub fn reader(&self) -> HeldReader {
        // `self.clone()` copies the pointer, so the reader keeps the file held.
        return HeldReader {
            file: self.clone(),
            at: 0,
            leading: false,
            interruptible: false,
        };
    }

    /// A reader like [`HeldFile::reader`]
    /// whose wait for a missing piece can be ended.
    #[must_use]
    pub fn reader_that_can_be_interrupted(&self) -> HeldReader {
        return HeldReader {
            file: self.clone(),
            at: 0,
            leading: false,
            interruptible: true,
        };
    }

    /// The leading reader:
    /// the reading thread reads ahead of its place.
    #[must_use]
    pub fn leading_reader(&self) -> HeldReader {
        return HeldReader {
            file: self.clone(),
            at: 0,
            leading: true,
            interruptible: false,
        };
    }

    /// The leading reader whose wait for a missing piece can be ended while the file stays usable.
    #[must_use]
    pub fn leading_reader_that_can_be_interrupted(&self) -> HeldReader {
        return HeldReader {
            file: self.clone(),
            at: 0,
            leading: true,
            interruptible: true,
        };
    }

    /// Whether the leading reader can go on for `margin` bytes without waiting.
    #[must_use]
    pub fn readiness(
        &self,
        margin: usize,
    ) -> Readiness {
        return self.handle.shared.lock().readiness(margin);
    }

    /// Wakes `thread` whenever a piece arrives or a read fails.
    pub fn wake_on_news(
        &self,
        thread: Thread,
    ) {
        self.handle.shared.lock().waker = Some(thread);
    }

    /// Whether every byte of the file is in memory.
    #[must_use]
    pub fn is_whole(&self) -> bool {
        return self.handle.shared.lock().is_whole();
    }

    /// How many bytes the file may hold now.
    #[must_use]
    pub fn room_bytes(&self) -> usize {
        return self.handle.shared.lock().room_bytes;
    }

    /// How many bytes the file gets once its first piece opened it,
    /// before it starts with only a few pieces.
    #[must_use]
    pub fn full_room_bytes(&self) -> usize {
        return self.handle.shared.lock().full_room_bytes;
    }

    /// Sets the room the file gets once its first piece opened it.
    pub fn set_full_room_bytes(
        &self,
        full_room_bytes: usize,
    ) {
        let mut held = self.handle.shared.lock();
        held.full_room_bytes = full_room_bytes;
        self.handle.shared.moved.notify_all();
    }

    /// What the file's size and time were when it was opened;
    /// nothing before it is open.
    #[must_use]
    pub fn stamp(&self) -> Option<Stamp> {
        return self.handle.shared.lock().stamp;
    }

    /// Whether the file can never be completed:
    /// it did not open,
    /// or it changed on the drive.
    #[must_use]
    pub fn is_spent(&self) -> bool {
        return self.handle.shared.lock().spent.is_some();
    }

    /// How many bytes are in memory now.
    #[must_use]
    pub fn held_bytes(&self) -> usize {
        return self.handle.shared.lock().held_bytes;
    }

    /// Stop reading this file for every holder of it and close it on the drive,
    /// without waiting for a read the system has not answered.
    /// Pieces already held can still be read;
    /// asking for another is an error.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// letGo(): void
    /// ```
    pub fn let_go(&self) {
        // What: `lock` gives sole access to what the reading thread shares.
        let mut held = self.handle.shared.lock();
        held.stop = true;
        // What: `Some` says there is a value: why no more can be read.
        held.spent = Some(drive::Why {
            kind: ErrorKind::Other,
            // What: `to_owned` copies the fixed text into a string of its own.
            words: "the file was let go".to_owned(),
        });
        // What: `as_ref` borrows the thread to wake, if one asked.
        if let Some(waker) = held.waker.as_ref() {
            waker.unpark();
        }
        self.handle.shared.moved.notify_all();
    }

    /// Ends the wait of every interruptible reader for a piece that has not come.
    /// The file is not spent:
    /// bytes already held stay,
    /// the reading goes on,
    /// and a later read waits again.
    pub fn interrupt_waiting_readers(&self) {
        let mut held = self.handle.shared.lock();
        held.wait_ended = true;
        if let Some(waker) = held.waker.as_ref() {
            waker.unpark();
        }
        self.handle.shared.moved.notify_all();
    }

    /// Lets interruptible readers wait again after `interrupt_waiting_readers`.
    pub fn let_readers_wait_again(&self) {
        let mut held = self.handle.shared.lock();
        held.wait_ended = false;
        self.handle.shared.moved.notify_all();
    }

    /// Allows the file another amount of memory and whether to read ahead at all.
    /// A file that no longer comes first only serves what its readers ask for.
    pub fn allow(
        &self,
        room_bytes: usize,
        ahead: bool,
    ) {
        let mut held = self.handle.shared.lock();
        held.room_bytes = room_bytes;
        held.ahead = ahead;
        self.handle.shared.moved.notify_all();
    }
}

/// What:
///     `HeldReader` reads a held file like an open file:
///     a place in it,
///     moved by reading and seeking.
///     `u64` is an unsigned 64-bit number (not `u32`,
///     which stops at 4 GB).
/// Why:
///     Each user of the bytes needs a place of its own.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// class HeldReader { file: HeldFile; at = 0; leading: boolean; }
/// ```
pub struct HeldReader {
    /// The file that is read.
    file: HeldFile,
    /// The next byte to give.
    at: u64,
    /// Whether this place is the one read ahead of.
    leading: bool,
    /// Whether ending the wait for a missing piece wakes this reader.
    interruptible: bool,
}

/// What a reader has beyond reading and seeking.
impl HeldReader {
    /// The size of the file,
    /// waiting until it is open.
    ///
    /// # Errors
    /// The file did not open.
    pub fn size(&self) -> std::io::Result<u64> {
        let shared = &self.file.handle.shared;
        let mut held = shared.lock();
        // `loop` is `while (true)`.
        loop {
            // `if let Some(x) = y` runs only when there is a value.
            if let Some(stamp) = held.stamp {
                return Ok(stamp.size);
            }
            if let Some(why) = held.spent.as_ref() {
                return Err(why.to_error());
            }
            if self.interruptible && held.wait_ended {
                return Err(Error::new(
                    ErrorKind::WouldBlock,
                    "the wait for the file was ended",
                ));
            }
            // Gives the record back, sleeps until the reading thread says something changed, takes it again.
            held = shared.wait(held);
        }
    }
}

/// What:
///     `impl Read for HeldReader` gives the type the method every byte consumer calls.
/// Why:
///     Whatever takes bytes from any reader can take them from this one.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// read(into: Uint8Array): number // 0 at the end
/// ```
impl Read for HeldReader {
    /// Copies bytes of the piece at the place,
    /// waiting for that piece alone.
    fn read(
        &mut self,
        into: &mut [u8],
    ) -> std::io::Result<usize> {
        // The trailing `?` hands an error on to the caller.
        let size = self.size()?;
        if self.at >= size || into.is_empty() {
            return Ok(0);
        }
        let shared = &self.file.handle.shared;
        let index = held_pieces::piece_of(self.at);
        let mut held = shared.lock();
        // A piece that is there is given without waking anybody:
        // a parser reads many times in one piece, and the reading thread has nothing new to do then.
        if held.pieces.contains_key(&index) {
            let given = held.copy_at(self.at, into);
            self.at += given as u64;
            if self.leading && held.move_leading(self.at) {
                shared.moved.notify_all();
            }
            return Ok(given);
        }
        if self.leading {
            held.leading_at = self.at;
        }
        held.wanted.push((index, self.leading));
        shared.moved.notify_all();
        let outcome = loop {
            if held.pieces.contains_key(&index) {
                break Ok(());
            }
            if let Some(why) = held.spent.as_ref() {
                break Err(why.to_error());
            }
            // A piece that is already known to fail ends this loop on its first round, without any wait.
            if let Some(why) = held.known_to_fail(index) {
                break Err(why.to_error());
            }
            if self.interruptible && held.wait_ended {
                break Err(Error::new(
                    ErrorKind::WouldBlock,
                    "the wait for the file was ended",
                ));
            }
            held = shared.wait(held);
        };
        held.unwant(index, self.leading);
        outcome?;
        // `copy_at` copies out of the piece and answers how many bytes it gave.
        let given = held.copy_at(self.at, into);
        // `as u64` widens the count.
        self.at += given as u64;
        if self.leading {
            held.leading_at = self.at;
        }
        shared.moved.notify_all();
        return Ok(given);
    }
}

/// What:
///     `impl Seek for HeldReader` moves the place.
/// Why:
///     Parsers of file formats jump in a file.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// seek(to: { start: number } | { end: number } | { current: number }): number
/// ```
impl Seek for HeldReader {
    /// Moves the place;
    /// the leading reader takes what is read ahead with it.
    fn seek(
        &mut self,
        to: SeekFrom,
    ) -> std::io::Result<u64> {
        // `match` picks the branch by the variant of `to` and takes its number out.
        let target = match to {
            SeekFrom::Start(offset) => Some(offset),
            // `checked_add_signed` answers `None` instead of wrapping around.
            SeekFrom::End(offset) => self.size()?.checked_add_signed(offset),
            SeekFrom::Current(offset) => self.at.checked_add_signed(offset),
        };
        let Some(place) = target else {
            return Err(Error::new(
                ErrorKind::InvalidInput,
                "seek before the start of the file",
            ));
        };
        self.at = place;
        if self.leading {
            let shared = &self.file.handle.shared;
            // `move_leading` says whether the place is now in another piece: only then is there news.
            if shared.lock().move_leading(place) {
                shared.moved.notify_all();
            }
        }
        return Ok(place);
    }
}

/// Tests with a file in memory that counts,
/// delays,
/// stops answering and fails.
#[cfg(test)]
#[path = "lib_tests.rs"]
mod tests;

/// Tests of the room a picture-bearing file gets ahead of its place.
#[cfg(test)]
#[path = "picture_ahead_tests.rs"]
mod picture_ahead_tests;

/// What:
///     The tests of how the drive requests and the choosing of pieces grow with a file's length.
///     `cfg(all(test, unix))` compiles them for tests on Unix only,
///     where their clock exists.
/// Why:
///     They reach the reading thread's state,
///     which only this crate can.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // time-grows-linearly.unit.test.ts
/// ```
#[cfg(all(test, unix))]
#[path = "time_grows_linearly_tests.rs"]
mod time_grows_linearly_tests;
