//! What:
//!  Runs the real `check_guest_slot_move` binary over inert stand-ins in disposable folders.
//! Why:
//!  Callers depend on the CLI flags,
//!  default values,
//!  exit codes,
//!  streams and refusal sentences of the runnable entry point.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! const out = spawnSync(process.execPath, ['e2e/slot-state-and-move-refusal-guest.ts', step, ...flags], { env });
//! ```

use git_policy_cli_e2e::check_guest_slot_move_cli::{
    DEFAULT_NAME,
    default_log_dir,
    parse_command_line,
    request_of,
};
use crate::check_guest_slot_move_support::case::fresh_case;
use crate::check_guest_slot_move_support::run_cases::{
    find_case,
    materialized_argv,
    run_binary,
};
use crate::check_guest_slot_move_support::fixture_io::{
    field,
    fixture_driver,
    materialize,
    normalize,
    read_calls,
    repo_root,
};
use serde_json::Value;
use std::path::{
    Path,
    PathBuf,
};
use std::process::Output;

/// Run one fixture's stored argv through the real binary.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const output = spawnSync(driver, input.argv, { cwd: caseDir, env });
/// ```
fn run_stored_case(
    document: &Value,
    name: &str,
    case_dir: &Path,
    repo: &Path,
) -> Output {
    let case_entry: &Value = find_case(document, name);
    let input: &Value = &case_entry["input"];
    let argv: Vec<String> = materialized_argv(input, case_dir, repo);
    return run_binary(argv.as_slice(), input, case_dir, repo);
}

/// The expected refusal line the binary writes for one failed fixture outcome.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// `${error.name}: ${error.message}\n`;
/// ```
fn failure_line(expected_materialized: &Value) -> String {
    let error: &Value = &expected_materialized["outcome"]["error"];
    return format!(
        "{}: {}\n",
        field(error, "name"),
        field(error, "message")
    );
}

/// The default name,
/// log folder and flag parsing keep the TypeScript values.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// guestDriverOptions({ argv: [], defaultName: 'git-policy-cli-slot-state', defaultLogDir });
/// ```
#[test]
fn defaults_and_flags_match_the_typescript_options() {
    let empty: Vec<String> = Vec::new();
    let command = parse_command_line(empty.as_slice()).expect("empty line parses");
    let request = request_of(&command);
    assert_eq!(request.options.step, "");
    assert_eq!(request.options.name, DEFAULT_NAME);
    assert_eq!(request.options.log_dir, default_log_dir());
    assert!(request
        .options
        .log_dir
        .ends_with("package/git-policy/cli/target/slot-state-guest-logs"));
    assert!(!request.options.keep_guest);
    assert_eq!(request.backend_flag_word, None);
    let argv: Vec<String> = [
        "all",
        "--name",
        "guest-a",
        "--log-dir",
        "/logs",
        "--keep-guest",
        "--backend",
        "ovh",
    ]
    .iter()
    .map(|word| return (*word).to_owned())
    .collect();
    let full = parse_command_line(argv.as_slice()).expect("full line parses");
    let full_request = request_of(&full);
    assert_eq!(full_request.options.step, "all");
    assert_eq!(full_request.options.name, "guest-a");
    assert_eq!(full_request.options.log_dir, "/logs");
    assert!(full_request.options.keep_guest);
    assert_eq!(full_request.backend_flag_word.as_deref(), Some("ovh"));
}

/// Clap prints help and exits zero for `--help`.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// expect(out.status).toBe(0);
/// ```
#[test]
fn clap_help_prints_usage_and_exits_zero() {
    let document: Value = fixture_driver();
    let repo: PathBuf = repo_root();
    let scratch = fresh_case("slot-state-help-");
    let case_dir = scratch.path();
    let input: &Value = &find_case(&document, "unknown-step")["input"];
    let argv: Vec<String> = vec![String::from("--help")];
    let output = run_binary(argv.as_slice(), input, case_dir, repo.as_path());
    assert_eq!(output.status.code(), Some(0));
    let stdout: String = String::from_utf8_lossy(output.stdout.as_slice()).into_owned();
    let stderr: String = String::from_utf8_lossy(output.stderr.as_slice()).into_owned();
    assert!(stdout.contains("check_guest_slot_move"));
    assert!(stdout.contains("Usage:"));
    assert_eq!(stderr, "");
}

/// An unknown option is refused through clap with status two.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// expect(out.status).toBe(2);
/// ```
#[test]
fn clap_refuses_an_unknown_flag() {
    let document: Value = fixture_driver();
    let repo: PathBuf = repo_root();
    let scratch = fresh_case("slot-state-unknown-flag-");
    let case_dir = scratch.path();
    let input: &Value = &find_case(&document, "unknown-step")["input"];
    let argv: Vec<String> = ["create", "--no-such-flag"]
        .iter()
        .map(|word| return (*word).to_owned())
        .collect();
    let output = run_binary(argv.as_slice(), input, case_dir, repo.as_path());
    assert_eq!(output.status.code(), Some(2));
    let stderr: String = String::from_utf8_lossy(output.stderr.as_slice()).into_owned();
    assert!(stderr.contains("unexpected argument"));
    assert!(output.stdout.is_empty());
}

/// An unknown step exits one after making the log folder and prints the captured refusal.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// throw new Error(`unknown step 'bogus'; use create, prepare, run, destroy, all`);
/// ```
#[test]
fn unknown_step_exits_one_after_making_the_log_folder() {
    let document: Value = fixture_driver();
    let repo: PathBuf = repo_root();
    let scratch = fresh_case("slot-state-unknown-step-");
    let case_dir = scratch.path();
    let expected: Value = materialize(
        &find_case(&document, "unknown-step")["expected"],
        case_dir,
        repo.as_path(),
    );
    let output = run_stored_case(&document, "unknown-step", case_dir, repo.as_path());
    assert_eq!(output.status.code(), Some(1));
    assert!(output.stdout.is_empty());
    assert_eq!(
        String::from_utf8_lossy(output.stderr.as_slice()).into_owned(),
        failure_line(&expected)
    );
    assert!(case_dir.join("logs").is_dir());
}

/// A missing or unknown backend refuses before the log folder is made.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// expect(() => guestBackend()).toThrow('no backend named');
/// ```
#[test]
fn missing_and_unknown_backends_refuse_before_the_log_folder() {
    let document: Value = fixture_driver();
    let repo: PathBuf = repo_root();
    for name in ["create-no-backend-named", "create-unknown-backend-env"] {
        let scratch = fresh_case("slot-state-backend-");
        let case_dir = scratch.path();
        let expected: Value = materialize(
            &find_case(&document, name)["expected"],
            case_dir,
            repo.as_path(),
        );
        let output = run_stored_case(&document, name, case_dir, repo.as_path());
        assert_eq!(output.status.code(), Some(1), "{name}");
        assert!(output.stdout.is_empty(), "{name}");
        assert_eq!(
            String::from_utf8_lossy(output.stderr.as_slice()).into_owned(),
            failure_line(&expected),
            "{name}"
        );
        assert!(!case_dir.join("logs").exists(), "{name}");
    }
}

/// A successful recipe step prints its finished line and runs the recipe argv.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// expect(out.stdout).toBe(`git-policy slot-state guest: step 'create' finished; logs in ${caseDir}/logs\n`);
/// ```
#[test]
fn create_libvirt_prints_finished_line_and_matches_calls() {
    let document: Value = fixture_driver();
    let repo: PathBuf = repo_root();
    let scratch = fresh_case("slot-state-create-");
    let case_dir = scratch.path();
    let case_entry: &Value = find_case(&document, "create-libvirt");
    let expected: Value =
        materialize(&case_entry["expected"], case_dir, repo.as_path());
    let output = run_stored_case(&document, "create-libvirt", case_dir, repo.as_path());
    assert_eq!(output.status.code(), Some(0));
    assert_eq!(
        String::from_utf8_lossy(output.stdout.as_slice()).into_owned(),
        field(&expected, "stdout")
    );
    assert_eq!(
        String::from_utf8_lossy(output.stderr.as_slice()).into_owned(),
        ""
    );
    let calls: Value = normalize(&read_calls(case_dir), case_dir, repo.as_path());
    assert_eq!(calls, case_entry["expected"]["calls"]);
}

/// The keep-guest `all` run prints both its kept line and its finished line.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// console.log(`${label}: --keep-guest kept '${name}' to inspect and destroy`);
/// ```
#[test]
fn all_with_keep_guest_prints_both_lines_and_matches_calls() {
    let document: Value = fixture_driver();
    let repo: PathBuf = repo_root();
    let scratch = fresh_case("slot-state-keep-");
    let case_dir = scratch.path();
    let case_entry: &Value = find_case(&document, "all-keep-guest-ovh-success");
    let expected: Value =
        materialize(&case_entry["expected"], case_dir, repo.as_path());
    let output = run_stored_case(
        &document,
        "all-keep-guest-ovh-success",
        case_dir,
        repo.as_path(),
    );
    assert_eq!(output.status.code(), Some(0));
    assert_eq!(
        String::from_utf8_lossy(output.stdout.as_slice()).into_owned(),
        field(&expected, "stdout")
    );
    assert_eq!(
        String::from_utf8_lossy(output.stderr.as_slice()).into_owned(),
        ""
    );
    let calls: Value = normalize(&read_calls(case_dir), case_dir, repo.as_path());
    assert_eq!(calls, case_entry["expected"]["calls"]);
}

/// A failed work step and a failed destruction print both refusals and exit one.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// console.error(`${label}: destroying '${name}' also failed: ${String(destruction)}`);
/// throw workError;
/// ```
#[test]
fn all_work_and_destroy_failure_reports_both_failures() {
    let document: Value = fixture_driver();
    let repo: PathBuf = repo_root();
    let scratch = fresh_case("slot-state-two-failures-");
    let case_dir = scratch.path();
    let case_entry: &Value = find_case(&document, "all-work-and-destroy-failure");
    let expected: Value =
        materialize(&case_entry["expected"], case_dir, repo.as_path());
    let output = run_stored_case(
        &document,
        "all-work-and-destroy-failure",
        case_dir,
        repo.as_path(),
    );
    assert_eq!(output.status.code(), Some(1));
    assert!(output.stdout.is_empty());
    let expected_stderr: String = format!(
        "{}{}",
        field(&expected, "stderr"),
        failure_line(&expected)
    );
    assert_eq!(
        String::from_utf8_lossy(output.stderr.as_slice()).into_owned(),
        expected_stderr
    );
}

/// A kept guest after a prepare failure prints its kept line before the refusal.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// console.log(`${label}: --keep-guest kept '${name}' to inspect and destroy`);
/// throw error;
/// ```
#[test]
fn kept_guest_after_prepare_failure_prints_the_kept_line_then_refuses() {
    let document: Value = fixture_driver();
    let repo: PathBuf = repo_root();
    let scratch = fresh_case("slot-state-kept-failure-");
    let case_dir = scratch.path();
    let case_entry: &Value = find_case(&document, "all-keep-guest-prepare-failure");
    let expected: Value =
        materialize(&case_entry["expected"], case_dir, repo.as_path());
    let output = run_stored_case(
        &document,
        "all-keep-guest-prepare-failure",
        case_dir,
        repo.as_path(),
    );
    assert_eq!(output.status.code(), Some(1));
    assert_eq!(
        String::from_utf8_lossy(output.stdout.as_slice()).into_owned(),
        field(&expected, "stdout")
    );
    assert_eq!(
        String::from_utf8_lossy(output.stderr.as_slice()).into_owned(),
        failure_line(&expected)
    );
}

/// A pulled arm log missing a marker and a failed shared-folder step both exit one.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// throw new Error(`the pulled slot-state log lacks ${marker}; ...`);
/// ```
#[test]
fn missing_markers_and_shared_folder_failure_refuse_through_the_binary() {
    let document: Value = fixture_driver();
    let repo: PathBuf = repo_root();
    for case_name in ["run-libvirt-missing-markers", "run-ovh-shared-folder-failure"] {
        let scratch = fresh_case("slot-state-run-failure-");
        let case_dir = scratch.path();
        let expected: Value = materialize(
            &find_case(&document, case_name)["expected"],
            case_dir,
            repo.as_path(),
        );
        let output = run_stored_case(&document, case_name, case_dir, repo.as_path());
        assert_eq!(output.status.code(), Some(1), "{case_name}");
        assert!(output.stdout.is_empty(), "{case_name}");
        assert_eq!(
            String::from_utf8_lossy(output.stderr.as_slice()).into_owned(),
            failure_line(&expected),
            "{case_name}"
        );
    }
}

/// What:
///  A driver command that names an unknown step and no backend refuses the run.
/// Why:
///  The missing backend must be reported before the unknown step,
///  so a caller learns how to name a backend rather than which steps exist.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// spawnSync(node, ['e2e/slot-state-and-move-refusal-guest.ts', 'no-such-step']);
/// ```
#[test]
fn unknown_step_without_a_backend_refuses_with_the_missing_backend_message() {
    let document: Value = fixture_driver();
    let repo: PathBuf = repo_root();
    let scratch = fresh_case("slot-state-no-backend-unknown-step-");
    let case_dir = scratch.path();
    let input: &Value = &find_case(&document, "create-no-backend-named")["input"];
    let argv: Vec<String> = vec![String::from("no-such-step")];
    let output = run_binary(argv.as_slice(), input, case_dir, repo.as_path());
    assert_eq!(output.status.code(), Some(1), "missing backend exit code");
    assert!(output.stdout.is_empty(), "missing backend stdout");
    assert_eq!(
        String::from_utf8_lossy(output.stderr.as_slice()).into_owned(),
        "Error: no backend named: a guest driver drives libvirt, beam, ovh, gcloud, local-beam-gcloud, and MVM_BACKEND or --backend must name one of those\n",
        "missing backend stderr"
    );
    assert!(!case_dir.join("logs").exists(), "missing backend leaves no log folder");
}
