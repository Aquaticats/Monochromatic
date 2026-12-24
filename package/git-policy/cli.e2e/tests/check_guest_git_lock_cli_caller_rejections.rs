//! What:
//!  Caller rejection tests for the runnable managed-Git-lock guest driver.
//! Why:
//!  They verify backend and step validation,
//!  malformed shared command lines and the clap backend-grammar edge through the real executable.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! const child = spawnSync(driver, args, { env });
//! ```

/// What:
///  The filesystem helpers that build isolated error-case layouts.
///  These borrow paths (sibling owned `String` paths would lose path handling).
/// Why:
///  Each rejection case needs its own home,
///  runtime and log path.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { mkdirSync } from 'node:fs';
/// ```
use std::fs;
/// What:
///  The permission extension trait that reads and sets file modes.
///  `PermissionsExt` exposes Unix mode bits (sibling `Permissions` alone carries only a read-only flag).
/// Why:
///  The runtime folder is made owner-only and the log folder's mode is asserted.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// statSync(path).mode & 0o777;
/// ```
use std::os::unix::fs::PermissionsExt;
/// What:
///  The owned path type for disposable cases.
///  `PathBuf` owns joined case paths (sibling `String` would lose path handling and `Path` alone does not own one).
/// Why:
///  The binary receives the case's log path and working directory.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { join } from 'node:path';
/// ```
use std::path::PathBuf;

/// What:
///  The child process builder and output record.
///  `Command` starts the driver with an explicit environment (sibling
///  `process::exit` would end the test process) and `Output` holds its status
///  and streams.
/// Why:
///  Every rejection assertion reads the real executable's exit code and streams.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const result = spawnSync(driver, args, { env });
/// ```
use std::process::{
    Command,
    Output,
};

/// What:
///  The temporary directory helper for disposable caller cases.
///  `TempDir` removes the case tree when the test ends (sibling a fixed path would leave fixtures behind).
/// Why:
///  The caller tests never touch real user state.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// mkdtempSync(join(target, 'guest-managed-lock-rejection-'));
/// ```
use tempfile::TempDir;

/// One disposable rejection case.
struct RejectionCase {
    /// The temporary root that removes every folder at the end.
    _scratch: TempDir,
    /// The case folder used as the child's working directory and home.
    case_dir: PathBuf,
    /// The empty fixed PATH folder,
    /// since a rejection starts no program.
    empty_bin: PathBuf,
}

impl RejectionCase {
    /// Build a fresh isolated case layout.
    fn new() -> RejectionCase {
        let target_root: PathBuf = PathBuf::from(env!("CARGO_TARGET_TMPDIR"));
        fs::create_dir_all(target_root.as_path()).expect("target folder exists");
        let scratch: TempDir =
            tempfile::tempdir_in(target_root.as_path()).expect("scratch folder is created");
        let case_dir: PathBuf = scratch.path().to_path_buf();
        for relative in ["home", "runtime", "tmp", "bin"] {
            fs::create_dir_all(case_dir.join(relative)).expect("case folder is created");
        }
        fs::set_permissions(case_dir.join("runtime"), fs::Permissions::from_mode(0o700))
            .expect("runtime folder mode is set");
        let empty_bin: PathBuf = case_dir.join("bin");
        return RejectionCase {
            _scratch: scratch,
            case_dir,
            empty_bin,
        };
    }

    /// The log-folder path text passed with `--log-dir`.
    fn logs_text(&self) -> String {
        return self.case_dir.join("logs").to_string_lossy().into_owned();
    }

    /// Run the binary with extra environment variables.
    fn run(
        &self,
        arguments: &[&str],
        extra_variables: &[(&str, &str)],
    ) -> Output {
        let mut command: Command = Command::new(env!("CARGO_BIN_EXE_check_guest_git_lock"));
        command.args(arguments);
        command.current_dir(self.case_dir.as_path());
        command.env_clear();
        command.env("PATH", self.empty_bin.as_path());
        command.env("HOME", self.case_dir.join("home"));
        command.env("XDG_RUNTIME_DIR", self.case_dir.join("runtime"));
        command.env("TMPDIR", self.case_dir.join("tmp"));
        command.env("LANG", "C");
        command.env("LC_ALL", "C");
        command.env("GUEST_LOCK_STANDIN_DIR", self.case_dir.as_path());
        for (name, value) in extra_variables {
            command.env(name, value);
        }
        return command.output().expect("the driver binary starts");
    }
}

/// Check the binary's backend and step validation paths.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// expect(run(['create']).stderr).toContain('no backend named');
/// ```
#[test]
fn binary_reports_missing_and_unknown_backends_and_steps_before_steps_run() {
    let no_backend: RejectionCase = RejectionCase::new();
    let logs: String = no_backend.logs_text();
    let missing: Output = no_backend.run(&["create", "--log-dir", logs.as_str()], &[]);
    assert_eq!(missing.status.code(), Some(1), "missing backend exit code");
    assert_eq!(String::from_utf8_lossy(&missing.stdout), "");
    assert_eq!(
        String::from_utf8_lossy(&missing.stderr),
        "Error: no backend named: a guest driver drives libvirt, beam, ovh, gcloud, local-beam-gcloud, and MVM_BACKEND or --backend must name one of those\n"
    );
    assert!(
        !no_backend.case_dir.join("logs").exists(),
        "no log folder is made"
    );

    let empty_backend: RejectionCase = RejectionCase::new();
    let empty_logs: String = empty_backend.logs_text();
    let empty: Output = empty_backend.run(
        &["create", "--log-dir", empty_logs.as_str()],
        &[("MVM_BACKEND", "")],
    );
    assert_eq!(empty.status.code(), Some(1), "empty backend exit code");
    assert_eq!(
        String::from_utf8_lossy(&empty.stderr),
        "Error: no backend named: a guest driver drives libvirt, beam, ovh, gcloud, local-beam-gcloud, and MVM_BACKEND or --backend must name one of those\n"
    );
    assert!(
        !empty_backend.case_dir.join("logs").exists(),
        "no log folder is made"
    );

    let unknown_env: RejectionCase = RejectionCase::new();
    let env_logs: String = unknown_env.logs_text();
    let unknown: Output = unknown_env.run(
        &["create", "--log-dir", env_logs.as_str()],
        &[("MVM_BACKEND", "hetzner")],
    );
    assert_eq!(
        unknown.status.code(),
        Some(1),
        "unknown env backend exit code"
    );
    assert_eq!(
        String::from_utf8_lossy(&unknown.stderr),
        "Error: unknown backend 'hetzner': a guest driver drives libvirt, beam, ovh, gcloud, local-beam-gcloud, and MVM_BACKEND or --backend must name one of those\n"
    );
    assert!(
        !unknown_env.case_dir.join("logs").exists(),
        "no log folder is made"
    );

    let unknown_flag: RejectionCase = RejectionCase::new();
    let flag_logs: String = unknown_flag.logs_text();
    let flag: Output = unknown_flag.run(
        &[
            "create",
            "--backend",
            "hetzner",
            "--log-dir",
            flag_logs.as_str(),
        ],
        &[("MVM_BACKEND", "ovh")],
    );
    assert_eq!(
        flag.status.code(),
        Some(1),
        "unknown flag backend exit code"
    );
    assert_eq!(
        String::from_utf8_lossy(&flag.stderr),
        "Error: unknown backend 'hetzner': a guest driver drives libvirt, beam, ovh, gcloud, local-beam-gcloud, and MVM_BACKEND or --backend must name one of those\n"
    );
    assert!(
        !unknown_flag.case_dir.join("logs").exists(),
        "flag refusal makes no log folder"
    );

    let unknown_step: RejectionCase = RejectionCase::new();
    let step_logs: String = unknown_step.logs_text();
    let step: Output = unknown_step.run(
        &["bogus", "--log-dir", step_logs.as_str()],
        &[("MVM_BACKEND", "ovh")],
    );
    assert_eq!(step.status.code(), Some(1), "unknown step exit code");
    assert_eq!(String::from_utf8_lossy(&step.stdout), "");
    assert_eq!(
        String::from_utf8_lossy(&step.stderr),
        "GuestDriverError: unknown step 'bogus'; use create, prepare, pool, run, destroy, all\n"
    );
    let logs_path: PathBuf = unknown_step.case_dir.join("logs");
    assert!(
        logs_path.is_dir(),
        "log folder is made before step dispatch"
    );
    assert_eq!(
        logs_path
            .metadata()
            .expect("logs metadata")
            .permissions()
            .mode()
            & 0o777,
        0o700,
        "log folder is private"
    );
}

/// Check malformed shared command lines and the clap backend-grammar edge.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// expect(parse(['run', '--no-such-flag'])).toThrow();
/// ```
#[test]
fn binary_rejects_malformed_shared_flags_and_a_backend_before_the_step() {
    let malformed: RejectionCase = RejectionCase::new();
    let logs: String = malformed.logs_text();
    let cases: [(&[&str], &str); 4] = [
        (&["run", "--no-such-flag", "--log-dir"], "--no-such-flag"),
        (
            &["run", "--name", "first", "--name", "second", "--log-dir"],
            "--name",
        ),
        (&["run", "--name"], "--name"),
        (&["run", "extra", "--log-dir"], "extra"),
    ];
    for (prefix, needle) in cases {
        let mut arguments: Vec<&str> = prefix.to_vec();
        if *prefix.last().expect("prefix has words") == "--log-dir" {
            arguments.push(logs.as_str());
        }
        let output: Output = malformed.run(arguments.as_slice(), &[("MVM_BACKEND", "ovh")]);
        assert_eq!(
            output.status.code(),
            Some(2),
            "malformed line exit code for {prefix:?}"
        );
        let stderr: String = String::from_utf8_lossy(&output.stderr).into_owned();
        assert!(stderr.contains(needle), "refusal names {needle}: {stderr}");
        assert!(
            !malformed.case_dir.join("logs").exists(),
            "no log folder for {prefix:?}"
        );
    }

    let before_step: RejectionCase = RejectionCase::new();
    let before_logs: String = before_step.logs_text();
    let clap_refusal: Output = before_step.run(
        &[
            "--backend",
            "hetzner",
            "create",
            "--log-dir",
            before_logs.as_str(),
        ],
        &[],
    );
    assert_eq!(
        clap_refusal.status.code(),
        Some(2),
        "pre-step invalid backend exit code"
    );
    let stderr: String = String::from_utf8_lossy(&clap_refusal.stderr).into_owned();
    assert!(
        stderr.contains("hetzner"),
        "pre-step refusal names the word: {stderr}"
    );
    assert!(
        !before_step.case_dir.join("logs").exists(),
        "no log folder for pre-step refusal"
    );
}

/// What:
///  A driver command that names an unknown step and no backend refuses the run.
/// Why:
///  The missing backend must be reported before the unknown step,
///  so a caller learns how to name a backend rather than which steps exist.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// spawnSync(node, ['e2e/managed-git-lock-guest.ts', 'no-such-step']);
/// ```
#[test]
fn unknown_step_without_a_backend_refuses_with_the_missing_backend_message() {
    let case: RejectionCase = RejectionCase::new();
    let logs: String = case.logs_text();
    let output: Output = case.run(&["no-such-step", "--log-dir", logs.as_str()], &[]);
    assert_eq!(output.status.code(), Some(1), "missing backend exit code");
    assert_eq!(
        String::from_utf8_lossy(&output.stdout),
        "",
        "missing backend stdout"
    );
    assert_eq!(
        String::from_utf8_lossy(&output.stderr),
        "Error: no backend named: a guest driver drives libvirt, beam, ovh, gcloud, local-beam-gcloud, and MVM_BACKEND or --backend must name one of those\n",
        "missing backend stderr"
    );
    assert!(
        !case.case_dir.join("logs").exists(),
        "missing backend leaves no log folder"
    );
}
