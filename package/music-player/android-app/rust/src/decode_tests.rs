//! Tests for the decode loop's handling of persistent source I/O errors.

use super::*;
use std::io::Cursor;
use symphonia::core::audio::{
    AudioBuffer,
    AudioSpec as SymphoniaAudioSpec,
    Channels,
    GenericAudioBufferRef,
};
use symphonia::core::codecs::{
    CodecInfo,
    audio::{
        AudioCodecParameters,
        AudioDecoder,
        FinalizeResult,
        well_known::CODEC_ID_PCM_S16LE,
    },
};
use symphonia::core::errors::Error;
use symphonia::core::formats::{
    FORMAT_ID_NULL,
    FormatInfo,
    FormatReader,
    MediaInfo,
    SeekMode,
    SeekTo,
    SeekedTo,
    Track,
};
use symphonia::core::io::MediaSourceStream;
use symphonia::core::meta::{
    Metadata,
    MetadataLog,
};
use symphonia::core::packet::{
    Packet,
    PacketRef,
};
use symphonia::core::units::{
    Duration,
    Timestamp,
};

// A format reader with one damaged packet and one good one,
// after which the card is gone.
struct FailingFormat {
    format_info: FormatInfo,
    media_info: MediaInfo,
    tracks: Vec<Track>,
    metadata_log: MetadataLog,
    calls: usize,
}

// The FormatReader implementation that hands out the two packets.
impl FormatReader for FailingFormat {
    // Returns the fixed container description.
    fn format_info(&self) -> &FormatInfo {
        return &self.format_info;
    }

    // Returns the fixed media description.
    fn media_info(&self) -> &MediaInfo {
        return &self.media_info;
    }

    // Returns the empty metadata log.
    fn metadata(&mut self) -> Metadata<'_> {
        return self.metadata_log.metadata();
    }

    // Refuses seeks; this test only pulls packets.
    fn seek(
        &mut self,
        _mode: SeekMode,
        _to: SeekTo,
    ) -> Result<SeekedTo, Error> {
        return Err(Error::Unsupported("not seeked"));
    }

    // Returns no tracks; the loop matches the packet track id directly.
    fn tracks(&self) -> &[Track] {
        return &self.tracks;
    }

    // Yields a packet without bytes, one with bytes, and then the error of a card that is gone.
    fn next_packet(&mut self) -> Result<Option<Packet>, Error> {
        self.calls += 1;
        let bytes: Vec<u8> = match self.calls {
            1 => Vec::new(),
            2 => vec![1],
            _ => return Err(Error::IoError(std::io::Error::other("the card is gone"))),
        };
        return Ok(Some(Packet::new(
            1,
            Timestamp::new(0),
            Duration::new(0),
            bytes,
        )));
    }

    // Returns an empty media stream; unused by this test.
    fn into_inner<'s>(self: Box<Self>) -> MediaSourceStream<'s>
    where
        Self: 's,
    {
        return MediaSourceStream::new(Box::new(Cursor::new(Vec::<u8>::new())), Default::default());
    }
}

// A decoder that needs bytes for its one frame of silence.
struct OneFrameDecoder {
    codec_info: CodecInfo,
    codec_params: AudioCodecParameters,
    buffer: AudioBuffer<f32>,
}

// The AudioDecoder implementation that tells a packet that ends too early from a whole one.
impl AudioDecoder for OneFrameDecoder {
    // Resets nothing because there is no decoder state.
    fn reset(&mut self) {}

    // Returns the fixed codec description.
    fn codec_info(&self) -> &CodecInfo {
        return &self.codec_info;
    }

    // Returns the fixed codec parameters.
    fn codec_params(&self) -> &AudioCodecParameters {
        return &self.codec_params;
    }

    // Answers a packet that ends too early as symphonia's decoders do: with an I/O error about its bytes.
    fn decode_ref(
        &mut self,
        packet: &PacketRef<'_>,
    ) -> Result<GenericAudioBufferRef<'_>, Error> {
        if packet.data.is_empty() {
            return Err(Error::IoError(std::io::Error::from(
                std::io::ErrorKind::UnexpectedEof,
            )));
        }
        return Ok(GenericAudioBufferRef::F32(&self.buffer));
    }

    // Reports no verification result.
    fn finalize(&mut self) -> FinalizeResult {
        return FinalizeResult {
            verify_ok: None,
        };
    }

    // Returns the empty buffer.
    fn last_decoded(&self) -> GenericAudioBufferRef<'_> {
        return GenericAudioBufferRef::F32(&self.buffer);
    }
}

// A packet that ends too early is skipped and the track goes on; a card that is gone ends it with its error.
#[test]
fn a_damaged_packet_is_skipped_and_a_failed_source_ends_the_track() {
    let mut codec_params = AudioCodecParameters::new();
    codec_params.for_codec(CODEC_ID_PCM_S16LE);
    codec_params.with_sample_rate(44100);
    codec_params.with_channels(Channels::Discrete(1));
    let codec_info = CodecInfo {
        short_name: "test",
        long_name: "test",
        profiles: &[],
    };
    let mut buffer = AudioBuffer::new(SymphoniaAudioSpec::new(44100, Channels::Discrete(1)), 1);
    buffer.render_silence(None);
    let format = FailingFormat {
        format_info: FormatInfo {
            format: FORMAT_ID_NULL,
            short_name: "test",
            long_name: "test",
        },
        media_info: MediaInfo::default(),
        tracks: Vec::new(),
        metadata_log: MetadataLog::default(),
        calls: 0,
    };
    let mut source = SymphoniaSource {
        format: Some(Box::new(format)),
        flac: None,
        joined_flac: Default::default(),
        he_aac: None,
        decoder: Some(Box::new(OneFrameDecoder {
            codec_info,
            codec_params,
            buffer,
        })),
        track_id: 1,
        spec: AudioSpec {
            rate: 44100,
            channels: 1,
            duration_secs: 0.0,
        },
        pending: None,
        n_frames: None,
        time_base: None,
        origin: None,
        place: None,
        last: Default::default(),
    };

    let sound = source
        .decode_next_raw()
        .expect("the packet after the damaged one plays");
    assert_eq!(sound.len(), 1);

    let error = source
        .decode_next_raw()
        .expect_err("the error of the card must be returned");

    assert!(matches!(error, PlayerError::Decode(Error::IoError(_))));
}

// A fixture path beside the desktop fixtures both crates test.
fn fixture(name: &str) -> std::path::PathBuf {
    return std::path::Path::new(concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/../../desktop-app/fixture"
    ))
    .join(name);
}

/// What:
/// test a demuxed FLAC through Android's actual source constructor and packet loop.
/// Why:
/// checking only the audio cannot distinguish two decoders that agree sample for sample.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const source = new SymphoniaSource(format, track, track.id);
/// while (source.nextChunk().length) assert(!source.decoder);
/// ```
#[test]
fn shared_flac_plays_the_android_recordings_without_constructing_a_fallback() {
    for name in [
        "seek.flac",
        "tone-cover.flac",
        "loud-32-bit-mid-side.flac",
        "invented-flac-768khz.flac",
    ] {
        // Open the actual fixture, preserving its metadata blocks.
        let file = std::fs::File::open(fixture(name)).expect("FLAC recording");
        let media = MediaSourceStream::new(Box::new(file), Default::default());
        // The Android file descriptor path can lack a filename or extension.
        let format = symphonia::default::get_probe()
            .probe(
                &Hint::new(),
                media,
                FormatOptions::default(),
                MetadataOptions::default(),
            )
            .expect("FLAC reader");
        let track = format
            .first_track_known_codec(TrackType::Audio)
            .expect("audio track")
            .clone();
        let id = track.id;
        let mut source = SymphoniaSource::new(format, track, id).expect("FLAC stream");
        // A fallback created for any packet remains present for later seeks.
        assert!(
            source.flac.is_some() && source.decoder.is_none(),
            "{name} opened"
        );
        let mut count = 0;
        loop {
            let samples = source.next_chunk().expect("FLAC packet");
            if samples.is_empty() {
                break;
            }
            count += samples.len();
        }
        assert!(count > 0 && source.decoder.is_none(), "{name} decoded");
        source.seek(0.0).expect("seek with only the shared decoder");
        assert!(
            !source
                .next_chunk()
                .expect("first replayed packet")
                .is_empty()
        );
        assert!(source.decoder.is_none(), "{name} replayed");
    }
}

// WebM, Matroska and MKA sound files open and decode their first audible track.
#[test]
fn decodes_webm_matroska_and_mka() {
    for name in ["tone.webm", "tone.mkv", "tone.mka"] {
        let mut source = open(&fixture(name)).expect("the sound file opens");
        let spec = source.spec();
        assert!(spec.rate > 0, "{name}: positive rate");
        assert!(spec.channels >= 1, "{name}: at least one channel");
        let chunk = source.next_chunk().expect("the first chunk decodes");
        assert!(!chunk.is_empty(), "{name}: decoded samples");
    }
}

// Every sample of one fixture from its start to its end.
fn all_samples(name: &str) -> (AudioSpec, Vec<f32>) {
    let mut source = open(&fixture(name)).expect("the sound file opens");
    let spec = source.spec();
    let mut all = Vec::new();
    loop {
        let chunk = source.next_chunk().expect("the sound file decodes");
        if chunk.is_empty() {
            return (spec, all);
        }
        all.extend(chunk);
    }
}

/// What:
/// open HE-AAC playback and the Android peak readers through the same source factory.
/// Why:
/// the v2 recording declares a mono core,
/// yet both tracks output stereo.
/// The fixtures contain 43 and 52 packets respectively,
/// each with 2048 output frames.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const samples = decodeAll(path);
/// source.seek(1);
/// assert.equal(decodeRest(source).length, samples.length - rate * channels);
/// ```
#[test]
fn shared_he_aac_profiles_seek_and_measure_on_android() {
    // MP4 packet counts and rates were measured with the pinned container reader.
    const FRAMES_PER_PACKET: usize = 2048;
    for (name, rate, packets) in [
        ("tone.he-aac.m4a", 44_100, 43),
        ("ticks.he-aac-v2.m4a", 48_000, 52),
    ] {
        let path = fixture(name);
        let (spec, all) = all_samples(name);
        assert_eq!((spec.rate, spec.channels), (rate, 2));
        let channels = usize::from(spec.channels);
        let frames = packets * FRAMES_PER_PACKET;
        assert_eq!(all.len(), frames * channels);
        assert!((spec.duration_secs * f64::from(rate) - frames as f64).abs() < 1.0);
        assert!(all.iter().all(|sample| return sample.is_finite()));
        // The second half of both recordings contains a louder passage.
        let mut source = open(&path).expect("HE-AAC seek source");
        source.seek(1.0).expect("seek to one second");
        let mut remaining = Vec::new();
        loop {
            let block = source.next_chunk().expect("seeked HE-AAC block");
            if block.is_empty() {
                break;
            }
            remaining.extend(block);
        }
        assert_eq!(remaining.len(), all.len() - rate as usize * channels);
        // AAC-LC in decode_seek_tests.rs uses this same maximum sample error.
        // With only the usual pre-roll the stereo tick missed it by more than a factor of ten.
        let worst = remaining
            .iter()
            .zip(&all[rate as usize * channels..])
            .map(|(actual, expected)| return (actual - expected).abs())
            .fold(0.0_f32, f32::max);
        assert!(worst <= 0.001, "{name} seek changed a sample by {worst}");
        assert!(remaining.iter().any(|sample| return sample.abs() > 0.0));
        // A backwards seek must reset the high-frequency and stereo filter history.
        source.seek(0.0).expect("replay after EOF");
        let start = source.next_chunk().expect("first HE-AAC block");
        assert!(!start.is_empty());
        assert_eq!(start, all[..start.len()]);
        // Exercise both peak readers with original container inputs.
        let full = crate::truepeak::resolve_full(open(&path).expect("HE-AAC full scan"))
            .expect("full peak");
        let current = crate::truepeak::resolve_current_with_probe_inputs(
            open(&path).expect("HE-AAC playback scan"),
            truepeak_core::TrackProvenance::unknown(),
            None,
        )
        .expect("current peak");
        assert!(full.measured_peak.is_finite() && full.measured_peak > 0.0);
        assert!(current.measured_peak.is_finite() && current.measured_peak > 0.0);
    }
}

// One tick of a Matroska track in frames at `rate`, from its own time base.
fn frames_per_tick(
    path: &std::path::Path,
    rate: u32,
) -> usize {
    let file = std::fs::File::open(path).expect("the fixture opens for its time base");
    let stream = symphonia::core::io::MediaSourceStream::new(Box::new(file), Default::default());
    let mut hint = symphonia::core::formats::probe::Hint::new();
    if let Some(extension) = path.extension().and_then(std::ffi::OsStr::to_str) {
        hint.with_extension(extension);
    }
    let format = symphonia::default::get_probe()
        .probe(
            &hint,
            stream,
            symphonia::core::formats::FormatOptions::default(),
            symphonia::core::meta::MetadataOptions::default(),
        )
        .expect("the fixture probes for its time base");
    let track = format
        .first_track_known_codec(symphonia::core::formats::TrackType::Audio)
        .expect("the fixture has an audio track");
    let time_base = track.time_base.expect("Matroska has a time base");
    let frames =
        i64::from(rate) * i64::from(time_base.numer.get()) / i64::from(time_base.denom.get());
    return usize::try_from(frames.max(1)).expect("a tick covers frames");
}

// Opus songs end at the tone's length in Ogg, Matroska and MP4.
// FFmpeg decodes every one of these fixtures to the same frames as tone.wav.
// Ogg and MP4 are exact to the sample; Matroska states times in its own ticks,
// so its end can differ by less than one tick and is not shorter by one.
#[test]
fn opus_songs_end_where_the_file_says() {
    let (reference_spec, reference_samples) = all_samples("tone.wav");
    for name in [
        "tone.opus",
        "tone.mka",
        "tone.mkv",
        "tone.webm",
        "tone-opus.mp4",
        "tone-short-2.5.opus",
        "tone-short-2.5.mka",
        "tone-short-2.5.mp4",
    ] {
        let (spec, samples) = all_samples(name);
        assert_eq!(spec.rate, reference_spec.rate, "{name}: sample rate");
        assert_eq!(
            spec.channels, reference_spec.channels,
            "{name}: channel count"
        );
        let matroska = name.ends_with(".mka") || name.ends_with(".mkv") || name.ends_with(".webm");
        if matroska {
            let channels = usize::from(spec.channels);
            let tick_frames = frames_per_tick(&fixture(name), spec.rate);
            let frames = samples.len() / channels;
            let reference_frames = reference_samples.len() / channels;
            let difference = i64::try_from(frames).expect("frames fit")
                - i64::try_from(reference_frames).expect("frames fit");
            let tick = i64::try_from(tick_frames).expect("a tick fits");
            assert!(
                difference.abs() < tick,
                "{name}: {difference} frames from the reference, a tick is {tick_frames}"
            );
            assert!(
                difference > -tick,
                "{name}: shorter than the reference by a tick or more"
            );
        } else {
            assert_eq!(
                samples.len(),
                reference_samples.len(),
                "{name}: decoded frames match the tone's end"
            );
        }
    }
}

// M4A songs end where the file says: AAC and ALAC alike cut the lead-in and padding.
#[test]
fn m4a_songs_end_where_the_file_says() {
    for (name, reference) in [
        ("tone.aac.m4a", "tone.wav"),
        ("tone-cover.m4a", "tone.wav"),
        ("tone.alac.m4a", "tone.wav"),
        ("seek.aac.m4a", "seek.wav"),
        ("seek.alac.m4a", "seek.wav"),
    ] {
        let (spec, samples) = all_samples(name);
        let (reference_spec, reference_samples) = all_samples(reference);
        assert_eq!(spec.rate, reference_spec.rate, "{name}: sample rate");
        assert_eq!(
            spec.channels, reference_spec.channels,
            "{name}: channel count"
        );
        assert_eq!(
            samples.len(),
            reference_samples.len(),
            "{name}: decoded frames match the reference's end"
        );
    }
}

// A picture-only WebM or Matroska file is refused as having no audio track.
#[test]
fn picture_only_webm_and_matroska_are_refused_as_having_no_audio_track() {
    for name in ["picture-only.webm", "picture-only.mkv"] {
        let error = match open(&fixture(name)) {
            Ok(_) => panic!("{name}: a picture-only file must not open"),
            Err(error) => error,
        };
        match error {
            PlayerError::Unsupported(message) => {
                assert_eq!(message, "no audio track", "{name}");
            }
            other => panic!("{name}: expected Unsupported, got {other:?}"),
        }
    }
}

// The first audio track is chosen even when a video track comes first and another audio track follows.
#[test]
fn the_first_audio_track_of_matroska_is_chosen_over_a_following_one() {
    let source = open(&fixture("first-sound.mkv")).expect("the file with two audio tracks opens");
    let spec = source.spec();
    assert_eq!(spec.rate, 44100, "the first audio track's sample rate");
    assert_eq!(spec.channels, 2, "the first audio track's channel count");
}
