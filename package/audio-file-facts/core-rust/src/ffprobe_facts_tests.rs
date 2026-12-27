//! Tests of the conversion from FFmpeg's answers into the package's facts.

/// Import the package API under test.
use super::*;

/// What the app knows for these parser tests.
fn app() -> KnownByTheApp {
    return KnownByTheApp {
        size_bytes: Some(1_000_000),
        modified: Some("27 Dec 2026, 10:00".to_string()),
        created: None,
        duration_secs: Some(1.0),
        true_peak: "Not measured yet".to_string(),
        playback_level: "Not measured yet".to_string(),
    };
}

/// Finds one row among all groups by its heading and label.
fn find_row<'a>(
    groups: &'a [FactGroup],
    heading: &str,
    label: &str,
) -> Option<&'a FactRow> {
    for group in groups.iter() {
        if group.heading == heading {
            for row in group.rows.iter() {
                if row.label == label {
                    return Some(row);
                }
            }
        }
    }
    return None;
}

/// The ffprobe JSON for an Opus Matroska file names its format and tags.
#[test]
fn ffprobe_json_maps_matroska_opus_and_tags() {
    let text = r#"{
        "streams": [{
            "codec_name": "opus",
            "codec_type": "audio",
            "sample_fmt": "fltp",
            "sample_rate": "48000",
            "channels": 2,
            "bit_rate": "128000",
            "tags": {"title": "Stream title"}
        }],
        "format": {
            "format_name": "matroska,webm",
            "duration": "2.500000",
            "tags": {"title": "Invented title", "ARTIST": "Invented artist"}
        }
    }"#;
    let converted =
        facts_from_ffprobe_json(text, Some("mka")).expect("the JSON names a sound stream");
    assert_eq!(converted.sound_bit_rate.as_deref(), Some("128 kbps"));
    let groups = ordered_groups(Some(&converted.facts), &app());
    assert_eq!(
        find_row(&groups, "Sound", "Format").map(|row| return row.value.as_str()),
        Some("Opus in Matroska")
    );
    assert_eq!(
        find_row(&groups, "Sound", "Sample rate").map(|row| return row.value.as_str()),
        Some("48,000 Hz")
    );
    assert_eq!(
        find_row(&groups, "Sound", "Channels").map(|row| return row.value.as_str()),
        Some("2 (stereo)")
    );
    assert_eq!(
        find_row(&groups, "", "Title").map(|row| return row.value.as_str()),
        Some("Invented title; Stream title")
    );
    assert_eq!(
        find_row(&groups, "", "Artist").map(|row| return row.value.as_str()),
        Some("Invented artist")
    );
}

/// A refused 768 kHz FLAC JSON reads its raw bit depth and no sound bit rate.
#[test]
fn ffprobe_json_reads_flac_raw_bits_and_no_absent_stream_rate() {
    let text = r#"{
        "streams": [{
            "codec_name": "flac",
            "codec_type": "audio",
            "sample_fmt": "s16",
            "sample_rate": "768000",
            "channels": 2,
            "bits_per_sample": 0,
            "bits_per_raw_sample": "16"
        }],
        "format": {
            "format_name": "flac",
            "duration": "0.050000",
            "bit_rate": "3332320",
            "tags": {"encoder": "Lavf63.16.100"}
        }
    }"#;
    let converted =
        facts_from_ffprobe_json(text, Some("flac")).expect("the JSON names a sound stream");
    assert_eq!(converted.sound_bit_rate, None);
    let groups = ordered_groups(Some(&converted.facts), &app());
    assert_eq!(
        find_row(&groups, "Sound", "Format").map(|row| return row.value.as_str()),
        Some("FLAC, 16-bit")
    );
    assert_eq!(
        find_row(&groups, "Sound", "Sample rate").map(|row| return row.value.as_str()),
        Some("768,000 Hz")
    );
    assert_eq!(
        find_row(&groups, "File", "Encoder").map(|row| return row.value.as_str()),
        Some("Lavf63.16.100")
    );
}

/// An IMA ADPCM WAV JSON shows its depth and sound track bit rate.
#[test]
fn ffprobe_json_reads_adpcm_wav_depth_and_rate() {
    let text = r#"{
        "streams": [{
            "codec_name": "adpcm_ima_wav",
            "codec_type": "audio",
            "sample_fmt": "s16p",
            "sample_rate": "44100",
            "channels": 2,
            "bits_per_sample": 4,
            "bit_rate": "355224"
        }],
        "format": {"format_name": "wav", "duration": "0.300000"}
    }"#;
    let converted =
        facts_from_ffprobe_json(text, Some("wav")).expect("the JSON names a sound stream");
    assert_eq!(converted.sound_bit_rate.as_deref(), Some("355 kbps"));
    let groups = ordered_groups(Some(&converted.facts), &app());
    assert_eq!(
        find_row(&groups, "Sound", "Format").map(|row| return row.value.as_str()),
        Some("WAV, 4-bit")
    );
    assert_eq!(
        find_row(&groups, "Sound", "Channels").map(|row| return row.value.as_str()),
        Some("2 (stereo)")
    );
}

/// ffmpeg's input report gives the same format,
/// sound and tags without ffprobe.
#[test]
fn ffmpeg_report_reads_a_matroska_input() {
    let text = "Input #0, matroska,webm, from '/tmp/invented.mka':\n  Metadata:\n    title           : Invented title\n    ENCODER         : Lavf63.16.100\n  Duration: 00:00:01.00, start: 0.000000, bitrate: 133 kb/s\n  Stream #0:0: Audio: flac, 44100 Hz, stereo, s16\n    Metadata:\n      DURATION        : 00:00:01.000000000\nOutput #0, null, to 'pipe:':\n  Stream #0:0: Audio: pcm_s16le, 44100 Hz, stereo, s16, 1411 kb/s\n";
    let converted =
        facts_from_ffmpeg_report(text, Some("mka")).expect("the report names a sound stream");
    assert_eq!(converted.sound_bit_rate, None);
    let groups = ordered_groups(Some(&converted.facts), &app());
    assert_eq!(
        find_row(&groups, "Sound", "Format").map(|row| return row.value.as_str()),
        Some("FLAC in Matroska, 16-bit")
    );
    assert_eq!(
        find_row(&groups, "Sound", "Sample rate").map(|row| return row.value.as_str()),
        Some("44,100 Hz")
    );
    assert_eq!(
        find_row(&groups, "Sound", "Channels").map(|row| return row.value.as_str()),
        Some("2 (stereo)")
    );
    assert_eq!(
        find_row(&groups, "", "Title").map(|row| return row.value.as_str()),
        Some("Invented title")
    );
    assert_eq!(
        find_row(&groups, "File", "Encoder").map(|row| return row.value.as_str()),
        Some("Lavf63.16.100")
    );
    assert_eq!(
        find_row(&groups, "Other tags", "DURATION").map(|row| return row.value.as_str()),
        Some("00:00:01.000000000")
    );
}

/// ffmpeg's input report reads the sound track's own bit rate.
#[test]
fn ffmpeg_report_reads_the_sound_bit_rate() {
    let text = "Input #0, wav, from '/tmp/invented.wav':\n  Duration: 00:00:00.30, bitrate: 384 kb/s\n  Stream #0:0: Audio: adpcm_ima_wav ([17][0][0][0] / 0x0011), 44100 Hz, 2 channels, s16p, 352 kb/s\nOutput #0, null, to 'pipe:':\n";
    let converted =
        facts_from_ffmpeg_report(text, Some("wav")).expect("the report names a sound stream");
    assert_eq!(converted.sound_bit_rate.as_deref(), Some("352 kbps"));
    let groups = ordered_groups(Some(&converted.facts), &app());
    assert_eq!(
        find_row(&groups, "Sound", "Format").map(|row| return row.value.as_str()),
        Some("WAV")
    );
    assert_eq!(
        find_row(&groups, "Sound", "Channels").map(|row| return row.value.as_str()),
        Some("2 (stereo)")
    );
}

/// Nonsense or empty answers give no facts,
/// and keep away the rows they do not know.
#[test]
fn nonsense_and_empty_answers_give_no_facts() {
    assert!(facts_from_ffprobe_json("", None).is_none());
    assert!(facts_from_ffprobe_json("{}", None).is_none());
    assert!(facts_from_ffprobe_json("not json", None).is_none());
    assert!(facts_from_ffmpeg_report("", Some("flac")).is_none());
    assert!(facts_from_ffmpeg_report("not a report", Some("flac")).is_none());
    assert!(facts_from_ffmpeg_report("Input #0, flac, from '/x':\n", Some("flac")).is_none());
}
