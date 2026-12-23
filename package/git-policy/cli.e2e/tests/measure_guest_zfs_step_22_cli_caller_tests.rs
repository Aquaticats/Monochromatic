//! What:
//!  Caller-level controls for the step 22 measurement CLI executable.
//! Why:
//!  They exercise the real binary's option scan,
//!  backend refusal,
//!  log folder creation,
//!  child program start and exit status with an inert native stand-in.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! const run = spawnSync(node, ['e2e/zfs-step-22-measurements-guest.ts', ...argv], { env });
//! ```

use git_policy_cli_container_tests::guest_options_recipe_step::guest_recipe_path;
use serde_json::Value;
use std::fs;
use std::os::unix::fs::{
    PermissionsExt,
    symlink,
};
use std::path::{
    Path,
    PathBuf,
};
use std::process::{
    Command,
    Output,
};

/// Build one JSON object from ordered fields.
fn object_of(fields: Vec<(&str, Value)>) -> Value {
    let mut map: serde_json::Map<String, Value> = serde_json::Map::new();
    for (name, value) in fields {
        map.insert(name.to_owned(), value);
    }
    return Value::Object(map);
}

/// Create one disposable case folder under the crate's target directory.
fn fresh_case(name: &str) -> tempfile::TempDir {
    let parent: PathBuf = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("target");
    fs::create_dir_all(parent.as_path()).expect("target folder exists");
    let _name: &str = name;
    return tempfile::tempdir_in(parent.as_path()).expect("case folder");
}

/// Build an isolated environment for one binary invocation.
fn isolated_command(
    case_root: &Path,
    body: &mut dyn FnMut(&mut Command),
) -> Command {
    let mut command: Command = Command::new(env!("CARGO_BIN_EXE_measure_guest_zfs_step_22"));
    let _ = command
        .env_clear()
        .env("HOME", case_root.join("home"))
        .env("LANG", "C")
        .env("LC_ALL", "C");
    body(&mut command);
    return command;
}

/// Run one binary invocation and answer its output.
fn run_command(mut command: Command) -> Output {
    return command.output().expect("the driver binary starts");
}

/// Read one JSONL call record list.
fn recorded_calls(path: &Path) -> Vec<Value> {
    if !path.exists() {
        return Vec::new();
    }
    let text: String = fs::read_to_string(path).expect("call record reads");
    let mut calls: Vec<Value> = Vec::new();
    for line in text.split('\n') {
        if line.is_empty() {
            continue;
        }
        calls.push(serde_json::from_str(line).expect("call record is JSON"));
    }
    return calls;
}

/// Install the inert stand-in under one program name in a case bin folder.
fn install_stand_in(
    case_root: &Path,
    program: &str,
) -> PathBuf {
    let bin: PathBuf = case_root.join("bin");
    fs::create_dir_all(bin.as_path()).expect("bin folder");
    let link: PathBuf = bin.join(program);
    symlink(
        env!("CARGO_BIN_EXE_measure_guest_zfs_step_22_stand_in_program"),
        link.as_path(),
    )
    .expect("stand-in link");
    return bin;
}

#[test]
fn binary_rejects_unknown_steps_and_backends_with_isolated_paths() {
    let scratch: tempfile::TempDir = fresh_case("cli-errors");
    let root: PathBuf = scratch.path().to_path_buf();
    fs::create_dir_all(root.join("home").as_path()).expect("home folder");
    let check_home: PathBuf = root.join("check-home");
    let output: Output = run_command(isolated_command(root.as_path(), &mut |command| {
        let _ = command
            .env("CHECK_HOME", check_home.as_path())
            .env("MVM_BACKEND", "libvirt")
            .args(["nope", "--name", "guest-a", "--log-dir"]);
        let _ = command.arg(root.join("logs"));
    }));
    assert_eq!(output.status.code(), Some(1));
    assert!(output.stdout.is_empty());
    assert_eq!(
        String::from_utf8_lossy(output.stderr.as_slice()),
        "Error: unknown step 'nope'; use create, prepare, run, destroy or all\n"
    );
    assert!(check_home.join("home").is_dir());
    assert!(check_home.join("runtime").is_dir());
    let missing: Output = run_command(isolated_command(root.as_path(), &mut |command| {
        let _ = command
            .env("CHECK_HOME", root.join("missing-check"))
            .args(["create", "--name", "guest-a", "--log-dir"]);
        let _ = command.arg(root.join("logs"));
    }));
    assert_eq!(missing.status.code(), Some(1));
    assert!(missing.stdout.is_empty());
    assert_eq!(
        String::from_utf8_lossy(missing.stderr.as_slice()),
        "Error: no backend named: a guest driver drives libvirt, beam, ovh, gcloud, local-beam-gcloud, and MVM_BACKEND or --backend must name one of those\n"
    );
    assert!(!root.join("missing-check").exists());
    let unknown: Output = run_command(isolated_command(root.as_path(), &mut |command| {
        let _ = command
            .env("MVM_BACKEND", "hetzner")
            .args(["create", "--name", "guest-a", "--log-dir"]);
        let _ = command.arg(root.join("logs"));
    }));
    assert_eq!(unknown.status.code(), Some(1));
    assert_eq!(
        String::from_utf8_lossy(unknown.stderr.as_slice()),
        "Error: unknown backend 'hetzner': a guest driver drives libvirt, beam, ovh, gcloud, local-beam-gcloud, and MVM_BACKEND or --backend must name one of those\n"
    );
}

#[test]
fn binary_starts_the_inert_node_stand_in_with_the_recipe_arguments() {
    let scratch: tempfile::TempDir = fresh_case("cli-create");
    let root: PathBuf = scratch.path().to_path_buf();
    fs::create_dir_all(root.join("home").as_path()).expect("home folder");
    let bin: PathBuf = install_stand_in(root.as_path(), "node");
    let calls_path: PathBuf = root.join("calls.jsonl");
    let log_dir: PathBuf = root.join("logs");
    let output: Output = run_command(isolated_command(root.as_path(), &mut |command| {
        let _ = command
            .env("PATH", format!("{}:/usr/bin:/bin", bin.display()))
            .env("MVM_BACKEND", "libvirt")
            .env(
                "MEASURE_GUEST_ZFS_STEP_22_STAND_IN_CALLS",
                calls_path.as_path(),
            )
            .args(["create", "--name", "guest-a", "--log-dir"]);
        let _ = command.arg(log_dir.as_path());
    }));
    assert_eq!(output.status.code(), Some(0));
    assert!(output.stdout.is_empty());
    assert!(output.stderr.is_empty());
    let calls: Vec<Value> = recorded_calls(calls_path.as_path());
    assert_eq!(calls.len(), 1);
    assert_eq!(
        calls[0],
        object_of(vec![
            ("program", Value::String(String::from("node"))),
            (
                "args",
                Value::Array(vec![
                    Value::String(guest_recipe_path().to_string_lossy().into_owned()),
                    Value::String(String::from("create")),
                    Value::String(String::from("--backend")),
                    Value::String(String::from("libvirt")),
                    Value::String(String::from("--name")),
                    Value::String(String::from("guest-a")),
                    Value::String(String::from("--log-dir")),
                    Value::String(log_dir.to_string_lossy().into_owned()),
                    Value::String(String::from("--needs-vm")),
                    Value::String(String::from("kernel-modules")),
                ]),
            ),
        ])
    );
    let mode: u32 = fs::metadata(log_dir.as_path())
        .expect("log folder metadata")
        .permissions()
        .mode()
        & 0o777;
    assert_eq!(mode, 0o700);
}

#[test]
fn binary_first_flag_wins_and_reports_a_refused_recipe_step() {
    let scratch: tempfile::TempDir = fresh_case("cli-duplicates");
    let root: PathBuf = scratch.path().to_path_buf();
    fs::create_dir_all(root.join("home").as_path()).expect("home folder");
    let bin: PathBuf = install_stand_in(root.as_path(), "node");
    let calls_path: PathBuf = root.join("calls.jsonl");
    let first_log: PathBuf = root.join("logs-one");
    let second_log: PathBuf = root.join("logs-two");
    let output: Output = run_command(isolated_command(root.as_path(), &mut |command| {
        let _ = command
            .env("PATH", format!("{}:/usr/bin:/bin", bin.display()))
            .env("MVM_BACKEND", "libvirt")
            .env(
                "MEASURE_GUEST_ZFS_STEP_22_STAND_IN_CALLS",
                calls_path.as_path(),
            )
            .env("MEASURE_GUEST_ZFS_STEP_22_STAND_IN_STATUS", "7")
            .args([
                "create",
                "--name",
                "first",
                "--name",
                "second",
                "--log-dir",
            ]);
        let _ = command.arg(first_log.as_path());
        let _ = command.arg("--log-dir").arg(second_log.as_path());
    }));
    assert_eq!(output.status.code(), Some(1));
    assert!(output.stdout.is_empty());
    assert_eq!(
        String::from_utf8_lossy(output.stderr.as_slice()),
        "GuestDriverError: the guest recipe's create step exited 7\n"
    );
    let calls: Vec<Value> = recorded_calls(calls_path.as_path());
    assert_eq!(calls.len(), 1);
    let args: &Vec<Value> = calls[0]["args"].as_array().expect("args list");
    assert_eq!(args[5], Value::String(String::from("first")));
    assert_eq!(args[7], Value::String(first_log.to_string_lossy().into_owned()));
    assert!(first_log.is_dir());
    assert!(!second_log.exists());
}

/// What:
///  A driver command that names an unknown step and no backend refuses the run.
/// Why:
///  The missing backend must be reported before the unknown step,
///  so a caller learns how to name a backend rather than which steps exist.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// spawnSync(node, ['e2e/zfs-step-22-measurements-guest.ts', 'no-such-step']);
/// ```
#[test]
fn unknown_step_without_a_backend_refuses_with_the_missing_backend_message() {
    let scratch: tempfile::TempDir = fresh_case("cli-no-backend-unknown-step");
    let root: PathBuf = scratch.path().to_path_buf();
    fs::create_dir_all(root.join("home").as_path()).expect("home folder");
    let logs: PathBuf = root.join("logs");
    let output: Output = run_command(isolated_command(root.as_path(), &mut |command| {
        let _ = command
            .args(["no-such-step", "--name", "guest-a", "--log-dir"])
            .arg(logs.as_path());
    }));
    assert_eq!(output.status.code(), Some(1), "missing backend exit code");
    assert!(output.stdout.is_empty(), "missing backend stdout");
    assert_eq!(
        String::from_utf8_lossy(output.stderr.as_slice()).into_owned(),
        "Error: no backend named: a guest driver drives libvirt, beam, ovh, gcloud, local-beam-gcloud, and MVM_BACKEND or --backend must name one of those\n",
        "missing backend stderr"
    );
    assert!(!logs.exists(), "missing backend leaves no log folder");
}
