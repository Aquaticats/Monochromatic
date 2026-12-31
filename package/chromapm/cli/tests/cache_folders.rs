//! What:
//! End-to-end controls of `chromapm cache-folders`:
//! what it prints for one environment,
//! that a missing folder still exits 0,
//! and that it starts no program and opens no connection.
//! Why:
//! The wrapper and the doctor read this answer as a program,
//! and a command that started a program or reached the network would fail in the wrapper's guard.

use monochromatic_empty_home as _;

/// Imports the operating-system text types and their byte constructor.
use std::ffi::{
    OsStr,
    OsString,
};
/// Imports the file-system module.
use std::fs;
/// Imports the trait that reads and builds operating-system text from bytes.
use std::os::unix::ffi::{
    OsStrExt,
    OsStringExt,
};
/// Imports the trait that sets a stand-in program's mode.
use std::os::unix::fs::PermissionsExt;
/// Imports the borrowed and owned path types.
use std::path::{
    Path,
    PathBuf,
};
/// Imports the child process builder.
use std::process::{
    Command,
    Output,
};

/// One decoded line of the answer.
struct CacheLine {
    /// The package manager that owns the folder.
    owner: String,
    /// What the folder holds.
    kind: String,
    /// The folder's decoded bytes.
    path: Vec<u8>,
}

/// Decodes the answer's lines and percent-encoded paths.
fn decode_lines(output: &[u8]) -> Vec<CacheLine> {
    let mut lines: Vec<CacheLine> = Vec::new();
    let text: &str = std::str::from_utf8(output).expect("the report is ASCII");
    for line in text.lines() {
        let mut fields = line.split('\t');
        let owner: String = fields.next().expect("an owner").to_string();
        let kind: String = fields.next().expect("a kind").to_string();
        let encoded: &str = fields.next().expect("a path");
        assert!(
            fields.next().is_none(),
            "three fields on one line: {line:?}"
        );
        lines.push(CacheLine {
            owner,
            kind,
            path: percent_decode(encoded),
        });
    }
    return lines;
}

/// Decodes one percent-encoded path.
fn percent_decode(encoded: &str) -> Vec<u8> {
    let bytes: &[u8] = encoded.as_bytes();
    let mut decoded: Vec<u8> = Vec::new();
    let mut index: usize = 0;
    while index < bytes.len() {
        if bytes[index] == b'%' {
            let pair: &str = std::str::from_utf8(&bytes[index + 1..index + 3]).expect("hex");
            let value: u8 = u8::from_str_radix(pair, 16).expect("hex digits");
            decoded.push(value);
            index += 3;
        } else {
            decoded.push(bytes[index]);
            index += 1;
        }
    }
    return decoded;
}

/// One fixture home and folder.
struct Fixture {
    /// The disposable root.
    directory: tempfile::TempDir,
}

impl Fixture {
    /// Makes the root,
    /// its home and its work folder.
    fn made() -> Fixture {
        let directory: tempfile::TempDir =
            tempfile::tempdir_in(env!("CARGO_TARGET_TMPDIR")).expect("fixture root");
        fs::create_dir_all(directory.path().join("home")).expect("home");
        fs::create_dir_all(directory.path().join("work")).expect("work");
        fs::write(directory.path().join("pnpm-workspace.yaml"), "")
            .expect("isolate the fixture from a workspace above it");
        return Fixture {
            directory,
        };
    }

    /// The fixture's home.
    fn home(&self) -> PathBuf {
        return self.directory.path().join("home");
    }

    /// The fixture's work folder.
    fn work(&self) -> PathBuf {
        return self.directory.path().join("work");
    }
}

/// The binary's answer for one environment and folder.
fn cache_folders(
    fixture: &Fixture,
    environment: &[(&str, OsString)],
    folder: Option<&Path>,
) -> Output {
    let mut command = Command::new(env!("CARGO_BIN_EXE_chromapm"));
    command.env_clear();
    command.env("HOME", fixture.home());
    command.env("PATH", "/usr/bin:/bin");
    for (name, value) in environment {
        command.env(name, value);
    }
    command.arg("cache-folders");
    if let Some(given) = folder {
        command.arg("--folder").arg(given);
    }
    return command.output().expect("start chromapm");
}

/// One folder is printed for each manager in the environment.
#[test]
fn each_manager_folder_is_printed_for_the_environment() {
    let fixture: Fixture = Fixture::made();
    let out_dir: PathBuf = fixture.directory.path().join("out");
    let environment: Vec<(&str, OsString)> = vec![
        ("UV_CACHE_DIR", OsString::from("/fixture/uv-cache")),
        ("OUT_DIR", out_dir.clone().into_os_string()),
        (
            "CARGO_BUILD_BUILD_DIR",
            OsString::from("/fixture/cargo-build"),
        ),
        ("CARGO_HOME", OsString::from("/fixture/cargo-home")),
        (
            "PNPM_CONFIG_STORE_DIR",
            OsString::from("/fixture/pnpm-store"),
        ),
    ];
    let output: Output = cache_folders(
        &fixture,
        environment.as_slice(),
        Some(fixture.work().as_path()),
    );
    assert!(
        output.status.success(),
        "cache-folders failed: {}",
        String::from_utf8_lossy(&output.stderr)
    );
    let lines: Vec<CacheLine> = decode_lines(output.stdout.as_slice());
    let actual: Vec<(String, String, Vec<u8>)> = lines
        .iter()
        .map(|line| {
            return (line.owner.clone(), line.kind.clone(), line.path.clone());
        })
        .collect();
    let expected: Vec<(String, String, Vec<u8>)> = vec![
        (
            String::from("uv"),
            String::from("cache"),
            b"/fixture/uv-cache".to_vec(),
        ),
        (
            String::from("cargo"),
            String::from("build-script-output"),
            out_dir.as_os_str().as_bytes().to_vec(),
        ),
        (
            String::from("cargo"),
            String::from("build"),
            b"/fixture/cargo-build".to_vec(),
        ),
        (
            String::from("cargo"),
            String::from("registry"),
            b"/fixture/cargo-home/registry".to_vec(),
        ),
        (
            String::from("pnpm"),
            String::from("store"),
            b"/fixture/pnpm-store".to_vec(),
        ),
    ];
    assert_eq!(actual, expected);
}

/// A folder that is not there yet exits 0 and is still printed.
#[test]
fn a_missing_folder_exits_zero() {
    let fixture: Fixture = Fixture::made();
    let missing: PathBuf = fixture.directory.path().join("not-there-yet");
    let environment: Vec<(&str, OsString)> =
        vec![("UV_CACHE_DIR", missing.as_os_str().to_os_string())];
    let output: Output = cache_folders(
        &fixture,
        environment.as_slice(),
        Some(fixture.work().as_path()),
    );
    assert!(
        output.status.success(),
        "cache-folders failed: {}",
        String::from_utf8_lossy(&output.stderr)
    );
    let lines: Vec<CacheLine> = decode_lines(output.stdout.as_slice());
    assert!(
        lines
            .iter()
            .any(|line| return line.owner == "uv" && line.path == missing.as_os_str().as_bytes())
    );
    /* A folder argument that does not exist is still answered. */
    let missing_answer: Output = cache_folders(&fixture, &[], Some(missing.as_path()));
    assert!(missing_answer.status.success());
}

/// A path with a space,
/// a line break and bytes that are no UTF-8 stays one line.
#[test]
fn a_path_with_space_line_break_and_non_text_bytes_is_one_line() {
    let fixture: Fixture = Fixture::made();
    let raw: OsString = OsString::from_vec(b"a space\nand\xffbyte".to_vec());
    let full: PathBuf = fixture.work().join(OsStr::from_bytes(raw.as_bytes()));
    let environment: Vec<(&str, OsString)> =
        vec![("UV_CACHE_DIR", full.as_os_str().to_os_string())];
    let output: Output = cache_folders(
        &fixture,
        environment.as_slice(),
        Some(fixture.work().as_path()),
    );
    assert!(output.status.success());
    let text: &str = std::str::from_utf8(output.stdout.as_slice()).expect("ASCII report");
    let lines: Vec<CacheLine> = decode_lines(output.stdout.as_slice());
    assert_eq!(text.lines().count(), lines.len());
    assert!(text.ends_with('\n'));
    let uv_lines: Vec<&CacheLine> = lines
        .iter()
        .filter(|line| return line.owner == "uv")
        .collect();
    assert_eq!(uv_lines.len(), 1);
    assert_eq!(uv_lines[0].kind, "cache");
    assert_eq!(uv_lines[0].path, full.as_os_str().as_bytes());
    assert!(!output.stdout.contains(&0xff));
}

/// The command starts no program and opens no connection.
#[test]
fn it_starts_no_program_and_opens_no_connection() {
    let fixture: Fixture = Fixture::made();
    let stand_ins: PathBuf = fixture.directory.path().join("stand-ins");
    fs::create_dir_all(stand_ins.as_path()).expect("stand-ins");
    let marker: PathBuf = fixture.directory.path().join("a-program-started");
    for name in ["sh", "bash", "git", "pnpm", "cargo", "uv", "curl", "wget"] {
        let path: PathBuf = stand_ins.join(name);
        fs::write(
            path.as_path(),
            format!("#!/bin/sh\ntouch {}\n", marker.to_string_lossy()),
        )
        .expect("write stand-in");
        let mut permissions = fs::metadata(path.as_path())
            .expect("stand-in metadata")
            .permissions();
        permissions.set_mode(0o755);
        fs::set_permissions(path.as_path(), permissions).expect("stand-in mode");
    }
    let output: Output = Command::new(env!("CARGO_BIN_EXE_chromapm"))
        .env_clear()
        .env("HOME", fixture.home())
        .env("PATH", stand_ins.as_path())
        .env("UV_CACHE_DIR", "/fixture/uv")
        .arg("cache-folders")
        .arg("--folder")
        .arg(fixture.work())
        .output()
        .expect("start chromapm");
    assert!(output.status.success());
    assert!(!marker.exists(), "a stand-in program was started");
    /* strace shows the only execve is chromapm itself and no connect call. */
    let log: PathBuf = fixture.directory.path().join("strace.log");
    let traced: Output = Command::new("strace")
        .args(["-f", "-e", "trace=execve,connect", "-o"])
        .arg(log.as_path())
        .arg(env!("CARGO_BIN_EXE_chromapm"))
        .arg("cache-folders")
        .arg("--folder")
        .arg(fixture.work())
        .env_clear()
        .env("HOME", fixture.home())
        .env("PATH", "/usr/bin:/bin")
        .env("UV_CACHE_DIR", "/fixture/uv")
        .output()
        .expect("start strace");
    assert!(
        traced.status.success(),
        "strace run failed: {}",
        String::from_utf8_lossy(&traced.stderr)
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
