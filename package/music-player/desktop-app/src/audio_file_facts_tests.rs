//! Tests of reading File details facts through the installed FFmpeg programs,
//! and of a stand-in that gives no answer,
//! gives nonsense,
//! or does not end.

/// Import the reader under test.
use super::{
    FactsStop,
    read_from_file,
    read_with_stop,
    through_ffmpeg,
};
/// Import the group and row types.
use monochromatic_audio_file_facts::{
    FactGroup,
    FactRow,
    KnownByTheApp,
    ordered_groups,
};
/// Import the path types.
use std::path::{
    Path,
    PathBuf,
};
/// Import the channel used to wait for a canceled read in a test thread.
use std::sync::mpsc::{
    Receiver,
    Sender,
    channel,
};
/// Import the durations used to wait for a started stand-in.
use std::time::{
    Duration,
    Instant,
};

/// The wait for a test step to finish on a loaded host.
const PATIENCE: Duration = monochromatic_waiting_in_tests::A_HANG;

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

/// The committed invented fixture path.
fn fixture(name: &str) -> PathBuf {
    return crate::test_fixture::fixture(name);
}

/// Refused files Symphonia cannot read show what FFmpeg says of them.
#[test]
fn refused_invented_files_read_their_facts_from_ffmpeg() {
    if crate::decode::installed_ffmpeg().is_none() {
        tracing::warn!("no FFmpeg is installed, so File details cannot fall back");
        return;
    }
    let cases = [
        (
            "invented-flac-768khz.flac",
            "FLAC, 16-bit",
            "768,000 Hz",
            "2 (stereo)",
        ),
        (
            "invented-ima-adpcm-3bits.wav",
            "WAV",
            "44,100 Hz",
            "2 (stereo)",
        ),
        (
            "invented-matroska.mka",
            "FLAC in Matroska, 16-bit",
            "44,100 Hz",
            "2 (stereo)",
        ),
    ];
    for (name, format, rate, channels) in cases {
        let path = fixture(name);
        assert!(
            read_from_file(&path).is_some(),
            "{name} reads its facts through the public reader"
        );
        let read = read_with_stop(&path, &FactsStop::new());
        let facts = read
            .facts
            .as_ref()
            .unwrap_or_else(|| panic!("{name} reads its facts through FFmpeg"));
        let groups = ordered_groups(Some(facts), &known());
        let format_value = find_row(&groups, "Sound", "Format")
            .map(|row| return row.value.as_str())
            .unwrap_or_default();
        if name.ends_with(".wav") {
            assert!(
                format_value.starts_with(format),
                "{name} names its format: {format_value}"
            );
            assert!(format_value.ends_with("-bit"), "{name} names a bit depth: {format_value}");
        } else {
            assert_eq!(
                find_row(&groups, "Sound", "Format").map(|row| return row.value.as_str()),
                Some(format),
                "{name} names its format"
            );
        }
        assert_eq!(
            find_row(&groups, "Sound", "Sample rate").map(|row| return row.value.as_str()),
            Some(rate),
            "{name} names its rate"
        );
        assert_eq!(
            find_row(&groups, "Sound", "Channels").map(|row| return row.value.as_str()),
            Some(channels),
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
    let wav = read_with_stop(&fixture("invented-ima-adpcm-3bits.wav"), &FactsStop::new());
    assert!(
        wav.sound_bit_rate.as_deref().is_some_and(|rate| return rate.ends_with(" kbps")),
        "the WAV sound bit rate FFmpeg says is shown: {:?}",
        wav.sound_bit_rate
    );
}

/// Without ffprobe the installed ffmpeg still gives the facts from its input report.
#[test]
fn ffmpeg_alone_reads_refused_files_without_ffprobe() {
    let Some(ffmpeg) = crate::decode::installed_ffmpeg() else {
        tracing::warn!("no FFmpeg is installed, so the report fallback cannot run");
        return;
    };
    let path = fixture("invented-matroska.mka");
    let converted = through_ffmpeg::read_facts_with_programs(
        &path,
        Some("mka"),
        &ffmpeg,
        None,
        &FactsStop::new(),
    )
    .expect("the ffmpeg report gives facts");
    let groups = ordered_groups(Some(&converted.facts), &known());
    assert_eq!(
        find_row(&groups, "Sound", "Format").map(|row| return row.value.as_str()),
        Some("FLAC in Matroska, 16-bit")
    );
    assert_eq!(
        find_row(&groups, "Sound", "Sample rate").map(|row| return row.value.as_str()),
        Some("44,100 Hz")
    );
    assert_eq!(
        find_row(&groups, "", "Title").map(|row| return row.value.as_str()),
        Some("Invented title")
    );
}

/// Writes an executable stand-in program in a fresh scratch folder.
#[cfg(unix)]
fn stand_in(
    name: &str,
    body: &str,
) -> (PathBuf, PathBuf) {
    use std::os::unix::fs::PermissionsExt;
    let folder = crate::test_scratch::scratch_root().join(format!(
        "ffmpeg-facts-{name}-{}",
        std::process::id()
    ));
    std::fs::create_dir_all(&folder).expect("the stand-in folder is made");
    let program = folder.join("ffmpeg");
    std::fs::write(&program, body).expect("the stand-in is written");
    std::fs::set_permissions(&program, std::fs::Permissions::from_mode(0o755))
        .expect("the stand-in is executable");
    return (folder, program);
}

/// A file path the stand-in can be handed.
#[cfg(unix)]
fn stand_in_input(folder: &Path) -> PathBuf {
    let path = folder.join("invented.flac");
    std::fs::write(&path, b"not read by the stand-in").expect("the input is written");
    return path;
}

/// Each broken stand-in gives no facts and ends.
#[cfg(unix)]
#[test]
fn broken_ffmpeg_stand_ins_give_no_facts() {
    for (name, body) in [
        ("silent", "#!/bin/sh\nexit 0\n"),
        (
            "nonsense",
            "#!/bin/sh\nprintf 'not an input report\\n' >&2\nexit 0\n",
        ),
    ] {
        let (folder, program) = stand_in(name, body);
        let input = stand_in_input(&folder);
        let stop = FactsStop::new();
        let converted = through_ffmpeg::read_facts_with_programs(
            &input,
            Some("flac"),
            &program,
            None,
            &stop,
        );
        assert!(converted.is_none(), "{name}: no facts are invented");
        let _ = std::fs::remove_dir_all(&folder);
    }
}

/// A stand-in that never ends is killed when the read is cancelled.
#[cfg(unix)]
#[test]
fn a_never_ending_ffmpeg_stand_in_is_killed_on_cancel() {
    let (folder, program) = stand_in(
        "never-ending",
        "#!/bin/sh\nprintf '%s\\n' \"$$\" > \"$(dirname \"$0\")/pid\"\nexec sleep 60\n",
    );
    let input = stand_in_input(&folder);
    let pid_file = folder.join("pid");
    let stop = FactsStop::new();
    let (sender, receiver): (Sender<Option<monochromatic_audio_file_facts::FfmpegFacts>>, Receiver<_>) =
        channel();
    let reading_program = program.clone();
    let reading_input = input.clone();
    let reading_stop = stop.clone();
    let reader = std::thread::spawn(move || {
        let converted = through_ffmpeg::read_facts_with_programs(
            &reading_input,
            Some("flac"),
            &reading_program,
            None,
            &reading_stop,
        );
        let _ = sender.send(converted);
    });
    let end = Instant::now() + PATIENCE;
    while !pid_file.is_file() {
        assert!(Instant::now() < end, "the stand-in never started");
        std::thread::sleep(Duration::from_millis(1));
    }
    let pid_text = std::fs::read_to_string(&pid_file).expect("the stand-in wrote its pid");
    let pid: i32 = pid_text.trim().parse().expect("the pid is a number");
    stop.cancel();
    let converted = receiver
        .recv_timeout(PATIENCE)
        .expect("the cancelled read ends");
    assert!(converted.is_none(), "a cancelled read gives no facts");
    reader.join().expect("the reader thread ends");
    let end = Instant::now() + PATIENCE;
    loop {
        // SAFETY: signal 0 only asks whether this pid exists.
        let alive = unsafe { libc::kill(pid, 0) == 0 };
        if !alive || Instant::now() >= end {
            assert!(!alive, "the stand-in process {pid} is gone after cancel");
            break;
        }
        std::thread::sleep(Duration::from_millis(1));
    }
    let _ = std::fs::remove_dir_all(&folder);
}
