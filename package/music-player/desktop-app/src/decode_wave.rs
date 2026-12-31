//! Connect the shared WAVE playback route to the desktop player's Source interface.

/// What:
///     Both decoders expose the same metadata and player operations.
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
use monochromatic_audio_decode::wave::WavePlayback;
/// The app may supply a held file,
/// a paced reader or a file directly.
use symphonia::core::io::MediaSource;

/// What:
///     Implement this app's trait for WAVE playback over its existing source abstraction.
/// Why:
///     The player's decoder selection can return a boxed Source for all formats.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// class WaveSource extends WavePlayback<MediaSource> implements Source {}
/// ```
impl Source for WavePlayback<Box<dyn MediaSource>> {
    /// Readiness depends on how far one decoder request can reach into held data.
    fn largest_packet_bytes(&self) -> u64 {
        return WavePlayback::largest_packet_bytes(self);
    }

    /// Preserve source sample rate,
    /// channel count and exact frame duration.
    fn spec(&self) -> AudioSpec {
        return AudioSpec {
            rate: self.reader().rate(),
            channels: self.reader().channels(),
            duration_secs: self.duration_secs(),
        };
    }

    /// Keep the shared reader's empty-at-end convention and propagate the source error.
    fn next_chunk(&mut self) -> Result<Vec<f32>, PlayerError> {
        return Ok(WavePlayback::next_chunk(self)?);
    }

    /// Jump to the closest frame without resetting the file's read-ahead policy.
    fn seek(
        &mut self,
        secs: f64,
    ) -> Result<(), PlayerError> {
        self.seek_seconds(secs)?;
        return Ok(());
    }
}

/// Confirm source selection through the player entry point.
#[cfg(test)]
#[path = "decode_wave_tests.rs"]
mod tests;
