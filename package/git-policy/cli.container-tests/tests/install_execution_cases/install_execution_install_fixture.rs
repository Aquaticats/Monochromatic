//! What:
//!  One disposable checkout,
//!  fake tool registry stand-ins and isolated environment for an install case.
//! Why:
//!  Every captured install case needs an explicit temporary home,
//!  a throwaway Git checkout and inert programs without touching host state.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // createInstallFixture from stand-in-install-programs-for-tests.ts
//! ```

/// Import `PathBuf` for fixture locations.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { join } from 'node:path';
/// ```
use std::path::PathBuf;
/// Import `Duration` for the bounded installer and build directory path.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // deadlineMilliseconds: 120_000
/// ```
use std::time::Duration;
/// Import the command types for running the install binary.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // spawn(process.execPath, [installPath, ...])
/// ```
use std::process::Command;
/// Import the supervisor's bounded child run.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // await runGateCommand(...)
/// ```
use monochromatic_starting_and_watching_programs::starting_programs_catching_signals_and_keeping_their_output::captured_child_run_to_its_end::output_of_within_bound;
/// Import the JSON tree for options and recorded calls.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // JSON.stringify(...)
/// ```
use serde_json::Value;
/// Import fixture helpers for directories,
/// stand-in links and plain Git setup.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { fixtureGit } from './install-fixture-checkout-reads-for-tests.ts';
/// ```
use super::install_execution_fixture_programs::{
    link_stand_in,
    plain_git_output,
    scratch_directory,
};
/// Import the wall clock reader for journal timestamp checks.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Date.now()
/// ```
use git_policy_cli_container_tests::install_execution_install::system_time_milliseconds;

/// What:
///  `INITIAL_LOCK_VERSION` is the release the fixture checkout starts locked to.
/// Why:
///  The captured fixture's first commit records the release before the one installed.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // '0.6.1-alpha.9'
/// ```
const INITIAL_LOCK_VERSION: &str = "0.6.1-alpha.9";

/// What:
///  `COMMIT_TIMING_FILE_NAME` is the timing record name beside the Git directory.
/// Why:
///  A fixture option writes one recorded line to this file.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // join(repository, '.git', 'monochromatic-git-policy-cli-commit-timing.jsonl')
/// ```
const COMMIT_TIMING_FILE_NAME: &str = "monochromatic-git-policy-cli-commit-timing.jsonl";

/// What:
///  `stand_in_option_string` reads one string option from a captured case.
/// Why:
///  Version notice stream,
///  failing step and concurrent values arrive as JSON options.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function optionString(options: Record<string, unknown>, name: string): string | undefined
/// ```
fn stand_in_option_string<'a>(
    options: &'a Value,
    name: &str,
) -> Option<&'a str> {
    return options.get(name).and_then(Value::as_str);
}

/// What:
///  `stand_in_option_true` reads one boolean option from a captured case.
/// Why:
///  The fixture options toggle lock changes,
///  concurrent commits and root-mode answers.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function optionTrue(options: Record<string, unknown>, name: string): boolean
/// ```
fn stand_in_option_true(
    options: &Value,
    name: &str,
) -> bool {
    return options.get(name).and_then(Value::as_bool).unwrap_or(false);
}

/// What:
///  `lock_record_text` formats the captured one-line repository lockfile.
/// Why:
///  The fake registry and the initial fixture commit write this exact text.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// `{"tools":{"cargo:monochromatic-git-policy-cli":"${version}"}}\n`
/// ```
pub fn lock_record_text(version: &str) -> String {
    return format!("{{\"tools\":{{\"cargo:monochromatic-git-policy-cli\":\"{version}\"}}}}\n");
}

/// What:
///  `InstallRun` holds the installer's completed status,
///  streams and the clock readings around its run.
/// Why:
///  The journal timestamp check needs to know when the run happened.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type InstallRun = { status: number; stdout: string; stderr: string; before: number; after: number };
/// ```
pub struct InstallRun {
    /// The installer's exit status,
    /// or minus one when it had none.
    pub status: i32,
    /// Everything the installer printed on standard output.
    pub stdout: String,
    /// Everything the installer printed on standard error.
    pub stderr: String,
    /// The wall clock reading before the installer started.
    pub before_milliseconds: i64,
    /// The wall clock reading after the installer exited.
    pub after_milliseconds: i64,
}

/// What:
///  `InstallFixture` owns one disposable checkout and its environment.
/// Why:
///  A captured install case runs against this fixture and reads its state after.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type InstallFixture = { repository: string; directory: string; globalLockPath: string; environment: Record<string, string> };
/// ```
pub struct InstallFixture {
    /// The disposable root that removes itself on drop.
    _directory: tempfile::TempDir,
    /// The fixture root path.
    pub(super) root: PathBuf,
    /// The throwaway Git checkout.
    pub(super) repository: PathBuf,
    /// The installer working directory,
    /// distinct from the checkout.
    cwd: PathBuf,
    /// The fixture home folder.
    pub(super) home: PathBuf,
    /// The fixture machine-global lock path.
    pub(super) global_lock_path: PathBuf,
    /// The complete environment for the installer process.
    environment: Vec<(String, String)>,
}

/// What:
///  `impl InstallFixture` creates a fixture and reads its state after a run.
/// Why:
///  Every captured command case uses the same fixture layout and checks.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// createInstallFixture({ version, options })
/// ```
impl InstallFixture {
    /// What:
    ///  `create` prepares one fixture checkout,
    ///  home,
    ///  fake registry stand-ins and optional fixture state.
    /// Why:
    ///  The captured command needs a real repository and inert programs.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// await createInstallFixture({ version, options })
    /// ```
    pub fn create(
        version: &str,
        options: &Value,
        case_name: &str,
        replace_pants: bool,
    ) -> InstallFixture {
        // `directory` owns the disposable root.
        let directory: tempfile::TempDir = scratch_directory("install-execution-");
        // `root` is the fixture root path.
        let root: PathBuf = directory.path().to_path_buf();
        // `repository` is the throwaway checkout folder.
        let repository: PathBuf = root.join("repo");
        // `programs` is the folder put first on the installer's `PATH`.
        let programs: PathBuf = root.join("path");
        // `home` is the fixture home folder.
        let home: PathBuf = root.join("home");
        // `config_home` is the fixture config folder.
        let config_home: PathBuf = root.join("config");
        // `cwd` is the installer working directory.
        let cwd: PathBuf = root.join("cwd");
        for folder in [
            repository.as_path(),
            programs.as_path(),
            home.as_path(),
            config_home.as_path(),
            cwd.as_path(),
            root.join("cache").as_path(),
            root.join("data").as_path(),
            root.join("state").as_path(),
            root.join("tmp").as_path(),
        ] {
            // `create_dir_all` makes each fixture folder.
            std::fs::create_dir_all(folder).expect("the fixture folder is created");
        }
        for name in ["pants", "git", "journalctl", "chromapm"] {
            link_stand_in(programs.as_path(), name);
        }
        // `global_lock_path` is the fixture's machine-global lock.
        let global_lock_path: PathBuf = config_home
            .join("monochromatic-dev")
            .join("toolchain")
            .join("chromapm.lock.json");
        if let Some(global_version) = stand_in_option_string(options, "globalLockVersion") {
            // `toolchain_folder` is the parent folder of the global lock.
            let toolchain_folder: PathBuf = global_lock_path
                .parent()
                .expect("the global lock has a parent folder")
                .to_path_buf();
            std::fs::create_dir_all(toolchain_folder.as_path())
                .expect("the fixture toolchain folder is created");
            std::fs::write(
                global_lock_path.as_path(),
                format!(
                    "{{\"schemaVersion\":1,\"tools\":{{\"cargo:monochromatic-git-policy-cli\":{{\"version\":\"{global_version}\"}}}}}}\n"
                ),
            )
            .expect("the fixture machine-global lock is written");
        }
        std::fs::write(
            repository.join("chromapm.lock.json").as_path(),
            lock_record_text(INITIAL_LOCK_VERSION),
        )
        .expect("the initial fixture lockfile is written");
        plain_git_output(
            repository.as_path(),
            home.as_path(),
            &["init", "--quiet", "--initial-branch=main", "."],
        );
        plain_git_output(
            repository.as_path(),
            home.as_path(),
            &["add", "chromapm.lock.json"],
        );
        plain_git_output(
            repository.as_path(),
            home.as_path(),
            &["commit", "--quiet", "-m", "first", "chromapm.lock.json"],
        );
        if let Some(staged_version) = stand_in_option_string(options, "stagedLockVersion") {
            std::fs::write(
                repository.join("chromapm.lock.json").as_path(),
                lock_record_text(staged_version),
            )
            .expect("the staged fixture lockfile is written");
            plain_git_output(
                repository.as_path(),
                home.as_path(),
                &["add", "chromapm.lock.json"],
            );
        }
        if let Some(timing_line) = stand_in_option_string(options, "timingLine") {
            std::fs::write(
                repository
                    .join(".git")
                    .join(COMMIT_TIMING_FILE_NAME)
                    .as_path(),
                format!("{timing_line}\n"),
            )
            .expect("the fixture timing record is written");
        }
        // `environment` holds every variable the installer receives.
        let mut environment: Vec<(String, String)> = Vec::new();
        let path_text: String = format!(
            "{}:/usr/local/bin:/usr/bin:/bin",
            programs.to_string_lossy()
        );
        environment.push((String::from("PATH"), path_text));
        environment.push((String::from("HOME"), home.to_string_lossy().into_owned()));
        environment.push((
            String::from("XDG_CONFIG_HOME"),
            config_home.to_string_lossy().into_owned(),
        ));
        for (name, folder) in [
            ("XDG_CACHE_HOME", root.join("cache")),
            ("XDG_DATA_HOME", root.join("data")),
            ("XDG_STATE_HOME", root.join("state")),
            ("TMPDIR", root.join("tmp")),
        ] {
            environment.push((String::from(name), folder.to_string_lossy().into_owned()));
        }
        environment.push((String::from("GIT_CONFIG_NOSYSTEM"), String::from("1")));
        environment.push((String::from("GIT_CONFIG_GLOBAL"), String::from(git_policy_cli_container_tests::fixture_global_git_configuration::FIXTURE_GLOBAL_CONFIG)));
        for (name, value) in [
            ("GIT_AUTHOR_NAME", "Install Test"),
            ("GIT_AUTHOR_EMAIL", "install-test@example.invalid"),
            ("GIT_COMMITTER_NAME", "Install Test"),
            ("GIT_COMMITTER_EMAIL", "install-test@example.invalid"),
            ("LANG", "C"),
            ("LC_ALL", "C"),
        ] {
            environment.push((String::from(name), String::from(value)));
        }
        environment.push((
            String::from("INSTALL_EXECUTION_STAND_IN_DIR"),
            root.to_string_lossy().into_owned(),
        ));
        environment.push((
            String::from("INSTALL_EXECUTION_STAND_IN_VERSION"),
            String::from(version),
        ));
        if let Some(stream) = stand_in_option_string(options, "versionNoticeStream") {
            environment.push((
                String::from("INSTALL_EXECUTION_STAND_IN_VERSION_NOTICE_STREAM"),
                String::from(stream),
            ));
        }
        if let Some(step) = stand_in_option_string(options, "failStep") {
            environment.push((
                String::from("INSTALL_EXECUTION_STAND_IN_FAIL_STEP"),
                String::from(step),
            ));
        }
        if stand_in_option_true(options, "lockUnchanged") {
            environment.push((
                String::from("INSTALL_EXECUTION_STAND_IN_LOCK_UNCHANGED"),
                String::from("1"),
            ));
        }
        if let Some(concurrent) = stand_in_option_string(options, "concurrentLockVersion") {
            environment.push((
                String::from("INSTALL_EXECUTION_STAND_IN_CONCURRENT_LOCK_VERSION"),
                String::from(concurrent),
            ));
        }
        if stand_in_option_true(options, "concurrentCommit") {
            environment.push((
                String::from("INSTALL_EXECUTION_STAND_IN_CONCURRENT_COMMIT"),
                String::from("1"),
            ));
        }
        if stand_in_option_true(options, "withoutRootModes") {
            environment.push((
                String::from("INSTALL_EXECUTION_STAND_IN_WITHOUT_ROOT_MODES"),
                String::from("1"),
            ));
        }
        if replace_pants {
            // `interruption` selects the timeout or signal stand-in behavior.
            let interruption: &str = if case_name.contains("times-out") {
                "timeout"
            } else {
                "signal"
            };
            environment.push((
                String::from("INSTALL_EXECUTION_STAND_IN_INTERRUPT"),
                String::from(interruption),
            ));
        }
        return InstallFixture {
            _directory: directory,
            root,
            repository,
            cwd,
            home,
            global_lock_path,
            environment,
        };
    }

    /// What:
    ///  `root_text` returns the fixture root path text used for normalization.
    /// Why:
    ///  Captured placeholders replace this disposable path.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// fixture.directory
    /// ```
    pub fn root_text(&self) -> String {
        return self.root.to_string_lossy().into_owned();
    }

    /// What:
    ///  `cwd_text` returns the installer working directory text.
    /// Why:
    ///  Recorded Git calls name it as the installer working directory.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// process.cwd()
    /// ```
    pub fn cwd_text(&self) -> String {
        return self.cwd.to_string_lossy().into_owned();
    }

    /// What:
    ///  `repository_text` returns the fixture checkout path as text.
    /// Why:
    ///  A worktree case and the command line name it.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// fixture.repository
    /// ```
    pub fn repository_text(&self) -> String {
        return self.repository.to_string_lossy().into_owned();
    }

    /// What:
    ///  `add_worktree` creates a linked worktree of the fixture checkout.
    /// Why:
    ///  One captured case reads the timing record from a linked worktree.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// await fixtureGit({ directory: fixture.repository, args: ['worktree', 'add', '--quiet', '--detach', worktree] });
    /// ```
    pub fn add_worktree(&self) -> PathBuf {
        // `worktree` is the linked worktree path inside the fixture root.
        let worktree: PathBuf = self.root.join("worktree");
        // `worktree_text` owns the path text argument.
        let worktree_text: String = worktree.to_string_lossy().into_owned();
        plain_git_output(
            self.repository.as_path(),
            self.home.as_path(),
            &[
                "worktree",
                "add",
                "--quiet",
                "--detach",
                worktree_text.as_str(),
            ],
        );
        return worktree;
    }

    /// What:
    ///  `run_installer` runs the Rust install binary in this fixture.
    /// Why:
    ///  Every captured command case is replayed through the real executable.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// await runGateCommand({ program: process.execPath, args: [installPath, '--repository', repository, ...args], environment: fixture.environment });
    /// ```
    pub fn run_installer(
        &self,
        repository: &str,
        args: &[String],
    ) -> InstallRun {
        // `command` builds the install binary invocation.
        let mut command: Command = Command::new(env!("CARGO_BIN_EXE_install_wrapper"));
        command.args(["--repository", repository]);
        command.args(args);
        command.env_clear();
        for (name, value) in &self.environment {
            command.env(name, value);
        }
        command.current_dir(self.cwd.as_path());
        // `before` is the clock before the installer starts.
        let before: i64 = system_time_milliseconds();
        // `completed` is the bounded installer process output.
        let completed = output_of_within_bound(&mut command, Duration::from_secs(20))
            .expect("the install binary finishes within its test bound");
        // `after` is the clock after the installer exits.
        let after: i64 = system_time_milliseconds();
        return InstallRun {
            status: completed.status.code().unwrap_or(-1),
            stdout: String::from_utf8_lossy(completed.stdout.as_slice()).into_owned(),
            stderr: String::from_utf8_lossy(completed.stderr.as_slice()).into_owned(),
            before_milliseconds: before,
            after_milliseconds: after,
        };
    }

    /// What:
    ///  `lock_file_text` reads the checkout's lockfile text.
    /// Why:
    ///  Captured cases check the lockfile the install left in the worktree.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// await fileTextOf({ repository: fixture.repository, name: 'chromapm.lock.json' })
    /// ```
    pub fn lock_file_text(&self) -> String {
        return std::fs::read_to_string(self.repository.join("chromapm.lock.json").as_path())
            .expect("the fixture lockfile is readable");
    }
}
