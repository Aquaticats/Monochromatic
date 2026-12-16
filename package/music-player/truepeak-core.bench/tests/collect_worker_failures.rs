//! What:
//!  the collector fails nonzero when a decode worker panics or when measured plus failed
//!  tracks do not cover the corpus.
//! Why:
//!  detached workers and an unchecked count let a panic or a zero-worker run print
//!  `collected 0/N` and exit 0,
//!  leaving an incomplete corpus that looked complete.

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

/// Create a music root holding one file,
///  with stand-in `ffprobe` and `ffmpeg` returning a tiny valid measurement.
fn write_measurement_fixture(
    directory: &Path,
) -> (PathBuf, OsString) {
    let root = directory.join("music");
    fs::create_dir_all(&root).expect("make the music root");
    fs::write(root.join("track.wav"), b"").expect("write an audio file");
    let stand_ins = directory.join("stand-ins");
    fs::create_dir_all(&stand_ins).expect("make the stand-in folder");
    // Stand-in for ffprobe: reports the audio stream shape the collector parses.
    write_stand_in(
        &stand_ins.join("ffprobe"),
        "#!/bin/sh\nprintf '%s\\n' '{\"streams\":[{\"sample_rate\":\"44100\",\"channels\":2}],\"format\":{\"duration\":\"0.01\"}}'\n",
    );
    // Stand-in for ffmpeg: emits 64 zero bytes (16 stereo frames of silence).
    write_stand_in(
        &stand_ins.join("ffmpeg"),
        "#!/bin/sh\nhead -c 64 /dev/zero\n",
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
///  a worker that panics inside its decode ends the run with a nonzero exit and names
///  the panic instead of printing a complete-looking summary.
#[test]
fn a_panicking_worker_fails_the_collection() {
    let directory = scratch("collect_worker_panic");
    let (root, path) = write_measurement_fixture(&directory);
    let out = directory.join("out.jsonl");
    // A huge bin width overflows the per-bin sample count in the decode worker,
    //  forcing the worker thread to panic on its own measurement path.
    let output = run_collect(
        &directory,
        &path,
        &[
            root.to_str().expect("root path is UTF-8"),
            out.to_str().expect("out path is UTF-8"),
            "1e30",
            "1",
        ],
    );
    let stderr = String::from_utf8_lossy(&output.stderr).into_owned();
    assert!(
        !output.status.success(),
        "a panicked worker must fail the run, stdout: {}",
        String::from_utf8_lossy(&output.stdout),
    );
    assert!(
        stderr.contains("panicked"),
        "the error must name the worker panic: {stderr}"
    );
    assert!(
        stderr.contains(out.to_str().expect("out path is UTF-8")),
        "the error must name the output corpus: {stderr}"
    );
}

/// What:
///  a run with zero workers measures no track and must fail instead of reporting
///  `collected 0/N` as success.
#[test]
fn a_zero_worker_run_fails_when_tracks_are_unmeasured() {
    let directory = scratch("collect_zero_workers");
    let root = directory.join("music");
    fs::create_dir_all(&root).expect("make the music root");
    fs::write(root.join("track.wav"), b"").expect("write an audio file");
    let out = directory.join("out.jsonl");
    let output = run_collect(
        &directory,
        &OsString::from(env::var_os("PATH").unwrap_or_default()),
        &[
            root.to_str().expect("root path is UTF-8"),
            out.to_str().expect("out path is UTF-8"),
            "0.1",
            "0",
        ],
    );
    let stderr = String::from_utf8_lossy(&output.stderr).into_owned();
    assert!(
        !output.status.success(),
        "an incomplete corpus must fail, stdout: {}",
        String::from_utf8_lossy(&output.stdout),
    );
    assert!(
        stderr.contains("does not equal"),
        "the error must state the incomplete count: {stderr}"
    );
    assert!(
        stderr.contains(out.to_str().expect("out path is UTF-8")),
        "the error must name the output corpus: {stderr}"
    );
}
