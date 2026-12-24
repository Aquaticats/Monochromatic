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
/// The path type that is borrowed.
use std::path::Path;
/// The held file,
/// the size of its pieces and how ready it is.
use monochromatic_file_read_ahead::{
    HeldFile,
    PIECE_BYTES,
    Readiness,
};

/// Opens the track that is heard from its held file,
/// which reads ahead of the place.
/// The answer says through `readiness` whether its next sound waits for the drive.
pub(crate) fn open_heard(
    path: &Path,
    held: HeldFile,
) -> Result<Box<dyn Source>, PlayerError> {
    // Opening the heard track counts as an opening of an audio file, like `open`.
    #[cfg(test)]
    super::AUDIO_OPENS.fetch_add(1, std::sync::atomic::Ordering::Relaxed);
    let reader = held.leading_reader();
    // The size is known once the file is open; a file that does not open fails here as `File::open` does.
    reader.size()?;
    // `inner` is the decoder over the held bytes; `?` hands its error on.
    let inner = open_from(path, Box::new(crate::read_ahead::HeldMedia(reader)))?;
    // `Box::new(...)` puts the record on the heap; `Ok(...)` is the success variant.
    return Ok(Box::new(HeardSource { inner, held }));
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

    /// Ready when the piece after the place is in memory:
    /// more than one packet of any codec,
    /// and more than symphonia reads ahead.
    /// As the decoder inside says.
    fn reads_the_file_itself(&self) -> bool {
        return self.inner.reads_the_file_itself();
    }

    /// Whether the next samples are there.
    fn readiness(&self) -> Readiness {
        return self.held.readiness(PIECE_BYTES);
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
