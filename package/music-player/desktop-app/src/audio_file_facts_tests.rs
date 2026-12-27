//! Tests of reading File details facts through an installed or stand-in ffprobe.

/// Import the reader under test.
use super::{
    read_from_file,
    through_ffprobe,
};
/// Import the group and row types.
use monochromatic_audio_file_facts::{
    FactGroup,
    FactRow,
    KnownByTheApp,
    ordered_groups,
};
/// Import the path types.
use std::path::PathBuf;

/// What the app knows for these reader tests.
fn known() -> KnownByTheApp {
    return KnownByTheApp {
        size_bytes: Some(20_000),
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

/// A copy of invented-matroska.mka whose MuxingApp element is voided,
/// so Symphonia refuses it and the reader asks ffprobe.
fn refused_matroska_copy() -> PathBuf {
    let base = std::fs::read(
        PathBuf::from(env!("CARGO_MANIFEST_DIR"))
            .join("fixture")
            .join("invented-matroska.mka"),
    )
    .expect("the invented Matroska fixture is read");
    let mut bytes = base;
    let at = bytes
        .windows(3)
        .position(|window| return window == [0x4d, 0x80, 0x8d])
        .expect("the MuxingApp element is in the fixture");
    bytes[at..at + 16].fill(0);
    bytes[at] = 0xec;
    bytes[at + 1] = 0x8e;
    let folder = crate::test_scratch::scratch_root()
        .join(format!("ffprobe-refused-matroska-{}", std::process::id()));
    std::fs::create_dir_all(&folder).expect("the refused Matroska folder is made");
    let path = folder.join("invented-matroska-refused.mka");
    std::fs::write(&path, bytes).expect("the refused Matroska copy is written");
    return path;
}

/// Refused invented files show what the installed ffprobe says of them.
#[test]
fn refused_invented_files_read_their_facts_from_ffprobe() {
    if !super::ffprobe_installed() {
        eprintln!("SKIPPED: no ffprobe is installed, so File details cannot ask it");
        return;
    }
    let matroska = refused_matroska_copy();
    let cases = [
        (
            crate::test_fixture::fixture("invented-flac-768khz.flac"),
            "invented-flac-768khz.flac",
            "FLAC, 16-bit",
            "768,000 Hz",
        ),
        (
            crate::test_fixture::fixture("invented-ima-adpcm-3bits.wav"),
            "invented-ima-adpcm-3bits.wav",
            "WAV, 4-bit",
            "44,100 Hz",
        ),
        (
            matroska.clone(),
            "invented-matroska.mka",
            "FLAC in Matroska, 16-bit",
            "44,100 Hz",
        ),
    ];
    for (path, name, format, rate) in cases {
        let facts = read_from_file(&path)
            .unwrap_or_else(|| panic!("{name} reads its facts through ffprobe"));
        let groups = ordered_groups(Some(&facts), &known());
        assert_eq!(
            find_row(&groups, "Sound", "Format").map(|row| return row.value.as_str()),
            Some(format),
            "{name} names its format"
        );
        assert_eq!(
            find_row(&groups, "Sound", "Sample rate").map(|row| return row.value.as_str()),
            Some(rate),
            "{name} names its rate"
        );
        assert_eq!(
            find_row(&groups, "Sound", "Channels").map(|row| return row.value.as_str()),
            Some("2 (stereo)"),
            "{name} names its channels"
        );
        if name == "invented-matroska.mka" {
            assert_eq!(
                find_row(&groups, "", "Title").map(|row| return row.value.as_str()),
                Some("Invented title"),
                "{name} shows its tags"
            );
        }
    }
    let _ = std::fs::remove_dir_all(matroska.parent().expect("the scratch folder").to_path_buf());
}

/// A stand-in ffprobe that prints nonsense gives no facts.
#[cfg(unix)]
#[test]
fn a_nonsense_ffprobe_stand_in_gives_no_facts() {
    use std::os::unix::fs::PermissionsExt;
    let folder = crate::test_scratch::scratch_root()
        .join(format!("ffprobe-nonsense-{}", std::process::id()));
    std::fs::create_dir_all(&folder).expect("the stand-in folder is made");
    let program: PathBuf = folder.join("ffprobe");
    std::fs::write(&program, "#!/bin/sh\nprintf 'not json at all'\nexit 0\n")
        .expect("the stand-in is written");
    std::fs::set_permissions(&program, std::fs::Permissions::from_mode(0o755))
        .expect("the stand-in is executable");
    let input: PathBuf = folder.join("invented.mka");
    std::fs::write(&input, b"not read by the stand-in").expect("the input is written");
    let facts = through_ffprobe::read_facts_with_program(&program, &input, Some("mka"));
    assert!(facts.is_none(), "nonsense gives no facts");
    let _ = std::fs::remove_dir_all(&folder);
}
