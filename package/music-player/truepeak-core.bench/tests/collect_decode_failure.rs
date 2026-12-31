//! What:
//!  a track whose ffmpeg exits nonzero is counted as failed and gets no row,
//!  instead of becoming a short measured track.
//! Why:
//!  a failed decode still writes the audio it got to stdout,
//!  so dropping ffmpeg's exit status recorded the partial audio as a complete track with a wrong full peak.

use monochromatic_empty_home as _;

use std::env;
use std::ffi::OsString;
use std::fs;
use std::os::unix::fs::PermissionsExt;
use std::path::{
    Path,
    PathBuf,
};
use std::process::{
    Command,
    Output,
};

/// The audio file name in the one-track fixture.
const TRACK_NAME: &str = "track.wav";
/// Text the stand-in ffmpeg writes to stderr before failing.
const STAND_IN_ERROR: &str = "simulated decode failure";

/// A fresh scratch directory for the test.
fn scratch(name: &str) -> PathBuf {
    let directory = PathBuf::from(env!("CARGO_TARGET_TMPDIR")).join(name);
    fs::remove_dir_all(&directory).ok();
    fs::create_dir_all(&directory).expect("make the scratch directory");
    return directory;
}

/// Write an executable stand-in program at `path`.
fn write_stand_in(
    path: &Path,
    body: &str,
) {
    fs::write(path, body).expect("write the stand-in");
    fs::set_permissions(path, fs::Permissions::from_mode(0o755))
        .expect("make the stand-in executable");
}

/// Create a one-track music root and stand-in `ffprobe`/`ffmpeg` programs.
///
/// What:
///  `ffprobe` reports a stereo audio stream and `ffmpeg` emits part of a decode
///  and then fails with a message on stderr.
/// Why:
///  this reproduces the corrupt or truncated file that produces audio and a nonzero exit in one run.
fn write_failing_decode_fixture(directory: &Path) -> (PathBuf, OsString) {
    let root = directory.join("music");
    fs::create_dir_all(&root).expect("make the music root");
    fs::write(root.join(TRACK_NAME), b"").expect("write an audio file");
    let stand_ins = directory.join("stand-ins");
    fs::create_dir_all(&stand_ins).expect("make the stand-in folder");
    // Stand-in for ffprobe: reports the audio stream shape the collector parses.
    write_stand_in(
        &stand_ins.join("ffprobe"),
        "#!/bin/sh\nprintf '%s\\n' '{\"streams\":[{\"sample_rate\":\"44100\",\"channels\":2}],\"format\":{\"duration\":\"0.01\"}}'\n",
    );
    // Stand-in for ffmpeg: emits partial audio, reports a decode error, then exits nonzero.
    write_stand_in(
        &stand_ins.join("ffmpeg"),
        "#!/bin/sh\nhead -c 64 /dev/zero\nprintf '%s\\n' 'simulated decode failure' >&2\nexit 1\n",
    );
    let mut path = OsString::from(stand_ins.as_os_str());
    if let Some(existing) = env::var_os("PATH") {
        path.push(":");
        path.push(existing);
    }
    return (root, path);
}

/// Run the collector binary with `arguments` and `path`.
fn run_collect(
    working_directory: &Path,
    path: &OsString,
    arguments: &[&str],
) -> Output {
    return Command::new(env!("CARGO_BIN_EXE_truepeak-core-collect"))
        .current_dir(working_directory)
        .env("PATH", path)
        .args(arguments)
        .output()
        .expect("run the collector binary");
}

/// What:
///  a failed ffmpeg decode counts in the failed total and writes no track row.
/// Why:
///  a partial decode recorded as measured carries a wrong full peak into the corpus,
///  which every search and evaluation then scores as truth.
#[test]
fn a_failed_decode_is_counted_and_writes_no_row() {
    let directory = scratch("collect_decode_failure");
    let (root, path) = write_failing_decode_fixture(&directory);
    let out = directory.join("out.jsonl");
    let output = run_collect(
        &directory,
        &path,
        &[
            root.to_str().expect("root path is UTF-8"),
            out.to_str().expect("out path is UTF-8"),
        ],
    );
    let stdout = String::from_utf8_lossy(&output.stdout).into_owned();
    let stderr = String::from_utf8_lossy(&output.stderr).into_owned();
    assert!(
        output.status.success(),
        "a counted failed track keeps the run's summary contract: {stdout}\n{stderr}"
    );
    assert!(
        stdout.contains("collected 0/1 tracks (1 failed)"),
        "the failed decode must count as one failed track, not one measured track: {stdout}"
    );
    assert!(
        stderr.contains("decode failed"),
        "the decode failure must be logged: {stderr}"
    );
    assert!(
        stderr.contains(TRACK_NAME),
        "the log must name the failed track: {stderr}"
    );
    assert!(
        stderr.contains(STAND_IN_ERROR),
        "the ffmpeg diagnostic must reach stderr: {stderr}"
    );
    let rows = fs::read_to_string(&out).expect("read the output corpus");
    assert!(
        rows.trim().is_empty(),
        "a failed decode must write no corpus row: {rows}"
    );
}
