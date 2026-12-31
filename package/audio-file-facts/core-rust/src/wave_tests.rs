//! Tests of WAV chunk walking and raw key meanings.

use super::*;
use crate::invented_file_builders::*;
use crate::wave_info::collect_wave_tags;
use std::io::Cursor;
use std::sync::Arc;
use std::sync::atomic::{
    AtomicUsize,
    Ordering,
};

fn app_for_tests() -> KnownByTheApp {
    return KnownByTheApp {
        size_bytes: None,
        modified: None,
        created: None,
        duration_secs: None,
        true_peak: "Not measured yet".to_string(),
        playback_level: "Not measured yet".to_string(),
    };
}

fn title_of(file: Vec<u8>) -> Option<String> {
    let facts = read_facts(Box::new(Cursor::new(file)), Some("wav"))?;
    let groups = ordered_groups(Some(&facts), &app_for_tests());
    for group in groups.iter() {
        for row in group.rows.iter() {
            if row.label == "Title" {
                return Some(row.value.clone());
            }
        }
    }
    return None;
}

/// FFprobe n9.1 reads 16 stereo frames of signed 64-bit PCM from this file.
/// The fallback must retain tags even when no file extension guides the probe.
#[test]
fn integer_wave_metadata_keeps_the_title_and_full_sample_width() {
    let file = include_bytes!("../../../music-player/desktop-app/fixture/integer-depth.wav");
    let facts = read_facts(Box::new(Cursor::new(file.as_slice())), None)
        .expect("integer WAVE accepted by the player");
    let rate = 48_000;
    let channels = 2;
    let frames = 16;
    assert_eq!(facts.format_name, "WAV");
    assert_eq!(facts.bits_per_sample, Some(i64::BITS));
    assert!(!facts.float_bits);
    assert_eq!(facts.sample_rate, Some(rate));
    assert_eq!(facts.channels, Some(channels));
    assert_eq!(
        facts.duration_secs,
        Some(f64::from(frames) / f64::from(rate))
    );
    assert_eq!(
        facts.sound_bit_rate_bps,
        Some(u64::from(rate) * channels as u64 * u64::from(i64::BITS))
    );
    let groups = ordered_groups(Some(&facts), &app_for_tests());
    let values = |label: &str| {
        return groups
            .iter()
            .flat_map(|group| return &group.rows)
            .filter(|row| return row.label == label)
            .map(|row| return row.value.as_str())
            .collect::<Vec<_>>();
    };
    assert_eq!(values("Title"), ["Integer depth"]);
    assert_eq!(values("Format"), ["WAV, 64-bit"]);
    assert_eq!(values("Channels"), ["2 (stereo)"]);
}

/// HE-AAC v2 expands its mono core to stereo.
/// AAC LC retains its original channel count.
#[test]
fn parametric_stereo_changes_only_the_he_aac_v2_output_layout() {
    let stereo = include_bytes!("../../../music-player/desktop-app/fixture/ticks.he-aac-v2.m4a");
    let mono = include_bytes!("../../../music-player/desktop-app/fixture/seek.aac.m4a");
    for (file, expected) in [(stereo.as_slice(), 2), (mono.as_slice(), 1)] {
        let facts = read_facts(Box::new(Cursor::new(file)), Some("m4a")).expect("AAC track");
        assert_eq!(facts.channels, Some(expected));
    }
}

#[test]
fn wav_reads_info_after_the_sound() {
    let file = wav_file_info_after_sound(&[("INAM", "After Song")]);
    assert_eq!(title_of(file), Some("After Song".to_string()));
}

#[test]
fn wav_broken_length_ends_the_walk() {
    let file = wav_file_broken_info_length_after_sound(&[("INAM", "Never Read")]);
    assert_eq!(title_of(file), None);
}

#[test]
fn non_wav_reads_only_twelve_bytes_and_seeks_back() {
    let file = flac_file(&["TITLE=Flac".to_string()], false);
    let reads = Arc::new(AtomicUsize::new(0));
    let seeks = Arc::new(AtomicUsize::new(0));
    let mut source = CountingSource {
        inner: Cursor::new(file),
        read_bytes: Arc::clone(&reads),
        seek_count: Arc::clone(&seeks),
    };
    let mut records = Vec::new();
    assert!(!collect_wave_tags(&mut source, &mut records));
    assert!(records.is_empty());
    assert_eq!(reads.load(Ordering::Relaxed), 12);
    assert_eq!(seeks.load(Ordering::Relaxed), 1);
    assert_eq!(source.inner.position(), 0);
}

#[test]
fn wav_reads_id3_chunk() {
    let tag = id3v2_file(&[("TIT2", "Id3 Song")]);
    let file = wav_file_with_id3(&tag);
    assert_eq!(title_of(file), Some("Id3 Song".to_string()));
}

#[test]
fn raw_id3_names_and_duplicates_share_one_row() {
    let mut facts = AudioFileFacts {
        format_name: "FLAC".to_string(),
        ..AudioFileFacts::default()
    };
    crate::tags::collect_tags(
        &[symphonia::core::meta::Tag::new(
            symphonia::core::meta::RawTag::new("TIT2", "Raw Song"),
        )],
        false,
        &mut facts.tag_records,
    );
    facts.tag_records.push(crate::tags::TagRecord {
        raw_key: "TITLE".to_string(),
        raw_text: "Raw Song".to_string(),
        standard: Some(symphonia::core::meta::StandardTag::TrackTitle(
            "Raw Song".to_string().into(),
        )),
        from_id3v1: false,
    });
    crate::ordering::finalize_facts(&mut facts);
    let groups = ordered_groups(Some(&facts), &app_for_tests());
    let mut titles = 0;
    for group in groups.iter() {
        for row in group.rows.iter() {
            if row.label == "Title" {
                assert_eq!(row.value, "Raw Song");
                titles += 1;
            }
        }
    }
    assert_eq!(titles, 1);
}
