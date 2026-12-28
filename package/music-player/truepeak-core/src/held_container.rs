//! Container helpers shared by both music players for files held in memory:
//! length and timebase conversions,
//! the room a picture-bearing file gets,
//! and reopening a reader after its end.

/// Import the held file type.
use monochromatic_file_read_ahead::{
    HeldFile,
    picture_room,
};
/// Import the standard library's seeking interfaces.
use std::io::{
    Seek,
    SeekFrom,
};
/// Import the codec parameter type.
use symphonia::core::codecs::CodecParameters;
/// Import the video codec identifier type.
use symphonia::core::codecs::video::VideoCodecId;
/// Import the MJPEG codec identifier.
use symphonia::core::codecs::video::well_known::CODEC_ID_MJPEG;
/// Import the four-character code type.
use symphonia::core::common::FourCc;
/// Import Symphonia's error type.
use symphonia::core::errors::Error;
/// Import the demuxer and track types.
use symphonia::core::formats::{
    FormatOptions,
    FormatReader,
    Track,
    TrackType,
    probe::Hint,
};
/// Import the media source types.
use symphonia::core::io::{
    MediaSource,
    MediaSourceStream,
};
/// Import the metadata options.
use symphonia::core::meta::MetadataOptions;
/// Import the time base type.
use symphonia::core::units::TimeBase;

/// Nanoseconds in one second,
/// for converting container durations.
const NANOS_PER_SECOND: f64 = 1_000_000_000.0;

/// Length in seconds from the container's media info.
pub fn container_duration_secs(format: &dyn FormatReader) -> Option<f64> {
    let info = format.media_info();
    let duration = info.duration?;
    let time_base = info.time_base?;
    let time = time_base.calc_duration(duration)?;
    let seconds = time.as_nanos() as f64 / NANOS_PER_SECOND;
    if !seconds.is_finite() || seconds <= 0.0 {
        return None;
    }
    return Some(seconds);
}

/// Sample rate of `track`,
/// when its audio parameters state one.
pub fn audio_sample_rate(track: &Track) -> Option<u32> {
    let params = track.codec_params.as_ref()?.audio()?;
    return params.sample_rate;
}

/// Length of `track` in seconds,
/// from its frame count when that and its rate are known,
/// else from the container.
pub fn track_duration_secs(
    format: &dyn FormatReader,
    track: &Track,
) -> Option<f64> {
    let sample_rate = match audio_sample_rate(track) {
        Some(rate) if rate > 0 => Some(rate),
        _ => None,
    };
    if let (Some(frames), Some(used_rate)) = (track.num_frames, sample_rate) {
        return Some(frames as f64 / f64::from(used_rate));
    }
    return container_duration_secs(format);
}

/// Whether `track` is a video track that shows a moving picture.
/// A still cover is container metadata,
/// an attachment,
/// or a video track of a still-picture codec.
pub fn track_shows_moving_picture(track: &Track) -> bool {
    if track.track_type() != Some(TrackType::Video) {
        return false;
    }
    let Some(CodecParameters::Video(video)) = track.codec_params.as_ref() else {
        return false;
    };
    let still_codes = [
        CODEC_ID_MJPEG,
        VideoCodecId::new(FourCc::new(*b"png ")),
        VideoCodecId::new(FourCc::new(*b"jpeg")),
        VideoCodecId::new(FourCc::new(*b"jpe ")),
        VideoCodecId::new(FourCc::new(*b"webp")),
        VideoCodecId::new(FourCc::new(*b"gif ")),
    ];
    return !still_codes.contains(&video.codec);
}

/// Gives a held file with a moving picture only a stretch ahead of its place.
/// Only the room changes:
/// a file that was let go meanwhile is not read ahead again.
pub fn limit_held_picture(
    held: Option<&HeldFile>,
    format: &dyn FormatReader,
    track: &Track,
) {
    let Some(file) = held else {
        return;
    };
    let has_picture = format.tracks().iter().any(track_shows_moving_picture);
    let full_room = file.full_room_bytes();
    let length_secs = track_duration_secs(format, track);
    let stamp = file.stamp();
    let room = match (has_picture, length_secs, stamp) {
        (true, Some(length), Some(opened)) => picture_room(opened.size, length, full_room),
        _ => full_room,
    };
    file.set_room_bytes(room);
}

/// Reads the header of a held file from `media`
/// and gives it the stretch room when it has a moving picture.
pub fn limit_picture_room_of_held(
    held: &HeldFile,
    hint: Hint,
    media: Box<dyn MediaSource>,
) {
    let mss = MediaSourceStream::new(media, Default::default());
    let format = match symphonia::default::get_probe().probe(
        &hint,
        mss,
        FormatOptions::default(),
        MetadataOptions::default(),
    ) {
        Ok(format) => format,
        Err(error) => {
            let ended =
                matches!(&error, Error::IoError(io) if io.kind() == std::io::ErrorKind::WouldBlock);
            if ended || held.is_spent() {
                return;
            }
            tracing::debug!(error = %error, "the next track's header could not be read");
            held.set_room_bytes(held.full_room_bytes());
            return;
        }
    };
    if let Some(track) = format.first_track_known_codec(TrackType::Audio).cloned() {
        limit_held_picture(Some(held), format.as_ref(), &track);
        return;
    }
    held.set_room_bytes(held.full_room_bytes());
}

/// Frames at `sample_rate` covered by `ticks` of a track with `time_base`.
/// Without a time base a tick is one frame.
pub fn frames_from_ticks(
    time_base: Option<TimeBase>,
    sample_rate: u32,
    ticks: i64,
) -> i64 {
    let Some(base) = time_base else {
        return ticks;
    };
    if sample_rate == 0 {
        return ticks;
    }
    let numer = i128::from(base.numer.get());
    let denom = i128::from(base.denom.get());
    let value = i128::from(ticks) * numer * i128::from(sample_rate) / denom;
    return i64::try_from(value).unwrap_or(if value < 0 { i64::MIN } else { i64::MAX });
}

/// Ticks of a track with `time_base` at `frames` frames per `sample_rate`.
/// Without a time base a tick is one frame.
pub fn ticks_from_frames(
    time_base: Option<TimeBase>,
    sample_rate: u32,
    frames: i64,
) -> i64 {
    let Some(base) = time_base else {
        return frames;
    };
    if sample_rate == 0 {
        return frames;
    }
    let numer = i128::from(base.numer.get());
    let denom = i128::from(base.denom.get());
    let value = i128::from(frames) * denom / (numer * i128::from(sample_rate));
    return i64::try_from(value).unwrap_or(if value < 0 { i64::MIN } else { i64::MAX });
}

/// Gives a Matroska reader with no old frames before another seek try.
/// Other containers keep their reader and their queue.
pub fn reopen_matroska_for_another_try(
    holder: &mut Option<Box<dyn FormatReader>>
) -> Result<(), Error> {
    let Some(reader) = holder.as_deref() else {
        return Ok(());
    };
    if reader.format_info().short_name != "matroska" {
        return Ok(());
    }
    reopen_after_the_end(holder)?;
    return Ok(());
}

/// Reopens a reader that reached its end when its container cannot seek from there:
/// MP4 and Matroska (WebM).
/// Other containers keep their reader.
/// Answers whether it was reopened.
pub fn reopen_after_the_end(holder: &mut Option<Box<dyn FormatReader>>) -> Result<bool, Error> {
    let Some(reader) = holder.as_deref() else {
        return Ok(false);
    };
    let short = reader.format_info().short_name;
    if !matches!(short, "isomp4" | "mp4" | "matroska") {
        return Ok(false);
    }
    let Some(old) = holder.take() else {
        return Ok(false);
    };
    let mut stream = old.into_inner();
    stream.seek(SeekFrom::Start(0))?;
    *holder = Some(symphonia::default::get_probe().probe(
        &Hint::new(),
        stream,
        FormatOptions::default(),
        MetadataOptions::default(),
    )?);
    return Ok(true);
}
