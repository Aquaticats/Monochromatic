//! Moving a demuxer for a seek:
//! the frame number of the place,
//! the move to just before it,
//! and the new reader an MP4 file needs after its end.

/// What:
///     Import the error type of the app.
/// Why:
///     Every function here can fail.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { PlayerError } from "@/error";
/// ```
use crate::error::PlayerError;
/// What:
///     `Seek` is the standard library's interface for moving to a byte position,
///     and `SeekFrom` says from where.
/// Why:
///     The stream of a reader that is opened again starts from its first byte.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in: stream.seek(0)
/// ```
/// What:
///     `Hint` tells the prober what to expect.
/// Why:
///     An empty one is enough:
///     the contents tell the format.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { Hint } from "symphonia/formats/probe";
/// ```
/// What:
///     The demuxer types:
///     its options,
///     its interface,
///     how exactly to seek and where to.
/// Why:
///     These are what a seek and a reopen call.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { FormatOptions, FormatReader, SeekMode, SeekTo } from "symphonia/formats";
/// ```
use symphonia::core::formats::{
    FormatReader,
    SeekMode,
    SeekTo,
};
/// Import the packet type for the Matroska seek hand-off.
use symphonia::core::packet::Packet;
/// What:
///     The options for reading tags.
/// Why:
///     Opening a reader asks for them;
///     the defaults do.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { MetadataOptions } from "symphonia/meta";
/// ```
/// What:
///     `Duration` is a span of frames and `Timestamp` a frame number,
///     each a wrapper around a plain number.
/// Why:
///     Seeks are asked for by frame number.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type Duration = number; type Timestamp = number;
/// ```
use symphonia::core::units::{
    Duration,
    TimeBase,
    Timestamp,
};
/// What:
///     Import the step that asks a reader for a frame before the place,
///     and the interface it asks through.
/// Why:
///     Both apps seek alike.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { SeeksByFrame, seekToBeforeThePlace } from "truepeak-core/seek-to-the-place";
/// ```
/// Import the shared Matroska tick conversion helpers.
use truepeak_core::held_container::{
    frames_from_ticks,
    ticks_from_frames,
};
/// Import the shared seek-by-frame helpers.
use truepeak_core::seek_to_the_place::{
    SeeksByFrame,
    seek_to_before_the_place,
};

/// What:
///     `format_of` lends the demuxer out of the `Option` that holds it,
///     or fails when there is none.
///     `as_deref` looks through the `Box` (an owned pointer to the demuxer).
/// Why:
///     There is none only after reopening failed.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function formatOf(format?: FormatReader): FormatReader
/// ```
pub(crate) fn format_of(
    format: &Option<Box<dyn FormatReader>>
) -> Result<&dyn FormatReader, PlayerError> {
    return match format.as_deref() {
        Some(reader) => Ok(reader),
        None => Err(PlayerError::Unsupported(
            "seek: the file is not open".to_string(),
        )),
    };
}

/// Counts readers opened again after the end,
/// for tests.
#[cfg(test)]
static REOPENS: std::sync::atomic::AtomicUsize = std::sync::atomic::AtomicUsize::new(0);

/// Number of readers opened again after the end,
/// for tests.
#[cfg(test)]
pub(crate) fn reopens() -> usize {
    return REOPENS.load(std::sync::atomic::Ordering::Relaxed);
}

/// [`format_of`] for a reader that is moved.
pub(crate) fn format_mut_of(
    format: &mut Option<Box<dyn FormatReader>>
) -> Result<&mut dyn FormatReader, PlayerError> {
    return match format.as_deref_mut() {
        Some(reader) => Ok(reader),
        None => Err(PlayerError::Unsupported(
            "seek: the file is not open".to_string(),
        )),
    };
}

/// What:
///     `place_of` turns seconds from the first sound into the frame number of that place,
///     with the sample rate.
///     The pair `(i64, u32)` is like a two-element array in TS.
///     `origin` is the frame number of the first sound.
/// Why:
///     A seek needs the number before it decides whether the reader has to move.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function placeOf(format: FormatReader, trackId: number, secs: number, origin?: number): [number, number]
/// ```
pub(crate) fn place_of(
    format: &dyn FormatReader,
    track_id: u32,
    secs: f64,
    origin: Option<i64>,
) -> Result<(i64, u32), PlayerError> {
    // The sample rate of the track turns seconds into frames. `let mut` because the loop fills it in.
    let mut rate: Option<u32> = None;
    for track in format.tracks() {
        // `if let Some(params) = ...` runs only for a track that has codec parameters.
        if track.id == track_id
            && let Some(params) = &track.codec_params
            && let Some(audio) = params.audio()
        {
            rate = audio.sample_rate;
        }
    }
    let Some(known) = rate else {
        return Err(PlayerError::Unsupported(
            "seek: unknown sample rate".to_string(),
        ));
    };
    // A negative number, or one that is not a number, means the start.
    let secs_clamped = if secs > 0.0 { secs } else { 0.0 };
    // `as i64` turns the rounded frame count into the signed type of frame numbers.
    let frames = (secs_clamped * f64::from(known)).round() as i64;
    return Ok((origin.unwrap_or(0).saturating_add(frames), known));
}

/// What:
///     `struct ByFrame` pairs the demuxer with the track to seek in.
///     `<'reader>` (a lifetime) says the loan of the demuxer must outlive the record.
/// Why:
///     The shared step moves a reader through one method,
///     and this gives the demuxer that method.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type ByFrame = { format: FormatReader; trackId: number };
/// ```
struct ByFrame<'reader> {
    /// The demuxer,
    /// lent changeably.
    format: &'reader mut dyn FormatReader,
    /// The track that is played.
    track_id: u32,
    /// The track's sample rate.
    rate: u32,
    /// The track's time base.
    time_base: Option<TimeBase>,
}

/// What:
///     `impl SeeksByFrame for ByFrame` gives the record the method the shared step calls.
///     `SeekTo::Timestamp` means "by frame number" (`SeekTo::Time` would count from frame 0,
///     which some streams do not have).
///     The answer is `actual_ts`,
///     the frame really landed on.
/// Why:
///     So the shared step can ask again when the demuxer overshoots.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// seekToFrame(frame) { return this.format.seek("accurate", { ts: frame, trackId: this.trackId }).actualTs; }
/// ```
impl SeeksByFrame for ByFrame<'_> {
    /// The demuxer's own error,
    /// handed on unchanged.
    type Failure = symphonia::core::errors::Error;

    /// Asks the demuxer for the packet at or before `frame` and answers where it landed.
    fn seek_to_frame(
        &mut self,
        frame: i64,
    ) -> Result<i64, Self::Failure> {
        // The trailing `?` hands the demuxer's error on.
        let ticks = ticks_from_frames(self.time_base, self.rate, frame);
        let landed = self.format.seek(
            SeekMode::Accurate,
            SeekTo::Timestamp {
                ts: Timestamp::new(ticks),
                track_id: self.track_id,
            },
        )?;
        return Ok(frames_from_ticks(
            self.time_base,
            self.rate,
            landed.actual_ts.get(),
        ));
    }
}

/// What:
///     `seek_format` moves a demuxer to a little before `place`,
///     a frame number on the reader's time line.
///     `&mut dyn FormatReader` is a changeable loan of any demuxer (sibling `Box<dyn FormatReader>` would take it over).
/// Why:
///     A demuxer lands where a packet begins,
///     before the place.
///     The caller drops the frames before the place,
///     so the first sound is the one at the place.
///     Both decode paths use it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function seekFormat(format: FormatReader, trackId: number, place: number): void
/// ```
pub(crate) fn seek_format(
    format: &mut dyn FormatReader,
    track_id: u32,
    place: i64,
) -> Result<Option<Packet>, PlayerError> {
    let (_, rate) = place_of(format, track_id, 0.0, None)?;
    // Where the track's frame numbers begin, how long it says it is, and its time base.
    let mut start: i64 = 0;
    let mut highest: Option<i64> = None;
    let mut time_base: Option<TimeBase> = None;
    for track in format.tracks() {
        if track.id == track_id {
            time_base = track.time_base;
            // `.get()` takes the plain number out of a `Timestamp`.
            start = frames_from_ticks(time_base, rate, track.start_ts.get());
            // A reader refuses a frame after the end it declares.
            if let Some(total) = track.duration {
                let length = frames_from_ticks(time_base, rate, total.get() as i64);
                highest = Some(start.saturating_add(length));
            } else if let Some(total) = track.num_frames {
                let end = Timestamp::new(start).saturating_add(Duration::new(total));
                highest = Some(end.get());
            }
        }
    }
    if format.format_info().short_name == "matroska" {
        // Symphonia 0.6.1's Matroska cue seek sets the cluster timestamp from a cue time
        // divided by nanoseconds per tick, which is zero for ordinary files, and a retry
        // leaves stale packets in its queue. Read from the start to just before the place,
        // and hand the last packet before it to the decoder.
        let mut previous: Option<Packet> = None;
        loop {
            let Some(packet) = format.next_packet()? else {
                return Ok(previous);
            };
            if packet.track_id != track_id {
                continue;
            }
            let pts_frames = frames_from_ticks(time_base, rate, packet.pts.get());
            if pts_frames >= place {
                return Ok(previous.or(Some(packet)));
            }
            previous = Some(packet);
        }
    }
    // `&mut ByFrame { ... }` lends a freshly built record; `?` hands a refusal on.
    seek_to_before_the_place(
        place,
        rate,
        start,
        highest,
        &mut ByFrame {
            format,
            track_id,
            rate,
            time_base,
        },
    )?;
    return Ok(None);
}

/// Reopens an MP4 or Matroska reader that reached its end.
pub(crate) fn reopen_after_the_end(
    holder: &mut Option<Box<dyn FormatReader>>
) -> Result<(), PlayerError> {
    let reopened = truepeak_core::held_container::reopen_after_the_end(holder)?;
    #[cfg(test)]
    if reopened {
        REOPENS.fetch_add(1, std::sync::atomic::Ordering::Relaxed);
    }
    let _ = reopened;
    return Ok(());
}
