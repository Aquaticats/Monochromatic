//! What:
//!  Integration tests for the empty-home process environment.
//!  Each test starts this crate's own test binary as a child
//!  and observes the child's environment from outside.
//! Why:
//!  The crate acts before `main`,
//!  so only a real process start shows what it did:
//!  the environment variables,
//!  the folders and their removal at exit.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // spawn(process.execPath, [testFile, '--exact', 'helper_process']);
//! ```
#![cfg(unix)]

use monochromatic_empty_home as _;
use monochromatic_empty_home::{
    NO_EMPTY_HOME_STATUS,
    reach_the_real_session,
    real_home_path,
    real_search_path,
};

use std::collections::BTreeMap;
use std::env;
use std::fs;
use std::os::unix::fs::PermissionsExt;
use std::os::unix::net::UnixListener;
use std::path::{
    Path,
    PathBuf,
};
use std::process::{
    Child,
    Command,
    Output,
    Stdio,
};
use std::time::{
    Duration,
    Instant,
};

/// The longest Unix socket path in bytes,
/// from the `sun_path` field of a socket address.
const SOCKET_PATH_LIMIT: usize = 107;

/// How long a test waits for its child test process.
const CHILD_DEADLINE: Duration = Duration::from_secs(30);

/// How long a poll waits before asking the child again.
const POLL_INTERVAL: Duration = Duration::from_millis(10);

/// The permission bits reported by the helper.
const PERMISSION_MASK: u32 = 0o777;

/// The permission bits of a stand-in program.
const PROGRAM_MODE: u32 = 0o755;

/// What the stand-in of the real Git prints.
const REAL_GIT_WORDS: &str = "the real Git";

/// What the stand-in of the wrapper prints.
const WRAPPER_WORDS: &str = "the wrapper";

/// The test name the child test binary runs.
const HELPER_TEST_NAME: &str = "helper_process";

/// The variable that carries the helper's mode to the child test process.
const HELPER_MODE_VARIABLE: &str = "EMPTY_HOME_HELPER_MODE";

/// The variable that carries the report path to the child test process.
const REPORT_PATH_VARIABLE: &str = "EMPTY_HOME_REPORT_PATH";

/// The guard variable the library sets when a process is already isolated.
const GUARD_VARIABLE: &str = "MONOCHROMATIC_REAL_HOME";

/// The variables the helper reports,
/// so the parent can inspect them.
const REPORTED_VARIABLES: [&str; 14] = [
    "HOME",
    "USERPROFILE",
    "XDG_CACHE_HOME",
    "XDG_CONFIG_HOME",
    "XDG_DATA_HOME",
    "XDG_RUNTIME_DIR",
    "XDG_STATE_HOME",
    "TMPDIR",
    "TMP",
    "TEMP",
    "DBUS_SESSION_BUS_ADDRESS",
    "CARGO_HOME",
    "RUSTUP_HOME",
    GUARD_VARIABLE,
];

/// The variables that must name existing empty folders inside the fresh root.
const FRESH_VARIABLES: [&str; 10] = [
    "HOME",
    "USERPROFILE",
    "XDG_CACHE_HOME",
    "XDG_CONFIG_HOME",
    "XDG_DATA_HOME",
    "XDG_RUNTIME_DIR",
    "XDG_STATE_HOME",
    "TMPDIR",
    "TMP",
    "TEMP",
];

/// The folder names the fresh root holds.
const FRESH_FOLDER_NAMES: [&str; 7] = ["home", "cache", "config", "data", "r", "state", "tmp"];

/// Make a fresh scratch folder under Cargo's test temporary folder.
fn scratch_dir(name: &str) -> PathBuf {
    let folder: PathBuf = PathBuf::from(env!("CARGO_TARGET_TMPDIR"))
        .join(format!("empty-home-rust-{}-{name}", std::process::id()));
    let _ = fs::remove_dir_all(&folder);
    fs::create_dir_all(&folder).expect("make the scratch folder");
    return folder;
}

/// Make a stand-in real home folder for a child test process.
fn real_home_dir(scratch: &Path) -> PathBuf {
    let folder: PathBuf = scratch.join("real-home");
    fs::create_dir_all(&folder).expect("make the stand-in real home");
    return folder;
}

/// Build the command that starts the helper test in this crate's test binary.
fn child_command() -> Command {
    let executable: PathBuf = env::current_exe().expect("find this test binary");
    let mut command = Command::new(executable);
    command.args(["--exact", HELPER_TEST_NAME, "--ignored", "--test-threads=1"]);
    return command;
}

/// Give the child a stand-in real home,
/// temporary folder,
/// report path and mode.
fn prepare_child(
    command: &mut Command,
    real_home: &Path,
    temporary: &Path,
    report: &Path,
    mode: &str,
) {
    command.env_remove(GUARD_VARIABLE);
    command.env_remove("CARGO_TARGET_TMPDIR");
    command.env_remove("CARGO_HOME");
    command.env_remove("RUSTUP_HOME");
    command.env_remove("DBUS_SESSION_BUS_ADDRESS");
    command.env("HOME", real_home);
    command.env("USERPROFILE", real_home);
    command.env("TMPDIR", temporary);
    command.env("TMP", temporary);
    command.env("TEMP", temporary);
    command.env(HELPER_MODE_VARIABLE, mode);
    command.env(REPORT_PATH_VARIABLE, report);
}

/// Run a child test process with a bounded wait and captured output.
fn run_child(mut command: Command) -> Output {
    let mut child: Child = command
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .expect("start the child test binary");
    let deadline: Instant = Instant::now() + CHILD_DEADLINE;
    loop {
        match child.try_wait().expect("ask the child process status") {
            Some(_status) => {
                return child
                    .wait_with_output()
                    .expect("read the child process output");
            }
            None => {
                if Instant::now() >= deadline {
                    let _ = child.kill();
                    let _ = child.wait();
                    panic!("the child process did not end within {CHILD_DEADLINE:?}");
                }
                std::thread::sleep(POLL_INTERVAL);
            }
        }
    }
}

/// Wait until the helper writes its report,
/// bounded by the child deadline.
fn wait_for_report(
    report: &Path,
    child: &mut Child,
) {
    let deadline: Instant = Instant::now() + CHILD_DEADLINE;
    while !report.exists() {
        if let Some(status) = child.try_wait().expect("ask the child process status") {
            panic!("the child ended before writing its report: {status:?}");
        }
        if Instant::now() >= deadline {
            let _ = child.kill();
            let _ = child.wait();
            panic!("the child did not write its report within {CHILD_DEADLINE:?}");
        }
        std::thread::sleep(POLL_INTERVAL);
    }
}

/// Read a helper report into a map keyed by field name.
fn report_of(report: &Path) -> BTreeMap<String, String> {
    let text: String = fs::read_to_string(report).expect("read the helper report");
    let mut fields: BTreeMap<String, String> = BTreeMap::new();
    for line in text.lines() {
        if let Some((key, value)) = line.split_once('=') {
            fields.insert(String::from(key), String::from(value));
        }
    }
    return fields;
}

/// Remove one test's scratch folder.
fn remove_scratch(scratch: &Path) {
    fs::remove_dir_all(scratch).expect("remove the scratch folder");
}

/// Write an executable stand-in program that prints its words.
fn write_program(
    path: &Path,
    words: &str,
) {
    fs::write(path, format!("#!/bin/sh\necho '{words}'\n")).expect("write the stand-in program");
    let mut permissions = fs::metadata(path)
        .expect("read the stand-in program's mode")
        .permissions();
    permissions.set_mode(PROGRAM_MODE);
    fs::set_permissions(path, permissions).expect("make the stand-in program executable");
}

/// Make two folders with a `git` each:
/// a wrapper stand-in first and the real Git after it.
fn git_stand_ins(
    scratch: &Path,
    wrapper_name: &str,
) -> (PathBuf, PathBuf) {
    let wrapper: PathBuf = scratch.join("wrapper");
    let real: PathBuf = scratch.join("real");
    fs::create_dir_all(&wrapper).expect("make the wrapper stand-in folder");
    fs::create_dir_all(&real).expect("make the real-Git stand-in folder");
    let wrapper_program: PathBuf = wrapper.join(wrapper_name);
    write_program(&wrapper_program, WRAPPER_WORDS);
    std::os::unix::fs::symlink(&wrapper_program, wrapper.join("git"))
        .expect("link the wrapper stand-in as git");
    write_program(&real.join("git"), REAL_GIT_WORDS);
    return (wrapper, real);
}

/// The PATH value of folders in order.
fn path_of(folders: &[&Path]) -> String {
    let mut text: String = String::new();
    for folder in folders {
        if !text.is_empty() {
            text.push(':');
        }
        text.push_str(folder.to_string_lossy().as_ref());
    }
    return text;
}

/// Run the standard passing helper and return its report and scratch folder.
fn passing_child(
    name: &str,
    configure: impl FnOnce(&mut Command, &Path),
) -> (BTreeMap<String, String>, PathBuf, PathBuf) {
    let scratch: PathBuf = scratch_dir(name);
    let fake_home: PathBuf = real_home_dir(&scratch);
    let temporary: PathBuf = scratch.join("temp");
    fs::create_dir_all(&temporary).expect("make the stand-in temporary folder");
    let report_path: PathBuf = scratch.join("report.txt");
    let mut command: Command = child_command();
    prepare_child(&mut command, &fake_home, &temporary, &report_path, "pass");
    configure(&mut command, &scratch);
    let output: Output = run_child(command);
    assert!(
        output.status.success(),
        "the helper failed: {}",
        String::from_utf8_lossy(&output.stderr)
    );
    let report: BTreeMap<String, String> = report_of(&report_path);
    return (report, scratch, fake_home);
}

/// Run the helper in a child and return its report map.
fn report_from(
    name: &str,
    mode: &str,
    configure: impl FnOnce(&mut Command, &Path),
) -> (BTreeMap<String, String>, PathBuf, PathBuf) {
    let scratch: PathBuf = scratch_dir(name);
    let fake_home: PathBuf = real_home_dir(&scratch);
    let temporary: PathBuf = scratch.join("temp");
    fs::create_dir_all(&temporary).expect("make the stand-in temporary folder");
    let report_path: PathBuf = scratch.join("report.txt");
    let mut command: Command = child_command();
    prepare_child(&mut command, &fake_home, &temporary, &report_path, mode);
    configure(&mut command, &scratch);
    let _output: Output = run_child(command);
    let report: BTreeMap<String, String> = report_of(&report_path);
    return (report, scratch, fake_home);
}

/// Write every reported variable,
/// folder facts and `real_home_path` to one file.
fn write_report(
    report: &Path,
    socket_state: &str,
    git_state: &str,
) {
    let mut text: String = String::new();
    for name in REPORTED_VARIABLES {
        match env::var_os(name) {
            Some(raw) => {
                let rendered: String = raw.to_string_lossy().into_owned();
                text.push_str(&format!("{name}={rendered}\n"));
                let path: PathBuf = PathBuf::from(raw);
                let exists: bool = path.is_dir();
                text.push_str(&format!("{name}.exists={exists}\n"));
                let empty: bool = fs::read_dir(&path).is_ok_and(|mut entries| {
                    return entries.next().is_none();
                });
                text.push_str(&format!("{name}.empty={empty}\n"));
                let mode: u32 = fs::metadata(&path)
                    .ok()
                    .map(|metadata| {
                        return metadata.permissions().mode() & PERMISSION_MASK;
                    })
                    .unwrap_or(0);
                text.push_str(&format!("{name}.mode={mode:o}\n"));
            }
            None => {
                text.push_str(&format!("{name}=<absent>\n"));
            }
        }
    }
    match env::var_os("PATH") {
        Some(raw) => text.push_str(&format!("PATH={}\n", raw.to_string_lossy())),
        None => text.push_str("PATH=<absent>\n"),
    }
    let start_path: std::ffi::OsString = real_search_path();
    text.push_str(&format!("START_PATH={}\n", start_path.to_string_lossy()));
    if let Some(home) = env::var_os("HOME") {
        if let Some(root) = Path::new(&home).parent() {
            let bin: PathBuf = root.join("bin");
            text.push_str(&format!("BIN.exists={}\n", bin.is_dir()));
            match fs::read_link(bin.join("git")) {
                Ok(target) => {
                    text.push_str(&format!("BIN.git={}\n", target.to_string_lossy()));
                }
                Err(_) => text.push_str("BIN.git=<absent>\n"),
            }
        }
    }
    let real_marker: PathBuf = real_home_path("real-marker");
    text.push_str(&format!("REAL={}\n", real_marker.to_string_lossy()));
    text.push_str(&format!("SOCKET={socket_state}\n"));
    text.push_str(&format!("GIT={git_state}\n"));
    fs::write(report, text).expect("write the helper report");
}

// SAFETY: the declarations match the C library's own on every Unix system.
unsafe extern "C" {
    /// Makes a second process that runs on from the same place.
    fn fork() -> i32;
    /// Waits until one child process has ended.
    fn waitpid(
        process: i32,
        status: *mut i32,
        options: i32,
    ) -> i32;
}

/// Make a child with `fork(2)` that exits as an ordinary process does,
/// and wait for its end.
fn fork_a_child_that_exits() {
    // SAFETY: the helper runs alone with one test thread, and the child only exits.
    let child: i32 = unsafe { fork() };
    if child == 0 {
        std::process::exit(0);
    }
    assert!(child > 0, "fork made no child");
    let mut status: i32 = 0;
    // SAFETY: `status` is a live integer and `child` is this process's own child.
    let ended: i32 = unsafe { waitpid(child, &raw mut status, 0) };
    assert_eq!(ended, child);
}

/// The helper test the parent tests start in a child test binary.
#[test]
#[ignore = "started as a child by the other tests"]
fn helper_process() {
    let mode: String = env::var(HELPER_MODE_VARIABLE).expect("read the helper mode");
    let report: PathBuf =
        PathBuf::from(env::var_os(REPORT_PATH_VARIABLE).expect("read the helper report path"));
    let mut socket_state: String = String::from("unused");
    if mode == "socket" {
        socket_state = String::from("failed");
        if let Some(runtime) = env::var_os("XDG_RUNTIME_DIR") {
            let socket_path: PathBuf = PathBuf::from(runtime).join("socket");
            if UnixListener::bind(&socket_path).is_ok() {
                socket_state = String::from("bound");
            }
        }
    }
    if mode == "fork" {
        fork_a_child_that_exits();
    }
    if mode == "session" {
        reach_the_real_session();
    }
    let mut git_state: String = String::from("unused");
    if mode == "git" {
        git_state = match Command::new("git").output() {
            Ok(output) => String::from_utf8_lossy(&output.stdout).trim().to_string(),
            Err(error) => format!("<no git: {error}>"),
        };
    }
    write_report(&report, socket_state.as_str(), git_state.as_str());
    if mode == "fail" {
        panic!("the helper fails on purpose");
    }
    if mode == "hold" {
        loop {
            std::thread::sleep(POLL_INTERVAL);
        }
    }
}

#[test]
fn starts_with_an_empty_home_and_its_folders() {
    let (report, scratch, _fake_home) = passing_child("fresh-folders", |_command, _scratch| {});
    let home: PathBuf = PathBuf::from(&report["HOME"]);
    let root: PathBuf = home
        .parent()
        .expect("the fresh home has a parent root")
        .to_path_buf();
    for name in FRESH_VARIABLES {
        let value: &String = report
            .get(name)
            .unwrap_or_else(|| panic!("{name} is reported"));
        assert_ne!(value, "<absent>", "{name} must be set");
        let path: PathBuf = PathBuf::from(value);
        assert!(
            path.starts_with(&root),
            "{name} must lie inside the fresh root"
        );
        assert_eq!(
            report[&format!("{name}.exists")],
            "true",
            "{name} must be a folder"
        );
        assert_eq!(
            report[&format!("{name}.empty")],
            "true",
            "{name} must be empty"
        );
        assert_eq!(
            report[&format!("{name}.mode")],
            "700",
            "{name} must be private"
        );
    }
    assert_eq!(report["HOME"], report["USERPROFILE"]);
    assert_eq!(report["TMPDIR"], report["TMP"]);
    assert_eq!(report["TMPDIR"], report["TEMP"]);
    remove_scratch(&scratch);
}

#[test]
fn keeps_real_tool_folders_that_were_set() {
    let (report, scratch, fake_home) = passing_child("tool-set", |command, scratch| {
        command.env("CARGO_HOME", scratch.join("real-home").join("chosen-cargo"));
        command.env(
            "RUSTUP_HOME",
            scratch.join("real-home").join("chosen-rustup"),
        );
    });
    assert_eq!(
        PathBuf::from(&report["CARGO_HOME"]),
        fake_home.join("chosen-cargo")
    );
    assert_eq!(
        PathBuf::from(&report["RUSTUP_HOME"]),
        fake_home.join("chosen-rustup")
    );
    remove_scratch(&scratch);
}

#[test]
fn fills_real_tool_folders_that_were_unset() {
    let (report, scratch, fake_home) = passing_child("tool-unset", |_command, _scratch| {});
    assert_eq!(
        PathBuf::from(&report["CARGO_HOME"]),
        fake_home.join(".cargo")
    );
    assert_eq!(
        PathBuf::from(&report["RUSTUP_HOME"]),
        fake_home.join(".rustup")
    );
    remove_scratch(&scratch);
}

#[test]
fn removes_the_session_bus() {
    let (report, scratch, _fake_home) = passing_child("remove-session-bus", |command, _scratch| {
        command.env("DBUS_SESSION_BUS_ADDRESS", "unix:path=stand-in");
    });
    assert_eq!(report["DBUS_SESSION_BUS_ADDRESS"], "<absent>");
    remove_scratch(&scratch);
}

#[test]
fn gives_a_test_that_asks_the_session_it_was_started_with() {
    let (report, scratch, fake_home) =
        report_from("session-back", "session", |command, _scratch| {
            command.env("XDG_RUNTIME_DIR", "/stand-in/session");
            command.env("DBUS_SESSION_BUS_ADDRESS", "unix:path=/stand-in/bus");
        });
    assert_eq!(report["XDG_RUNTIME_DIR"], "/stand-in/session");
    assert_eq!(
        report["DBUS_SESSION_BUS_ADDRESS"],
        "unix:path=/stand-in/bus"
    );
    assert_ne!(
        PathBuf::from(&report["HOME"]),
        fake_home,
        "the home stays the empty one"
    );
    remove_scratch(&scratch);
}

#[test]
fn gives_no_session_where_the_process_was_started_with_none() {
    let (report, scratch, _fake_home) =
        report_from("session-none", "session", |command, _scratch| {
            command.env_remove("XDG_RUNTIME_DIR");
            command.env_remove("MONOCHROMATIC_REAL_RUNTIME_DIR");
            command.env_remove("MONOCHROMATIC_REAL_SESSION_BUS");
        });
    assert_eq!(report["XDG_RUNTIME_DIR"], "<absent>");
    assert_eq!(report["DBUS_SESSION_BUS_ADDRESS"], "<absent>");
    remove_scratch(&scratch);
}

#[test]
fn places_the_fresh_folder_under_cargos_test_temporary_folder() {
    let scratch: PathBuf = scratch_dir("cargo-temp-location");
    let fake_home: PathBuf = real_home_dir(&scratch);
    let temporary: PathBuf = scratch.join("temp");
    fs::create_dir_all(&temporary).expect("make the stand-in temporary folder");
    let report_path: PathBuf = scratch.join("report.txt");
    let cargo_temporary: PathBuf = PathBuf::from(env!("CARGO_TARGET_TMPDIR"));
    fs::create_dir_all(&cargo_temporary).expect("make Cargo's test temporary folder");
    let mut command: Command = child_command();
    prepare_child(&mut command, &fake_home, &temporary, &report_path, "pass");
    command.env("CARGO_TARGET_TMPDIR", &cargo_temporary);
    let output: Output = run_child(command);
    assert!(
        output.status.success(),
        "the helper failed: {}",
        String::from_utf8_lossy(&output.stderr)
    );
    let report: BTreeMap<String, String> = report_of(&report_path);
    let home: PathBuf = PathBuf::from(&report["HOME"]);
    let root: PathBuf = home
        .parent()
        .expect("the fresh home has a parent root")
        .to_path_buf();
    assert_eq!(
        root.parent().expect("the fresh root has a parent"),
        cargo_temporary.as_path()
    );
    remove_scratch(&scratch);
}

#[test]
fn falls_back_to_the_real_temporary_folder_when_cargos_path_is_too_long() {
    let (report, scratch, _fake_home) = passing_child("cargo-temp-too-long", |command, scratch| {
        let mut long_path: PathBuf = scratch.join("long-cargo-temp");
        while long_path.as_os_str().len() <= SOCKET_PATH_LIMIT {
            long_path.push("long-folder-name");
        }
        fs::create_dir_all(&long_path).expect("make the long Cargo-like temporary folder");
        command.env("CARGO_TARGET_TMPDIR", &long_path);
    });
    let home: PathBuf = PathBuf::from(&report["HOME"]);
    let root: PathBuf = home
        .parent()
        .expect("the fresh home has a parent root")
        .to_path_buf();
    assert_eq!(
        root.parent().expect("the fresh root has a parent"),
        scratch.join("temp").as_path()
    );
    remove_scratch(&scratch);
}

#[test]
fn keeps_socket_paths_under_the_unix_limit() {
    let scratch: PathBuf = scratch_dir("socket-path");
    let fake_home: PathBuf = real_home_dir(&scratch);
    let temporary: PathBuf = PathBuf::from(env!("CARGO_TARGET_TMPDIR"));
    let report_path: PathBuf = scratch.join("report.txt");
    let mut command: Command = child_command();
    prepare_child(
        &mut command,
        &fake_home,
        temporary.as_path(),
        &report_path,
        "socket",
    );
    let mut long_path: PathBuf = scratch.join("long-cargo-temp");
    while long_path.as_os_str().len() <= SOCKET_PATH_LIMIT {
        long_path.push("long-folder-name");
    }
    fs::create_dir_all(&long_path).expect("make the long Cargo-like temporary folder");
    command.env("CARGO_TARGET_TMPDIR", &long_path);
    let output: Output = run_child(command);
    assert!(
        output.status.success(),
        "the helper failed: {}",
        String::from_utf8_lossy(&output.stderr)
    );
    let report: BTreeMap<String, String> = report_of(&report_path);
    let runtime: PathBuf = PathBuf::from(&report["XDG_RUNTIME_DIR"]);
    let socket_path: PathBuf = runtime.join("socket");
    assert!(
        socket_path.as_os_str().len() <= SOCKET_PATH_LIMIT,
        "the socket path {} is longer than {SOCKET_PATH_LIMIT} bytes",
        socket_path.display()
    );
    assert_eq!(report["SOCKET"], "bound");
    remove_scratch(&scratch);
}

#[test]
fn a_process_without_an_empty_home_runs_no_test() {
    let scratch: PathBuf = scratch_dir("no-room");
    let fake_home: PathBuf = real_home_dir(&scratch);
    let file: PathBuf = scratch.join("a-file");
    fs::write(&file, "").expect("make the file that stands where a folder has to be");
    let report_path: PathBuf = scratch.join("report.txt");
    let mut command: Command = child_command();
    prepare_child(
        &mut command,
        &fake_home,
        file.join("temp").as_path(),
        &report_path,
        "pass",
    );
    let output: Output = run_child(command);
    assert_eq!(output.status.code(), Some(NO_EMPTY_HOME_STATUS));
    let said: String = String::from_utf8_lossy(&output.stderr).into_owned();
    assert!(
        said.contains("no fresh folder could be made in"),
        "it said: {said}"
    );
    assert!(!report_path.exists(), "a test ran without an empty home");
    remove_scratch(&scratch);
}

#[test]
fn a_forked_child_that_exits_leaves_the_folder() {
    let (report, scratch, _fake_home) = report_from("fork", "fork", |_command, _scratch| {});
    assert_eq!(report["HOME.exists"], "true");
    remove_scratch(&scratch);
}

#[test]
fn removes_the_folder_after_a_passing_process() {
    let (report, scratch, _fake_home) = passing_child("remove-after-pass", |_command, _scratch| {});
    let home: PathBuf = PathBuf::from(&report["HOME"]);
    let root: PathBuf = home
        .parent()
        .expect("the fresh home has a parent root")
        .to_path_buf();
    assert!(
        !root.exists(),
        "the passing process must remove its fresh root"
    );
    remove_scratch(&scratch);
}

#[test]
fn removes_the_folder_after_a_failing_process() {
    let (report, scratch, _fake_home) =
        report_from("remove-after-fail", "fail", |_command, _scratch| {});
    let home: PathBuf = PathBuf::from(&report["HOME"]);
    let root: PathBuf = home
        .parent()
        .expect("the fresh home has a parent root")
        .to_path_buf();
    assert!(
        !root.exists(),
        "the failing process must remove its fresh root"
    );
    remove_scratch(&scratch);
}

#[test]
fn a_killed_process_leaves_only_its_folder() {
    let scratch: PathBuf = scratch_dir("killed-process");
    let fake_home: PathBuf = real_home_dir(&scratch);
    let temporary: PathBuf = scratch.join("temp");
    fs::create_dir_all(&temporary).expect("make the stand-in temporary folder");
    let report_a: PathBuf = scratch.join("report-a.txt");
    let mut command_a: Command = child_command();
    prepare_child(&mut command_a, &fake_home, &temporary, &report_a, "hold");
    let mut child_a: Child = command_a
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .expect("start the child that will be killed");
    wait_for_report(&report_a, &mut child_a);
    child_a.kill().expect("kill the child process");
    let _killed_output: Output = child_a
        .wait_with_output()
        .expect("reap the killed child process");
    let report_map_a: BTreeMap<String, String> = report_of(&report_a);
    let root_a: PathBuf = PathBuf::from(&report_map_a["HOME"])
        .parent()
        .expect("the fresh home has a parent root")
        .to_path_buf();
    assert!(root_a.is_dir(), "the killed process leaves its fresh root");
    let mut entries: Vec<String> = fs::read_dir(&root_a)
        .expect("list the killed process's fresh root")
        .map(|entry| {
            return entry
                .expect("read a fresh folder entry")
                .file_name()
                .to_string_lossy()
                .into_owned();
        })
        .collect();
    entries.sort();
    let mut expected: Vec<String> = FRESH_FOLDER_NAMES
        .iter()
        .map(|name| {
            return String::from(*name);
        })
        .collect();
    expected.sort();
    assert_eq!(
        entries, expected,
        "the killed process leaves only its fresh folders"
    );
    let report_b: PathBuf = scratch.join("report-b.txt");
    let mut command_b: Command = child_command();
    prepare_child(&mut command_b, &fake_home, &temporary, &report_b, "pass");
    let output_b: Output = run_child(command_b);
    assert!(
        output_b.status.success(),
        "the second helper failed: {}",
        String::from_utf8_lossy(&output_b.stderr)
    );
    let report_map_b: BTreeMap<String, String> = report_of(&report_b);
    let root_b: PathBuf = PathBuf::from(&report_map_b["HOME"])
        .parent()
        .expect("the fresh home has a parent root")
        .to_path_buf();
    assert_ne!(root_a, root_b, "a later process makes its own fresh root");
    assert!(
        !root_b.exists(),
        "the later passing process removes only its own root"
    );
    assert!(
        root_a.is_dir(),
        "the later process leaves the killed process's root alone"
    );
    let remaining: Vec<PathBuf> = fs::read_dir(&temporary)
        .expect("list the stand-in temporary folder")
        .map(|entry| {
            return entry.expect("read a temporary folder entry").path();
        })
        .collect();
    assert_eq!(
        remaining,
        vec![root_a.clone()],
        "only the killed process's folder remains"
    );
    fs::remove_dir_all(&root_a).expect("remove the killed process's fresh root");
    remove_scratch(&scratch);
}

#[test]
fn child_processes_inherit_the_same_home_and_create_none_of_their_own() {
    let scratch: PathBuf = scratch_dir("inherited-home");
    let report_path: PathBuf = scratch.join("report.txt");
    let parent_home: std::ffi::OsString = env::var_os("HOME").expect("HOME is set in the parent");
    let parent_real: std::ffi::OsString =
        env::var_os(GUARD_VARIABLE).expect("the parent is isolated");
    let mut command: Command = child_command();
    command.env(HELPER_MODE_VARIABLE, "pass");
    command.env(REPORT_PATH_VARIABLE, &report_path);
    let output: Output = run_child(command);
    assert!(
        output.status.success(),
        "the inherited helper failed: {}",
        String::from_utf8_lossy(&output.stderr)
    );
    let report: BTreeMap<String, String> = report_of(&report_path);
    assert_eq!(
        PathBuf::from(&report["HOME"]),
        PathBuf::from(parent_home),
        "a child process keeps its parent's fresh home"
    );
    assert_eq!(
        PathBuf::from(&report[GUARD_VARIABLE]),
        PathBuf::from(parent_real),
        "a child process keeps the real home record"
    );
    let parent_marker: PathBuf = real_home_path("real-marker");
    assert_eq!(
        PathBuf::from(&report["REAL"]),
        parent_marker,
        "a child process names the same real home"
    );
    remove_scratch(&scratch);
}

#[test]
fn a_list_run_creates_no_folder() {
    let scratch: PathBuf = scratch_dir("list-run");
    let fake_home: PathBuf = real_home_dir(&scratch);
    let temporary: PathBuf = scratch.join("temp");
    let cargo_temporary: PathBuf = scratch.join("cargo-temp");
    let report_path: PathBuf = scratch.join("report.txt");
    let executable: PathBuf = env::current_exe().expect("find this test binary");
    let mut command = Command::new(executable);
    command.arg("--list");
    command.env_remove(GUARD_VARIABLE);
    command.env_remove("CARGO_HOME");
    command.env_remove("RUSTUP_HOME");
    command.env_remove("DBUS_SESSION_BUS_ADDRESS");
    command.env("HOME", &fake_home);
    command.env("USERPROFILE", &fake_home);
    command.env("TMPDIR", &temporary);
    command.env("TMP", &temporary);
    command.env("TEMP", &temporary);
    command.env("CARGO_TARGET_TMPDIR", &cargo_temporary);
    command.env(REPORT_PATH_VARIABLE, &report_path);
    let output: Output = run_child(command);
    assert!(
        output.status.success(),
        "the list run failed: {}",
        String::from_utf8_lossy(&output.stderr)
    );
    let listing: String = String::from_utf8_lossy(&output.stdout).into_owned();
    assert!(listing.contains(HELPER_TEST_NAME), "the list names tests");
    assert!(
        !temporary.exists(),
        "a list run creates no folder in the real temporary folder"
    );
    assert!(
        !cargo_temporary.exists(),
        "a list run creates no folder in Cargo's temporary folder"
    );
    assert!(!report_path.exists(), "a list run starts no helper test");
    remove_scratch(&scratch);
}

#[test]
fn names_a_path_in_the_real_home() {
    let (report, scratch, fake_home) = passing_child("real-home-marker", |_command, _scratch| {});
    assert_eq!(
        PathBuf::from(&report["REAL"]),
        fake_home.join("real-marker")
    );
    remove_scratch(&scratch);
}

#[test]
fn git_in_the_empty_home_is_the_real_git_behind_the_wrapper() {
    let (report, scratch, _fake_home) =
        report_from("real-git-behind-wrapper", "git", |command, scratch| {
            let (wrapper, real) = git_stand_ins(scratch, "monochromatic-git-policy-cli");
            command.env("PATH", path_of(&[wrapper.as_path(), real.as_path()]));
        });
    let home: PathBuf = PathBuf::from(&report["HOME"]);
    let root: PathBuf = home
        .parent()
        .expect("the fresh home has a parent root")
        .to_path_buf();
    let old_path: String = path_of(&[&scratch.join("wrapper"), &scratch.join("real")]);
    assert_eq!(
        report["GIT"], REAL_GIT_WORDS,
        "the wrapper stand-in answered instead of the real Git"
    );
    assert_eq!(
        report["PATH"],
        format!("{}:{old_path}", root.join("bin").display())
    );
    assert_eq!(report["START_PATH"], old_path);
    assert_eq!(report["BIN.exists"], "true");
    assert_eq!(
        PathBuf::from(&report["BIN.git"]),
        scratch.join("real").join("git")
    );
    remove_scratch(&scratch);
}

#[test]
fn a_wrapper_whose_name_carries_a_suffix_is_still_the_wrapper() {
    let (report, scratch, _fake_home) =
        report_from("wrapper-name-suffix", "git", |command, scratch| {
            let (wrapper, real) =
                git_stand_ins(scratch, "monochromatic-git-policy-cli-0.6.1-alpha.154");
            command.env("PATH", path_of(&[wrapper.as_path(), real.as_path()]));
        });
    assert_eq!(report["GIT"], REAL_GIT_WORDS);
    assert_eq!(report["BIN.exists"], "true");
    remove_scratch(&scratch);
}

#[test]
fn leaves_the_search_path_alone_when_the_real_git_stands_first() {
    let (report, scratch, _fake_home) = report_from("real-git-first", "git", |command, scratch| {
        let (wrapper, real) = git_stand_ins(scratch, "monochromatic-git-policy-cli");
        command.env("PATH", path_of(&[real.as_path(), wrapper.as_path()]));
    });
    let old_path: String = path_of(&[&scratch.join("real"), &scratch.join("wrapper")]);
    assert_eq!(report["GIT"], REAL_GIT_WORDS);
    assert_eq!(report["PATH"], old_path);
    assert_eq!(report["START_PATH"], old_path);
    assert_eq!(report["BIN.exists"], "false");
    remove_scratch(&scratch);
}

#[test]
fn leaves_the_search_path_alone_when_only_the_wrapper_stands_on_it() {
    let (report, scratch, _fake_home) =
        report_from("only-the-wrapper", "git", |command, scratch| {
            let (wrapper, _real) = git_stand_ins(scratch, "monochromatic-git-policy-cli");
            command.env("PATH", path_of(&[wrapper.as_path()]));
        });
    let old_path: String = path_of(&[&scratch.join("wrapper")]);
    assert_eq!(report["GIT"], WRAPPER_WORDS);
    assert_eq!(report["PATH"], old_path);
    assert_eq!(report["START_PATH"], old_path);
    assert_eq!(report["BIN.exists"], "false");
    remove_scratch(&scratch);
}

#[test]
fn leaves_the_search_path_alone_when_no_git_stands_on_it() {
    let (report, scratch, _fake_home) = report_from("no-git-on-path", "git", |command, scratch| {
        let empty: PathBuf = scratch.join("empty-path");
        fs::create_dir_all(&empty).expect("make the empty PATH folder");
        command.env("PATH", empty.to_string_lossy().to_string());
    });
    let old_path: String = scratch.join("empty-path").to_string_lossy().to_string();
    assert_eq!(report["PATH"], old_path);
    assert_eq!(report["START_PATH"], old_path);
    assert_eq!(report["BIN.exists"], "false");
    assert!(
        report["GIT"].starts_with("<no git:"),
        "git ran without any git on PATH: {}",
        report["GIT"]
    );
    remove_scratch(&scratch);
}

#[test]
fn a_child_with_a_cleared_environment_keeps_what_it_did_before() {
    let scratch: PathBuf = scratch_dir("cleared-environment");
    let fake_home: PathBuf = real_home_dir(&scratch);
    let temporary: PathBuf = scratch.join("temp");
    fs::create_dir_all(&temporary).expect("make the stand-in temporary folder");
    let report_path: PathBuf = scratch.join("report.txt");
    let mut command: Command = child_command();
    command.env_clear();
    command.env("HOME", &fake_home);
    command.env("USERPROFILE", &fake_home);
    command.env("TMPDIR", &temporary);
    command.env("TMP", &temporary);
    command.env("TEMP", &temporary);
    command.env(HELPER_MODE_VARIABLE, "pass");
    command.env(REPORT_PATH_VARIABLE, &report_path);
    let output: Output = run_child(command);
    assert!(
        output.status.success(),
        "the cleared child failed: {}",
        String::from_utf8_lossy(&output.stderr)
    );
    let report: BTreeMap<String, String> = report_of(&report_path);
    assert_eq!(report["PATH"], "<absent>");
    assert_eq!(report["START_PATH"], "");
    assert_eq!(report["BIN.exists"], "false");
    assert_eq!(report["HOME.exists"], "true");
    remove_scratch(&scratch);
}
