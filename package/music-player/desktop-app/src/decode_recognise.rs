//! Recognising a file's format without looking for tags at its end.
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

/// Import symphonia's error type.
/// What:
///     `Result` is symphonia's success-or-failure answer.
/// Why:
///     Recognising a format can fail,
///     and the caller treats it as before.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in: a thrown Error
/// ```
use symphonia::core::errors::Result;
/// Import the hint about a format.
/// What:
///     `Hint` carries the file's extension to symphonia's recogniser.
/// Why:
///     It is handed on unchanged.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import type { Hint } from "symphonia/probe";
/// ```
use symphonia::core::formats::probe::Hint;
/// Import the reader of a format and its settings.
/// What:
///     `FormatReader` takes a file apart into packets of sound;
///     `FormatOptions` are its settings.
/// Why:
///     Recognising a format answers with its reader.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { FormatReader, FormatOptions } from "symphonia/formats";
/// ```
use symphonia::core::formats::{
    FormatOptions,
    FormatReader,
};
/// Import symphonia's interface for a stream of bytes and its buffer.
/// What:
///     `MediaSource` is what symphonia decodes from;
///     `MediaSourceStream` is the buffer in front of it.
/// Why:
///     This file wraps one and builds the other.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { MediaSource, MediaSourceStream } from "symphonia/io";
/// ```
use symphonia::core::io::{
    MediaSource,
    MediaSourceStream,
};
/// Import the settings of reading tags.
/// What:
///     `MetadataOptions` limits what tag readers take in.
/// Why:
///     The recogniser asks for them;
/// tags at the start of a file are still read.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { MetadataOptions } from "symphonia/meta";
/// ```
use symphonia::core::meta::MetadataOptions;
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

/// The reader of the format of `media`,
/// found without a look at the end of the file.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function recognise(hint: Hint, media: MediaSource): FormatReader
/// ```
pub(crate) fn recognise(
    hint: &Hint,
    media: Box<dyn MediaSource>,
) -> Result<Box<dyn FormatReader>> {
    // What:     `Box::new(...)` puts the wrapper on the heap, where the stream owns it;
    //           `AtomicBool::new(false)` is the flag not yet set.
    // Why:      The stream takes its source by value.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const stream = new MediaSourceStream(new NoLookAtTheEnd(media));
    // ```
    let stream = MediaSourceStream::new(
        Box::new(NoLookAtTheEnd { media, asked: AtomicBool::new(false) }),
        Default::default(),
    );
    return symphonia::default::get_probe().probe(hint, stream, FormatOptions::default(), MetadataOptions::default());
}
