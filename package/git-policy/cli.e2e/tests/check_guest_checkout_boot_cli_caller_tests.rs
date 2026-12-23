//! What:
//!  Caller-level controls for the checkout boot CLI executable.
//! Why:
//!  They prove the real binary keeps the captured flags,
//!  backend refusals,
//!  log-folder effects,
//!  recipe failure lines and whole-run create refusal with inert natives.

use git_policy_cli_container_tests::stand_in_program_that_only_exits::write_a_program_that_only_exits;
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

/// The exit status of a stand-in whose work succeeds.
const SUCCEEDS: u8 = 0;
/// The exit status of a stand-in whose work fails.
const FAILS: u8 = 1;

fn fresh_case(prefix: &str) -> tempfile::TempDir {
    let parent: PathBuf = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("target");
    fs::create_dir_all(parent.as_path()).expect("target folder exists");
    let _prefix: &str = prefix;
    return tempfile::tempdir_in(parent.as_path()).expect("case folder");
}

fn install_stand_in(
    case_dir: &Path,
    program: &str,
    status: u8,
) -> PathBuf {
    let bin: PathBuf = case_dir.join("bin");
    fs::create_dir_all(bin.as_path()).expect("bin folder");
    write_a_program_that_only_exits(bin.join(program).as_path(), status);
    return bin;
}

fn run_binary(
    case_dir: &Path,
    argument_words: &[&str],
    extra_environment: &[(&str, &str)],
) -> Output {
    let mut command: Command =
        Command::new(env!("CARGO_BIN_EXE_check_guest_checkout_boot"));
    command.args(argument_words);
    command.env_clear();
    command.env(
        "PATH",
        format!("{}:/usr/bin:/bin", case_dir.join("bin").to_string_lossy()),
    );
    command.env("HOME", case_dir.join("home"));
    command.env("XDG_RUNTIME_DIR", case_dir.join("runtime"));
    command.env("LANG", "C.UTF-8");
    for (name, value) in extra_environment {
        command.env(name, value);
    }
    return command.output().expect("driver binary starts");
}

fn stream_text(bytes: &[u8]) -> String {
    return String::from_utf8_lossy(bytes).into_owned();
}

fn make_case() -> (tempfile::TempDir, PathBuf, String) {
    let scratch = fresh_case("checkout-boot-cli");
    let case_dir: PathBuf = scratch.path().to_path_buf();
    fs::create_dir_all(case_dir.join("home").as_path()).expect("home folder");
    fs::create_dir_all(case_dir.join("runtime").as_path()).expect("runtime folder");
    let logs: String = case_dir.join("logs").to_string_lossy().into_owned();
    return (scratch, case_dir, logs);
}

#[test]
fn create_step_runs_inert_node_and_makes_owner_only_logs() {
    let (scratch, case_dir, logs) = make_case();
    let _bin: PathBuf = install_stand_in(case_dir.as_path(), "node", SUCCEEDS);
    let output: Output = run_binary(
        case_dir.as_path(),
        &[
            "create",
            "--name",
            "guest-a",
            "--log-dir",
            logs.as_str(),
            "--backend",
            "libvirt",
        ],
        &[],
    );
    assert_eq!(output.status.code(), Some(0));
    assert_eq!(
        stream_text(output.stdout.as_slice()),
        format!("zfs step 19 guest: step 'create' finished; logs in {logs}\n")
    );
    assert_eq!(stream_text(output.stderr.as_slice()), "");
    let metadata = fs::metadata(logs.as_str()).expect("logs folder exists");
    assert_eq!(metadata.permissions().mode() & 0o777, 0o700);
    drop(scratch);
}

#[test]
fn first_flag_wins_and_unknown_or_valueless_flags_keep_defaults() {
    let (scratch, case_dir, _logs) = make_case();
    let _bin: PathBuf = install_stand_in(case_dir.as_path(), "node", SUCCEEDS);
    let first: String = case_dir.join("first-logs").to_string_lossy().into_owned();
    let second: String = case_dir.join("second-logs").to_string_lossy().into_owned();
    let duplicate: Output = run_binary(
        case_dir.as_path(),
        &[
            "create",
            "--name",
            "first",
            "--name",
            "second",
            "--log-dir",
            first.as_str(),
            "--log-dir",
            second.as_str(),
            "--backend",
            "ovh",
        ],
        &[],
    );
    assert_eq!(duplicate.status.code(), Some(0));
    assert!(Path::new(first.as_str()).is_dir());
    assert!(!Path::new(second.as_str()).exists());
    let unknown_logs: PathBuf = case_dir.join("unknown-logs");
    let unknown_text: String = unknown_logs.to_string_lossy().into_owned();
    let unknown: Output = run_binary(
        case_dir.as_path(),
        &[
            "create",
            "--name",
            "guest-a",
            "--bogus",
            "value",
            "--log-dir",
            unknown_text.as_str(),
            "--backend",
            "libvirt",
        ],
        &[],
    );
    assert_eq!(unknown.status.code(), Some(0));
    assert!(unknown_logs.is_dir());
    let trailing_logs: PathBuf = case_dir.join("trailing-logs");
    let trailing_text: String = trailing_logs.to_string_lossy().into_owned();
    let trailing: Output = run_binary(
        case_dir.as_path(),
        &[
            "create",
            "--backend",
            "libvirt",
            "--log-dir",
            trailing_text.as_str(),
            "--name",
        ],
        &[],
    );
    assert_eq!(trailing.status.code(), Some(0));
    assert!(trailing_logs.is_dir());
    drop(scratch);
}

#[test]
fn recipe_failure_prints_the_guest_driver_error() {
    let (scratch, case_dir, logs) = make_case();
    let _bin: PathBuf = install_stand_in(case_dir.as_path(), "node", FAILS);
    let output: Output = run_binary(
        case_dir.as_path(),
        &[
            "prepare",
            "--name",
            "guest-a",
            "--log-dir",
            logs.as_str(),
            "--backend",
            "ovh",
        ],
        &[],
    );
    assert_eq!(output.status.code(), Some(1));
    assert_eq!(stream_text(output.stdout.as_slice()), "");
    assert_eq!(
        stream_text(output.stderr.as_slice()),
        "GuestDriverError: the guest recipe's prepare step exited 1\n"
    );
    drop(scratch);
}

#[test]
fn missing_and_unknown_backend_refuse_before_making_logs() {
    let (scratch, case_dir, logs) = make_case();
    let missing: Output = run_binary(
        case_dir.as_path(),
        &["create", "--name", "guest-a", "--log-dir", logs.as_str()],
        &[],
    );
    assert_eq!(missing.status.code(), Some(1));
    assert_eq!(stream_text(missing.stdout.as_slice()), "");
    assert_eq!(
        stream_text(missing.stderr.as_slice()),
        "Error: no backend named: a guest driver drives libvirt, beam, ovh, gcloud, local-beam-gcloud, and MVM_BACKEND or --backend must name one of those\n"
    );
    assert!(!Path::new(logs.as_str()).exists());
    let unknown: Output = run_binary(
        case_dir.as_path(),
        &[
            "create",
            "--name",
            "guest-a",
            "--log-dir",
            logs.as_str(),
            "--backend",
            "hetzner",
        ],
        &[],
    );
    assert_eq!(unknown.status.code(), Some(1));
    assert_eq!(
        stream_text(unknown.stderr.as_slice()),
        "Error: unknown backend 'hetzner': a guest driver drives libvirt, beam, ovh, gcloud, local-beam-gcloud, and MVM_BACKEND or --backend must name one of those\n"
    );
    assert!(!Path::new(logs.as_str()).exists());
    drop(scratch);
}

#[test]
fn unknown_step_refuses_before_making_logs() {
    let (scratch, case_dir, logs) = make_case();
    let output: Output = run_binary(
        case_dir.as_path(),
        &[
            "nope",
            "--log-dir",
            logs.as_str(),
            "--backend",
            "libvirt",
        ],
        &[],
    );
    assert_eq!(output.status.code(), Some(1));
    assert_eq!(stream_text(output.stdout.as_slice()), "");
    assert_eq!(
        stream_text(output.stderr.as_slice()),
        "Error: unknown step 'nope'; use create, prepare, destroy, layout, build, rebuild, harness, record, units, refusals, underlay, snapdir, boot, boot-install, boot-clone, boot-reboot, boot-read, boot-read-failed, migration, shutdown, refused-removal, enclosed-unit, claim-owner, built-removal, remove\n"
    );
    assert!(!Path::new(logs.as_str()).exists());
    drop(scratch);
}

#[test]
fn all_create_failure_reports_no_guest_destroyed() {
    let (scratch, case_dir, logs) = make_case();
    let _bin: PathBuf = install_stand_in(case_dir.as_path(), "node", FAILS);
    let output: Output = run_binary(
        case_dir.as_path(),
        &[
            "all",
            "--name",
            "guest-a",
            "--log-dir",
            logs.as_str(),
            "--backend",
            "ovh",
        ],
        &[],
    );
    assert_eq!(output.status.code(), Some(1));
    assert_eq!(stream_text(output.stdout.as_slice()), "");
    assert_eq!(
        stream_text(output.stderr.as_slice()),
        "zfs step 19 guest: no guest was destroyed, because this run did not create 'guest-a'\nGuestDriverError: the guest recipe's create step exited 1\n"
    );
    drop(scratch);
}

/// What:
///  A driver command that names an unknown step and no backend refuses the run.
/// Why:
///  The missing backend must be reported before the unknown step,
///  so a caller learns how to name a backend rather than which steps exist.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// spawnSync(node, ['e2e/zfs-step-19-guest.ts', 'no-such-step']);
/// ```
#[test]
fn unknown_step_without_a_backend_refuses_with_the_missing_backend_message() {
    let (scratch, case_dir, logs) = make_case();
    let output: Output = run_binary(
        case_dir.as_path(),
        &["no-such-step", "--log-dir", logs.as_str()],
        &[],
    );
    assert_eq!(output.status.code(), Some(1), "missing backend exit code");
    assert_eq!(stream_text(output.stdout.as_slice()), "", "missing backend stdout");
    assert_eq!(
        stream_text(output.stderr.as_slice()),
        "Error: no backend named: a guest driver drives libvirt, beam, ovh, gcloud, local-beam-gcloud, and MVM_BACKEND or --backend must name one of those\n",
        "missing backend stderr"
    );
    assert!(!Path::new(logs.as_str()).exists(), "missing backend leaves no log folder");
    drop(scratch);
}
