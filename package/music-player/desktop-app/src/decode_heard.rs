//! The decoder of the track that is heard,
//! over its file held in memory.

/// Import what the decoder is made of.
/// What:
///     `super::` is the module this file belongs to,
/// `decode`.
/// Why:
///     The same probing serves a file and a held file.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { AudioSpec, Source, openFrom } from "./decode";
/// ```
use super::{
    AudioSpec,
    Source,
    open_from,
};
/// The app's error type.
use crate::error::PlayerError;
/// The held file,
/// the size of its pieces and how ready it is.
use monochromatic_file_read_ahead::{
    HeldFile,
    HeldReader,
    PIECE_BYTES,
    Readiness,
};
/// The path type that is borrowed.
use std::path::Path;
/// Import the settings of symphonia's stream.
/// What:
///     `symphonia` is the Rust audio decoding library this player is built on.
///     A `MediaSourceStream` is the buffered stream it decodes from,
///     and `MediaSourceStreamOptions` holds the size of that buffer.
/// Why:
///     How far ahead the bytes must be held follows from how much the decoder takes at once.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { StreamOptions } from "symphonia/io";
/// ```
use symphonia::core::io::MediaSourceStreamOptions;

/// Opens the track that is heard from its held file,
/// which reads ahead of the place.
/// The answer says through `readiness` whether its next sound waits for the drive.
#[cfg(test)]
pub(crate) fn open_heard(
    path: &Path,
    held: HeldFile,
) -> Result<Box<dyn Source>, PlayerError> {
    let reader = held.leading_reader();
    return open_heard_with_reader(path, reader, held);
}

/// Opens the track that is heard from its held file,
/// whose wait for a missing piece a newer command can end.
pub(crate) fn open_heard_interruptible(
    path: &Path,
    held: HeldFile,
) -> Result<Box<dyn Source>, PlayerError> {
    let reader = held.leading_reader_that_can_be_interrupted();
    return open_heard_with_reader(path, reader, held);
}

/// Opens the track over `reader`,
/// keeping `held` for readiness.
fn open_heard_with_reader(
    path: &Path,
    reader: HeldReader,
    held: HeldFile,
) -> Result<Box<dyn Source>, PlayerError> {
    // Opening the heard track counts as an opening of an audio file, like `open`.
    #[cfg(test)]
    super::AUDIO_OPENS.fetch_add(1, std::sync::atomic::Ordering::Relaxed);
    // The size is known once the file is open; a file that does not open fails here as `File::open` does.
    reader.size()?;
    // `inner` is the decoder over the held bytes; `?` hands its error on.
    let inner = open_from(
        path,
        super::recognise::no_look_at_the_end(Box::new(crate::read_ahead::HeldMedia(reader))),
        Some(&held),
    )?;
    // `Box::new(...)` puts the record on the heap; `Ok(...)` is the success variant.
    return Ok(Box::new(HeardSource {
        inner,
        held,
    }));
}

/// A decoder over a held file,
/// which can say whether it would wait.
struct HeardSource {
    /// The decoder.
    inner: Box<dyn Source>,
    /// The bytes it reads.
    held: HeldFile,
}

/// Everything is the decoder's own answer,
/// but for the readiness.
impl Source for HeardSource {
    /// The decoder's answer.
    fn prefers_sequential_analysis(&self) -> bool {
        return self.inner.prefers_sequential_analysis();
    }

    /// The decoder's answer.
    fn largest_packet_bytes(&self) -> u64 {
        return self.inner.largest_packet_bytes();
    }

    /// As the decoder inside says.
    fn reads_the_file_itself(&self) -> bool {
        return self.inner.reads_the_file_itself();
    }

    /// Whether the next samples are there:
    /// the bytes one chunk can reach are all in memory.
    ///
    /// A chunk reaches its largest packet and one more read of symphonia's (half its buffer).
    /// The margin is never less than that buffer and never more than a piece:
    /// a smaller room holds the piece of the place and one more.
    /// A file with a packet beyond that (FLAC with many channels or very large blocks)
    /// can make this thread wait in a read until the next piece arrives:
    /// the sound plays on from the output's buffer and then has a gap,
    /// and keys wait meanwhile.
    fn readiness(&self) -> Readiness {
        // What:     `buffer_len` is the size of the buffer symphonia reads a stream through (64 KiB);
        //           `default()` builds the settings `open_from` uses.
        let buffer = MediaSourceStreamOptions::default().buffer_len;
        // What:     `try_from` narrows a `u64` to `usize`; `unwrap_or` takes the largest number when it does not fit.
        let packet = usize::try_from(self.inner.largest_packet_bytes()).unwrap_or(usize::MAX);
        // What:     `clamp(low, high)` keeps a number inside two bounds.
        // Why:      A whole piece for every file stopped the sound with nearly all of a held piece unheard.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const margin = Math.min(Math.max(packet + buffer / 2, buffer), PIECE_BYTES);
        // ```
        let margin = packet.saturating_add(buffer / 2).clamp(buffer, PIECE_BYTES);
        return self.held.readiness(margin);
    }

    /// The decoder's answer.
    fn spec(&self) -> AudioSpec {
        return self.inner.spec();
    }

    /// The decoder's answer.
    fn next_chunk(&mut self) -> Result<Vec<f32>, PlayerError> {
        return self.inner.next_chunk();
    }

    /// The decoder's answer.
    fn seek(
        &mut self,
        secs: f64,
    ) -> Result<(), PlayerError> {
        return self.inner.seek(secs);
    }
}
