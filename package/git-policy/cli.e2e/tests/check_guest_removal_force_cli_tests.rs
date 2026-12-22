//! What:
//!  CLI grammar,
//!  caller-boundary and default-path tests for the removal-force guest driver.
//! Why:
//!  The reference corpus drives documented valid flags;
//!  these controls discriminate rejected grammar inputs,
//!  exit statuses,
//!  final error lines and the default log path without any real guest command.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // node e2e/removal-force-guest.ts <bad input> prints one error line and exits 1.
//! ```

/// Import the disposable case-folder helper for child directories.
/// What:
///     `fresh_case` creates a target-folder temporary directory whose files
///     and modes stay outside real user state.
/// Why:
///     Each binary caller test runs in a disposal folder of its own.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// await mkdtemp(join(packageTarget, 'case-'));
/// ```
#[path = "check_guest_removal_force_support/check_guest_removal_force_case_folder.rs"]
mod check_guest_removal_force_case_folder;

/// Import the driver entry points and helpers under test.
/// What:
///     `DEFAULT_GUEST_NAME`,
/// `RemovalForceStep`,
///     `default_log_directory`,
/// `package_root_above_crate`,
///     `parse_removal_force_command` and `RemovalForceCommand` are the
///     reusable CLI surface.
/// Why:
///     The tests compare the documented grammar,
///     defaults and error behavior.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { options, defaultLogDirectory } from './removal-force-guest.ts';
/// ```
use git_policy_cli_e2e::check_guest_removal_force::{
    DEFAULT_GUEST_NAME,
    RemovalForceCommand,
    RemovalForceStep,
    default_log_directory,
    package_root_above_crate,
    parse_removal_force_command,
};

/// Import the bounded child wait from the shared program supervisor.
/// What:
///     `output_of_within_bound` runs a child command with a deadline and
///     returns its status and captured streams (sibling `Command::output`
///     waits forever).
/// Why:
///     Binary caller tests must not hang on a broken executable.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const output = await execFile(program, args, { timeout: 30_000 });
/// ```
use monochromatic_starting_and_watching_programs::starting_programs_catching_signals_and_keeping_their_output::captured_child_run_to_its_end::output_of_within_bound;

/// Import the process command and output types.
/// What:
///     `Command` starts the built binary with a child-only environment;
///     `Output` holds its status,
///     stdout and stderr (siblings `Child` would need manual waiting).
/// Why:
///     The caller tests run the real binary entry without touching process
///     state.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { spawnSync } from 'node:child_process';
/// ```
use std::process::{
    Command,
    Output,
};

/// Import `Duration` for the child wait ceiling.
/// What:
///     `Duration::from_secs` states the thirty-second bound (siblings raw
///     integers carry no time unit).
/// Why:
///     Every caller wait has a deadline.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const ONE_CALL_MILLISECONDS = 30_000;
/// ```
use std::time::Duration;

/// Import `Path` and `PathBuf` for default path comparisons.
/// What:
///     `Path` borrows a filesystem path and `PathBuf` owns the expected one
///     (siblings `String` lose path normalization).
/// Why:
///     The default log path and package root are filesystem paths.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { resolve } from 'node:path';
/// ```
use std::path::{
    Path,
    PathBuf,
};

/// Import the disposable case helper.
/// What:
///     `fresh_case` makes one target-folder temporary directory and removes it
///     when dropped.
/// Why:
///     The child binary and its log path stay in disposable state.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const scratch = await mkdtemp(join(packageTarget, 'removal-force-cli-'));
/// ```
use crate::check_guest_removal_force_case_folder::fresh_case;

/// The maximum time one built-binary caller call may take.
const ONE_CALL_CEILING: Duration = Duration::from_secs(30);

/// Run the built removal-force binary with a cleared child environment and
/// the given arguments.
fn run_binary(
    scratch: &Path,
    arguments: &[&str],
) -> Output {
    let mut command: Command = Command::new(env!("CARGO_BIN_EXE_check_guest_removal_force"));
    command.env_clear();
    command.args(arguments);
    command.current_dir(scratch);
    return output_of_within_bound(&mut command, ONE_CALL_CEILING)
        .expect("built removal-force binary ends inside its bound");
}

/// Read one captured error line for a binary call.
fn stderr_text(output: &Output) -> String {
    return String::from_utf8(output.stderr.clone()).expect("stderr is UTF-8");
}

/// What:
///  Parse every documented flag into its typed field.
/// Why:
///  Clap owns the grammar and `--backend` remains a string for the captured
///  unknown-backend refusal.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// expect(options()).toEqual({ step: 'all', name: 'guest-a', logDir: '/logs', keepGuest: true, fresh: true, arms: '1,6a', backend: 'ovh' });
/// ```
#[test]
fn check_guest_removal_force_parser_accepts_documented_flags() {
    let arguments: Vec<String> = [
        "all",
        "--name",
        "guest-a",
        "--log-dir",
        "/logs",
        "--keep-guest",
        "--fresh",
        "--arms",
        "1,6a",
        "--backend",
        "ovh",
    ]
    .iter()
    .map(|word| return (*word).to_owned())
    .collect();
    let command: RemovalForceCommand =
        parse_removal_force_command(arguments.as_slice()).expect("documented flags parse");
    assert_eq!(command.step.as_deref(), Some("all"));
    assert_eq!(command.name.as_deref(), Some("guest-a"));
    assert_eq!(command.log_dir.as_deref(), Some("/logs"));
    assert!(command.keep_guest);
    assert!(command.fresh);
    assert_eq!(command.arms.as_deref(), Some("1,6a"));
    assert_eq!(command.backend.as_deref(), Some("ovh"));
}

/// What:
///  Keep absent flags absent and accept empty documented values.
/// Why:
///  Absence selects defaults and an empty `--backend` falls through to
///  `MVM_BACKEND` while an empty `--arms` selects the whole catalog.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// expect(flagWord({ read, flag: '--backend', fallback: '' })).toBe('');
/// ```
#[test]
fn check_guest_removal_force_parser_keeps_absence_and_empty_values() {
    let empty_arguments: Vec<String> = Vec::new();
    let absent: RemovalForceCommand =
        parse_removal_force_command(empty_arguments.as_slice()).expect("empty command line parses");
    assert_eq!(absent.step, None);
    assert_eq!(absent.name, None);
    assert_eq!(absent.log_dir, None);
    assert!(!absent.keep_guest);
    assert!(!absent.fresh);
    assert_eq!(absent.arms, None);
    assert_eq!(absent.backend, None);
    let arguments: Vec<String> = ["arm", "--backend", "", "--arms", ""]
        .iter()
        .map(|word| return (*word).to_owned())
        .collect();
    let empty_values: RemovalForceCommand =
        parse_removal_force_command(arguments.as_slice()).expect("empty values parse");
    assert_eq!(empty_values.step.as_deref(), Some("arm"));
    assert_eq!(empty_values.backend.as_deref(), Some(""));
    assert_eq!(empty_values.arms.as_deref(), Some(""));
}

/// What:
///  Reject unknown flags,
///  missing flag values and extra positional words.
/// Why:
///  The Rust port uses clap for its documented grammar and reports these as
///  grammar refusals.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// expect(() => parseCommand(['create', '--bogus'])).toThrow();
/// ```
#[test]
fn check_guest_removal_force_parser_rejects_bad_grammar() {
    let unknown_flag: Vec<String> = ["create", "--bogus"]
        .iter()
        .map(|word| return (*word).to_owned())
        .collect();
    assert!(parse_removal_force_command(unknown_flag.as_slice()).is_err());
    let missing_value: Vec<String> = ["create", "--name"]
        .iter()
        .map(|word| return (*word).to_owned())
        .collect();
    assert!(parse_removal_force_command(missing_value.as_slice()).is_err());
    let extra_word: Vec<String> = ["create", "extra"]
        .iter()
        .map(|word| return (*word).to_owned())
        .collect();
    assert!(parse_removal_force_command(extra_word.as_slice()).is_err());
}

/// What:
///  Recognize the six step words and refuse another word.
/// Why:
///  The typed step enum owns dispatch and unknown-word validation.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// expect(steps.get('nope')).toBeUndefined();
/// ```
#[test]
fn check_guest_removal_force_steps_are_closed() {
    assert_eq!(
        RemovalForceStep::from_word("create"),
        Some(RemovalForceStep::Create)
    );
    assert_eq!(
        RemovalForceStep::from_word("prepare"),
        Some(RemovalForceStep::Prepare)
    );
    assert_eq!(
        RemovalForceStep::from_word("build"),
        Some(RemovalForceStep::Build)
    );
    assert_eq!(
        RemovalForceStep::from_word("arm"),
        Some(RemovalForceStep::Arm)
    );
    assert_eq!(
        RemovalForceStep::from_word("destroy"),
        Some(RemovalForceStep::Destroy)
    );
    assert_eq!(
        RemovalForceStep::from_word("all"),
        Some(RemovalForceStep::All)
    );
    assert_eq!(RemovalForceStep::from_word("bogus"), None);
}

/// What:
///  Derive the default log folder and package root from this crate's manifest.
/// Why:
///  Both paths keep the TypeScript defaults and do not depend on the process
///  working folder.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// expect(defaultLogDirectory()).toBe(resolve(import.meta.dirname, '../cli/target/removal-force-guest-logs'));
/// ```
#[test]
fn check_guest_removal_force_default_paths_match_the_old_package() {
    let manifest_dir: &Path = Path::new(env!("CARGO_MANIFEST_DIR"));
    let package_root: &Path = manifest_dir
        .ancestors()
        .nth(2)
        .expect("package root is above this crate");
    let expected_log_dir: PathBuf =
        package_root.join("git-policy/cli/target/removal-force-guest-logs");
    assert_eq!(
        Path::new(default_log_directory().as_str()),
        expected_log_dir.as_path()
    );
    assert_eq!(package_root_above_crate(), package_root.to_path_buf());
    assert_eq!(DEFAULT_GUEST_NAME, "removal-force-guest");
}

/// What:
///  Run the built binary with no backend and compare its final error line.
/// Why:
///  A caller sees exit status one and the captured plain-Error sentence.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// node e2e/removal-force-guest.ts  # exits 1 with "Error: no backend named..."
/// ```
#[test]
fn check_guest_removal_force_binary_refuses_no_backend() {
    let scratch: tempfile::TempDir = fresh_case();
    let output: Output = run_binary(scratch.path(), &[]);
    assert_eq!(output.status.code(), Some(1));
    assert_eq!(
        std::str::from_utf8(output.stdout.as_slice()).expect("stdout is UTF-8"),
        ""
    );
    assert_eq!(
        stderr_text(&output),
        "Error: no backend named: a guest driver drives libvirt, beam, ovh, gcloud, local-beam-gcloud, and MVM_BACKEND or --backend must name one of those\n"
    );
}

/// What:
///  Run the built binary with an unknown step and compare its error and absent
///  log folder.
/// Why:
///  Step validation happens before the log folder is created.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // --log-dir folder is not made for an unknown step
/// ```
#[test]
fn check_guest_removal_force_binary_refuses_unknown_step_before_mkdir() {
    let scratch: tempfile::TempDir = fresh_case();
    let log_dir: PathBuf = scratch.path().join("logs");
    let log_dir_text: String = log_dir.to_string_lossy().into_owned();
    let output: Output = run_binary(
        scratch.path(),
        &[
            "bogus",
            "--backend",
            "libvirt",
            "--log-dir",
            log_dir_text.as_str(),
        ],
    );
    assert_eq!(output.status.code(), Some(1));
    assert_eq!(
        stderr_text(&output),
        "GuestDriverError: unknown step 'bogus'; use create, prepare, build, arm, destroy, all\n"
    );
    assert!(!log_dir.exists());
}

/// What:
///  Run the built binary with an unknown arm word and compare its error and
///  absent log folder.
/// Why:
///  Arm validation happens before step dispatch and folder creation.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // --arms 99 refuses with the catalog's valid names
/// ```
#[test]
fn check_guest_removal_force_binary_refuses_unknown_arm_before_mkdir() {
    let scratch: tempfile::TempDir = fresh_case();
    let log_dir: PathBuf = scratch.path().join("logs");
    let log_dir_text: String = log_dir.to_string_lossy().into_owned();
    let output: Output = run_binary(
        scratch.path(),
        &[
            "create",
            "--backend",
            "libvirt",
            "--arms",
            "99",
            "--log-dir",
            log_dir_text.as_str(),
        ],
    );
    assert_eq!(output.status.code(), Some(1));
    assert_eq!(
        stderr_text(&output),
        "Error: unknown arm(s) 99; use 1, 2, 3, 3b, 4a, 4b, 4c, 4d, 5, 6a, 6b, 6c, 7a, 7b, 7c, 7d, 7e, 7f\n"
    );
    assert!(!log_dir.exists());
}

/// What:
///  Run the built binary with an unknown flag and expect clap's usage refusal.
/// Why:
///  The documented grammar rejects unknown flags before any driver action.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // clap exits 2 with a usage error for an unknown option
/// ```
#[test]
fn check_guest_removal_force_binary_rejects_unknown_flag() {
    let scratch: tempfile::TempDir = fresh_case();
    let output: Output = run_binary(scratch.path(), &["create", "--unknown-flag"]);
    assert_eq!(output.status.code(), Some(2));
    let stderr: String = stderr_text(&output);
    assert!(stderr.contains("unexpected argument"), "{stderr}");
    assert_eq!(
        std::str::from_utf8(output.stdout.as_slice()).expect("stdout is UTF-8"),
        ""
    );
}
