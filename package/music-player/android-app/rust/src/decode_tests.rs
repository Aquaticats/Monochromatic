//! Android playback,
//! seek,
//! metering and provider error controls.

use super::*;
use std::io::{
    self,
    ErrorKind,
    Read,
    Seek,
    SeekFrom,
};

/// A provider with damaged bytes between two valid packets.
/// Once the
/// readable prefix ends,
/// every further read reports the same device failure.
struct LostCard(Cursor<Vec<u8>>);

impl Read for LostCard {
    fn read(
        &mut self,
        output: &mut [u8],
    ) -> io::Result<usize> {
        if self.0.position() >= self.0.get_ref().len() as u64 {
            return Err(io::Error::other("the card is gone"));
        }
        return self.0.read(output);
    }
}

impl Seek for LostCard {
    fn seek(
        &mut self,
        _: SeekFrom,
    ) -> io::Result<u64> {
        panic!("unexpected pipe seek");
    }
}

impl MediaSource for LostCard {
    fn is_seekable(&self) -> bool {
        return false;
    }
    fn byte_len(&self) -> Option<u64> {
        return None;
    }
}

#[test]
fn a_damaged_packet_is_skipped_and_a_failed_source_ends_the_track() {
    // ffprobe n9.1 reports the fifth and tenth packet offsets in seek.mp3.
    const DAMAGED: usize = 1063;
    const GONE: usize = 2108;
    let original = std::fs::read(fixture("seek.mp3")).expect("fixture");
    let mut bytes = original[..GONE].to_vec();
    bytes.splice(DAMAGED..DAMAGED, [0xff, 0, 0, 0]);
    let mut source =
        open_media_source(Box::new(LostCard(Cursor::new(bytes)))).expect("probe before loss");
    let mut expected = open_media_source(Box::new(Cursor::new(original))).expect("control");
    let mut heard = 0;
    loop {
        match source.next_chunk() {
            Ok(chunk) => {
                assert!(!chunk.is_empty(), "the failed card was reported as EOF");
                assert_eq!(chunk, expected.next_chunk().expect("reference packet"));
                heard += 1;
            }
            Err(error) => {
                assert!(error.is_failed_read());
                assert!(
                    matches!(error,PlayerError::Io(cause) if cause.to_string()=="the card is gone")
                );
                break;
            }
        }
    }
    assert!(heard >= 5, "must play beyond the damaged packet");
}

#[test]
fn decoder_self_test_uses_real_pcm_and_invalid_descriptors_are_rejected() {
    assert!(self_test());
    assert!(open_borrowed_fd(-1).is_err());
    assert!(open_borrowed_fd_for_measuring(-1).is_err());
    for kind in [
        ErrorKind::WouldBlock,
        ErrorKind::UnexpectedEof,
        ErrorKind::InvalidData,
        ErrorKind::Unsupported,
    ] {
        assert!(!PlayerError::from(io::Error::from(kind)).is_failed_read());
    }
}

// A fixture path beside the desktop fixtures both crates test.
fn fixture(name: &str) -> std::path::PathBuf {
    return std::path::Path::new(concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/../../desktop-app/fixture"
    ))
    .join(name);
}

/// A provider descriptor can lack an extension.
/// Verify that FLAC uses the
/// shared reader through the entire stream,
/// including a seek after EOF.
#[test]
fn shared_flac_plays_the_android_recordings_without_constructing_a_fallback() {
    for name in [
        "seek.flac",
        "tone-cover.flac",
        "loud-32-bit-mid-side.flac",
        "invented-flac-768khz.flac",
    ] {
        let file = File::open(fixture(name)).expect("FLAC recording");
        let mut source = open_track(Box::new(file), None).expect("FLAC stream");
        assert!(matches!(*source, Track::Flac(_)), "{name} opened");
        let mut count = 0;
        loop {
            let samples = source.next_chunk().expect("FLAC packet");
            if samples.is_empty() {
                break;
            }
            count += samples.len();
        }
        assert!(
            count > 0 && matches!(*source, Track::Flac(_)),
            "{name} decoded"
        );
        source
            .seek_seconds(0.0)
            .expect("seek with only the shared decoder");
        assert!(
            !source
                .next_chunk()
                .expect("first replayed packet")
                .is_empty()
        );
        assert!(matches!(*source, Track::Flac(_)), "{name} replayed");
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

// Read Matroska's actual TimestampScale from the Segment Info element.
// RFC 9559 defines it in nanoseconds, defaulting to a millisecond.
pub(super) fn frames_per_tick(
    path: &Path,
    rate: u32,
) -> usize {
    use monochromatic_audio_decode::matroska::elements::Input;
    const SEGMENT: u32 = 0x1853_8067;
    const INFO: u32 = 0x1549_a966;
    const TIMESTAMP_SCALE: u32 = 0x2a_d7_b1;
    const NANOS_PER_SECOND: u64 = 1_000_000_000;
    let file = File::open(path).expect("fixture");
    let mut input = Input::open(file).expect("Matroska input");
    let mut limit = None;
    for wanted in [SEGMENT, INFO] {
        loop {
            let element = input
                .next(limit)
                .expect("element")
                .expect("Matroska parent");
            if element.id == wanted {
                limit = element.end;
                break;
            }
            input.skip(element.limit().expect("end")).expect("child");
        }
    }
    let mut scale = NANOS_PER_SECOND / 1000;
    while let Some(element) = input.next(limit).expect("info child") {
        let end = element.limit().expect("end of info child");
        if element.id == TIMESTAMP_SCALE {
            scale = input.integer(end, false).expect("TimestampScale");
            break;
        }
        input.skip(end).expect("next value");
    }
    let frames = u64::from(rate) * scale / NANOS_PER_SECOND;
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
