//! Audio decoding through the shared in-process Rust library.
//! The desktop owns cancellable reads and output scheduling.
//! File formats,
//! packet history and sample timing live in monochromatic-audio-decode.

#[cfg(test)]
#[path = "decode_ffmpeg.rs"]
mod ffmpeg;

#[cfg(test)]
#[path = "decode_ffmpeg_lookup.rs"]
mod lookup;

#[path = "decode_heard.rs"]
mod heard;
#[path = "decode_open_from.rs"]
mod open_from;

use crate::error::PlayerError;
#[cfg(test)]
pub(crate) use heard::open_heard;
pub(crate) use heard::open_heard_interruptible;
use monochromatic_file_read_ahead::Readiness;
pub(crate) use open_from::limit_picture_room_of_held;
use open_from::open_from;
use std::{
    fs::File,
    path::Path,
};

/// Share the stream descriptor with the true-peak meter.
///  `pub use` re-exports another crate's public type,
///  so callers keep writing `crate::decode::AudioSpec`.
/// Why:
///       The decoder trait and every caller report one descriptor,
///  and the shared crate already owns the same three fields
///  (`package/music-player/truepeak-core/src/source.rs`).
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export type { AudioSpec } from "truepeak-core";
/// ```
pub use truepeak_core::AudioSpec;

/// A decoder belongs to one worker thread.
/// Its samples feed playback and the peak meter.
pub trait Source: Send {
    /// Use a single sequential pass for peak analysis if each seek would start another decoder.
    /// This does not disable interactive seeks during playback.
    fn prefers_sequential_analysis(&self) -> bool {
        return false;
    }

    /// Whether the next sound can be decoded without waiting for a drive.
    /// A source that reads its file itself cannot tell and says it can.
    fn readiness(&self) -> Readiness {
        return Readiness::Ready;
    }

    /// The most bytes of the file one chunk takes,
    /// or 0 when the file does not say.
    fn largest_packet_bytes(&self) -> u64 {
        return 0;
    }

    /// Whether this decoder reads the file on the drive itself,
    /// whatever of it is held in memory.
    fn reads_the_file_itself(&self) -> bool {
        return false;
    }

    /// What:
    ///      `fn spec(&self) -> AudioSpec;` a method signature (no body,
    ///  the implementor provides it).
    ///  `&self` borrows the source read-only.
    /// Why:
    ///       Callers query rate/channels/duration without consuming it.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// spec(): AudioSpec;
    /// ```
    fn spec(&self) -> AudioSpec;

    /// What:
    ///      `fn next_chunk(&mut self) -> Result<Vec<f32>, PlayerError>;`.
    ///  `&mut self` = exclusive borrow (decoding advances internal state).
    ///  `Vec<f32>` is an owned,
    ///           growable array of 32-bit floats (sibling:
    ///  `&[f32]` borrowed slice,
    ///  `[f32; N]` fixed array);
    ///  we return owned so the caller can keep it past this call.
    ///  An EMPTY `Vec` is the agreed signal for end-of-stream.
    /// Why:
    ///       Pull the next block of interleaved samples,
    ///  or learn we are done.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// nextChunk(): number[]; // [] means EOF
    /// ```
    fn next_chunk(&mut self) -> Result<Vec<f32>, PlayerError>;

    /// What:
    ///      `fn seek(&mut self, secs: f64) -> Result<(), PlayerError>;`.
    ///  `Result<(), E>` means "succeeds with no value,
    ///  or fails with E";
    ///  `()` is the empty/unit type
    ///           (like `void`).
    /// Why:
    ///       Jump playback to a position in seconds.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// seek(secs: number): void;
    /// ```
    fn seek(
        &mut self,
        secs: f64,
    ) -> Result<(), PlayerError>;
}

/// Test counter of audio file opens,
/// so a start can prove it opened no music file.
#[cfg(test)]
static AUDIO_OPENS: std::sync::atomic::AtomicUsize = std::sync::atomic::AtomicUsize::new(0);

/// Reset the audio-open counter before one measurement.
#[cfg(test)]
pub(crate) fn reset_audio_opens() {
    AUDIO_OPENS.store(0, std::sync::atomic::Ordering::Relaxed);
}

/// Count audio file opens since the last reset.
#[cfg(test)]
pub(crate) fn audio_opens() -> usize {
    return AUDIO_OPENS.load(std::sync::atomic::Ordering::Relaxed);
}

/// What:
///      `pub fn open(path: &Path) -> Result<Box<dyn Source>, PlayerError>`.
///  `Box<dyn Source>` is an owning pointer to a heap value whose concrete type is erased to
///           "something implementing `Source`" (dynamic dispatch).
///  Siblings:
///  `Rc<dyn Source>` / `Arc<dyn Source>` are SHARED pointers;
///  we use `Box` because exactly one owner
///           (the engine) holds the source.
/// Why:
///       Probe the file,
///  find its audio track,
///  and return the right kind of decoder without the caller caring which.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function open(path: string): Source { ... }
/// ```
pub fn open(path: &Path) -> Result<Box<dyn Source>, PlayerError> {
    #[cfg(test)]
    AUDIO_OPENS.fetch_add(1, std::sync::atomic::Ordering::Relaxed);
    // What:     `if let Some(held) = ...` runs only when somebody holds this file in memory.
    // Why:      The estimate and the whole measurement take the bytes that are played, not the drive's.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const held = join(path); if (held) return openFrom(path, new HeldMedia(held.reader()));
    // ```
    if let Some(held) = crate::read_ahead::join(path) {
        // Without a look at the end of the file, which would ask the drive for a piece far from the music.
        return open_from(
            path,
            Box::new(crate::read_ahead::HeldMedia(held.reader())),
            Some(&held),
        );
    }
    // What:     `File::open(path)?`. `File::open` returns `Result<File, io::Error>`; the `?`
    //           operator UNWRAPS the `Ok` value, or RETURNS the error early (converting it
    //           to `PlayerError` via our `From` impl).
    // Why:      Get an OS handle to the audio file, or bail with an i/o error.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const file = await fsOpen(path);
    // ```
    // Nothing is opened from a drive that is being ejected.
    let file = crate::files_on_the_drive::Counted::<File>::open(path)?;
    // A measuring thread's reads wait their turn; any other thread gets the plain file.
    return open_from(path, crate::measure::paced_reads::source(file), None);
}

/// FFprobe reports 1/1000 seconds per tick on tone.mka,
/// tone.webm,
/// tone.mkv,
/// tone-short-2.5.mka and seek.webm.
/// Keep that independent reference for the
/// sample bounds,
/// without asking the reader under test for its own tolerance.
#[cfg(test)]
fn matroska_tick_frames(rate: u32) -> usize {
    return (rate as usize / 1000).max(1);
}

#[cfg(test)]
#[path = "decode_he_aac_tests.rs"]
mod he_aac_tests;
#[cfg(test)]
#[path = "decode_mended_files_tests.rs"]
mod mended_files_tests;
#[cfg(test)]
#[path = "decode_seek_tests.rs"]
mod seek_tests;
#[cfg(test)]
#[path = "decode_tests.rs"]
mod tests;
