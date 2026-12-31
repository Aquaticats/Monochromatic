//! Compare the header work before setting a held file's moving-picture read-ahead budget.
//! Keep all Symphonia types inside the previous-player control.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // Compare the previous and current header probes that decide a held file's picture room.
//! ```

/// What:
///     `crate::compare_playback_cost::compare_turns` is the shared turn-rotating timing judge
///     that extends overlapping samples and records medians slower than either control.
/// Why:
///     The header probe must be compared with the old player under the same D203 measurement rule.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { compareTurns } from "./compare_playback_cost.ts";
/// ```
use crate::compare_playback_cost::compare_turns;
/// What:
///     `monochromatic_audio_decode` is the shared in-process audio library.
///     `matroska::moving_picture_duration` reads only a Matroska/WebM header for duration and moving video,
///     and `mp4::moving_picture_duration` does the same for MP4/QuickTime.
///     Their siblings are the full playback readers,
///     which would decode audio and read sample data.
/// Why:
///     The candidate arm must call the exact header functions the background picture probe uses.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { matroska, mp4 } from "../../../audio-decode/core-rust/src/lib.ts";
/// ```
use monochromatic_audio_decode::{
    matroska,
    mp4,
};
/// What:
///     `TakeATurn` is the trait the shared timing helper calls to run one arm of one turn.
///     Its `take_a_turn` returns that turn's durations.
/// Why:
///     Implementing it lets `compare_turns` alternate this header probe batch between candidate and old control.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import type { TakeATurn } from "../../../speed-comparison-in-turns/core-rust/src/taking_turns.ts";
/// ```
use monochromatic_speed_comparison_in_turns::taking_turns::TakeATurn;
/// What:
///     `std` is Rust's standard library.
///     `hint::black_box` blocks optimization of the timed probe result.
///     `io::Cursor` wraps the fixture bytes as an in-memory seekable reader;
///     `Read` and `Seek` are the traits that provide `read_exact` and `rewind` on the cursor.
///     `Duration` and `Instant` are the monotonic timing types.
///     Their siblings are an owned `Vec<u8>` copy and `SystemTime`,
///     which can move with the wall clock.
/// Why:
///     All fixtures are embedded byte slices read through cursors,
///     and each probe turn is timed with a monotonic clock.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { performance } from "node:perf_hooks";
/// // Built in: a Cursor is a readable over a Uint8Array, and `blackBox` is a benchmark fence.
/// ```
use std::{
    hint::black_box,
    io::{
        Cursor,
        Read,
        Seek,
    },
    time::{
        Duration,
        Instant,
    },
};
/// What:
///     `symphonia` is the pinned previous-player library.
///     `CodecParameters` is its enum of codec parameter records,
///     with a `Video` variant used here.
///     `VideoCodecId` is its video codec identifier type and `CODEC_ID_MJPEG` is its built-in MJPEG identifier;
///     `FourCc` builds other video identifiers from four bytes;
///     `TrackType::Audio` selects an audio track,
///     `Hint` carries an empty probe hint,
///     and `MediaSourceStream` wraps an in-memory source for the old probe.
///     Their siblings are the shared MP4 and Matroska header probes,
///     used by the candidate arm.
/// Why:
///     The control must ask the old Symphonia probe how it classified video tracks and what duration it converted,
///     including its still-image codec exclusion list.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in: no Node equivalent; this control runs the Rust crate the previous player used.
/// ```
use symphonia::core::{
    codecs::{
        CodecParameters,
        video::{
            VideoCodecId,
            well_known::CODEC_ID_MJPEG,
        },
    },
    common::FourCc,
    formats::{
        TrackType,
        probe::Hint,
    },
    io::MediaSourceStream,
};

/// What:
///     `previous` runs the old truepeak-core `limit_picture_room_of_held` policy through the previous player's
///     duration and video-track check,
///     returning the optional moving-picture duration in seconds.
///     `data: &[u8]` borrows one fixture's bytes.
///     It probes the bytes with Symphonia,
///     finds an audio track (returning `None` without one),
///     checks every track for a moving video codec while excluding still-image codecs,
///     and then returns `None` for no moving video or the audio track's duration from frames/rate
///     or from the container's media info duration and time base.
///     The still-image exclusion list is `CODEC_ID_MJPEG`,
///     `png `,
///     `jpeg`,
///     `jpe `,
///     `webp` and `gif `.
/// Why:
///     This is the control arm for the header probe work;
///     a still cover must not shrink the read-ahead room,
///     while a moving video with a positive duration must.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function previous(data: Uint8Array): number | undefined {
///   const reader = probe(new Hint(), new MediaSourceStream(new Cursor(data)));
///   const audio = reader.firstTrackKnownCodec(TrackType.Audio);
///   if (!audio) return undefined;
///   const video = reader.tracks().some((track) => { ... moving video ... });
///   if (!video) return undefined;
///   const rate = audio.codecParams?.audio()?.sampleRate;
///   if (audio.numFrames !== undefined && rate) return audio.numFrames / rate;
///   const info = reader.mediaInfo();
///   return info.duration === undefined ? undefined : info.timeBase.calcDuration(info.duration).seconds;
/// }
/// ```
fn previous(data: &[u8]) -> Option<f64> {
    // What:
    //     `MediaSourceStream::new(Box::new(Cursor::new(data)), Default::default())`
    //     wraps the borrowed fixture slice in an in-memory source and then in Symphonia's stream.
    // Why:
    //     The previous probe expects its `MediaSourceStream` over the fixture bytes.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const stream = new MediaSourceStream(new Cursor(data));
    // ```
    let stream = MediaSourceStream::new(Box::new(Cursor::new(data)), Default::default());
    // What:
    //     `symphonia::default::get_probe().probe(&Hint::new(), stream, ...)`
    //     runs the old format probe; `.expect("previous player probe")` fails the test if it refuses the fixture.
    // Why:
    //     The control must use the previous player's probe registry and classifiers.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const reader = probe(new Hint(), stream);
    // ```
    let reader = symphonia::default::get_probe()
        .probe(&Hint::new(), stream, Default::default(), Default::default())
        .expect("previous player probe");
    // What:
    //     `reader.first_track_known_codec(TrackType::Audio)?` selects the first audio track,
    //     using the `?` operator on `Option` to return `None` from `previous` when there is none.
    // Why:
    //     The old policy reports a duration only for a file with an audio track to play.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const audio = reader.firstTrackKnownCodec(TrackType.Audio);
    // if (!audio) return undefined;
    // ```
    let audio = reader.first_track_known_codec(TrackType::Audio)?;
    // What:
    //     `reader.tracks().iter().any(|track| { ... })` loops over every track and returns true on the first moving video.
    //     Inside the closure, `let Some(CodecParameters::Video(params)) = &track.codec_params else { return false; }`
    //     extracts video parameters or skips non-video tracks.
    //     `still` is an array of still-image codec identifiers,
    //     built from `CODEC_ID_MJPEG` and `VideoCodecId::new(FourCc::new(*b"...")))` for the four-byte names;
    //     `!still.contains(&params.codec)` treats a codec not in that list as moving video.
    // Why:
    //     A still cover image is encoded as a video track too,
    //     so only a moving video codec may trigger the smaller picture room, matching the old policy.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const video = reader.tracks().some((track) => {
    //   if (track.codecParams?.kind !== "Video") return false;
    //   const still = [CODEC_ID_MJPEG, "png ", "jpeg", "jpe ", "webp", "gif "];
    //   return !still.includes(track.codecParams.codec);
    // });
    // ```
    let video = reader.tracks().iter().any(|track| {
        // Match only video tracks; other track kinds cannot be a moving picture.
        let Some(CodecParameters::Video(params)) = &track.codec_params else {
            return false;
        };
        // List the still-image codecs the old player excluded from moving-picture policy.
        let still = [
            CODEC_ID_MJPEG,
            VideoCodecId::new(FourCc::new(*b"png ")),
            VideoCodecId::new(FourCc::new(*b"jpeg")),
            VideoCodecId::new(FourCc::new(*b"jpe ")),
            VideoCodecId::new(FourCc::new(*b"webp")),
            VideoCodecId::new(FourCc::new(*b"gif ")),
        ];
        // A video codec outside the still list counts as a moving picture.
        return !still.contains(&params.codec);
    });
    // What:
    //     `if !video { return None; }` returns the absent duration for an audio-only file or still cover.
    // Why:
    //     Without moving video the old policy keeps the full read-ahead room and reports no picture duration.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // if (!video) return undefined;
    // ```
    if !video {
        return None;
    }
    // What:
    //     `let rate = audio.codec_params.as_ref()?.audio()?.sample_rate;`
    //     borrows the audio parameters and extracts the optional sample rate using `?` on both optional steps.
    // Why:
    //     Duration from a frame count needs the track's sample rate, and an absent rate skips that route.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const rate = audio.codecParams?.audio()?.sampleRate;
    // ```
    let rate = audio.codec_params.as_ref()?.audio()?.sample_rate;
    // What:
    //     `if let (Some(frames), Some(hz)) = (audio.num_frames, rate) && hz != 0`
    //     enters when both a frame count and a non-zero rate are present;
    //     `frames as f64 / f64::from(hz)` returns the duration in seconds.
    // Why:
    //     The old policy prefers converting the audio track's declared frame count to seconds at its rate.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // if (audio.numFrames !== undefined && rate !== undefined && rate !== 0) {
    //   return audio.numFrames / rate;
    // }
    // ```
    if let (Some(frames), Some(hz)) = (audio.num_frames, rate)
        && hz != 0
    {
        return Some(frames as f64 / f64::from(hz));
    }
    // What:
    //     `let info = reader.media_info()` reads the container media info;
    //     `let time = info.time_base?.calc_duration(info.duration?)?` uses `?` on each optional field,
    //     multiplies the optional duration ticks by the optional time base to get a `Time`,
    //     and converts it to seconds with `time.as_nanos() as f64 / 1_000_000_000.0`.
    // Why:
    //     When the audio track has no frame count, the old player fell back to the container's duration and time base.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const info = reader.mediaInfo();
    // const time = info.timeBase.calcDuration(info.duration);
    // return Number(time.nanos) / 1_000_000_000;
    // ```
    let info = reader.media_info();
    let time = info.time_base?.calc_duration(info.duration?)?;
    return Some(time.as_nanos() as f64 / 1_000_000_000.0);
}

/// What:
///     `current` runs the shared player's background header probe on `data` and returns its optional picture duration.
///     `data: &[u8]` borrows one fixture's bytes.
///     It creates an in-memory `Cursor`,
///     reads an eight-byte signature into `signature`,
///     and if bytes 4..8 equal `b"ftyp"` calls `mp4::moving_picture_duration(&mut cursor)` on the same cursor.
///     Otherwise it rewinds the cursor and calls `matroska::moving_picture_duration(&mut cursor)`.
///     This includes the initial signature read the background probe performs on both platforms.
/// Why:
///     The candidate arm must match the real preliminary signature read and MP4/Matroska dispatch,
///     not call the two header functions without that common work.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function current(data: Uint8Array): number | undefined {
///   const cursor = new Cursor(data);
///   const signature = readExact(cursor, 8);
///   if (ascii(signature.slice(4)) === "ftyp") return mp4.movingPictureDuration(cursor);
///   cursor.rewind();
///   return matroska.movingPictureDuration(cursor);
/// }
/// ```
fn current(data: &[u8]) -> Option<f64> {
    // What:
    //     `let mut cursor = Cursor::new(data)` wraps the fixture slice in a mutable in-memory cursor.
    // Why:
    //     Both header probes read and seek through that cursor.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const cursor = new Cursor(data);
    // ```
    let mut cursor = Cursor::new(data);
    // What:
    //     `let mut signature = [0; 8]` allocates the eight-byte signature buffer,
    //     and `cursor.read_exact(&mut signature).expect("header")` fills it or fails the test.
    // Why:
    //     The real background probe reads these eight bytes before dispatching by container type.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const signature = readExact(cursor, 8);
    // ```
    let mut signature = [0; 8];
    cursor.read_exact(&mut signature).expect("header");
    // What:
    //     `if &signature[4..] == b"ftyp"` checks the second four-byte word for the MP4 file-type box;
    //     when true, `return mp4::moving_picture_duration(&mut cursor).expect("MP4 header")` runs the MP4 probe
    //     and fails the test if it errors.
    // Why:
    //     MP4 header parsing reads boxes by absolute offsets and does not need the signature read rewound.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // if (ascii(signature.slice(4)) === "ftyp") return mp4.movingPictureDuration(cursor);
    // ```
    if &signature[4..] == b"ftyp" {
        return mp4::moving_picture_duration(&mut cursor).expect("MP4 header");
    }
    // What:
    //     `cursor.rewind().expect("rewind")` returns the cursor to byte zero,
    //     and `return matroska::moving_picture_duration(&mut cursor).expect("Matroska header")`
    //     runs the Matroska probe and fails the test if it errors.
    // Why:
    //     The Matroska probe starts at byte zero, so the eight signature bytes must be rewound before handing it over.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // cursor.rewind();
    // return matroska.movingPictureDuration(cursor);
    // ```
    cursor.rewind().expect("rewind");
    return matroska::moving_picture_duration(&mut cursor).expect("Matroska header");
}

/// What:
///     `Probe<'a>` wraps one fixture's borrowed bytes as the timed header-probe workload.
///     The unnamed `&'a [u8]` field borrows the bytes for the batch's lifetime.
///     Its sibling is a struct with named fields,
///     unnecessary for one field.
/// Why:
///     `TakeATurn` needs a reusable value that runs the header probe on the fixture in every arm.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type Probe = { data: Uint8Array };
/// ```
struct Probe<'a>(
    /// What:
    ///     `&'a [u8]` borrows the fixture bytes;
    ///     its sibling `Vec<u8>` would own a copy.
    /// Why:
    ///     The fixture is already static data and the probe reads it without modification.
    &'a [u8],
);

/// What:
///     The `impl TakeATurn for Probe<'_>` block time a batch of separate opens on identical in-memory bytes,
///     as the startup gates do.
/// Why:
///     The old and new probes must run on the same fixture with the same open count and batch size.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Probe implements TakeATurn.
/// ```
impl TakeATurn for Probe<'_> {
    /// What:
    ///     `take_a_turn` selects `current` when `arm == 1` and `previous` otherwise,
    ///     starts `Instant::now()`,
    ///     loops 128 times calling `black_box(inspect(black_box(self.0)))`,
    ///     and returns `vec![start.elapsed()]`.
    /// Why:
    ///     128 separate opens amortize timer overhead while keeping each probe independent,
    ///     and `black_box` hides the fixture and result from the optimizer.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// takeATurn(arm: number): Duration[] {
    ///   const inspect = arm === 1 ? current : previous;
    ///   const start = performance.now();
    ///   for (let i = 0; i < 128; i++) blackBox(inspect(blackBox(this.data)));
    ///   return [performance.now() - start];
    /// }
    /// ```
    fn take_a_turn(
        &mut self,
        arm: usize,
    ) -> Vec<Duration> {
        // What:
        //     `let inspect = if arm == 1 { current } else { previous };`
        //     chooses a function item of one shared signature for the arm,
        //     with `current` as the candidate and `previous` as the control.
        // Why:
        //     Picking the function once outside the loop avoids a branch on every repetition.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const inspect = arm === 1 ? current : previous;
        // ```
        let inspect = if arm == 1 { current } else { previous };
        // Record the monotonic start of this turn.
        let start = Instant::now();
        // What:
        //     `for _ in 0..128` repeats the header probe 128 times;
        //     `inspect(black_box(self.0))` runs the chosen probe on the opaque fixture bytes,
        //     and the outer `black_box` keeps its result from being removed.
        // Why:
        //     Each repetition is a separate open of identical bytes, matching the startup gate measurement.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // for (let i = 0; i < 128; i++) blackBox(inspect(blackBox(this.data)));
        // ```
        for _ in 0..128 {
            black_box(inspect(black_box(self.0)));
        }
        // Return the elapsed turn time as the one phase duration.
        return vec![start.elapsed()];
    }
}

/// What:
///     `#[cfg(test)] #[path = "previous_picture_tests.rs"] mod tests;`
///     declares the sidecar module holding the picture-probe correctness and speed test.
/// Why:
///     Tests stay in sidecars by package rule and can still call the private `previous`,
///     `current` and `Probe`.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // import "./previous_picture_tests.ts"; // tests only
/// ```
#[cfg(test)]
#[path = "previous_picture_tests.rs"]
mod tests;
