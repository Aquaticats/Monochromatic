//! Probing a stream and picking its decoder.

/// Import the Symphonia decoder source and the decoder trait.
use super::{
    Source,
    SymphoniaSource,
};
/// Import the audio codec parameter reader and its unsupported error helper.
use super::{
    audio_params_or_unsupported,
    recognise,
};
/// Import the player's error type.
use crate::error::PlayerError;
/// Import the Opus decoder.
use crate::opus::OpusSource;
/// Import the path type of the file being opened.
use std::path::Path;
/// Import the Opus codec identifier.
use symphonia::core::codecs::audio::well_known::CODEC_ID_OPUS;
/// Import the probe hint and format options.
use symphonia::core::formats::{
    FormatOptions,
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
/// Connect the shared readers to the same Source trait as the fallback decoders.
#[path = "decode_from_bytes.rs"]
mod from_bytes;
/// Select the shared playback route by signature before the general format probe.
use monochromatic_audio_decode::playback::{
    Access,
    Opened,
};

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
    let media = recognise::no_look_at_the_end(Box::new(crate::read_ahead::HeldMedia(
        held.reader_that_can_be_interrupted(),
    )));
    truepeak_core::held_container::limit_picture_room_of_held(held, hint, media);
}

/// Probes the stream and picks the decoder.
pub(super) fn open_from(
    path: &Path,
    media: Box<dyn MediaSource>,
    held: Option<&monochromatic_file_read_ahead::HeldFile>,
) -> Result<Box<dyn Source>, PlayerError> {
    // Held readers support seeking. Their first is_seekable response belongs to
    // Symphonia's no-look-at-the-end wrapper, so leave it intact on fallback.
    // Only complete inputs may answer duration queries from the tail.
    let file = held;
    let access = match file {
        Some(held_file) if !held_file.is_whole() => Access::Held,
        None if !media.is_seekable() => Access::ForwardOnly,
        _ => Access::Complete,
    };
    let remaining =
        match Opened::with_mp4(media, access, truepeak_core::mp4_packet_decoder::create)? {
            Opened::Ready(track) => {
                if let Some(held_file) = file {
                    let seconds = track.duration_secs();
                    truepeak_core::held_container::set_picture_room(
                        held_file,
                        track.has_video(),
                        (seconds > 0.0).then_some(seconds),
                    );
                }
                return Ok(track);
            }
            Opened::Other(input) => input,
        };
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
    let mss = MediaSourceStream::new(remaining, Default::default());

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
    let format = symphonia::default::get_probe().probe(
        &hint,
        mss,
        FormatOptions::default(),
        MetadataOptions::default(),
    )?;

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
    truepeak_core::held_container::limit_held_picture(held, format.as_ref(), &track);

    if is_opus {
        return Ok(Box::new(OpusSource::new(format, track, track_id)?));
    }
    return Ok(Box::new(SymphoniaSource::new(format, track, track_id)?));
}
