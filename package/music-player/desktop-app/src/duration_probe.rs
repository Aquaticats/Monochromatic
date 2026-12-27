//! Reads one file's length from its container header,
//! without decoding any audio.
//!
//! What:
//! `probe_duration_secs` opens a file,
//! probes its format,
//! and divides the frame count by the sample rate.
//! Why:
//! the library rows show each track's length before the slow true-peak measurement has run,
//! and the header holds it for most formats.
//! Formats whose header omits the frame count give `None`.

/// Imports the file type that the probe opens.
use std::fs::File;
/// Imports the path type that names the probed file.
use std::path::Path;

/// Imports the hint that tells the format probe the file extension.
use symphonia::core::formats::probe::Hint;
/// Imports the format options,
/// and the track type that read the container header.
use symphonia::core::formats::{
    FormatOptions,
    TrackType,
};
/// Imports the media source stream that wraps the file for the probe.
use symphonia::core::io::MediaSourceStream;
/// Imports the metadata options that the probe is called with.
use symphonia::core::meta::MetadataOptions;

/// What:
///      `pub fn probe_duration_secs(path: &Path) -> Option<f64>`.
///  The length in seconds from the container header,
/// or `None` when it cannot be read.
/// Why:
///       A header read is cheap enough to run for every track at queue load,
/// while a full decode is not.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export function probeDurationSecs(path: string): number | null {
///   const track = probeFormat(path)?.firstAudioTrack();
///   const frames = track?.numFrames;
///   return frames != null && track.sampleRate ? frames / track.sampleRate : null;
/// }
/// ```
#[cfg(test)]
static DURATION_PROBES: std::sync::atomic::AtomicUsize = std::sync::atomic::AtomicUsize::new(0);

/// Reset the test counter of duration header probes.
#[cfg(test)]
pub(crate) fn reset_duration_probes() {
    DURATION_PROBES.store(0, std::sync::atomic::Ordering::Relaxed);
}

/// Count duration header probes since the last reset.
#[cfg(test)]
pub(crate) fn duration_probes() -> usize {
    return DURATION_PROBES.load(std::sync::atomic::Ordering::Relaxed);
}

/// Read just the container header for the length in seconds;
/// tests count each probe.
pub fn probe_duration_secs(path: &Path) -> Option<f64> {
    #[cfg(test)]
    DURATION_PROBES.fetch_add(1, std::sync::atomic::Ordering::Relaxed);
    // Counted while open, and not opened from a drive that is being ejected.
    let file = match crate::files_on_the_drive::Counted::<File>::open(path) {
        Ok(file) => file,
        Err(error) => {
            tracing::debug!(path = %path.display(), error = %error, "duration probe could not open the file");
            return None;
        }
    };
    let stream = MediaSourceStream::new(
        crate::measure::paced_reads::source(file),
        Default::default(),
    );
    let mut hint = Hint::new();
    if let Some(extension) = path.extension().and_then(std::ffi::OsStr::to_str) {
        hint.with_extension(extension);
    }
    let format = match symphonia::default::get_probe().probe(
        &hint,
        stream,
        FormatOptions::default(),
        MetadataOptions::default(),
    ) {
        Ok(format) => format,
        Err(error) => {
            tracing::debug!(path = %path.display(), error = %error, "duration probe could not read the format");
            return None;
        }
    };
    // `?` returns None when there is no usable audio stream; a broken file still has a name.
    let track = format.first_track_known_codec(TrackType::Audio)?;
    // Stop here if the selected stream has no audio parameters.
    let params = crate::decode::audio_params_of(track)?;
    // A missing or zero rate gives no length.
    let sample_rate = match params.sample_rate {
        Some(0) | None => return None,
        Some(rate) => rate,
    };
    // Matroska and WebM state their length in the container rather than a frame count.
    return match track.num_frames {
        Some(frames) => frames_to_secs(frames, sample_rate),
        None => crate::decode::container_duration_secs(format.as_ref()),
    };
}

/// What:
///      `fn frames_to_secs(frames: u64, rate: u32) -> Option<f64>`.
///  Converts a frame count at a sample rate into seconds,
/// or `None` for a zero rate.
/// Why:
///       A zero rate would divide by zero,
/// and a header with no rate has no usable length.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const framesToSecs = (frames: number, rate: number) => (rate > 0 ? frames / rate : null);
/// ```
fn frames_to_secs(
    frames: u64,
    rate: u32,
) -> Option<f64> {
    if rate == 0 {
        return None;
    }
    return Some(frames as f64 / f64::from(rate));
}

/// Unit tests of `duration_probe`,
/// in the sidecar file `duration_probe_tests.rs`.
/// Role of the module:
/// reads one file's length from its container header,
/// without decoding any audio.
#[cfg(test)]
#[path = "duration_probe_tests.rs"]
mod tests;
