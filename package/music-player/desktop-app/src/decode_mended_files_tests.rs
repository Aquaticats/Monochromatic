//! Files the fork's Symphonia mended open without FFmpeg and give their sound.
//!
//! The invented Matroska fixture carries every element the old refusal list named once;
//! a void element removes one of them without moving any offset.

use std::path::PathBuf;

use super::{
    Error,
    PlayerError,
    Source,
    open,
};
use symphonia::core::formats::{
    FormatOptions,
    probe::Hint,
};
use symphonia::core::io::MediaSourceStream;
use symphonia::core::meta::MetadataOptions;

/// EBML Void element ID.
const EBML_VOID_ID: u64 = 0xEC;
/// EBML Tracks element ID.
const TRACKS: u64 = 0x1654_AE6B;
/// Length in seconds of the invented tone inside the Matroska fixture.
const INVENTED_DURATION_SECS: f64 = 1.0;
/// EBML master element IDs descended into while looking for a target.
const MASTER_ELEMENT_IDS: &[u64] = &[
    0x1A45_DFA3,
    0x1853_8067,
    0x114D_9B74,
    0x4DBB,
    0x1549_A966,
    TRACKS,
    0xAE,
    0xE0,
    0xE1,
    0x1C53_BB6B,
    0xBB,
    0xB7,
    0x1F43_B675,
    0xA0,
    0x75A1,
    0x1941_A469,
    0x61A7,
    0x1043_A770,
    0x45B9,
    0x4520,
    0xB6,
    0x80,
    0x1254_C367,
    0x7373,
    0x63C0,
    0x67C8,
    0x6240,
    0x6D80,
    0x55B0,
];
/// EBML TrackNumber element ID.
const TRACK_NUMBER: u64 = 0xD7;
/// EBML SeekHead element ID.
const SEEK_HEAD: u64 = 0x114D_9B74;
/// EBML Cues element ID.
const CUES: u64 = 0x1C53_BB6B;
/// EBML MuxingApp element ID.
const MUXING_APP: u64 = 0x4D80;
/// EBML TrackUID element ID.
const TRACK_UID: u64 = 0x73C5;
/// EBML SeekID element ID.
const SEEK_ID: u64 = 0x53AB;
/// EBML SeekPosition element ID.
const SEEK_POSITION: u64 = 0x53AC;
/// EBML CueTime element ID.
const CUE_TIME: u64 = 0xB3;
/// EBML CueTrackPositions element ID.
const CUE_TRACK_POSITIONS: u64 = 0xB7;
/// EBML CueTrack element ID.
const CUE_TRACK: u64 = 0xF7;
/// EBML CueClusterPosition element ID.
const CUE_CLUSTER_POSITION: u64 = 0xF1;
/// EBML TagName element ID.
const TAG_NAME: u64 = 0x45A3;
/// EBML FileUID element ID.
const FILE_UID: u64 = 0x46AE;
/// EBML EditionUID element ID.
const EDITION_UID: u64 = 0x45BC;
/// EBML ChapterUID element ID.
const CHAPTER_UID: u64 = 0x73C4;
/// EBML ChapterTimeStart element ID.
const CHAPTER_TIME_START: u64 = 0x91;
/// EBML ChapString element ID.
const CHAP_STRING: u64 = 0x85;
/// EBML WritingApp element ID.
const WRITING_APP: u64 = 0x5741;

/// One element the old refusal list named and the EBML element ID to void.
struct Case {
    /// Element the old refusal list named.
    name: &'static str,
    /// EBML element ID to replace with a Void element.
    element: u64,
}

/// Every element the old refusal list named.
const CASES: &[Case] = &[
    Case {
        name: "muxing app",
        element: MUXING_APP,
    },
    Case {
        name: "writing app",
        element: WRITING_APP,
    },
    Case {
        name: "edition uid",
        element: EDITION_UID,
    },
    Case {
        name: "track uid",
        element: TRACK_UID,
    },
    Case {
        name: "seek track id",
        element: SEEK_ID,
    },
    Case {
        name: "seek track position",
        element: SEEK_POSITION,
    },
    Case {
        name: "cue time",
        element: CUE_TIME,
    },
    Case {
        name: "cue track positions",
        element: CUE_TRACK_POSITIONS,
    },
    Case {
        name: "cue track",
        element: CUE_TRACK,
    },
    Case {
        name: "cue cluster position",
        element: CUE_CLUSTER_POSITION,
    },
    Case {
        name: "tag name",
        element: TAG_NAME,
    },
    Case {
        name: "attached file uid",
        element: FILE_UID,
    },
    Case {
        name: "chapter uid",
        element: CHAPTER_UID,
    },
    Case {
        name: "chapter time start",
        element: CHAPTER_TIME_START,
    },
    Case {
        name: "chapter display name",
        element: CHAP_STRING,
    },
];

/// Read an EBML element ID and its length.
fn read_element_id(
    data: &[u8],
    pos: usize,
) -> (u64, usize) {
    let first = *data.get(pos).expect("an element id byte");
    let mut mask: u8 = 0x80;
    let mut length: usize = 1;
    while length <= 8 && first & mask == 0 {
        mask >>= 1;
        length += 1;
    }
    assert!(length <= 8, "invalid EBML element id at {pos}");
    let mut value: u64 = 0;
    for byte in &data[pos..pos + length] {
        value = (value << 8) | u64::from(*byte);
    }
    return (value, length);
}

/// Read an EBML element size,
/// its length and whether it is unknown.
fn read_element_size(
    data: &[u8],
    pos: usize,
) -> (u64, usize, bool) {
    let first = *data.get(pos).expect("an element size byte");
    let mut mask: u8 = 0x80;
    let mut length: usize = 1;
    while length <= 8 && first & mask == 0 {
        mask >>= 1;
        length += 1;
    }
    assert!(length <= 8, "invalid EBML element size at {pos}");
    let mut value: u64 = u64::from(first & (mask - 1));
    for byte in &data[pos + 1..pos + length] {
        value = (value << 8) | u64::from(*byte);
    }
    let unknown = value == (1_u64 << (7 * length)) - 1;
    return (value, length, unknown);
}

/// Encode an EBML size in the shortest form the layout allows.
fn encode_size(value: u64) -> Vec<u8> {
    for length in 1..=8_usize {
        let maximum = (1_u64 << (7 * length)) - 2;
        if value <= maximum {
            let marker = 1_u64 << (7 * length);
            let encoded = (marker | value).to_be_bytes();
            return encoded[8 - length..].to_vec();
        }
    }
    panic!("size too large for EBML: {value}");
}

/// A Void element filling exactly `total` bytes.
fn void_bytes(total: usize) -> Vec<u8> {
    for header_length in 1..=8_usize {
        let header_total = 1 + header_length;
        let Some(payload) = total.checked_sub(header_total) else {
            continue;
        };
        let maximum = (1_u64 << (7 * header_length)) - 2;
        if u64::try_from(payload).expect("payload fits") <= maximum {
            let mut replacement: Vec<u8> = vec![u8::try_from(EBML_VOID_ID).expect("void id")];
            replacement
                .extend_from_slice(&encode_size(u64::try_from(payload).expect("payload fits")));
            replacement.resize(total, 0);
            return replacement;
        }
    }
    panic!("element too small to void: {total} bytes");
}

/// Replace every matching element in `start..end` with a Void element of its size.
fn void_elements(
    data: &mut [u8],
    start: usize,
    end: usize,
    target: u64,
) -> usize {
    let mut pos = start;
    let mut voided = 0;
    while pos < end {
        let (element_id, id_length) = read_element_id(data, pos);
        let (size, size_length, unknown) = read_element_size(data, pos + id_length);
        let data_start = pos + id_length + size_length;
        let element_end = if unknown {
            end
        } else {
            data_start + usize::try_from(size).expect("element size fits")
        };
        assert!(
            element_end <= end && element_end >= data_start,
            "element 0x{element_id:x} at {pos} overruns its parent"
        );
        if element_id == target {
            let replacement = void_bytes(element_end - pos);
            data[pos..element_end].copy_from_slice(&replacement);
            voided += 1;
        } else if MASTER_ELEMENT_IDS.contains(&element_id) {
            voided += void_elements(data, data_start, element_end, target);
        }
        pos = element_end;
    }
    return voided;
}

/// The fixture bytes with one EBML element voided.
fn bytes_without(
    base: &[u8],
    element: u64,
) -> Vec<u8> {
    let mut bytes = base.to_vec();
    let end = bytes.len();
    let count = void_elements(&mut bytes, 0, end, element);
    assert!(
        count > 0,
        "element 0x{element:02x} is absent from the fixture"
    );
    return bytes;
}

/// Probe bytes with Symphonia alone and the named extension.
fn probe_symphonia_bytes(
    bytes: Vec<u8>,
    extension: &str,
) -> Result<(), Error> {
    let stream = MediaSourceStream::new(Box::new(std::io::Cursor::new(bytes)), Default::default());
    let mut hint = Hint::new();
    hint.with_extension(extension);
    let format = symphonia::default::get_probe().probe(
        &hint,
        stream,
        FormatOptions::default(),
        MetadataOptions::default(),
    )?;
    drop(format);
    return Ok(());
}

/// The committed invented Matroska fixture.
fn base_fixture() -> PathBuf {
    return crate::test_fixture::fixture("invented-matroska.mka");
}

/// Write bytes under the build folder so the player can open them by path.
fn written_file(
    name: &str,
    bytes: &[u8],
) -> PathBuf {
    let folder = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("target/test-tracks/mended");
    std::fs::create_dir_all(&folder).expect("a folder for mended tracks");
    let path = folder.join(name);
    std::fs::write(&path, bytes).expect("the mended track is written");
    return path;
}

/// The largest absolute sample of every chunk.
fn decode_peak(source: &mut dyn Source) -> f32 {
    let mut peak: f32 = 0.0;
    loop {
        let chunk = source.next_chunk().expect("the track decodes");
        if chunk.is_empty() {
            return peak;
        }
        for sample in chunk {
            peak = peak.max(sample.abs());
        }
    }
}

/// The samples from where the source stands to its end.
fn rest(source: &mut dyn Source) -> Vec<f32> {
    let mut samples: Vec<f32> = Vec::new();
    loop {
        let chunk = source.next_chunk().expect("the track decodes");
        if chunk.is_empty() {
            return samples;
        }
        samples.extend(chunk);
    }
}

/// Every voided element still opens and plays through Symphonia alone,
/// and the invented fixture without the fault is the control.
#[test]
fn each_mended_matroska_element_opens_and_plays_without_ffmpeg() {
    let base_path = base_fixture();
    let base_bytes = std::fs::read(&base_path).expect("the invented fixture");
    probe_symphonia_bytes(base_bytes.clone(), "mkv").expect("the control fixture is read");
    let mut base_source = open(&base_path).expect("the control fixture opens");
    let base_spec = base_source.spec();
    let base_peak = decode_peak(base_source.as_mut());
    assert!(base_peak > 0.0, "the control fixture has sound");
    let base_full = crate::truepeak::resolve_full(&base_path).expect("control full peak");
    let base_current = crate::truepeak::resolve_current(&base_path).expect("control current peak");
    for (index, case) in CASES.iter().enumerate() {
        let broken = bytes_without(&base_bytes, case.element);
        probe_symphonia_bytes(broken.clone(), "mkv").unwrap_or_else(|error| {
            panic!(
                "Symphonia reads the file without its {}: {error}",
                case.name
            )
        });
        let path = written_file(&format!("mended-{index}.mka"), &broken);
        let mut source = open(&path)
            .unwrap_or_else(|error| panic!("the file without its {} opens: {error}", case.name));
        assert!(
            !source.prefers_sequential_analysis(),
            "the file without its {} uses Symphonia, not FFmpeg",
            case.name
        );
        let spec = source.spec();
        assert_eq!(
            (spec.rate, spec.channels),
            (base_spec.rate, base_spec.channels),
            "the file without its {} keeps the control format",
            case.name
        );
        assert!(
            (spec.duration_secs - INVENTED_DURATION_SECS).abs() < 0.05,
            "the file without its {} reports its duration: {} against {INVENTED_DURATION_SECS}",
            case.name,
            spec.duration_secs
        );
        let peak = decode_peak(source.as_mut());
        assert!(
            (peak - base_peak).abs() < 1e-5,
            "the file without its {} has peak {peak} instead of {base_peak}",
            case.name
        );
        let half = spec.duration_secs / 2.0;
        source
            .seek(half)
            .unwrap_or_else(|error| panic!("the file without its {} seeks: {error}", case.name));
        let after_seek = rest(source.as_mut());
        assert!(
            !after_seek.is_empty(),
            "the file without its {} has sound after a seek",
            case.name
        );
        assert!(
            after_seek.iter().all(|sample| return sample.is_finite()),
            "the file without its {} gives finite sound after a seek",
            case.name
        );
        drop(source);
        let full = crate::truepeak::resolve_full(&path).expect("full peak measurement");
        assert!(
            (full.measured_peak - base_full.measured_peak).abs() < 1e-4,
            "the file without its {} full peak {} instead of {}",
            case.name,
            full.measured_peak,
            base_full.measured_peak
        );
        let current = crate::truepeak::resolve_current(&path).expect("current peak measurement");
        assert!(
            (current.measured_peak - base_current.measured_peak).abs() < 1e-4,
            "the file without its {} current peak {} instead of {}",
            case.name,
            current.measured_peak,
            base_current.measured_peak
        );
    }
}

/// An element a player needs keeps the file refused,
/// and a truncated file stays refused too.
#[test]
fn a_damaged_file_stays_refused() {
    let base = std::fs::read(base_fixture()).expect("the invented fixture");
    let missing_track_number = bytes_without(&base, TRACK_NUMBER);
    let error = probe_symphonia_bytes(missing_track_number.clone(), "mkv")
        .expect_err("Symphonia refuses a missing track number");
    let Error::DecodeError(answer) = error else {
        panic!("missing TrackNumber gave `{error:?}`");
    };
    assert_eq!(answer, "mkv: missing track number");
    let path = written_file("missing-track-number.mka", &missing_track_number);
    let opened = open(&path);
    let open_error = opened.err().expect("a needed element must not open");
    match open_error {
        PlayerError::Decode(Error::DecodeError(reported)) => {
            assert_eq!(reported, "mkv: missing track number");
        }
        other => panic!("a needed element gave {other:?}"),
    }
    let truncated = &base[..base.len() / 2];
    let truncated_path = written_file("truncated.mka", truncated);
    assert!(
        open(&truncated_path).is_err(),
        "a truncated file stays refused"
    );
}

/// A Matroska file with junk after its Segment header before Tracks is read by Symphonia.
#[test]
fn matroska_with_junk_before_tracks_is_read_by_symphonia() {
    let base_path = base_fixture();
    let base = std::fs::read(&base_path).expect("the invented Matroska fixture");
    let broken = matroska_with_junk_before_tracks(&base);
    probe_symphonia_bytes(broken.clone(), "mkv")
        .expect("Symphonia resyncs past the junk to Tracks");
    let path = written_file("junk-segment.mka", &broken);
    let mut base_source = open(&base_path).expect("the control fixture opens");
    let base_peak = decode_peak(base_source.as_mut());
    let base_full = crate::truepeak::resolve_full(&base_path).expect("control full peak");
    let base_current = crate::truepeak::resolve_current(&base_path).expect("control current peak");
    let mut source = open(&path).expect("the junk Segment Matroska opens");
    assert!(!source.prefers_sequential_analysis());
    let spec = source.spec();
    let peak = decode_peak(source.as_mut());
    assert!((peak - base_peak).abs() < 1e-5);
    source
        .seek(spec.duration_secs / 2.0)
        .expect("the junk Segment Matroska seeks");
    let after_seek = rest(source.as_mut());
    assert!(!after_seek.is_empty());
    assert!(after_seek.iter().all(|sample| return sample.is_finite()));
    drop(source);
    let full = crate::truepeak::resolve_full(&path).expect("full peak measurement");
    let current = crate::truepeak::resolve_current(&path).expect("current peak measurement");
    assert!((full.measured_peak - base_full.measured_peak).abs() < 1e-4);
    assert!((current.measured_peak - base_current.measured_peak).abs() < 1e-4);
}

/// A Matroska file with junk after an unknown-size Segment header.
fn matroska_with_junk_before_tracks(base: &[u8]) -> Vec<u8> {
    // A recording that was never finished has a Segment of unknown size.
    // Offsets inside SeekHead and Cues would be stale after the junk insertion.
    let without_pointers = bytes_without(&bytes_without(base, SEEK_HEAD), CUES);
    assert_eq!(&without_pointers[40..44], &[0x18, 0x53, 0x80, 0x67]);
    let (_, size_length, unknown) = read_element_size(&without_pointers, 44);
    assert!(
        !unknown && size_length == 8,
        "the fixture has an 8-byte Segment size"
    );
    let junk: Vec<u8> = std::iter::repeat_n(0x0a, 134).collect();
    let mut bytes = Vec::new();
    bytes.extend_from_slice(&without_pointers[..44]);
    bytes.extend_from_slice(&[0x01, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff]);
    bytes.extend_from_slice(&junk);
    bytes.extend_from_slice(&without_pointers[52..]);
    let (_, _, still_unknown) = read_element_size(&bytes, 44);
    assert!(
        still_unknown,
        "the junk fixture has an unknown-size Segment"
    );
    return bytes;
}

/// A place in the second complete cluster of the unfinished recording.
const UNFINISHED_FORWARD_PLACE_SECS: f64 = 0.3;
/// A place in the first complete cluster of the unfinished recording.
const UNFINISHED_BACK_PLACE_SECS: f64 = 0.1;

/// An unfinished recording plays,
/// jumps forward and back,
/// and ends without an error.
#[test]
fn unfinished_matroska_plays_jumps_and_ends_without_an_error() {
    let path = crate::test_fixture::fixture("unfinished-matroska.mka");
    let bytes = std::fs::read(&path).expect("the unfinished recording fixture");
    probe_symphonia_bytes(bytes, "mkv").expect("Symphonia opens the unfinished recording");
    let mut source = open(&path).expect("the unfinished recording opens");
    assert!(!source.prefers_sequential_analysis());
    let spec = source.spec();
    assert_eq!((spec.rate, spec.channels), (8_000, 1));
    assert!(
        !source
            .next_chunk()
            .expect("the unfinished recording plays")
            .is_empty(),
        "the unfinished recording gives sound at its start"
    );
    source
        .seek(UNFINISHED_FORWARD_PLACE_SECS)
        .expect("a jump forward lands");
    let after_forward = source
        .next_chunk()
        .expect("the unfinished recording plays after the forward jump");
    assert!(!after_forward.is_empty());
    source
        .seek(UNFINISHED_BACK_PLACE_SECS)
        .expect("a jump back lands");
    let after_back = source
        .next_chunk()
        .expect("the unfinished recording plays after the back jump");
    assert!(!after_back.is_empty());
    loop {
        let chunk = source
            .next_chunk()
            .expect("the unfinished recording ends without an error");
        if chunk.is_empty() {
            break;
        }
        assert!(chunk.iter().all(|sample| return sample.is_finite()));
    }
}

/// A WAV with IMA ADPCM 3 bits plays through Symphonia.
#[test]
fn wav_ima_adpcm_3_bits_plays_without_ffmpeg() {
    let path = crate::test_fixture::fixture("invented-ima-adpcm-3bits.wav");
    let bytes = std::fs::read(&path).expect("the IMA ADPCM fixture");
    probe_symphonia_bytes(bytes.clone(), "wav").expect("Symphonia reads 3-bit IMA ADPCM");
    let mut source = open(&path).expect("IMA 3 bits opens");
    assert!(!source.prefers_sequential_analysis());
    let spec = source.spec();
    assert_eq!(spec.rate, 44_100);
    assert_eq!(spec.channels, 2);
    let peak = decode_peak(source.as_mut());
    assert!(peak > 0.0 && peak <= 1.0);
    drop(source);
    let mut seeking = open(&path).expect("IMA 3 bits opens again for its seek");
    seeking
        .seek(spec.duration_secs / 2.0)
        .expect("IMA 3 bits seeks");
    let after_seek = rest(seeking.as_mut());
    assert!(!after_seek.is_empty());
    assert!(after_seek.iter().all(|sample| return sample.is_finite()));
    let full = crate::truepeak::resolve_full(&path).expect("full peak measurement");
    let current = crate::truepeak::resolve_current(&path).expect("current peak measurement");
    assert!(full.measured_peak.is_finite() && full.measured_peak > 0.0);
    assert!(current.measured_peak.is_finite() && current.measured_peak > 0.0);
    let truncated = bytes[..200].to_vec();
    let damaged = written_file("truncated-ima-3-bits.wav", &truncated);
    let played = match open(&damaged) {
        Ok(mut opened) => match opened.next_chunk() {
            Ok(chunk) => !chunk.is_empty(),
            Err(_) => false,
        },
        Err(_) => false,
    };
    assert!(!played, "a truncated IMA WAV gives no playable sound");
}

/// The number FFmpeg gives the one sound track of a FLAC file.
const FLAC_STREAM_ID: u32 = 0;

/// The committed loud 32-bit mid-side stereo FLAC fixture.
fn flac_32_bit_fixture() -> PathBuf {
    return crate::test_fixture::fixture("loud-32-bit-mid-side.flac");
}

/// What:
/// open a real FLAC with the same demuxer and constructor as playback.
/// Why:
/// retain the concrete source so a fallback is visible even if it produces identical PCM.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const format = probe(fixture(name));
/// const track = format.firstTrackKnownCodec("audio");
/// return new SymphoniaSource(format, track, track.id);
/// ```
fn flac_source(name: &str) -> super::SymphoniaSource {
    // The reader sees a real file, including any picture metadata.
    let file = std::fs::File::open(crate::test_fixture::fixture(name)).expect("FLAC recording");
    let media = MediaSourceStream::new(Box::new(file), Default::default());
    let mut hint = Hint::new();
    hint.with_extension("flac");
    // Use the same default format and metadata handling as the player.
    let format = symphonia::default::get_probe()
        .probe(
            &hint,
            media,
            FormatOptions::default(),
            MetadataOptions::default(),
        )
        .expect("FLAC reader");
    // Own the track so the source can take ownership of the reader.
    let track = format
        .first_track_known_codec(symphonia::core::formats::TrackType::Audio)
        .expect("audio track")
        .clone();
    let id = track.id;
    return super::SymphoniaSource::new(format, track, id).expect("playable FLAC");
}

/// No supported FLAC fixture should need a second audio decoder,
/// including after seeking.
#[test]
fn shared_flac_decodes_every_player_recording_without_fallback() {
    for name in [
        "tone.flac",
        "tone-cover.flac",
        "seek.flac",
        "loud-32-bit-mid-side.flac",
        "invented-flac-768khz.flac",
    ] {
        let mut source = flac_source(name);
        // The first packet is decoded during open and cached for playback.
        assert!(
            source.flac.is_some() && source.decoder.is_none(),
            "{name} opened"
        );
        // Drain every packet so the last partial block is checked too.
        let samples = rest(&mut source);
        assert!(
            !samples.is_empty() && source.decoder.is_none(),
            "{name} played"
        );
        // Reopen the beginning through the same reader's seek path.
        source.seek(0.0).expect("seek back to the start");
        assert_eq!(rest(&mut source), samples, "{name} replay");
        assert!(
            source.decoder.is_none(),
            "{name} remained on the shared decoder"
        );
    }
}

/// Force just the shared layout check to fail.
/// The original reader must still supply
/// that very packet to the fallback,
/// without repeating or losing any samples.
#[test]
fn unsupported_flac_packet_starts_the_fallback_on_the_same_bytes() {
    let mut reference = flac_source("tone.flac");
    let expected = rest(&mut reference);
    let mut source = flac_source("tone.flac");
    assert!(source.decoder.is_none());
    // The stream is stereo. A mono layout cannot accept its subsequent packets.
    let (stream, _) = source.flac.as_mut().expect("shared layout");
    stream.channels = 1;
    assert_eq!(rest(&mut source), expected);
    assert!(source.decoder.is_some());
    // Restore the stereo layout and reset an initialized fallback along with the packet reader.
    source.flac.as_mut().expect("shared layout").0.channels = 2;
    source.seek(0.0).expect("seek with a fallback decoder");
    assert_eq!(rest(&mut source), expected);
}

/// A 32-bit mid-side FLAC decodes near full scale through the shared Rust decoder,
/// seeks,
/// and measures the same peak both ways.
#[test]
fn flac_32_bit_plays_without_ffmpeg() {
    let path = flac_32_bit_fixture();
    let bytes = std::fs::read(&path).expect("the 32-bit FLAC fixture");
    probe_symphonia_bytes(bytes, "flac").expect("Symphonia reads the 32-bit FLAC");
    let mut source = open(&path).expect("the 32-bit FLAC fixture opens");
    assert!(!source.prefers_sequential_analysis());
    let spec = source.spec();
    assert_eq!(spec.rate, 48_000);
    assert_eq!(spec.channels, 2);
    let peak = decode_peak(source.as_mut());
    assert!(
        peak > 0.9 && peak <= 1.0,
        "the loud fixture decodes near full scale, got {peak}"
    );
    let mut seeking = open(&path).expect("the 32-bit FLAC opens again for its seek");
    seeking.seek(0.1).expect("the 32-bit FLAC seeks");
    let after_seek = rest(seeking.as_mut());
    assert!(
        !after_seek.is_empty(),
        "the 32-bit FLAC has sound after a seek"
    );
    assert!(
        after_seek.iter().all(|sample| return sample.is_finite()),
        "the 32-bit FLAC gives finite sound after a seek"
    );
    drop(seeking);
    let full = crate::truepeak::resolve_full(&path).expect("full peak measurement");
    let current = crate::truepeak::resolve_current(&path).expect("current peak measurement");
    assert!(full.measured_peak > 0.9 && full.measured_peak <= 1.0);
    assert!(current.measured_peak > 0.9 && current.measured_peak <= 1.0);
    assert!(
        (full.measured_peak - current.measured_peak).abs() < 1e-4,
        "full peak {} and current peak {} agree",
        full.measured_peak,
        current.measured_peak
    );
    if super::ffmpeg::installed_ffmpeg().is_none() {
        tracing::warn!("no FFmpeg is installed, so the sample-by-sample comparison is skipped");
        return;
    }
    let mut reference = super::ffmpeg::open(
        &path,
        super::ffmpeg::Selection::container_track("flac", FLAC_STREAM_ID, spec.duration_secs),
        super::PlayerError::Unsupported("the 32-bit FLAC reference".to_string()),
    )
    .expect("FFmpeg opens the 32-bit FLAC reference");
    let mut expected = rest(reference.as_mut());
    let decoded = rest(open(&path).expect("the 32-bit FLAC opens again").as_mut());
    assert_eq!(
        decoded.len(),
        expected.len(),
        "sample count differs from FFmpeg"
    );
    let worst = decoded
        .iter()
        .zip(expected.iter_mut())
        .map(|(one, other)| return (one - *other).abs())
        .fold(0.0_f32, f32::max);
    assert!(
        worst <= 1e-4,
        "a 32-bit FLAC sample differs from FFmpeg by {worst}"
    );
    assert!(
        expected.iter().any(|sample| return sample.abs() > 0.9),
        "the reference has loud samples"
    );
}

/// Symphonia reads the 768 kHz container and the shared Rust decoder plays its packets.
#[test]
fn flac_768khz_is_read_by_symphonia_and_plays_without_ffmpeg() {
    let path = crate::test_fixture::fixture("invented-flac-768khz.flac");
    let bytes = std::fs::read(&path).expect("the 768 kHz fixture");
    probe_symphonia_bytes(bytes, "flac").expect("Symphonia reads 768 kHz FLAC");
    let mut source = open(&path).expect("the 768 kHz FLAC opens");
    assert!(!source.prefers_sequential_analysis());
    let spec = source.spec();
    assert_eq!(spec.rate, 768_000);
    assert_eq!(spec.channels, 2);
    let peak = decode_peak(source.as_mut());
    assert!(peak > 0.0 && peak <= 1.0);
    let mut seeking = open(&path).expect("the 768 kHz FLAC opens again for its seek");
    seeking
        .seek(spec.duration_secs / 2.0)
        .expect("the 768 kHz FLAC seeks");
    let after_seek = rest(seeking.as_mut());
    assert!(!after_seek.is_empty());
    assert!(after_seek.iter().all(|sample| return sample.is_finite()));
    drop(seeking);
    let full = crate::truepeak::resolve_full(&path).expect("full peak measurement");
    let current = crate::truepeak::resolve_current(&path).expect("current peak measurement");
    assert!(full.measured_peak.is_finite() && full.measured_peak > 0.0);
    assert!(current.measured_peak.is_finite() && current.measured_peak > 0.0);
}
