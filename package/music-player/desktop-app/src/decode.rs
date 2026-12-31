//! Audio decoding through the shared in-process Rust library.
//! The desktop owns cancellable reads and output scheduling.
//! File formats,
//! packet history and sample timing live in `monochromatic_audio_decode`.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! export function open(path: string): Source;
//! export type { AudioSpec } from "../../../music-player/truepeak-core/src/source.ts";
//! ```

/// What:
///     `decode_ffmpeg` is the desktop test module that runs the installed FFmpeg process
///     as an independent reference decoder.
///     `decode_ffmpeg_lookup` finds that installed executable,
///     and both are compiled only under `#[cfg(test)]`.
///     Their sibling is the shared Rust decoder below,
///     which is the production path.
/// Why:
///     Tests compare the shared decoder's samples against an external process on the same fixtures,
///     and those test-only adapters stay out of the shipped binary.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // import "./decode_ffmpeg.ts"; // tests only
/// // import "./decode_ffmpeg_lookup.ts"; // tests only
/// ```
#[cfg(test)]
#[path = "decode_ffmpeg.rs"]
mod ffmpeg;

/// What:
///     `decode_ffmpeg_lookup` is the test helper module that locates the installed FFmpeg executable.
/// Why:
///     The FFmpeg reference tests need one place to find the program on the test machine.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // import "./decode_ffmpeg_lookup.ts"; // tests only
/// ```
#[cfg(test)]
#[path = "decode_ffmpeg_lookup.rs"]
mod lookup;

/// What:
///     `decode_heard` is the desktop module that tracks which pieces came from bytes already heard,
///     and reports readiness and largest-packet margins for a held source.
///     Its sibling is `decode_open_from`,
///     which connects a caller-owned source to the shared reader.
/// Why:
///     A held file answers reads from memory ahead of the drive,
///     and this adapter remembers that a source has already started reading those bytes.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import "./decode_heard.ts";
/// ```
#[path = "decode_heard.rs"]
mod heard;
/// What:
///     `decode_open_from` is the module that applies the access policy and opens one source through the shared reader.
///     Its sibling `decode_heard` wraps the opened source to track heard bytes.
/// Why:
///     Both `open` and the FFmpeg comparison need the same access selection and picture-room bookkeeping.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import * as openFrom from "./decode_open_from.ts";
/// ```
#[path = "decode_open_from.rs"]
mod open_from;

/// What:
///     `crate::error::PlayerError` is the desktop player's one error type across decoding and playback.
///     Its siblings are the shared library's `io::Error`,
///     which this file converts,
///     and `anyhow::Error`,
///     which the application uses for startup errors but not for playback.
/// Why:
///     Every method of `Source` returns `Result<_, PlayerError>`,
///     and the UI needs to tell a lost file from an unsupported format.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { PlayerError } from "./error.ts";
/// ```
use crate::error::PlayerError;
/// What:
///     `heard::open_heard` is the test and internal entry that opens a source with heard-byte tracking.
///     It returns the player's `Source` trait object and is compiled only under `#[cfg(test)]`.
/// Why:
///     Tests open a source through the heard-byte wrapper and then inspect or play it through the same trait.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export { openHeard } from "./decode_heard.ts";
/// ```
#[cfg(test)]
pub(crate) use heard::open_heard;
/// What:
///     `heard::open_heard_interruptible` is the production entry whose held reads can be interrupted by a newer command.
///     It returns the player's `Source` trait object.
/// Why:
///     The engine opens tracks through this re-export,
///     and keeping the heard-byte wrapper in its own module leaves this file as the trait and entry point.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export { openHeardInterruptible } from "./decode_heard.ts";
/// ```
pub(crate) use heard::open_heard_interruptible;
/// What:
///     `monochromatic_file_read_ahead::Readiness` is the enum that says whether the bytes a decoder wants next
///     are in memory (`Ready`),
///     still coming (`Waiting`),
///     or known to fail (`Failing`).
///     Its sibling is a plain `bool`,
///     which could not distinguish "wait" from "this read has failed".
/// Why:
///     The controller asks a source for its readiness before calling `next_chunk`,
///     and it treats a wait differently from a failed read.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { Readiness } from "../../../file-read-ahead/core-rust/src/lib.ts";
/// ```
use monochromatic_file_read_ahead::Readiness;
/// What:
///     `open_from::limit_picture_room_of_held` is re-exported so the read-ahead layer can adjust a held file's room
///     from its header.
///     Its sibling `open_from` is the private function that opens one source through the shared reader.
/// Why:
///     The controller starts the next track's picture probe through this crate-level name,
///     and the open helper itself stays private to this module's functions.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export { limitPictureRoomOfHeld } from "./decode_open_from.ts";
/// ```
pub(crate) use open_from::limit_picture_room_of_held;
/// What:
///     `open_from::open_from` is the private function that selects access and calls the shared reader.
/// Why:
///     `open` below calls it once for a held file and once for a plain file,
///     so the access decision lives beside its held-file bookkeeping.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { openFrom } from "./decode_open_from.ts";
/// ```
use open_from::open_from;
/// What:
///     `std::fs::File` is an owned operating-system file handle opened from a path;
///     `std::path::Path` is a borrowed filesystem path.
///     Their siblings are a bare `RawFd` descriptor,
///     which carries no ownership,
///     and a `String` path,
///     which would allocate instead of borrowing the caller's path.
/// Why:
///     `open` receives the caller's `Path`,
///     opens an owned `File`,
///     and hands that handle to the shared decoder or read-ahead source.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { openSync } from "node:fs";
/// import type { PathLike } from "node:fs";
/// ```
use std::{
    fs::File,
    path::Path,
};

/// What:
///     `truepeak_core::AudioSpec` is the output format record with `rate`,
///     `channels` and `duration_secs`.
///     `pub use` re-exports another crate's public type so callers keep writing `crate::decode::AudioSpec`;
///     its siblings are a new local copy of the fields,
///     which would drift from the meter's definition,
///     and importing `truepeak_core::AudioSpec` directly at each caller.
/// Why:
///     The decoder trait and the true-peak meter must describe the same output format with one type,
///     and the shared crate already owns the same three fields (`package/music-player/truepeak-core/src/source.rs`).
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export type { AudioSpec } from "../../../music-player/truepeak-core/src/source.ts";
/// ```
pub use truepeak_core::AudioSpec;

/// What:
///     `Source` is the trait the desktop engine uses to pull decoded audio from one open track.
///     `Send` lets a value move from the opening thread to the playback worker thread.
///     The methods beside `spec`,
///     `next_chunk` and `seek` are optional capabilities a source may report;
///     their default implementations return the conservative answer.
///     Its sibling is the shared library's `Track`,
///     whose methods this trait adapts to `PlayerError`;
///     the extra default methods let the desktop controller plan reads and sequential analysis.
/// Why:
///     The engine holds one boxed `Source` and calls these methods without knowing the format,
///     and the extra reports let it choose a sequential peak scan or a bounded read margin.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// interface Source {
///   prefersSequentialAnalysis(): boolean;
///   readiness(): Readiness;
///   largestPacketBytes(): number;
///   readsTheFileItself(): boolean;
///   spec(): AudioSpec;
///   nextChunk(): Float32Array; // empty means EOF
///   seek(seconds: number): void;
/// }
/// ```
pub trait Source: Send {
    /// What:
    ///     `prefers_sequential_analysis` answers whether the background peak scan should read once from start to end
    ///     rather than seeking around the track.
    ///     The default `return false` means seeking is cheap.
    /// Why:
    ///     A stream decoder that restarts from the beginning on every seek would make a seek-driven peak scan
    ///     repeat the whole decode,
    ///     so such a source asks for one sequential pass.
    ///     Interactive seeks during playback are not disabled by this answer.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// prefersSequentialAnalysis(): boolean { return false; }
    /// ```
    fn prefers_sequential_analysis(&self) -> bool {
        // Default sources allow the peak scan to seek freely.
        return false;
    }

    /// What:
    ///     `readiness` reports whether the next bytes this source wants are already held,
    ///     still coming from the drive,
    ///     or known to fail.
    ///     The default `Readiness::Ready` means the source reads its own file directly and this layer cannot see ahead.
    /// Why:
    ///     The controller checks readiness before decoding so waiting bytes do not block the window's thread,
    ///     while a source that is not wrapped by read-ahead has nothing to wait for.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// readiness(): Readiness { return Readiness.Ready; }
    /// ```
    fn readiness(&self) -> Readiness {
        // A source with no held-byte awareness is always safe to read now.
        return Readiness::Ready;
    }

    /// What:
    ///     `largest_packet_bytes` reports the largest compressed packet the source may read in one block,
    ///     or zero when the format does not declare one.
    ///     Its sibling is the sample count returned by `spec`,
    ///     which is output size rather than compressed input size.
    /// Why:
    ///     The read-ahead margin must cover one whole packet so a decode never waits mid-packet for the drive,
    ///     and zero tells the caller the container gave no bound.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// largestPacketBytes(): number { return 0; }
    /// ```
    fn largest_packet_bytes(&self) -> u64 {
        // The default format gives no packet-size bound.
        return 0;
    }

    /// What:
    ///     `reads_the_file_itself` answers whether this source opens or reads the drive directly,
    ///     whatever part of the file is also held in memory.
    ///     The default `false` means it reads through the held-reader layer.
    /// Why:
    ///     A drive being ejected must stop a source that still reads the file itself,
    ///     while a source reading only held bytes can continue.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// readsTheFileItself(): boolean { return false; }
    /// ```
    fn reads_the_file_itself(&self) -> bool {
        // A source that does not override this reads through the held layer.
        return false;
    }

    /// What:
    ///     `spec` reports the output sample rate,
    ///     channel count and known duration without advancing the decoder.
    ///     `&self` borrows the source read-only.
    /// Why:
    ///     The output stream,
    ///     the meter and the UI all query the format before consuming the track.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// spec(): AudioSpec;
    /// ```
    fn spec(&self) -> AudioSpec;

    /// What:
    ///     `next_chunk` returns the next interleaved block of `f32` samples,
    ///     an empty `Vec` at the end of the stream,
    ///     or a `PlayerError` when the read or decode fails.
    ///     `&mut self` borrows the source for advancing its decoder position.
    ///     `Vec<f32>` owns the block so the caller can keep it past this call;
    ///     its sibling `&[f32]` would borrow the decoder's buffer and forbid the next read while it is used.
    /// Why:
    ///     The engine pulls blocks until the empty end marker,
    ///     and the peak meter feeds on the same blocks.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// nextChunk(): number[]; // [] means EOF
    /// ```
    fn next_chunk(&mut self) -> Result<Vec<f32>, PlayerError>;

    /// What:
    ///     `seek` moves playback to `secs` seconds from the first audible frame.
    ///     `&mut self` changes the decoder's position,
    ///     and `Result<(), PlayerError>` is success with the unit value `()` or a `PlayerError`.
    /// Why:
    ///     The person can jump within a track,
    ///     and seeking a held file must not reset its read-ahead policy.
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

/// What:
///     `AUDIO_OPENS` is a test-only counter of audio file opens,
///     living in an atomic integer so tests can reset and read it without a lock.
///     `std::sync::atomic::AtomicUsize` is an unsigned integer safe to share between threads;
///     its siblings `usize` and `AtomicU64` are a plain non-shared integer and a wider atomic.
/// Why:
///     A start or cache test proves that opening a folder opened no music file,
///     and the count must be visible across the test's threads.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// let audioOpens = 0; // tests only
/// ```
#[cfg(test)]
static AUDIO_OPENS: std::sync::atomic::AtomicUsize = std::sync::atomic::AtomicUsize::new(0);

/// What:
///     `reset_audio_opens` stores zero into the test-only open counter.
///     `Ordering::Relaxed` allows only atomicity,
///     with no ordering against other memory;
///     its siblings `Acquire` and `Release` are needed when an atomic also publishes other data.
/// Why:
///     Each test measures opens since its own reset,
///     and the counter carries no other state that would need ordering.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// audioOpens = 0;
/// ```
#[cfg(test)]
pub(crate) fn reset_audio_opens() {
    AUDIO_OPENS.store(0, std::sync::atomic::Ordering::Relaxed);
}

/// What:
///     `audio_opens` returns the number of test-observed audio opens since the last reset.
///     `AUDIO_OPENS.load(Ordering::Relaxed)` reads the atomic counter with the same relaxed memory order.
/// Why:
///     Tests compare this count with zero to prove a cache hit or restored state opened no music file.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function audioOpens(): number { return audioOpensCount; }
/// ```
#[cfg(test)]
pub(crate) fn audio_opens() -> usize {
    // Read the shared open counter for a test assertion.
    return AUDIO_OPENS.load(std::sync::atomic::Ordering::Relaxed);
}

/// What:
///     `open(path)` probes the audio file at `path`,
///     finds its playable track,
///     and returns a boxed `Source` the engine can read and seek.
///     It first checks for a held copy of that path,
///     and otherwise opens a counted file and wraps it with the measuring-read pacing source.
///     `Box<dyn Source>` is an owning heap pointer whose concrete source type is erased to "something implementing `Source`";
///     its siblings `Rc<dyn Source>` and `Arc<dyn Source>` are shared owners,
///     while only the engine holds this source.
///     `Result<Box<dyn Source>, PlayerError>` is either that source or a `PlayerError`.
/// Why:
///     The engine needs one uniform decoder choice without knowing which container or codec the file holds.
///     When bytes are already held the estimate and playback should use those bytes rather than the drive,
///     and a measuring thread's reads should wait their turn.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function open(path: string): Source {
///   const held = join(path);
///   if (held) return openFrom(path, new HeldMedia(held.reader()), held);
///   const file = Counted.open(path);
///   return openFrom(path, pacedSource(file), undefined);
/// }
/// ```
pub fn open(path: &Path) -> Result<Box<dyn Source>, PlayerError> {
    // What:
    //     `AUDIO_OPENS.fetch_add(1, Ordering::Relaxed)` adds one to the test-only counter
    //     as an atomic read-modify-write, and is compiled only under `#[cfg(test)]`.
    // Why:
    //     Tests count every call into the production open entry to check cache-hit and restore behavior.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // audioOpens += 1; // tests only
    // ```
    #[cfg(test)]
    AUDIO_OPENS.fetch_add(1, std::sync::atomic::Ordering::Relaxed);
    // What:
    //     `if let Some(held) = crate::read_ahead::join(path)` asks the read-ahead registry
    //     whether this path currently has a fresh held copy, borrowing `path` read-only.
    //     On a match, `held` owns a clone of the held file,
    //     which is passed to `open_from` together with a `HeldMedia` reader over its bytes.
    // Why:
    //     A playing track or the next track may already be in memory,
    //     so opening it again must reuse those bytes instead of reading the drive.
    //     The comment in the original code notes that this path does not ask the drive for the file's end.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const held = join(path);
    // if (held) return openFrom(path, new HeldMedia(held.reader()), held);
    // ```
    if let Some(held) = crate::read_ahead::join(path) {
        // What:
        //     `Box::new(crate::read_ahead::HeldMedia(held.reader()))` builds a boxed held-byte source;
        //     `held.reader()` gives a reader positioned at the start of the held bytes.
        //     `Some(&held)` lends the held file to `open_from` so it can set the picture room without consuming it.
        // Why:
        //     The shared decoder reads through `HeldMedia` and never touches the drive for bytes already held.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // return openFrom(path, new HeldMedia(held.reader()), held);
        // ```
        return open_from(
            path,
            Box::new(crate::read_ahead::HeldMedia(held.reader())),
            Some(&held),
        );
    }
    // What:
    //     `crate::files_on_the_drive::Counted::<File>::open(path)?` opens the file
    //     while registering it as an open file on the drive, and `?` returns an open error as `PlayerError`.
    //     `Counted` refuses the open if the drive is being ejected and counts the handle while it lives.
    // Why:
    //     An eject must not race a new open,
    //     and the controller uses the open count to tell when the drive can be released.
    //     The comment in the original says nothing is opened from a drive that is being ejected.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const file = Counted.open(path);
    // ```
    let file = crate::files_on_the_drive::Counted::<File>::open(path)?;
    // What:
    //     `crate::measure::paced_reads::source(file)` wraps the counted file so a measuring thread's reads
    //     wait their turn; playback threads get the plain file.
    //     `open_from(path, ..., None)` receives the source with no held copy.
    // Why:
    //     Measuring scans must not compete with the track being heard on the drive,
    //     and this wrapper decides whether the current thread needs pacing.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return openFrom(path, pacedSource(file), undefined);
    // ```
    return open_from(path, crate::measure::paced_reads::source(file), None);
}

/// What:
///     `matroska_tick_frames` converts a Matroska timestamp tick to frames for the desktop tests.
///     `rate as usize` widens the sample rate to the machine's unsigned integer for division,
///     `/ 1000` is one millisecond at that rate,
///     and `.max(1)` keeps a very low rate at one frame per tick.
///     `ffprobe` reports 1/1000 seconds per tick on `tone.mka`,
///     `tone.webm`,
///     `tone.mkv`,
///     `tone-short-2.5.mka` and `seek.webm`,
///     and this helper keeps that independent reference for sample bounds.
/// Why:
///     The tests check seek sample bounds without asking the reader under test for its own tolerance,
///     so the tick-to-frame conversion must come from the independent reference's known tick length.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function matroskaTickFrames(rate: number): number {
///   return Math.max(1, Math.trunc(rate / 1000));
/// }
/// ```
#[cfg(test)]
fn matroska_tick_frames(rate: u32) -> usize {
    // What:
    //     `rate as usize` casts the `u32` sample rate to the pointer-sized `usize` used by slice and frame counts;
    //     `usize::max` then keeps the quotient at least one.
    // Why:
    //     A rate below one thousand still advances at least one frame per millisecond tick,
    //     matching the test reference's rounded tolerance.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return Math.max(1, Math.trunc(rate / 1000));
    // ```
    return (rate as usize / 1000).max(1);
}

/// What:
///     `decode_he_aac_tests` is the sidecar module of HE-AAC decoding tests for this file.
///     It is compiled only under `#[cfg(test)]` and found through `#[path]` beside this file.
/// Why:
///     The package rule keeps unit tests out of shipped modules,
///     while these tests still exercise the private opening state and shared decoder.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // import "./decode_he_aac_tests.ts"; // tests only
/// ```
#[cfg(test)]
#[path = "decode_he_aac_tests.rs"]
mod he_aac_tests;
/// What:
///     `decode_mended_files_tests` is the sidecar module that checks decoder handling of mended fixtures.
/// Why:
///     The mended-file cases need the same private opening functions and stay out of shipped builds.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // import "./decode_mended_files_tests.ts"; // tests only
/// ```
#[cfg(test)]
#[path = "decode_mended_files_tests.rs"]
mod mended_files_tests;
/// What:
///     `decode_seek_tests` is the sidecar module that checks seeking through a source.
/// Why:
///     Seeking needs the decoder's internal state and stays out of shipped builds.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // import "./decode_seek_tests.ts"; // tests only
/// ```
#[cfg(test)]
#[path = "decode_seek_tests.rs"]
mod seek_tests;
/// What:
///     `decode_tests` is the sidecar module of general opening tests for this file.
/// Why:
///     Opening and format-selection tests need the private entry points and stay out of shipped builds.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // import "./decode_tests.ts"; // tests only
/// ```
#[cfg(test)]
#[path = "decode_tests.rs"]
mod tests;
