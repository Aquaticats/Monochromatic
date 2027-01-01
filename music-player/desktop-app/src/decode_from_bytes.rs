//! Connect the shared playback reader to the desktop player's Source interface.

/// What:
///     All decoders expose the same metadata and player operations.
/// Why:
///     The engine and peak meter can keep reading from the input the player already opened.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import type { AudioSpec, Source } from "./decode";
/// ```
use crate::decode::{
    AudioSpec,
    Source,
};
/// Surface failed reads,
/// including cancellation of held file requests.
use crate::error::PlayerError;
/// The shared reader owns all decoding,
/// first-packet buffering and seeking.
use monochromatic_audio_decode::playback::Track as FileTrack;
/// The app may supply a held file,
/// a paced reader or a file directly.
use monochromatic_audio_decode::source::MediaSource;

/// What:
///     Implement this app's trait for the shared playback reader over its existing source abstraction.
/// Why:
///     The player's decoder selection can return a boxed Source for all formats.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// class FileSource extends FileTrack<MediaSource> implements Source {}
/// ```
impl Source for FileTrack<Box<dyn MediaSource>> {
    /// Readiness depends on how far one decoder request can reach into held data.
    fn largest_packet_bytes(&self) -> u64 {
        return FileTrack::largest_packet_bytes(self);
    }

    /// Preserve source sample rate,
    /// channel count and known duration.
    fn spec(&self) -> AudioSpec {
        return AudioSpec {
            rate: self.rate(),
            channels: self.channels(),
            duration_secs: self.duration_secs(),
        };
    }

    /// Keep the shared reader's empty-at-end convention and propagate the source error.
    fn next_chunk(&mut self) -> Result<Vec<f32>, PlayerError> {
        return FileTrack::next_chunk(self).map_err(classify_error);
    }

    /// Jump to the closest frame without resetting the file's read-ahead policy.
    fn seek(
        &mut self,
        secs: f64,
    ) -> Result<(), PlayerError> {
        return self.seek_seconds(secs).map_err(classify_error);
    }
}

/// Confirm source selection through the player entry point.
#[cfg(test)]
#[path = "decode_from_bytes_tests.rs"]
mod tests;

/// Preserve cancellations and storage failures independently of damaged packets.
fn classify_error(error: std::io::Error) -> PlayerError {
    if error.kind() == std::io::ErrorKind::InvalidData {
        return PlayerError::Decode(error);
    }
    return PlayerError::Io(error);
}
