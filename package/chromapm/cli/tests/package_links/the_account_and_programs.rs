//! What:
//! The controls that `package-links` leaves the whole account folder unchanged,
//! starts no program and opens no connection.
//! Why:
//! The merge build folder is short-lived and must leave no installed-folder record,
//! allowance,
//! store marker or fetch record in the account,
//! and the wrapper's guard refuses a command that starts another program or reaches the network.

/// Imports the fixture and the account snapshot helper.
use super::{
    Fixture,
    snapshot_of,
};
/// Imports the file-system module.
use std::fs;
/// Imports the trait that sets a stand-in program's mode.
use std::os::unix::fs::PermissionsExt;
/// Imports the owned path type.
use std::path::PathBuf;
/// Imports the child process builder and output record.
use std::process::{
    Command,
    Output,
};

#[test]
fn the_whole_account_folder_is_unchanged() {
    let fixture: Fixture = Fixture::new();
    fixture.workspace(&["apps/*"]);
    fixture.write_source("apps/one/package.json", b"{}\n");
    fixture.write_source("node_modules/root.txt", b"root\n");
    fixture.symlink_source("node_modules/workspace-link", "../apps/one");
    fixture.write_source("apps/one/node_modules/entry.txt", b"entry\n");
    let before = snapshot_of(fixture.account().as_path());

    let output: Output = fixture.run(&[]);
    assert_eq!(
        output.status.code(),
        Some(0),
        "{}",
        String::from_utf8_lossy(output.stderr.as_slice())
    );
    let after = snapshot_of(fixture.account().as_path());
    assert_eq!(after, before);
    for forbidden in [
        "data/monochromatic-dev/chromapm/installed-folders",
        "state/monochromatic-dev/allowed-lists",
        "data/monochromatic-dev/toolchain/an-install-finished",
        "data/monochromatic-dev/chromapm/fetches",
    ] {
        assert!(
            !fixture.account().join(forbidden).exists(),
            "the command left {forbidden}"
        );
    }
}

#[test]
fn it_starts_no_program_and_opens_no_connection() {
    let fixture: Fixture = Fixture::new();
    fixture.workspace(&["apps/*"]);
    fixture.write_source("node_modules/root.txt", b"root\n");
    let stand_ins: PathBuf = fixture.directory.path().join("stand-ins");
    fs::create_dir_all(stand_ins.as_path()).expect("make stand-ins");
    let marker: PathBuf = fixture.directory.path().join("a-program-started");
    for name in ["sh", "bash", "git", "pnpm", "cargo", "uv", "curl", "wget"] {
        let path: PathBuf = stand_ins.join(name);
        fs::write(
            path.as_path(),
            format!(
                "#!/bin/sh\ntouch '{}'\n",
                marker.to_string_lossy()
            ),
        )
        .expect("write stand-in");
        let mut permissions = fs::metadata(path.as_path())
            .expect("stand-in metadata")
            .permissions();
        permissions.set_mode(0o755);
        fs::set_permissions(path.as_path(), permissions).expect("stand-in mode");
    }
    let destination: PathBuf = fixture.destination();
    let source: PathBuf = fixture.source();
    let arguments: [&str; 5] = [
        "package-links",
        "--folder",
        destination.to_str().expect("utf-8 destination"),
        "--from",
        source.to_str().expect("utf-8 source"),
    ];
    let output: Output = fixture
        .command()
        .env("PATH", stand_ins.as_path())
        .args(arguments)
        .output()
        .expect("run chromapm package-links");
    assert!(
        output.status.success(),
        "{}",
        String::from_utf8_lossy(output.stderr.as_slice())
    );
    assert!(!marker.exists(), "a stand-in program was started");

    let fresh: Fixture = Fixture::new();
    fresh.workspace(&["apps/*"]);
    fresh.write_source("node_modules/root.txt", b"root\n");
    let fresh_destination: PathBuf = fresh.destination();
    let fresh_source: PathBuf = fresh.source();
    let log: PathBuf = fixture.directory.path().join("strace.log");
    let traced: Output = Command::new("strace")
        .args(["-f", "-e", "trace=execve,connect", "-o"])
        .arg(log.as_path())
        .arg(env!("CARGO_BIN_EXE_chromapm"))
        .args([
            "package-links",
            "--folder",
            fresh_destination.to_str().expect("utf-8 destination"),
            "--from",
            fresh_source.to_str().expect("utf-8 source"),
        ])
        .env_clear()
        .env("HOME", fresh.account().join("home"))
        .env("PATH", "/usr/bin:/bin")
        .output()
        .expect("start strace");
    assert!(
        traced.status.success(),
        "strace run failed: {}",
        String::from_utf8_lossy(traced.stderr.as_slice())
    );
    let log_text: String = fs::read_to_string(log.as_path()).expect("read strace log");
    for line in log_text.lines() {
        assert!(
            !line.contains("connect("),
            "the command opened a connection: {line}"
        );
    }
    let execves: Vec<&str> = log_text
        .lines()
        .filter(|line| return line.contains("execve("))
        .collect();
    assert_eq!(
        execves.len(),
        1,
        "more than one program started: {execves:?}"
    );
}
