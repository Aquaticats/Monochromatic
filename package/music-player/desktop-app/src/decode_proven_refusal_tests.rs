//! Each proven refusal is refused by Symphonia,
//! plays,
//! seeks and measures the same peak through the installed FFmpeg.
//! The invented Matroska fixture carries every listed element once;
//! a void element removes one of them without moving any offset.

use std::path::PathBuf;

use super::{
    PROVEN_REFUSALS,
    ProvenRefusal,
    RefusalFormat,
    RefusalKind,
    proof_heading,
    proven_refusal,
};
use crate::decode::{
    Error,
    PlayerError,
    Source,
    SymphoniaSource,
    ffmpeg,
    open,
};
use symphonia::core::codecs::audio::AudioCodecParameters;
use symphonia::core::formats::well_known::{
    FORMAT_ID_FLAC,
    FORMAT_ID_MKV,
};
use symphonia::core::formats::{
    FormatOptions,
    TrackType,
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
/// EBML MuxingApp element ID.
const MUXING_APP: u64 = 0x4D80;
/// EBML TrackUID element ID from the proof page.
const TRACK_UID: u64 = 0x73C5;
/// EBML SeekID element ID from the proof page.
const SEEK_ID: u64 = 0x53AB;
/// EBML SeekPosition element ID from the proof page.
const SEEK_POSITION: u64 = 0x53AC;
/// EBML CueTime element ID from the proof page.
const CUE_TIME: u64 = 0xB3;
/// EBML CueTrackPositions element ID from the proof page.
const CUE_TRACK_POSITIONS: u64 = 0xB7;
/// EBML CueTrack element ID from the proof page.
const CUE_TRACK: u64 = 0xF7;
/// EBML CueClusterPosition element ID from the proof page.
const CUE_CLUSTER_POSITION: u64 = 0xF1;
/// EBML TagName element ID from the proof page.
const TAG_NAME: u64 = 0x45A3;
/// EBML FileUID element ID from the proof page.
const FILE_UID: u64 = 0x46AE;
/// EBML EditionUID element ID from the proof page.
const EDITION_UID: u64 = 0x45BC;
/// EBML ChapterUID element ID from the proof page.
const CHAPTER_UID: u64 = 0x73C4;
/// EBML ChapterTimeStart element ID from the proof page.
const CHAPTER_TIME_START: u64 = 0x91;
/// EBML ChapString element ID from the proof page.
const CHAP_STRING: u64 = 0x85;
/// EBML WritingApp element ID.
const WRITING_APP: u64 = 0x5741;

/// One listed answer and the invented Matroska element whose absence gives it.
struct Case {
    /// Exact Symphonia error text for the missing element.
    answer: &'static str,
    /// EBML element ID to replace with a Void element.
    element: u64,
}

/// The element for each entry in the proof page,
/// in the same order as `PROVEN_REFUSALS`.
const CASES: &[Case] = &[
    Case {
        answer: "mkv: missing info muxing app",
        element: MUXING_APP,
    },
    Case {
        answer: "mkv: missing info writing app",
        element: WRITING_APP,
    },
    Case {
        answer: "mkv: missing edition uid",
        element: EDITION_UID,
    },
    Case {
        answer: "mkv: missing track uid",
        element: TRACK_UID,
    },
    Case {
        answer: "mkv: missing seek track id",
        element: SEEK_ID,
    },
    Case {
        answer: "mkv: missing seek track position",
        element: SEEK_POSITION,
    },
    Case {
        answer: "mkv: missing time in cue",
        element: CUE_TIME,
    },
    Case {
        answer: "mkv: missing positions in cue",
        element: CUE_TRACK_POSITIONS,
    },
    Case {
        answer: "mkv: missing track in cue track positions",
        element: CUE_TRACK,
    },
    Case {
        answer: "mkv: missing position in cue track positions",
        element: CUE_CLUSTER_POSITION,
    },
    Case {
        answer: "mkv: missing tag name",
        element: TAG_NAME,
    },
    Case {
        answer: "mkv: missing attached file uid",
        element: FILE_UID,
    },
    Case {
        answer: "mkv: missing chapter uid",
        element: CHAPTER_UID,
    },
    Case {
        answer: "mkv: missing chapter atom time start",
        element: CHAPTER_TIME_START,
    },
    Case {
        answer: "mkv: missing chapter display name",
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

/// Probe bytes with Symphonia alone,
/// without the player's FFmpeg fallback.
fn probe_symphonia(bytes: Vec<u8>) -> Result<(), Error> {
    let stream = MediaSourceStream::new(Box::new(std::io::Cursor::new(bytes)), Default::default());
    let mut hint = Hint::new();
    hint.with_extension("mkv");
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

/// Write bytes under the build folder so FFmpeg can read them by path.
fn written_file(
    name: &str,
    bytes: &[u8],
) -> PathBuf {
    let folder = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("target/test-tracks/refusals");
    std::fs::create_dir_all(&folder).expect("a folder for refused tracks");
    let path = folder.join(name);
    std::fs::write(&path, bytes).expect("the refused track is written");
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

/// Every answer is on the proof page under the heading the list names.
#[test]
fn proof_page_holds_each_listed_refusal_and_its_heading() {
    let matroska_answers: Vec<&ProvenRefusal> = PROVEN_REFUSALS
        .iter()
        .filter(|entry| {
            return entry.format == RefusalFormat::Matroska && entry.listed_answer().is_some();
        })
        .collect();
    assert_eq!(
        matroska_answers.len(),
        CASES.len() + 1,
        "every proven Matroska answer has one invented fixture case"
    );
    for case in CASES {
        let found = matroska_answers
            .iter()
            .any(|entry| return entry.listed_answer() == Some(case.answer));
        assert!(found, "the Matroska answer `{}` is listed", case.answer);
    }
    assert!(
        PROVEN_REFUSALS.iter().any(|entry| {
            return entry.format == RefusalFormat::Flac
                && entry.listed_answer() == Some("flac: stream sample rate out of bounds");
        }),
        "the FLAC 768 kHz answer entry is on the list"
    );
    for (format, words) in [
        (RefusalFormat::Matroska, "mkv: missing Tracks element"),
        (
            RefusalFormat::Wave,
            "wav: bits per sample for fmt_adpcm must be 4 bits",
        ),
    ] {
        assert!(
            PROVEN_REFUSALS.iter().any(|entry| {
                return entry.format == format && entry.listed_answer() == Some(words);
            }),
            "the `{words}` answer entry is on the list"
        );
    }
    assert!(
        PROVEN_REFUSALS
            .iter()
            .any(|entry| return entry.format == RefusalFormat::Flac
                && entry.listed_answer().is_none()),
        "the FLAC 32-bit file-fact entry is on the list"
    );
    assert!(
        !PROVEN_REFUSALS
            .iter()
            .any(|entry| return entry
                .listed_answer()
                .is_some_and(|answer| return answer.contains("missing track number")
                    || answer.contains("missing codec id")
                    || answer.contains("free bit-rate"))),
        "an element a player needs or the ambiguous free bit-rate answer is not on the list"
    );
    for entry in PROVEN_REFUSALS {
        let page_path = PathBuf::from(env!("CARGO_MANIFEST_DIR"))
            .join("../../..")
            .join(entry.proof.page);
        let page = std::fs::read_to_string(&page_path).expect("the proof page is readable");
        if let Some(answer) = entry.listed_answer() {
            assert!(page.contains(answer), "the proof page lacks `{answer}`");
        }
        let heading = proof_heading(entry.proof);
        assert!(
            page.contains(heading),
            "the proof page lacks the heading `{heading}`"
        );
    }
    let matroska_page = PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .join("../../..")
        .join(PROVEN_REFUSALS[0].proof.page);
    let page = std::fs::read_to_string(&matroska_page).expect("the proof page is readable");
    assert!(
        page.contains("`mkv: missing track number`"),
        "the control refused element is on the proof page"
    );
}

/// A file-fact entry of the second kind matches only its declared format and facts.
#[test]
fn a_file_fact_entry_matches_the_declared_format_and_facts() {
    let entry = PROVEN_REFUSALS
        .iter()
        .find(|entry| return entry.format == RefusalFormat::Flac && entry.listed_answer().is_none())
        .expect("the FLAC 32-bit file-fact entry is on the list");
    let RefusalKind::FileSaysWronglyDecoded {
        bits_per_sample,
    } = entry.kind
    else {
        panic!("the FLAC entry is a file-fact entry");
    };
    assert_eq!(bits_per_sample, 32);
    let audio_32 = AudioCodecParameters {
        bits_per_sample: Some(32),
        sample_rate: Some(44_100),
        ..Default::default()
    };
    let audio_96 = AudioCodecParameters {
        bits_per_sample: Some(32),
        sample_rate: Some(96_000),
        ..Default::default()
    };
    let audio_16 = AudioCodecParameters {
        bits_per_sample: Some(16),
        sample_rate: Some(44_100),
        ..Default::default()
    };
    let audio_none = AudioCodecParameters::default();
    assert!(entry.matches_file(FORMAT_ID_FLAC, &audio_32));
    assert!(entry.matches_file(FORMAT_ID_FLAC, &audio_96));
    assert!(!entry.matches_file(FORMAT_ID_FLAC, &audio_16));
    assert!(!entry.matches_file(FORMAT_ID_FLAC, &audio_none));
    assert!(!entry.matches_file(FORMAT_ID_MKV, &audio_32));
    assert!(!entry.names_answer("mkv: missing info muxing app"));
    assert_eq!(entry.listed_answer(), None);
}

/// Symphonia refuses each invented variant with the exact listed words.
/// When a later Symphonia reads one of these files,
/// this test fails and that entry is removed from `decode_refusals.rs`.
#[test]
fn every_proven_refusal_is_refused_by_symphonia_with_its_exact_words() {
    let base = std::fs::read(base_fixture()).expect("the invented fixture");
    probe_symphonia(base.clone()).expect("the control fixture is read by Symphonia");
    for case in CASES {
        let broken = bytes_without(&base, case.element);
        let error = match probe_symphonia(broken) {
            Ok(()) => panic!(
                "Symphonia now reads the fixture for `{}`; remove that entry from the proven list",
                case.answer
            ),
            Err(error) => error,
        };
        let Error::DecodeError(answer) = error else {
            panic!(
                "Symphonia answered `{error:?}` for `{}` instead of its listed words",
                case.answer
            );
        };
        assert_eq!(
            answer, case.answer,
            "the answer for element 0x{:02x} changed",
            case.element
        );
        assert!(
            proven_refusal(&Error::DecodeError(answer)).is_some(),
            "the answer `{answer}` is on the list"
        );
    }
}

/// Each proven refusal plays,
/// seeks and measures the same peak as the fixture without the fault.
#[test]
fn each_proven_refusal_plays_seeks_and_measures_the_same_peak() {
    let base_path = base_fixture();
    let base_bytes = std::fs::read(&base_path).expect("the invented fixture");
    if ffmpeg::installed_ffmpeg().is_none() {
        tracing::warn!("no FFmpeg is installed, so the refusal fallback cannot run");
        return;
    }
    let mut base_source = open(&base_path).expect("the control fixture opens");
    let base_spec = base_source.spec();
    let base_peak = decode_peak(base_source.as_mut());
    assert!(base_peak > 0.0, "the control fixture has sound");
    let base_full = crate::truepeak::resolve_full(&base_path).expect("control full peak");
    let base_current = crate::truepeak::resolve_current(&base_path).expect("control current peak");
    for (index, case) in CASES.iter().enumerate() {
        let path = written_file(
            &format!("refusal-{index}.mka"),
            &bytes_without(&base_bytes, case.element),
        );
        let mut source = open(&path).unwrap_or_else(|error| {
            panic!("`{}` should open through FFmpeg: {error}", case.answer)
        });
        assert!(
            source.prefers_sequential_analysis(),
            "`{}` uses the sequential FFmpeg source",
            case.answer
        );
        let spec = source.spec();
        assert_eq!(
            (spec.rate, spec.channels),
            (base_spec.rate, base_spec.channels),
            "`{}` keeps the control format",
            case.answer
        );
        assert!(
            (spec.duration_secs - INVENTED_DURATION_SECS).abs() < 0.05,
            "`{}` reports its duration from FFmpeg: {} against {INVENTED_DURATION_SECS}",
            case.answer,
            spec.duration_secs
        );
        let peak = decode_peak(source.as_mut());
        assert!(
            (peak - base_peak).abs() < 1e-5,
            "`{}` has peak {peak} instead of {base_peak}",
            case.answer
        );
        let half = spec.duration_secs / 2.0;
        source
            .seek(half)
            .unwrap_or_else(|error| panic!("`{}` seeks: {error}", case.answer));
        let after_seek = rest(source.as_mut());
        assert!(
            !after_seek.is_empty(),
            "`{}` has sound after a seek",
            case.answer
        );
        assert!(
            after_seek.iter().all(|sample| return sample.is_finite()),
            "`{}` gives finite sound after a seek",
            case.answer
        );
        drop(source);
        let full = crate::truepeak::resolve_full(&path).expect("full peak measurement");
        assert!(
            (full.measured_peak - base_full.measured_peak).abs() < 1e-4,
            "`{}` full peak {} instead of {}",
            case.answer,
            full.measured_peak,
            base_full.measured_peak
        );
        let current = crate::truepeak::resolve_current(&path).expect("current peak measurement");
        assert!(
            (current.measured_peak - base_current.measured_peak).abs() < 1e-4,
            "`{}` current peak {} instead of {}",
            case.answer,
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
    let error = probe_symphonia(missing_track_number.clone())
        .expect_err("Symphonia refuses a missing track number");
    let Error::DecodeError(answer) = error else {
        panic!("missing TrackNumber gave `{error:?}`");
    };
    assert_eq!(answer, "mkv: missing track number");
    assert!(
        proven_refusal(&Error::DecodeError(answer)).is_none(),
        "a needed element is not on the proven list"
    );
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

/// Names beginning with `-` and names with quotes and Japanese letters reach FFmpeg safely.
#[test]
fn refused_file_names_with_dash_quotes_and_japanese_letters_open() {
    if ffmpeg::installed_ffmpeg().is_none() {
        tracing::warn!("no FFmpeg is installed, so the named files cannot fall back");
        return;
    }
    let base = std::fs::read(base_fixture()).expect("the invented fixture");
    let broken = bytes_without(&base, MUXING_APP);
    for name in ["-begins-with-dash.mka", "引用'と'日本語.mka"] {
        let path = written_file(name, &broken);
        assert_eq!(
            path.file_name()
                .and_then(std::ffi::OsStr::to_str)
                .expect("the test name is text"),
            name
        );
        let mut source = open(&path)
            .unwrap_or_else(|error| panic!("`{name}` should open through FFmpeg: {error}"));
        assert!(
            decode_peak(source.as_mut()) > 0.0,
            "`{name}` plays through FFmpeg"
        );
    }
}

/// The committed loud 32-bit mid-side stereo FLAC fixture.
fn flac_32_bit_fixture() -> PathBuf {
    return crate::test_fixture::fixture("loud-32-bit-mid-side.flac");
}

/// Decode the FLAC fixture with Symphonia alone,
/// without the player's FFmpeg fallback.
fn symphonias_own_flac_peak(path: &PathBuf) -> f32 {
    let file = std::fs::File::open(path).expect("the 32-bit FLAC fixture opens");
    let stream = MediaSourceStream::new(Box::new(file), Default::default());
    let mut hint = Hint::new();
    hint.with_extension("flac");
    let format = symphonia::default::get_probe()
        .probe(
            &hint,
            stream,
            FormatOptions::default(),
            MetadataOptions::default(),
        )
        .expect("Symphonia probes the 32-bit FLAC fixture");
    let (track, track_id) = {
        let track = format
            .first_track_known_codec(TrackType::Audio)
            .expect("the FLAC fixture has an audio track");
        (track.clone(), track.id)
    };
    let mut source =
        SymphoniaSource::new(format, track, track_id).expect("Symphonia starts its FLAC decoder");
    return decode_peak(&mut source);
}

/// A 32-bit FLAC goes to the installed FFmpeg for playing and measuring;
/// without FFmpeg it plays as Symphonia does today.
#[test]
fn flac_32_bit_plays_and_measures_through_ffmpeg_as_proven() {
    let path = flac_32_bit_fixture();
    let installed = ffmpeg::installed_ffmpeg().is_some();
    let mut source = open(&path).expect("the 32-bit FLAC fixture opens");
    let spec = source.spec();
    assert_eq!(spec.rate, 48_000);
    assert_eq!(spec.channels, 2);
    assert!(
        (spec.duration_secs - 0.25).abs() < 0.05,
        "the fixture reports its quarter second, got {}",
        spec.duration_secs
    );
    if !installed {
        tracing::warn!("no FFmpeg is installed, so the 32-bit FLAC keeps Symphonia's decode");
        assert!(!source.prefers_sequential_analysis());
        assert!(decode_peak(source.as_mut()) > 0.0);
        return;
    }
    assert!(
        source.prefers_sequential_analysis(),
        "the 32-bit FLAC fixture goes to the installed FFmpeg"
    );
    let peak = decode_peak(source.as_mut());
    assert!(
        peak > 0.9 && peak <= 1.0,
        "the loud fixture decodes near full scale, got {peak}"
    );
    source.seek(0.1).expect("the 32-bit FLAC seeks");
    let after_seek = rest(source.as_mut());
    assert!(
        !after_seek.is_empty(),
        "the 32-bit FLAC has sound after a seek"
    );
    assert!(
        after_seek.iter().all(|sample| return sample.is_finite()),
        "the 32-bit FLAC gives finite sound after a seek"
    );
    drop(source);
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
    let symphonia_peak = symphonias_own_flac_peak(&path);
    assert!(
        (symphonia_peak - peak).abs() > 0.01,
        "Symphonia's wrong 32-bit decode gives peak {symphonia_peak} against FFmpeg's {peak}"
    );
}

/// The committed invented 768 kHz FLAC fixture.
fn flac_768khz_fixture() -> PathBuf {
    return crate::test_fixture::fixture("invented-flac-768khz.flac");
}

/// A 768 kHz FLAC is refused by Symphonia with its exact words and opened through FFmpeg.
#[test]
fn flac_768khz_is_refused_with_its_words_and_plays_through_ffmpeg() {
    let path = flac_768khz_fixture();
    let bytes = std::fs::read(&path).expect("the 768 kHz fixture");
    let stream = MediaSourceStream::new(Box::new(std::io::Cursor::new(bytes)), Default::default());
    let mut hint = Hint::new();
    hint.with_extension("flac");
    let error = match symphonia::default::get_probe().probe(
        &hint,
        stream,
        FormatOptions::default(),
        MetadataOptions::default(),
    ) {
        Ok(_) => panic!("Symphonia refuses 768 kHz FLAC"),
        Err(probe_error) => probe_error,
    };
    let Error::DecodeError(answer) = error else {
        panic!("768 kHz FLAC gave `{error:?}`");
    };
    assert_eq!(answer, "flac: stream sample rate out of bounds");
    let entry = proven_refusal(&Error::DecodeError(answer)).expect("the FLAC answer is listed");
    assert_eq!(entry.format, RefusalFormat::Flac);
    assert_eq!(entry.listed_answer(), Some(answer));
    if ffmpeg::installed_ffmpeg().is_none() {
        tracing::warn!("no FFmpeg is installed, so the 768 kHz FLAC fallback cannot run");
        let refused = match open(&path) {
            Ok(_) => panic!("without FFmpeg the FLAC stays refused"),
            Err(refused_error) => refused_error,
        };
        assert!(matches!(
            refused,
            PlayerError::Decode(Error::DecodeError(_))
        ));
        return;
    }
    let mut source = open(&path).expect("the 768 kHz FLAC opens through FFmpeg");
    assert!(source.prefers_sequential_analysis());
    let spec = source.spec();
    assert_eq!(spec.rate, 768_000);
    assert_eq!(spec.channels, 2);
    let peak = decode_peak(source.as_mut());
    assert!(peak > 0.0 && peak <= 1.0);
    source
        .seek(spec.duration_secs / 2.0)
        .expect("the 768 kHz FLAC seeks");
    let after_seek = rest(source.as_mut());
    assert!(!after_seek.is_empty());
    assert!(after_seek.iter().all(|sample| return sample.is_finite()));
    drop(source);
    let full = crate::truepeak::resolve_full(&path).expect("full peak measurement");
    let current = crate::truepeak::resolve_current(&path).expect("current peak measurement");
    assert!(full.measured_peak.is_finite() && full.measured_peak > 0.0);
    assert!(current.measured_peak.is_finite() && current.measured_peak > 0.0);
}

/// The committed base WAV fixture.
fn base_wav_fixture() -> PathBuf {
    return crate::test_fixture::fixture("tone.wav");
}

/// A WAV whose RIFF size field is 12 bytes shorter than its chunks.
fn short_riff_wav(base: &[u8]) -> Vec<u8> {
    let mut bytes = base.to_vec();
    assert_eq!(&bytes[..4], b"RIFF");
    let size = u32::from_le_bytes([bytes[4], bytes[5], bytes[6], bytes[7]]);
    bytes[4..8].copy_from_slice(&(size - 12).to_le_bytes());
    return bytes;
}

/// Set a WAV's RIFF size field to its actual file length minus 8.
fn set_riff_size_to_file(bytes: &mut [u8]) {
    assert_eq!(&bytes[..4], b"RIFF");
    let actual = u32::try_from(bytes.len() - 8).expect("small WAV");
    bytes[4..8].copy_from_slice(&actual.to_le_bytes());
}

/// The committed invented IMA ADPCM 3-bit WAV fixture.
fn ima_adpcm_3_bits_fixture() -> PathBuf {
    return crate::test_fixture::fixture("invented-ima-adpcm-3bits.wav");
}

/// A Matroska file with junk after an unknown-size Segment header.
/// The junk hides the Tracks element from Symphonia's EBML scan.
fn matroska_with_junk_after_unknown_segment(base: &[u8]) -> Vec<u8> {
    assert_eq!(&base[40..44], &[0x18, 0x53, 0x80, 0x67]);
    let mut bytes = Vec::new();
    bytes.extend_from_slice(&base[..44]);
    bytes.extend_from_slice(&[0x01, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff]);
    bytes.extend(std::iter::repeat_n(0x0a, 134));
    bytes.extend_from_slice(&base[52..]);
    return bytes;
}

/// A Matroska file with junk after an unknown-size Segment header is refused with its words
/// and played through FFmpeg.
#[test]
fn matroska_missing_tracks_is_refused_with_its_words_and_plays_through_ffmpeg() {
    let base_path = base_fixture();
    let base = std::fs::read(&base_path).expect("the invented Matroska fixture");
    let broken = matroska_with_junk_after_unknown_segment(&base);
    let error = probe_symphonia(broken.clone()).expect_err("Symphonia refuses missing Tracks");
    let Error::DecodeError(answer) = error else {
        panic!("missing Tracks gave `{error:?}`");
    };
    assert_eq!(answer, "mkv: missing Tracks element");
    let entry = proven_refusal(&Error::DecodeError(answer)).expect("missing Tracks is listed");
    assert_eq!(entry.format, RefusalFormat::Matroska);
    let path = written_file("junk-segment.mka", &broken);
    if ffmpeg::installed_ffmpeg().is_none() {
        tracing::warn!("no FFmpeg is installed, so the missing Tracks fallback cannot run");
        assert!(matches!(
            open(&path),
            Err(PlayerError::Decode(Error::DecodeError(_)))
        ));
        return;
    }
    let mut base_source = open(&base_path).expect("the control fixture opens");
    let base_peak = decode_peak(base_source.as_mut());
    let base_full = crate::truepeak::resolve_full(&base_path).expect("control full peak");
    let base_current = crate::truepeak::resolve_current(&base_path).expect("control current peak");
    let mut source = open(&path).expect("missing Tracks opens through FFmpeg");
    assert!(source.prefers_sequential_analysis());
    let spec = source.spec();
    let peak = decode_peak(source.as_mut());
    assert!((peak - base_peak).abs() < 1e-5);
    source
        .seek(spec.duration_secs / 2.0)
        .expect("missing Tracks seeks");
    let after_seek = rest(source.as_mut());
    assert!(!after_seek.is_empty());
    assert!(after_seek.iter().all(|sample| return sample.is_finite()));
    drop(source);
    let full = crate::truepeak::resolve_full(&path).expect("full peak measurement");
    let current = crate::truepeak::resolve_current(&path).expect("current peak measurement");
    assert!((full.measured_peak - base_full.measured_peak).abs() < 1e-4);
    assert!((current.measured_peak - base_current.measured_peak).abs() < 1e-4);
}

/// The short RIFF answer is not listed because a truncated WAV gives it too.
#[test]
fn wav_short_riff_answer_is_not_listed_because_a_truncated_wav_gives_it_too() {
    let base_path = base_wav_fixture();
    let base = std::fs::read(&base_path).expect("the base WAV fixture");
    let broken = short_riff_wav(&base);
    let error =
        probe_symphonia_bytes(broken.clone(), "wav").expect_err("Symphonia refuses short RIFF");
    let Error::DecodeError(answer) = error else {
        panic!("short RIFF gave `{error:?}`");
    };
    assert_eq!(
        answer,
        "riff: chunk length exceeds parent (list) chunk length"
    );
    assert!(
        proven_refusal(&Error::DecodeError(answer)).is_none(),
        "the short RIFF answer is not on the list"
    );
    let path = written_file("short-riff.wav", &broken);
    assert!(
        open(&path).is_err(),
        "without a list entry the short RIFF WAV stays refused"
    );
    let mut truncated = broken[..broken.len() / 2].to_vec();
    set_riff_size_to_file(&mut truncated);
    let damaged_error = probe_symphonia_bytes(truncated.clone(), "wav")
        .expect_err("the damaged WAV is refused too");
    assert!(
        matches!(&damaged_error, Error::DecodeError(words) if *words == answer),
        "the damaged WAV gives the same words: {damaged_error:?}"
    );
    let damaged = written_file("truncated-short-riff.wav", &truncated);
    assert!(
        open(&damaged).is_err(),
        "a truncated WAV giving the short RIFF answer stays refused"
    );
}

/// A WAV with IMA ADPCM 3 bits plays through FFmpeg.
/// A truncated one cannot.
#[test]
fn wav_ima_adpcm_3_bits_is_refused_with_its_words_and_plays_through_ffmpeg() {
    let path = ima_adpcm_3_bits_fixture();
    let bytes = std::fs::read(&path).expect("the IMA ADPCM fixture");
    let error = probe_symphonia_bytes(bytes.clone(), "wav").expect_err("Symphonia refuses 3 bits");
    let Error::DecodeError(answer) = error else {
        panic!("3 bits gave `{error:?}`");
    };
    assert_eq!(answer, "wav: bits per sample for fmt_adpcm must be 4 bits");
    let entry = proven_refusal(&Error::DecodeError(answer)).expect("IMA 3 bits is listed");
    assert_eq!(entry.format, RefusalFormat::Wave);
    if ffmpeg::installed_ffmpeg().is_none() {
        tracing::warn!("no FFmpeg is installed, so the IMA ADPCM fallback cannot run");
        assert!(matches!(
            open(&path),
            Err(PlayerError::Decode(Error::DecodeError(_)))
        ));
    } else {
        let mut source = open(&path).expect("IMA 3 bits opens through FFmpeg");
        assert!(source.prefers_sequential_analysis());
        let spec = source.spec();
        assert_eq!(spec.rate, 44_100);
        assert_eq!(spec.channels, 2);
        let peak = decode_peak(source.as_mut());
        assert!(peak > 0.0 && peak <= 1.0);
        source
            .seek(spec.duration_secs / 2.0)
            .expect("IMA 3 bits seeks");
        let after_seek = rest(source.as_mut());
        assert!(!after_seek.is_empty());
        assert!(after_seek.iter().all(|sample| return sample.is_finite()));
        drop(source);
        let full = crate::truepeak::resolve_full(&path).expect("full peak measurement");
        let current = crate::truepeak::resolve_current(&path).expect("current peak measurement");
        assert!(full.measured_peak.is_finite() && full.measured_peak > 0.0);
        assert!(current.measured_peak.is_finite() && current.measured_peak > 0.0);
    }
    let truncated = bytes[..200].to_vec();
    let truncated_error = probe_symphonia_bytes(truncated.clone(), "wav")
        .expect_err("the truncated IMA WAV is refused too");
    assert!(
        matches!(&truncated_error, Error::DecodeError(words) if *words == answer),
        "the truncated IMA WAV gives the same words: {truncated_error:?}"
    );
    let damaged = written_file("truncated-ima-3-bits.wav", &truncated);
    assert!(
        open(&damaged).is_err(),
        "a truncated IMA WAV that gives the listed words is still told it cannot be played"
    );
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
