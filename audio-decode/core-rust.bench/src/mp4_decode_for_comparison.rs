//! What:
//!     Uses the same MP4 source selection and packet decoders as the players for the candidate arm.
//!     The previous player's MP4 path is kept only as the control,
//!     and the turn-taking comparison alternates this arm with the old path so a slow moment hits both.
//! Why:
//!     An unclaimed file would measure a fallback against itself.
//!     This driver requires the shared reader to claim the MP4 fixture and use its own `Mp4` track
//!     before the speed of first sound and complete playback is compared with the control.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! export function play(bytes: Uint8Array, first: boolean): number[];
//! ```

/// What:
///     `monochromatic_audio_decode::playback` is the shared player's dispatching playback layer.
///     `Access::Complete` tells the reader the whole file is available in memory,
///     `Opened::open` probes the bytes into either a ready track or the unclaimed remainder,
///     and `Track` is the format-agnostic track whose methods this comparison calls.
///     Their siblings are the lower-level MP4 reader and packet decoder,
///     which the shared player hides behind this public API.
/// Why:
///     The candidate arm must call the same entry the music player calls,
///     so the comparison includes the real selection route.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { Access, Opened, Track } from "../../../audio-decode/core-rust/src/playback.ts";
/// ```
use monochromatic_audio_decode::playback::{
    Access,
    Opened,
    Track,
};
/// What:
///     `std::io::Cursor` wraps the borrowed fixture bytes as an in-memory seekable reader.
///     Its sibling `Vec<u8>` would own a copy,
///     while the fixture bytes already live in the test binary.
/// Why:
///     The shared MP4 reader accepts any `Read + Seek` source,
///     and the benchmark keeps storage latency out of the timing.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in: a Cursor is a readable over a Uint8Array.
/// ```
use std::io::Cursor;

/// What:
///     `play` opens one MP4 fixture through the shared playback entry and returns either its first chunk
///     or all interleaved samples through the end.
///     `bytes` borrows the fixture bytes,
///     and `first` selects first-sound against whole-file playback.
///     It refuses a file the shared reader did not claim and asserts that the claimed track is the MP4 variant.
/// Why:
///     First sound and complete playback are separate D203 requirements,
///     and an unclaimed file would let the shared arm fall back to old code and compare the control with itself.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function play(bytes: Uint8Array, first: boolean): number[] {
///   const opened = Opened.open(new Cursor(bytes), Access.Complete);
///   if (opened.kind !== "Ready") throw new Error("MP4 reader did not claim the fixture");
///   const track = opened.track;
///   if (!isMp4(track)) throw new Error("not an MP4 track");
///   const pcm: number[] = [];
///   for (;;) {
///     const chunk = track.nextChunk();
///     if (first) return chunk;
///     if (chunk.length === 0) return pcm;
///     pcm.push(...chunk);
///   }
/// }
/// ```
pub(super) fn play(
    bytes: &[u8],
    first: bool,
) -> Vec<f32> {
    // What:
    //     `let Opened::Ready(mut track) = Opened::open(...).expect("MP4 probe") else { panic!("MP4 reader did not claim the fixture"); };`
    //     opens the bytes and destructures the `Ready` variant of the `Opened` enum into a mutable `track` binding.
    //     The `else` branch panics when the reader returns its other variant, meaning no supported format claimed the file.
    //     `Opened::open` returns a `Result` whose error carries the unconsumed source, and `.expect(...)` extracts the value
    //     or stops the test on a read error.
    //     `Cursor::new(bytes)` wraps the borrowed slice as the input source.
    // Why:
    //     Measuring a fallback against itself would silently pass, so the candidate arm must prove the shared reader claimed this fixture.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const opened = Opened.open(new Cursor(bytes), Access.Complete);
    // if (opened.kind !== "Ready") throw new Error("MP4 reader did not claim the fixture");
    // let track = opened.track;
    // ```
    let Opened::Ready(mut track) =
        Opened::open(Cursor::new(bytes), Access::Complete).expect("MP4 probe")
    else {
        panic!("MP4 reader did not claim the fixture");
    };
    // What:
    //     `matches!(*track, Track::Mp4(_))` tests whether the boxed track is the MP4 variant,
    //     with `*track` dereferencing the `Box<Track>` and `_` accepting any inner MP4 reader;
    //     `assert!` stops the test when it is another format.
    // Why:
    //     The comparison is specifically the MP4 path, and an unexpected container would measure a different reader.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // if (track.kind !== "Mp4") throw new Error("not an MP4 track");
    // ```
    assert!(matches!(*track, Track::Mp4(_)));
    // What:
    //     `Vec::new()` creates an empty growable list of 32-bit floats for whole-file playback.
    //     `Vec<f32>` is Rust's owned growable array; its siblings are the borrowed `&[f32]` slice
    //     and the fixed-size `[f32; N]` array.
    // Why:
    //     Whole playback accumulates every chunk until the reader signals the end,
    //     and those samples must outlive each individual chunk.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const pcm: number[] = [];
    // ```
    let mut pcm = Vec::new();
    // Ask the shared track for chunks until the first-sound or end-of-file condition returns.
    loop {
        // What:
        //     `track.next_chunk().expect("shared MP4 samples")` asks the shared track for its next interleaved
        //     float block; an empty block marks the end, and `.expect` stops the test on a decode error.
        // Why:
        //     The player consumes a track through `next_chunk`, so timing this call times the same playback route.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const chunk = track.nextChunk();
        // ```
        let chunk = track.next_chunk().expect("shared MP4 samples");
        // For first sound, return this first block immediately.
        if first {
            return chunk;
        }
        // For whole playback, an empty block means the track ended; return everything collected so far.
        if chunk.is_empty() {
            return pcm;
        }
        // Append this block's samples to the owned whole-file output and read the next block.
        pcm.extend(chunk);
    }
}
