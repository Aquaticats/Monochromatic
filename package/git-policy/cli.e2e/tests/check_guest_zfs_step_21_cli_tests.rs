//! Call the real `check_guest_zfs_step_21` executable on valid and rejected command lines.
//! Why:
//!  Module tests prove the library records;
//!  these caller tests prove the binary's argument selection,
//!  exit status,
//!  printed lines,
//!  fixed PATH stand-ins and log folder effects.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! spawnSync(process.execPath, ['e2e/zfs-step-21-guest.ts', ...argv], { env });
//! ```

/// Declare the shared fixture support module from its file.
/// What:
///  The sibling support source provides disposable case folders and inert links (sibling module folder unnecessary).
/// Why:
///  Each caller test runs in its own folder.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import * as support from './support.ts';
/// ```
#[path = "check_guest_zfs_step_21_support/check_guest_zfs_step_21_case_folder_support.rs"]
mod support_case_folder;
#[path = "check_guest_zfs_step_21_support/check_guest_zfs_step_21_cli_stand_in_support.rs"]
mod support_cli_stand_in;

/// Import process spawning and output records.
/// What:
///  `Command` starts the compiled driver binary;
///  `Output` holds its status and streams (sibling shell wrapper would reinterpret words).
/// Why:
///  The caller tests invoke the binary directly without a shell.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { spawnSync } from 'node:child_process';
/// ```
use std::path::Path;
use std::process::{
    Command,
    Output,
};

/// The fixed stand-in executable used for successful inert commands.
/// What:
///  `TRUE_PROGRAM` is the system `true` executable (sibling shell builtin is unavailable to `Command`).
/// Why:
///  A symlink under the case's fixed PATH gives the driver an inert zero-status program.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const TRUE_PROGRAM = '/usr/bin/true';
/// ```
const TRUE_PROGRAM: &str = "/usr/bin/true";

/// The fixed stand-in executable used for failed inert commands.
/// What:
///  `FALSE_PROGRAM` is the system `false` executable (sibling shell builtin is unavailable to `Command`).
/// Why:
///  A symlink under the case's fixed PATH gives the driver an inert nonzero-status program.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const FALSE_PROGRAM = '/usr/bin/false';
/// ```
const FALSE_PROGRAM: &str = "/usr/bin/false";

/// Run the driver binary with a fixed disposable environment.
/// What:
///  `run_binary` starts `check_guest_zfs_step_21` with `PATH` led by the case's bin folder,
///  a disposable HOME and runtime folder,
///  and only the named extra variables.
///  The borrowed words and pairs are copied into the command.
/// Why:
///  No caller test reads or changes the real account's environment or state.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// spawnSync(binary, argv, { env: { PATH, HOME, XDG_RUNTIME_DIR, ...extra }, encoding: 'utf8' });
/// ```
fn run_binary(
    case_dir: &Path,
    argument_words: &[&str],
    extra_environment: &[(&str, &str)],
) -> Output {
    // Build the command from the compiled binary path.
    // Why: Cargo records that path for this crate's integration tests.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const command = spawnSync(process.execPath, argv);
    // ```
    let mut command: Command =
        Command::new(env!("CARGO_BIN_EXE_check_guest_zfs_step_21"));
    command.args(argument_words);
    // Clear inherited variables so no host setting reaches the run.
    // Why: A real user's MVM_BACKEND,
    // CHECK_HOME or session places must not decide a test.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const env = { PATH, HOME, XDG_RUNTIME_DIR, LANG };
    // ```
    command.env_clear();
    // Put the case bin folder first on the fixed PATH.
    // Why: Stand-in links named `node` or `mvm` are found before system programs.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // env.PATH = `${join(caseDir, 'bin')}:/usr/bin:/bin`;
    // ```
    let path_text: String = format!(
        "{}:/usr/bin:/bin",
        case_dir.join("bin").to_string_lossy()
    );
    command.env("PATH", path_text);
    // Give the child disposable home and runtime folders.
    // Why: Even an accidental child program cannot touch real user state.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // env.HOME = join(caseDir, 'home'); env.XDG_RUNTIME_DIR = join(caseDir, 'runtime');
    // ```
    command.env("HOME", case_dir.join("home"));
    command.env("XDG_RUNTIME_DIR", case_dir.join("runtime"));
    command.env("LANG", "C.UTF-8");
    // Add the case's extra environment variables.
    // Why: Backend and malformed-line cases supply their own values.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // for (const [name, value] of extra) env[name] = value;
    // ```
    for (name, value) in extra_environment {
        command.env(name, value);
    }
    // Run the binary and capture both streams.
    // Why: Caller assertions compare status and printed diagnostics.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return command.output();
    // ```
    return command.output().expect("driver binary starts");
}

/// Read one output stream as text.
/// What:
///  `stream_text` decodes captured bytes with lossy UTF-8 (sibling strict decode would panic on an OS message).
/// Why:
///  Assertions compare printed error sentences.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// output.stderr.toString('utf8');
/// ```
fn stream_text(bytes: &[u8]) -> String {
    // Decode the captured bytes into owned text.
    // Why: The assertions compare exact sentences.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return Buffer.from(bytes).toString('utf8');
    // ```
    return String::from_utf8_lossy(bytes).into_owned();
}

/// Check that a valid create step runs through the inert stand-in and makes its log folder.
/// What:
///  `create_step_runs_the_inert_recipe_and_makes_owner_only_logs` links `node` to `true` and invokes create.
/// Why:
///  It proves the CLI caller reaches the recipe command and the captured folder mode.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// spawnSync(node, ['e2e/zfs-step-21-guest.ts', 'create', '--name', 'guest-a', '--log-dir', logs, '--backend', 'gcloud']);
/// ```
#[test]
fn create_step_runs_the_inert_recipe_and_makes_owner_only_logs() {
    // Create one disposable case folder.
    // Why: The stand-in link and logs live only there.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const caseDir = freshCase();
    // ```
    let scratch: tempfile::TempDir = support_case_folder::fresh_case();
    let case_dir: &Path = scratch.path();
    // Link an inert zero-status `node` on the fixed PATH.
    // Why: The recipe command starts `node` and succeeds.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // symlinkSync('/usr/bin/true', join(caseDir, 'bin', 'node'));
    // ```
    let _linked: std::path::PathBuf = support_cli_stand_in::link_stand_in(case_dir, "node", TRUE_PROGRAM);
    // Build the log folder and command words.
    // Why: The caller passes the same shared flags as the TypeScript driver.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const logs = join(caseDir, 'logs');
    // ```
    let logs: std::path::PathBuf = case_dir.join("logs");
    let logs_text: String = logs.to_string_lossy().into_owned();
    let output: Output = run_binary(
        case_dir,
        &[
            "create",
            "--name",
            "guest-a",
            "--log-dir",
            logs_text.as_str(),
            "--backend",
            "gcloud",
        ],
        &[],
    );
    // Check the successful status and silent output.
    // Why: The recipe step prints nothing itself.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // expect(output.status).toBe(0); expect(output.stdout).toBe(''); expect(output.stderr).toBe('');
    // ```
    assert_eq!(output.status.code(), Some(0), "create exit status");
    assert_eq!(stream_text(output.stdout.as_slice()), "", "create stdout");
    assert_eq!(stream_text(output.stderr.as_slice()), "", "create stderr");
    // Check the log folder exists with the captured owner-only mode.
    // Why: The driver's `mkdir` uses mode 0700.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // expect(statSync(logs).mode & 0o777).toBe(0o700);
    // ```
    let metadata = std::fs::metadata(logs.as_path()).expect("logs folder exists");
    let mode: u32 = std::os::unix::fs::PermissionsExt::mode(&metadata.permissions()) & 0o777;
    assert_eq!(mode, 0o700, "logs folder mode");
}

/// Check that a refused recipe step prints its class name and exits nonzero.
/// What:
///  `recipe_failure_prints_the_guest_driver_error` links `node` to `false` and invokes prepare.
/// Why:
///  The captured TypeScript error class and sentence reach the caller.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// expect(() => run(['prepare', '--name', 'guest-a', '--log-dir', logs, '--backend', 'libvirt'])).toThrow("the guest recipe's prepare step exited 1");
/// ```
#[test]
fn recipe_failure_prints_the_guest_driver_error() {
    // Create one disposable case folder.
    // Why: The false link and log folder are isolated.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const caseDir = freshCase();
    // ```
    let scratch: tempfile::TempDir = support_case_folder::fresh_case();
    let case_dir: &Path = scratch.path();
    // Link an inert nonzero `node` on the fixed PATH.
    // Why: The recipe step exits 1.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // symlinkSync('/usr/bin/false', join(caseDir, 'bin', 'node'));
    // ```
    let _linked: std::path::PathBuf = support_cli_stand_in::link_stand_in(case_dir, "node", FALSE_PROGRAM);
    // Invoke prepare with the disposable log folder.
    // Why: The caller reads the refusal sentence on stderr.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const logs = join(caseDir, 'logs');
    // ```
    let logs: std::path::PathBuf = case_dir.join("logs");
    let logs_text: String = logs.to_string_lossy().into_owned();
    let output: Output = run_binary(
        case_dir,
        &[
            "prepare",
            "--name",
            "guest-a",
            "--log-dir",
            logs_text.as_str(),
            "--backend",
            "libvirt",
        ],
        &[],
    );
    // Check the nonzero status and the captured error line.
    // Why: The TypeScript uncaught error prints its class and sentence.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // expect(output.status).toBe(1); expect(output.stderr).toBe("GuestDriverError: the guest recipe's prepare step exited 1\n");
    // ```
    assert_eq!(output.status.code(), Some(1), "refused recipe exit status");
    assert_eq!(stream_text(output.stdout.as_slice()), "", "refused recipe stdout");
    assert_eq!(
        stream_text(output.stderr.as_slice()),
        "GuestDriverError: the guest recipe's prepare step exited 1\n",
        "refused recipe stderr"
    );
}

/// Check the missing and unknown backend refusals before any folder is made.
/// What:
///  `missing_and_unknown_backend_refuse_with_the_captured_sentences` invokes two rejected command lines.
/// Why:
///  The driver resolves its backend before validation and `mkdir`,
///  matching the TypeScript Error text.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// expect(run(['create', '--log-dir', logs])).toThrow('no backend named');
/// expect(run(['create', '--backend', 'hetzner', '--log-dir', logs])).toThrow("unknown backend 'hetzner'");
/// ```
#[test]
fn missing_and_unknown_backend_refuse_with_the_captured_sentences() {
    // Create two separate disposable cases.
    // Why: Each refusal asserts that its log folder was never made.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const first = freshCase(); const second = freshCase();
    // ```
    let no_backend_scratch: tempfile::TempDir = support_case_folder::fresh_case();
    let no_backend_dir: &Path = no_backend_scratch.path();
    let no_backend_logs: std::path::PathBuf = no_backend_dir.join("logs");
    let no_backend_logs_text: String = no_backend_logs.to_string_lossy().into_owned();
    let missing_output: Output = run_binary(
        no_backend_dir,
        &[
            "create",
            "--name",
            "guest-a",
            "--log-dir",
            no_backend_logs_text.as_str(),
        ],
        &[],
    );
    // Check the missing-backend sentence and absent folder.
    // Why: No step may create a folder when no backend is named.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // expect(output.stderr).toBe('Error: no backend named: ...');
    // ```
    assert_eq!(missing_output.status.code(), Some(1), "missing backend status");
    assert_eq!(stream_text(missing_output.stdout.as_slice()), "", "missing backend stdout");
    assert_eq!(
        stream_text(missing_output.stderr.as_slice()),
        "Error: no backend named: a guest driver drives libvirt, beam, ovh, gcloud, local-beam-gcloud, and MVM_BACKEND or --backend must name one of those\n",
        "missing backend stderr"
    );
    assert!(!no_backend_logs.exists(), "missing backend leaves no log folder");
    // Run the unknown-backend case in its own disposable folder.
    // Why: The shared resolver names the typed word and every allowed kind.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const second = freshCase();
    // ```
    let unknown_scratch: tempfile::TempDir = support_case_folder::fresh_case();
    let unknown_dir: &Path = unknown_scratch.path();
    let unknown_logs: std::path::PathBuf = unknown_dir.join("logs");
    let unknown_logs_text: String = unknown_logs.to_string_lossy().into_owned();
    let unknown_output: Output = run_binary(
        unknown_dir,
        &[
            "create",
            "--name",
            "guest-a",
            "--log-dir",
            unknown_logs_text.as_str(),
            "--backend",
            "hetzner",
        ],
        &[],
    );
    // Check the unknown-backend sentence and absent folder.
    // Why: The backend check runs before the step and folder.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // expect(output.stderr).toBe("Error: unknown backend 'hetzner': ...");
    // ```
    assert_eq!(unknown_output.status.code(), Some(1), "unknown backend status");
    assert_eq!(stream_text(unknown_output.stdout.as_slice()), "", "unknown backend stdout");
    assert_eq!(
        stream_text(unknown_output.stderr.as_slice()),
        "Error: unknown backend 'hetzner': a guest driver drives libvirt, beam, ovh, gcloud, local-beam-gcloud, and MVM_BACKEND or --backend must name one of those\n",
        "unknown backend stderr"
    );
    assert!(!unknown_logs.exists(), "unknown backend leaves no log folder");
}

/// Check the unknown step refusal and absent log folder.
/// What:
///  `unknown_step_refuses_before_making_the_log_folder` invokes an unknown word with a valid backend.
/// Why:
///  The TypeScript driver looks up its step table before `mkdir`.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// expect(run(['nope', '--backend', 'libvirt', '--log-dir', logs])).toThrow("unknown step 'nope'");
/// ```
#[test]
fn unknown_step_refuses_before_making_the_log_folder() {
    // Create one disposable case folder.
    // Why: The test asserts the log folder was never made.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const caseDir = freshCase();
    // ```
    let scratch: tempfile::TempDir = support_case_folder::fresh_case();
    let case_dir: &Path = scratch.path();
    // Invoke an unknown step word with a valid backend.
    // Why: Only the step lookup should refuse.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const logs = join(caseDir, 'logs');
    // ```
    let logs: std::path::PathBuf = case_dir.join("logs");
    let logs_text: String = logs.to_string_lossy().into_owned();
    let output: Output = run_binary(
        case_dir,
        &[
            "nope",
            "--backend",
            "libvirt",
            "--log-dir",
            logs_text.as_str(),
        ],
        &[],
    );
    // Check the captured sentence and absent folder.
    // Why: Neither a command nor a folder should exist for the refused word.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // expect(output.stderr).toBe("Error: unknown step 'nope'; use create, prepare, tools, build, run, destroy or all\n");
    // ```
    assert_eq!(output.status.code(), Some(1), "unknown step status");
    assert_eq!(stream_text(output.stderr.as_slice()), "Error: unknown step 'nope'; use create, prepare, tools, build, run, destroy or all\n", "unknown step stderr");
    assert!(!logs.exists(), "unknown step leaves no log folder");
}

/// Check that a shared-folder install refusal names the command and answer.
/// What:
///  `tools_shared_folder_failure_prints_the_plain_error` links `mvm` to `false` and invokes tools on ovh.
/// Why:
///  The tools step starts with the shared-folder preparation and refuses with a plain Error.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// expect(run(['tools', '--name', 'guest-a', '--log-dir', logs, '--backend', 'ovh'])).toThrow('the machine did not make /mnt/shared');
/// ```
#[test]
fn tools_shared_folder_failure_prints_the_plain_error() {
    // Create one disposable case folder.
    // Why: The false mvm link and logs live there.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const caseDir = freshCase();
    // ```
    let scratch: tempfile::TempDir = support_case_folder::fresh_case();
    let case_dir: &Path = scratch.path();
    // Link an inert nonzero `mvm` on the fixed PATH.
    // Why: The shared-folder install command exits 1.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // symlinkSync('/usr/bin/false', join(caseDir, 'bin', 'mvm'));
    // ```
    let _linked: std::path::PathBuf = support_cli_stand_in::link_stand_in(case_dir, "mvm", FALSE_PROGRAM);
    // Invoke the tools step on the ovh backend.
    // Why: Ovh makes its shared folder before pushing scripts.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const logs = join(caseDir, 'logs');
    // ```
    let logs: std::path::PathBuf = case_dir.join("logs");
    let logs_text: String = logs.to_string_lossy().into_owned();
    let output: Output = run_binary(
        case_dir,
        &[
            "tools",
            "--name",
            "guest-a",
            "--log-dir",
            logs_text.as_str(),
            "--backend",
            "ovh",
        ],
        &[],
    );
    // Check the exit status and the plain Error line.
    // Why: A failed shared-folder command reports the refused command and consequence.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // expect(output.status).toBe(1); expect(output.stderr).toContain('Error: mvm --backend ovh exec guest-a');
    // ```
    assert_eq!(output.status.code(), Some(1), "tools failure status");
    assert_eq!(stream_text(output.stdout.as_slice()), "", "tools failure stdout");
    let stderr: String = stream_text(output.stderr.as_slice());
    assert!(!stderr.contains("install failed"), "empty log adds no mvm-said part");
    assert!(
        stderr.contains(
            "Error: mvm --backend ovh exec guest-a -- sudo --non-interactive -- install --directory --owner ubuntu --group ubuntu --mode 0755 /mnt/shared exited 1: the machine did not make /mnt/shared"
        ),
        "tools failure names the command: {stderr}"
    );
}

/// Check that clap refuses a flag without its value once the backend is valid.
/// What:
///  `malformed_flag_is_refused_by_clap` passes a trailing `--name` with `MVM_BACKEND` set.
/// Why:
///  The shared clap grammar reports the missing value while backend resolution still runs first.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// expect(run(['create', '--name'], { MVM_BACKEND: 'libvirt' })).toThrow();
/// ```
#[test]
fn malformed_flag_is_refused_by_clap() {
    // Create one disposable case folder.
    // Why: No guest command or log folder should be made.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const caseDir = freshCase();
    // ```
    let scratch: tempfile::TempDir = support_case_folder::fresh_case();
    let case_dir: &Path = scratch.path();
    // Invoke create with a trailing flag that has no value.
    // Why: Clap reports the missing value for `--name`.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // run(['create', '--name'], { MVM_BACKEND: 'libvirt' });
    // ```
    let output: Output = run_binary(
        case_dir,
        &["create", "--name"],
        &[("MVM_BACKEND", "libvirt")],
    );
    // Check the nonzero status and clap's diagnostic.
    // Why: The message names the flag whose value is absent.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // expect(output.status).toBe(1); expect(output.stderr).toContain('--name');
    // ```
    assert_eq!(output.status.code(), Some(1), "malformed flag status");
    let stderr: String = stream_text(output.stderr.as_slice());
    assert!(stderr.contains("--name"), "clap names --name: {stderr}");
    assert!(stderr.contains("value"), "clap says a value is required: {stderr}");
}

/// What:
///  A driver command that names an unknown step and no backend refuses the run.
/// Why:
///  The missing backend must be reported before the unknown step,
///  so a caller learns how to name a backend rather than which steps exist.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// spawnSync(node, ['e2e/zfs-step-21-guest.ts', 'no-such-step']);
/// ```
#[test]
fn unknown_step_without_a_backend_refuses_with_the_missing_backend_message() {
    let scratch: tempfile::TempDir = support_case_folder::fresh_case();
    let case_dir: &Path = scratch.path();
    let logs: std::path::PathBuf = case_dir.join("logs");
    let logs_text: String = logs.to_string_lossy().into_owned();
    let output: Output = run_binary(
        case_dir,
        &["no-such-step", "--log-dir", logs_text.as_str()],
        &[],
    );
    assert_eq!(output.status.code(), Some(1), "missing backend status");
    assert_eq!(stream_text(output.stdout.as_slice()), "", "missing backend stdout");
    assert_eq!(
        stream_text(output.stderr.as_slice()),
        "Error: no backend named: a guest driver drives libvirt, beam, ovh, gcloud, local-beam-gcloud, and MVM_BACKEND or --backend must name one of those\n",
        "missing backend stderr"
    );
    assert!(!logs.exists(), "missing backend leaves no log folder");
}
