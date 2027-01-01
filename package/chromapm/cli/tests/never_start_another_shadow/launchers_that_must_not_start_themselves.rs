//! A launcher can start another launcher,
//! provided the chain terminates.

use std::fs;
use std::path::{
    Path,
    PathBuf,
};
use std::process::Command;

use super::fixtures_and_bounded_runs::{
    EXECUTABLE,
    copy_program,
    finished,
    run_bounded,
    scratch,
};

/// A launcher:
/// a copy of the built program with a record beside it that names the program it starts.
fn make_launcher(
    path: &Path,
    real: &Path,
) {
    make_launcher_with_lock(path, real, Path::new("/dev/null"));
}

/// A launcher whose warning can compare an installed version with a lock.
fn make_launcher_with_lock(
    path: &Path,
    real: &Path,
    lock: &Path,
) -> chromapm::toolchain::launcher::LaunchRecord {
    copy_program(Path::new(EXECUTABLE), path);
    let record = chromapm::toolchain::launcher::LaunchRecord {
        tool_id: "cargo:monochromatic-demo-tool".to_string(),
        lock_file: lock.to_path_buf(),
        real: real.to_path_buf(),
        scope: chromapm::toolchain::scope::ScopeKind::Repo,
        source: None,
        placed: None,
    };
    fs::write(
        chromapm::toolchain::launcher::record_path(path),
        chromapm::toolchain::launcher::render_record(&record),
    )
    .expect("write the record");
    return record;
}

/// The command that starts a launcher with a bare environment.
fn command_for_launcher(launcher: &Path) -> Command {
    let mut command: Command = Command::new(launcher);
    command.arg("argument");
    command.env_clear();
    command.env("PATH", "/usr/bin:/bin");
    return command;
}

#[test]
fn a_launcher_whose_record_names_the_launcher_itself_stops_at_once_with_a_message() {
    let root = scratch();
    let launcher: PathBuf = root.path().join("launchers").join("tool");
    make_launcher(&launcher, &launcher);

    let output = finished(run_bounded(command_for_launcher(&launcher)));

    assert!(
        !output.status.success(),
        "a launcher that starts itself must not succeed"
    );
    assert!(
        String::from_utf8_lossy(&output.stderr).contains("itself"),
        "stderr: {}",
        String::from_utf8_lossy(&output.stderr)
    );
}

/// A lock behind the installed version normally warrants a warning naming the program about to start.
/// A refusal must never promise that start.
#[test]
fn a_refused_chain_never_promises_to_start_the_newer_version() {
    let root = scratch();
    let version = root.path().join("2.0.0");
    let current = root.path().join("current");
    let lock = root.path().join("chromapm.lock.json");
    let text = r#"{"tools":{"cargo:monochromatic-demo-tool":{"version":"1.0.0"}}}"#;
    fs::create_dir(&version).expect("make the installed version");
    std::os::unix::fs::symlink("2.0.0", &current).expect("point current at the installed version");
    fs::write(&lock, text).expect("write the older lock");
    let path = version.join("tool");
    let target = current.join("tool");
    let record = make_launcher_with_lock(&path, &target, &lock);
    // The same program and lock must produce a warning before the chain check.
    let launch = chromapm::toolchain::launcher::prepare_launch(&record, Some(text));
    assert!(
        launch
            .warning
            .expect("an older lock")
            .contains("; starting ")
    );

    let output = finished(run_bounded(command_for_launcher(&path)));
    let diagnostic = String::from_utf8_lossy(&output.stderr);
    assert!(!output.status.success());
    assert!(diagnostic.contains("leads back to itself"), "{diagnostic}");
    assert!(!diagnostic.contains("; starting "), "{diagnostic}");
}

#[test]
fn two_launchers_whose_records_name_each_other_stop_at_once_with_a_message() {
    let root = scratch();
    let (first, second) = (
        root.path().join("launchers").join("first"),
        root.path().join("launchers").join("second"),
    );
    make_launcher(&first, &second);
    make_launcher(&second, &first);

    let output = finished(run_bounded(command_for_launcher(&first)));

    assert!(
        !output.status.success(),
        "launchers that start each other must not succeed"
    );
    assert!(
        String::from_utf8_lossy(&output.stderr).contains("launcher"),
        "stderr: {}",
        String::from_utf8_lossy(&output.stderr)
    );
}

#[test]
fn a_launcher_that_names_a_launcher_of_a_real_program_still_reaches_the_program() {
    let root = scratch();
    let (outer, inner, real) = (
        root.path().join("launchers").join("outer"),
        root.path().join("launchers").join("inner"),
        root.path().join("real").join("tool"),
    );
    // The shadow starts this script as the real program, so a child process writes it.
    crate::through_a_child_process::write_program(
        real.as_path(),
        b"#!/bin/sh\nprintf 'REAL %s\\n' \"$*\"\n",
    );
    make_launcher(&inner, &real);
    make_launcher(&outer, &inner);

    let output = finished(run_bounded(command_for_launcher(&outer)));

    assert!(
        output.status.success(),
        "stderr: {}",
        String::from_utf8_lossy(&output.stderr)
    );
    assert_eq!(String::from_utf8_lossy(&output.stdout), "REAL argument\n");
}
