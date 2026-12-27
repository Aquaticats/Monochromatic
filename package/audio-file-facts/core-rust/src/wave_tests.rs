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
    collect_wave_tags(&mut source, &mut records);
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
