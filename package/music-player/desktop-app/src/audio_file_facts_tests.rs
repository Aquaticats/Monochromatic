//! Check the File details dialog against the shared native reader.

/// Import the reader under test.
use super::read_from_file;
/// Import the group and row types.
use monochromatic_audio_file_facts::{
    FactGroup,
    FactRow,
    KnownByTheApp,
    ordered_groups,
};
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

/// Mended invented files read their facts through the shared Rust reader.
#[test]
fn mended_invented_files_read_their_facts_from_the_shared_rust_reader() {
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
            "WAV",
            "44,100 Hz",
        ),
        (
            crate::test_fixture::fixture("invented-matroska.mka"),
            "invented-matroska.mka",
            "FLAC in Matroska, 16-bit",
            "44,100 Hz",
        ),
    ];
    for (path, name, format, rate) in cases {
        let facts = read_from_file(&path).unwrap_or_else(|| panic!("{name} reads its facts"));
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
}

/// Unsupported content leaves the dialog with just the facts the app already knew.
#[test]
fn unreadable_audio_preserves_known_details_without_launching_a_metadata_tool() {
    let tree =
        crate::test_scratch::scratch_root().join(format!("unknown-details-{}", std::process::id()));
    std::fs::create_dir_all(&tree).expect("fixture directory");
    let input = tree.join("invented.mka");
    std::fs::write(&input, b"unrecognized container").expect("create an unsupported file");
    let facts = read_from_file(&input);
    std::fs::remove_file(&input).expect("remove the fixture");
    std::fs::remove_dir(&tree).expect("remove its directory");
    assert!(facts.is_none());
    assert!(
        read_from_file(&input).is_none(),
        "a missing file also has no audio details"
    );
    let rows = ordered_groups(facts.as_ref(), &known());
    assert_eq!(
        find_row(&rows, "Sound", "Format")
            .expect("format row")
            .value,
        "Unknown"
    );
}

/// What:
/// Compare every row in File details with the shared reader's answer.
/// Why:
/// All playable examples must work on platforms without a metadata subprocess.
/// In TypeScript,
/// `for (const song of fixtures) compare(reader(song), dialog(song))`.
#[test]
fn playable_fixtures_get_the_same_file_details_from_the_shared_reader() {
    let mut compared = Vec::new();
    let mut missing = Vec::new();
    let mut rejected = Vec::new();
    for entry in std::fs::read_dir(crate::test_fixture::fixture_folder()).expect("fixtures") {
        let path = entry.expect("fixture").path();
        if !path.is_file() {
            continue;
        }
        let name = path
            .file_name()
            .expect("name")
            .to_string_lossy()
            .into_owned();
        let Ok(mut source) = crate::decode::open(&path) else {
            rejected.push(name);
            continue;
        };
        assert!(!source.next_chunk().expect("first sound").is_empty());
        let spec = source.spec();
        let Some(facts) = super::read_facts(
            Box::new(std::fs::File::open(&path).expect("fixture")),
            path.extension().and_then(std::ffi::OsStr::to_str),
        ) else {
            missing.push(name);
            continue;
        };
        let native = ordered_groups(Some(&facts), &known());
        let dialog = read_from_file(&path).expect("File details");
        assert_eq!(native, ordered_groups(Some(&dialog), &known()), "{name}");
        let layout = find_row(&native, "Sound", "Channels").expect("channel layout");
        let sample_rate = find_row(&native, "Sound", "Sample rate").expect("sample rate");
        let digits = sample_rate.value.replace(',', "");
        if digits != format!("{} Hz", spec.rate) {
            missing.push(format!("{name}: {} vs {} Hz", sample_rate.value, spec.rate));
        }
        if name == "integer-depth.wav" {
            let title = find_row(&native, "", "Title").expect("RIFF title");
            assert_eq!(title.value, "Integer depth");
            let format = find_row(&native, "Sound", "Format").expect("format");
            assert!(format.value.contains("64-bit"), "{}", format.value);
        }
        if layout.value.split_whitespace().next() != Some(spec.channels.to_string().as_str()) {
            missing.push(format!(
                "{name}: {} vs {} channels",
                layout.value, spec.channels
            ));
        }
        compared.push(name);
    }
    assert!(compared.iter().any(|name| return name == "tone.opus"));
    assert!(
        rejected
            .iter()
            .any(|name| return name == "picture-only.webm")
    );
    assert!(
        missing.is_empty(),
        "mismatches {missing:?}, played {compared:?}, rejected {rejected:?}"
    );
}
