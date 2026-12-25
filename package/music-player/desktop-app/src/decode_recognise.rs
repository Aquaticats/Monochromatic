//! Recognising the heard song's format without looking for tags at its end.
//!
//! Before symphonia recognises a format it asks the source whether it can seek,
//! and when it can,
//! it jumps to the end of the file to look for ID3v1 and APE tags.
//! What it finds there only goes into the list of tags,
//! which this player never reads:
//! names come from the file and levels from its own measuring.
//! On a cloud mount that look costs new requests before the first sound.
//! So the source answers "no" that one time and tells the truth afterwards,
//! to the format's own reader,
//! which seeks and finds the length as before.
//!
//! Only the heard song's held file is opened this way.
//! A file read straight from the drive keeps symphonia's own way:
//! the mend is for the song that is heard,
//! and nothing was measured for the others.

/// Import the standard library's reading and seeking interfaces.
/// What:
///     `Read`,
///     `Seek` and `SeekFrom`:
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
/// Import a flag that several threads may look at.
/// What:
///     `AtomicBool` is a true-or-false value changed in one step,
///     also through a shared borrow;
///     `Ordering` says how it is ordered against other memory.
/// Why:
///     The question about seeking takes `&self`,
///     and symphonia demands a source that threads may share.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in: a boolean field
/// ```
use std::sync::atomic::{
    AtomicBool,
    Ordering,
};
/// Import symphonia's interface for a stream of bytes.
/// What:
///     `MediaSource` is what symphonia decodes from.
/// Why:
///     This file wraps one.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import type { MediaSource } from "symphonia/io";
/// ```
use symphonia::core::io::MediaSource;

/// What:
///     `struct` is a record;
///     `Box<dyn MediaSource>` is an owned source of any type.
/// Why:
///     The wrapped source answers everything but the first question about seeking.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// class NoLookAtTheEnd implements MediaSource { asked = false; constructor(media: MediaSource) {} }
/// ```
struct NoLookAtTheEnd {
    /// The source itself.
    media: Box<dyn MediaSource>,
    /// Whether "can you seek" was asked already.
    asked: AtomicBool,
}

/// Reading is handed on.
impl Read for NoLookAtTheEnd {
    /// Bytes at the place.
    fn read(
        &mut self,
        into: &mut [u8],
    ) -> std::io::Result<usize> {
        return self.media.read(into);
    }
}

/// Seeking is handed on.
impl Seek for NoLookAtTheEnd {
    /// Moves the place.
    fn seek(
        &mut self,
        to: SeekFrom,
    ) -> std::io::Result<u64> {
        return self.media.seek(to);
    }
}

/// What symphonia asks of a stream beyond reading and seeking.
impl MediaSource for NoLookAtTheEnd {
    /// "No" the first time,
    /// which is the recogniser asking before it looks at the end.
    fn is_seekable(&self) -> bool {
        // What:     `swap` stores `true` and answers what was there before;
        //           `Relaxed` asks for no ordering of other memory.
        // Why:      Only the first question finds `false`.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const before = this.asked; this.asked = true; return before && this.media.isSeekable();
        // ```
        return self.asked.swap(true, Ordering::Relaxed) && self.media.is_seekable();
    }

    /// The length is the source's own.
    fn byte_len(&self) -> Option<u64> {
        return self.media.byte_len();
    }
}

/// `media` as a source whose format is recognised without a look at the end of the file.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function noLookAtTheEnd(media: MediaSource): MediaSource
/// ```
pub(crate) fn no_look_at_the_end(media: Box<dyn MediaSource>) -> Box<dyn MediaSource> {
    // What:     `Box::new(...)` puts the wrapper on the heap; `AtomicBool::new(false)` is the flag not yet set.
    // Why:      The stream that recognises the format takes its source by value.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return new NoLookAtTheEnd(media);
    // ```
    return Box::new(NoLookAtTheEnd {
        media,
        asked: AtomicBool::new(false),
    });
}
