//! What:
//! Starts the built `secret` program the way a person does.
//! Why:
//! The other tests call the library,
//! and none of them would notice a program that does not start.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! describe('starting the command', () => {});
//! ```

/// What:
/// Starting another program and what it left behind.
/// Why:
/// The program under test is a separate process.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { spawnSync } from 'node:child_process';
/// ```
use std::fs;
use std::io::Write;
use std::os::unix::fs::PermissionsExt;
use std::path::PathBuf;
use std::process::{
    Command,
    Output,
    Stdio,
};

/// What:
/// A folder for one test that is deleted when it ends.
/// Why:
/// The tests start the program with files of their own.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { mkdtempDisposable } from 'node:fs/promises';
/// ```
use monochromatic_disposable_test_folders::folders_child_processes_and_sinks_a_test_throws_away::disposable_test_folders::fixture;

/// The service without systemd around it.
/// It cannot work,
/// and it says so.
const STARTED_BY_HAND: [&str; 9] = [
    "service",
    "--files",
    "/",
    "--home",
    "/",
    "--person",
    "1",
    "--group-of-the-command",
    "1",
];

/// What:
/// Starts the program and waits for its end.
/// Why:
/// Every test does that first.
fn secret(arguments: &[&str]) -> Output {
    return Command::new(env!("CARGO_BIN_EXE_secret"))
        .args(arguments)
        .output()
        .expect("the program starts");
}

/// Without a command it shows what there is,
/// and its exit code is no success.
#[test]
fn without_a_command_it_shows_the_help() {
    let output: Output = secret(&[]);
    assert_eq!(output.status.code(), Some(2));
    let words: String = String::from_utf8_lossy(&output.stderr).into_owned();
    for command in ["shell", "run", "set", "rules", "install"] {
        assert!(words.contains(command), "{words}");
    }
}

/// The version is shown where output belongs.
#[test]
fn the_version_is_shown() {
    let output: Output = secret(&["--version"]);
    assert!(output.status.success());
    assert_eq!(
        String::from_utf8_lossy(&output.stdout).trim(),
        format!("secret {}", env!("CARGO_PKG_VERSION"))
    );
}

/// A command that cannot work here says why on one line.
/// The service is only ever started by systemd.
#[test]
fn a_failure_is_told_in_words() {
    let output: Output = secret(&STARTED_BY_HAND);
    assert_eq!(output.status.code(), Some(1));
    let words: String = String::from_utf8_lossy(&output.stderr).into_owned();
    assert!(
        words.starts_with("secret: ") && words.contains("systemd"),
        "{words}"
    );
    assert_eq!(words.lines().count(), 1);
}

/// What:
/// What:
/// A program and when it started.
/// Why:
/// A stand-in counts only while its program runs for this person.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { RunningProgram } from '@monochromatic-dev/secret-store-cli/ts';
/// ```
use secret_store::making_stand_ins::programs_that_are_running::RunningProgram;

/// What:
/// A stand-in of a program that runs for this person.
/// Why:
/// The hook recognises it by the program and the person.
fn stand_in() -> String {
    let program = RunningProgram::look_up(std::process::id())
        .expect("can look")
        .expect("this test runs");
    return format!(
        "standin-GH_TOKEN-{}-{}-{}",
        program.process,
        program.started,
        "0".repeat(32)
    );
}

/// Starts the program with these bytes on standard input.
/// Why:
/// The hook of Podman reads and writes its settings there.
fn secret_with_input(
    arguments: &[&str],
    input: &[u8],
) -> Output {
    let mut child = Command::new(env!("CARGO_BIN_EXE_secret"))
        .args(arguments)
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .expect("the program starts");
    child
        .stdin
        .take()
        .expect("has an input")
        .write_all(input)
        .expect("can be written");
    return child.wait_with_output().expect("the program ends");
}

/// The stage before Podman creates a container writes settings without a stand-in
/// out byte for byte,
/// also with a stand-in on a container without a network.
#[test]
fn precreate_keeps_the_settings_byte_for_byte() {
    let stand_in: String = stand_in();
    let inputs: Vec<Vec<u8>> = vec![
        b"{  \"ociVersion\" : \"1.2.0\",\n  \"unknown\": { \"n\": 1.20 },\n  \"process\": { \"env\": [\"PATH=/bin\"] }  }\n".to_vec(),
        format!(
            r#"{{ "process": {{ "env": ["GH_TOKEN={stand_in}"] }}, "root": {{ "path": "rootfs" }}, "linux": {{ "namespaces": [{{ "type": "network" }}] }} }}"#
        )
        .into_bytes(),
        format!(
            r#"{{ "process": {{ "env": ["GH_TOKEN={stand_in}"] }}, "root": {{ "path": "missing" }}, "linux": {{ "namespaces": [{{ "type": "pid" }}] }} }}"#
        )
        .into_bytes(),
    ];
    for input in &inputs {
        let output: Output = secret_with_input(&["precreate"], input);
        assert!(output.status.success(), "{:?}", output.status);
        assert_eq!(&output.stdout, input);
    }
}

/// What:
/// A link at the image's list to a magic file,
/// to a file of this computer or to a folder,
/// and a folder instead of a list,
/// each leave the settings byte for byte and the hook ends with 0.
#[test]
fn precreate_keeps_the_settings_on_a_strange_image_list() {
    let outside: PathBuf = fixture("precreate-outside").join("outside.pem");
    fs::write(&outside, b"OUTSIDE\n").expect("writes");
    let outside_folder: PathBuf = fixture("precreate-outside-folder");
    for kind in ["magic", "computer", "link-folder", "folder"] {
        let root: PathBuf = fixture(&format!("precreate-image-{kind}"));
        let certs: PathBuf = root.join("etc/ssl/certs");
        fs::create_dir_all(&certs).expect("makes folders");
        let list: PathBuf = certs.join("ca-certificates.crt");
        match kind {
            "magic" => std::os::unix::fs::symlink("/proc/self/mem", &list).expect("links"),
            "computer" => std::os::unix::fs::symlink("/etc/passwd", &list).expect("links"),
            "link-folder" => {
                std::os::unix::fs::symlink(&outside_folder, &list).expect("links")
            }
            _ => fs::create_dir(&list).expect("makes a folder"),
        }
        let input: Vec<u8> = format!(
            r#"{{ "process": {{ "env": ["GH_TOKEN={}"] }}, "root": {{ "path": "{}" }}, "linux": {{ "namespaces": [{{ "type": "pid" }}] }} }}"#,
            stand_in(),
            root.display()
        )
        .into_bytes();
        let output: Output = secret_with_input(&["precreate"], &input);
        assert!(output.status.success(), "{kind}: {:?}", output.status);
        assert_eq!(output.stdout, input, "{kind}");
    }
}

/// Started under another name,
/// the program changes the bundle of a creation and then becomes the runtime of the computer.
#[test]
fn under_another_name_it_becomes_the_runtime() {
    let folder: PathBuf = fixture("runtime-for-builds");
    let early: PathBuf = folder.join("early");
    let late: PathBuf = folder.join("late");
    fs::create_dir(&early).expect("makes a folder");
    fs::create_dir(&late).expect("makes a folder");
    let marker: PathBuf = folder.join("arguments.txt");
    for (place, name, output) in [
        (&early, "runc", "the wrong runtime\n"),
        (&late, "crun", "runtime-ran\n"),
    ] {
        let script: PathBuf = place.join(name);
        fs::write(
            &script,
            format!(
                "#!/bin/sh\nprintf '%s\\n' \"$@\" > {}\nprintf '{output}'\nexit 7\n",
                marker.display()
            ),
        )
        .expect("writes");
        fs::set_permissions(&script, fs::Permissions::from_mode(0o755)).expect("can be set");
    }
    let bundle: PathBuf = folder.join("bundle");
    fs::create_dir(&bundle).expect("makes a folder");
    let config: &[u8] = b"{ \"process\": { \"env\": [\"PATH=/bin\"] }, \"root\": { \"path\": \"rootfs\" } }";
    fs::write(bundle.join("config.json"), config).expect("writes");
    let link: PathBuf = folder.join("secret-store-for-builds");
    std::os::unix::fs::symlink(env!("CARGO_BIN_EXE_secret"), &link).expect("links");
    let search: std::ffi::OsString =
        std::env::join_paths([&early, &late]).expect("can be joined");
    let output: Output = Command::new(&link)
        .arg("create")
        .arg("--bundle")
        .arg(&bundle)
        .arg("the-container")
        .env("PATH", &search)
        .output()
        .expect("the program starts");
    assert_eq!(output.status.code(), Some(7));
    assert_eq!(String::from_utf8_lossy(&output.stdout), "runtime-ran\n");
    assert_eq!(
        fs::read_to_string(&marker).expect("was written"),
        format!(
            "create\n--bundle\n{}\nthe-container\n",
            bundle.display()
        )
    );
    assert_eq!(fs::read(bundle.join("config.json")).expect("reads"), config);
    let bad_bundle: PathBuf = folder.join("bad-bundle");
    fs::create_dir(&bad_bundle).expect("makes a folder");
    let bad_config: &[u8] = b"not JSON at all";
    fs::write(bad_bundle.join("config.json"), bad_config).expect("writes");
    let bad_output: Output = Command::new(&link)
        .arg("create")
        .arg("--bundle")
        .arg(&bad_bundle)
        .arg("the-container")
        .env("PATH", &search)
        .output()
        .expect("the program starts");
    assert_eq!(bad_output.status.code(), Some(7));
    assert_eq!(String::from_utf8_lossy(&bad_output.stdout), "runtime-ran\n");
    assert_eq!(
        fs::read(bad_bundle.join("config.json")).expect("reads"),
        bad_config
    );
}

/// A reader that goes away early,
/// as `head` does,
/// is no crash of the command.
/// The exit code of a crash is another one.
#[test]
fn a_reader_that_goes_away_is_no_crash() {
    let (reader, writer) = std::io::pipe().expect("a pipe can be made");
    drop(reader);
    let status = Command::new(env!("CARGO_BIN_EXE_secret"))
        .args(STARTED_BY_HAND)
        .stderr(writer)
        .status()
        .expect("the program starts");
    assert_eq!(status.code(), Some(1));
}
