//! Probing a stream and picking its decoder.
//! The probes of a refused file and of a file fact on the proven list go to the installed FFmpeg.

/// Import the HE-AAC fallback.
use super::he_aac;
/// Import the proven refusal list.
use super::refusals;
/// Import the Symphonia decoder source and the decoder trait.
use super::{
    Source,
    SymphoniaSource,
};
/// Import the audio codec parameter reader and its unsupported error helper.
use super::{
    audio_params_of,
    audio_params_or_unsupported,
    container_duration_secs,
    recognise,
};
/// Import the player's error type.
use crate::error::PlayerError;
/// Import the Opus decoder.
use crate::opus::OpusSource;
/// Import the path type of the file being opened.
use std::path::Path;
/// Import the codec parameter enum and the still-picture codec identifiers.
use symphonia::core::codecs::CodecParameters;
/// Import the Opus codec identifier.
use symphonia::core::codecs::audio::well_known::CODEC_ID_OPUS;
use symphonia::core::codecs::video::VideoCodecId;
use symphonia::core::codecs::video::well_known::CODEC_ID_MJPEG;
use symphonia::core::common::FourCc;
/// Import Symphonia's error enum.
use symphonia::core::errors::Error;
/// Import the probe hint and format options.
use symphonia::core::formats::{
    FormatOptions,
    TrackType,
    probe::Hint,
};
/// Import the track and demuxer types for the picture check.
use symphonia::core::formats::{
    FormatReader,
    Track,
};
/// Import the media source types.
use symphonia::core::io::{
    MediaSource,
    MediaSourceStream,
};
/// Import the metadata options.
use symphonia::core::meta::MetadataOptions;

/// Sample rate of `track`,
/// when the header states a nonzero one.
fn audio_sample_rate(track: &Track) -> Option<u32> {
    let params = audio_params_of(track)?;
    return params.sample_rate;
}

/// Length of `track` in seconds,
/// from its frame count when that and its rate are known,
/// else from the container.
fn track_duration_secs(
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
fn track_shows_moving_picture(track: &Track) -> bool {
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
fn limit_held_picture(
    held: Option<&monochromatic_file_read_ahead::HeldFile>,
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
        (true, Some(length), Some(opened)) => {
            monochromatic_file_read_ahead::picture_room(opened.size, length, full_room)
        }
        _ => full_room,
    };
    file.allow(room, true);
}

/// Reads only the header of a held file,
/// and gives it the stretch room when it has a moving picture.
pub(crate) fn limit_picture_room_of_held(
    path: &Path,
    held: &monochromatic_file_read_ahead::HeldFile,
) {
    let mut hint = Hint::new();
    if let Some(extension) = path.extension().and_then(std::ffi::OsStr::to_str) {
        hint.with_extension(extension);
    }
    // Only the header is wanted, so the held room stays at its start until it is known.
    held.allow(
        monochromatic_file_read_ahead::FEWEST_PIECES * monochromatic_file_read_ahead::PIECE_BYTES,
        true,
    );
    let media = recognise::no_look_at_the_end(Box::new(crate::read_ahead::HeldMedia(
        held.reader_that_can_be_interrupted(),
    )));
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
            tracing::debug!(path = %path.display(), error = %error, "the next track's header could not be read");
            held.allow(held.full_room_bytes(), true);
            return;
        }
    };
    if let Some(track) = format.first_track_known_codec(TrackType::Audio).cloned() {
        limit_held_picture(Some(held), format.as_ref(), &track);
        return;
    }
    held.allow(held.full_room_bytes(), true);
}

/// Probes the stream and picks the decoder.
pub(super) fn open_from(
    path: &Path,
    media: Box<dyn MediaSource>,
    held: Option<&monochromatic_file_read_ahead::HeldFile>,
) -> Result<Box<dyn Source>, PlayerError> {
    // What:     `MediaSourceStream::new(Box::new(file), Default::default())`. `Box::new(file)`
    //           heap-allocates the file and erases it to the `MediaSource` trait object the
    //           stream wants. `Default::default()` builds the default options struct (type
    //           inferred from the arg).
    // Why:      symphonia reads bytes through this buffered stream wrapper.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const mss = new MediaSourceStream(file, {});
    // ```
    let mss = MediaSourceStream::new(media, Default::default());

    // What:     `let mut hint = Hint::new();`. `Hint::new()` is a constructor returning an
    //           empty hint. `mut` marks the binding mutable so we can add the extension below.
    // Why:      A starting point to tell the prober the file's extension.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const hint = new Hint();
    // ```
    let mut hint = Hint::new();

    // What:     `if let Some(ext) = path.extension().and_then(std::ffi::OsStr::to_str)` takes the extension as text
    //           when the path has one and it is valid UTF-8. `OsStr::to_str`, passed as a path, replaces a one-
    //           argument closure.
    // Why:      Feed the extension as a hint so probing is fast/reliable.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const ext = extname(path).replace(/^\./, "");
    // if (ext) hint.withExtension(ext);
    // ```
    if let Some(ext) = path.extension().and_then(std::ffi::OsStr::to_str) {
        // What:     `hint.with_extension(ext);` records the extension on the hint.
        // Why:      Gives the prober a strong signal of the container format.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // hint.withExtension(ext);
        // ```
        hint.with_extension(ext);
    }

    // What:     `symphonia::default::get_probe().probe(&hint, mss, FormatOptions::default(), MetadataOptions::default())?`.
    //           `get_probe()` returns the global format prober; `.probe(...)` sniffs the
    //           stream and returns `Result<Box<dyn FormatReader>>` (0.5's `.format(...)`
    //           returned a `ProbeResult`; 0.6 hands the reader back directly). `&hint` lends
    //           the hint read-only; `mss` is MOVED in (the stream is consumed); the option
    //           structs are now passed BY VALUE (0.5 took `&` references). Trailing `?`
    //           unwraps or returns.
    // Why:      Detect the container and obtain a demuxer for it.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const format = getProbe().probe(hint, mss, {}, {});
    // ```
    let format = match symphonia::default::get_probe().probe(
        &hint,
        mss,
        FormatOptions::default(),
        MetadataOptions::default(),
    ) {
        Ok(format) => format,
        Err(error) => return refusals::open_if_refused(path, error),
    };

    // What:     a BLOCK expression `{ ... }` that produces a `(u32, bool, Track)` tuple and
    //           binds it to `(track_id, is_opus, track)`. The block scopes the immutable
    //           borrow of `format` (from `.first_track_known_codec()`) so it ends before we
    //           move `format` into the source below.
    // Why:      Read the track id, decide if it is Opus, and clone the track, then release
    //           the borrow so `format` is free to move.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const [trackId, isOpus, track] = (() => {
    //   const t = format.firstTrackKnownCodec(TrackType.Audio);
    //   if (!t) throw new PlayerError.Unsupported("no audio track");
    //   const audio = t.codecParams?.audio();
    //   if (!audio) throw new PlayerError.Unsupported("track has no audio codec parameters");
    //   return [t.id, audio.codec === CODEC_ID_OPUS, structuredClone(t)];
    // })();
    // ```
    let (track_id, is_opus, track) = {
        // What:     `format.first_track_known_codec(TrackType::Audio)`. A 0.6 `FormatReader`
        //           helper: returns `Option<&Track>` for the first AUDIO track whose codec id
        //           is known (non-null). This replaces the 0.5 `tracks().iter().find(...)`.
        // Why:      Locate the first decodable audio track.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const track = format.firstTrackKnownCodec(TrackType.Audio);
        // ```
        // What:     A file whose first known audio track is missing returns the unsupported error.
        // Why:      A file with no audio track is unsupported; report it.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // if (!track) throw new PlayerError.Unsupported("no audio track");
        // ```
        let Some(track) = format.first_track_known_codec(TrackType::Audio) else {
            return Err(PlayerError::Unsupported("no audio track".to_string()));
        };

        // What:     `audio_params_or_unsupported(track, ...)` gives the audio variant of the track's optional
        //           `CodecParameters`, or the unsupported error with the message it was given. `?` unwraps the
        //           parameters or returns the error.
        // Why:      We need the audio codec id to decide whether this is Opus.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const audio = track.codecParams?.audio();
        // if (!audio) throw new PlayerError.Unsupported("track has no audio codec parameters");
        // ```
        let audio_params =
            audio_params_or_unsupported(track, "track has no audio codec parameters")?;

        if let Some(entry) =
            refusals::file_says_wrongly_decoded(format.format_info().format, audio_params)
            && let Some(opened) = refusals::open_decoded_wrongly(path, entry)
        {
            return opened;
        }

        // What:     `(track.id, audio_params.codec == CODEC_ID_OPUS, track.clone())`.
        //           `track.id` is a `u32` (Copy). `audio_params.codec == CODEC_ID_OPUS`
        //           compares the `AudioCodecId` new-types (both `Copy`, `Eq`).
        //           `track.clone()` DEEP-COPIES the `Track` (id + codec params + timing) so
        //           it outlives the `format` borrow. Tail expression -> block value.
        // Why:      We need an owned `Track` (carrying delay/num_frames/start_ts and the
        //           audio params) to hand the source after we move `format`.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // return [track.id, audio.codec === CODEC_ID_OPUS, structuredClone(track)];
        // ```
        (track.id, audio_params.codec == CODEC_ID_OPUS, track.clone())
    };
    limit_held_picture(held, format.as_ref(), &track);

    if is_opus {
        return Ok(Box::new(OpusSource::new(format, track, track_id)?));
    }
    let fallback = he_aac::Candidate::from_track(format.format_info().format, &track);
    return match (SymphoniaSource::new(format, track, track_id), fallback) {
        (Ok(source), _) => Ok(Box::new(source)),
        (Err(error @ PlayerError::Decode(Error::Unsupported(_))), Some(candidate)) => {
            candidate.open(path, error)
        }
        (Err(error), _) => Err(error),
    };
}
