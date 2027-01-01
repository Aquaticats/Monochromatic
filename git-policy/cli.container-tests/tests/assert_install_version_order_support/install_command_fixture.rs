//! What:
//!  One disposable install checkout,
//!  fake registry stand-in tool path and isolated environment for the version order cases.
//! Why:
//!  Equal and newer machine-global lock rows run through the Rust install command with no host install,
//!  no host lock and no real package registry.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // createInstallFixture({ version, options: { globalLockVersion } })
//! ```

/// Import `PathBuf` for fixture locations.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { join } from 'node:path';
/// ```
use std::path::PathBuf;
/// Import `Duration` for the bounded installer run.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // deadlineMilliseconds: 20_000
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
/// Import the JSON tree for case options and recorded calls.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // JSON.stringify(...)
/// ```
use serde_json::Value;
/// Import the wrapper tool name the fake lockfile and stand-ins name.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { wrapperToolName } from './native-install-steps-the-release-version.ts';
/// ```
use git_policy_cli_container_tests::installation_release_version::WRAPPER_TOOL_NAME;
/// Import fixture helpers for directories,
/// stand-in links and plain Git setup.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { fixtureGit } from './install-fixture-checkout-reads-for-tests.ts';
/// ```
use crate::install_execution_fixture_programs::{
    link_stand_in,
    plain_git_lines,
    plain_git_output,
    plain_git_stdout,
    scratch_directory,
};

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
///  `INSTALLER_BOUND` is the bound for one fixture installer run.
/// Why:
///  The captured fixture finishes in about half a second and its bound stops a hang without bounding the host.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // deadlineMilliseconds: 20_000
/// ```
const INSTALLER_BOUND: Duration = Duration::from_secs(20);

/// What:
///  `InstallRun` holds the installer's completed status and both streams.
/// Why:
///  The captured case compares the exit status and the two captured streams.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type InstallRun = { status: number; stdout: string; stderr: string };
/// ```
pub struct InstallRun {
    /// The exit status,
    /// or minus one when the installer had none.
    pub status: i32,
    /// Everything the installer printed on standard output.
    pub stdout: String,
    /// Everything the installer printed on standard error.
    pub stderr: String,
}

/// What:
///  `InstallCommandFixture` owns one disposable checkout and its stand-in environment.
/// Why:
///  Every version order case runs the install binary against this fixture and reads its resulting state.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type InstallFixture = { repository: string; directory: string; globalLockPath: string; environment: Record<string, string> };
/// ```
pub struct InstallCommandFixture {
    /// The disposable root that removes itself on drop.
    _directory: tempfile::TempDir,
    /// The fixture root path.
    root: PathBuf,
    /// The throwaway Git checkout.
    repository: PathBuf,
    /// The installer working directory,
    /// distinct from the checkout.
    cwd: PathBuf,
    /// The fixture home folder.
    home: PathBuf,
    /// The fixture machine-global lock path.
    global_lock_path: PathBuf,
    /// The complete environment for the installer process.
    environment: Vec<(String, String)>,
}

/// What:
///  `option_string` reads one string option from a captured case.
/// Why:
///  Each version order case names its machine-global lock row this way.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function optionString(options: Record<string, unknown>, name: string): string | undefined
/// ```
fn option_string<'a>(
    options: &'a Value,
    name: &str,
) -> Option<&'a str> {
    return options.get(name).and_then(Value::as_str);
}

/// What:
///  `lock_record_text` formats the captured one-line repository lockfile.
/// Why:
///  The fake registry and the initial fixture commit write this exact text.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// `{"tools":{${wrapperToolName}:${JSON.stringify(version)}}}\n`
/// ```
fn lock_record_text(version: &str) -> String {
    return format!("{{\"tools\":{{\"{WRAPPER_TOOL_NAME}\":\"{version}\"}}}}\n");
}

/// What:
///  `impl InstallCommandFixture` creates the fixture and reads its state after a run.
/// Why:
///  Every version order case uses the same fixture layout and checks.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// createInstallFixture({ version, options })
/// ```
impl InstallCommandFixture {
    /// What:
    ///  `create` prepares one fixture checkout,
    ///  home,
    ///  fake registry stand-ins and optional machine-global lock row.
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
    ) -> InstallCommandFixture {
        // `directory` owns the disposable root.
        let directory: tempfile::TempDir = scratch_directory("assert-install-version-order-");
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
        if let Some(global_version) = option_string(options, "globalLockVersion") {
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
                    "{{\"schemaVersion\":1,\"tools\":{{\"{WRAPPER_TOOL_NAME}\":{{\"version\":\"{global_version}\"}}}}}}\n"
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
        // `environment` holds every variable the installer receives.
        let mut environment: Vec<(String, String)> = Vec::new();
        // What: `path_text` joins the stand-in folder with the minimal system path.
        // Why:
        //  Every tool name resolves to a stand-in and real Git comes from the
        //  inert system path rather than this repository's wrapper path.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const pathText = programs + ':/usr/bin:/bin';
        // ```
        let path_text: String = format!("{}:/usr/bin:/bin", programs.to_string_lossy());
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
        return InstallCommandFixture {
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
    ///  `repository_text` returns the fixture checkout path as text.
    /// Why:
    ///  The command line names this repository to the installer.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// fixture.repository
    /// ```
    pub fn repository_text(&self) -> String {
        return self.repository.to_string_lossy().into_owned();
    }

    /// What:
    ///  `run_installer` runs the Rust install binary in this fixture.
    /// Why:
    ///  Every captured version order case is replayed through the real executable with fake tool paths.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// await runGateCommand({ program: process.execPath, args: [installPath, '--repository', repository, ...args], environment: fixture.environment });
    /// ```
    pub fn run_installer(
        &self,
        args: &[String],
    ) -> InstallRun {
        // `repository` is the fixture checkout path text.
        let repository: String = self.repository_text();
        // `command` builds the install binary invocation.
        let mut command: Command = Command::new(env!("CARGO_BIN_EXE_install_wrapper"));
        command.args(["--repository", repository.as_str()]);
        command.args(args);
        command.env_clear();
        for (name, value) in &self.environment {
            command.env(name, value);
        }
        command.current_dir(self.cwd.as_path());
        // `completed` is the bounded installer process output.
        let completed = output_of_within_bound(&mut command, INSTALLER_BOUND)
            .expect("the install binary finishes within its test bound");
        return InstallRun {
            status: completed.status.code().unwrap_or(-1),
            stdout: String::from_utf8_lossy(completed.stdout.as_slice()).into_owned(),
            stderr: String::from_utf8_lossy(completed.stderr.as_slice()).into_owned(),
        };
    }

    /// What:
    ///  `commit_subjects` returns the checkout's commit subjects newest first.
    /// Why:
    ///  Captured cases check the lock commit was made and records the release.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// await commitSubjects({ repository: fixture.repository })
    /// ```
    pub fn commit_subjects(&self) -> Vec<String> {
        return plain_git_lines(
            self.repository.as_path(),
            self.home.as_path(),
            &["log", "--format=%s"],
        );
    }

    /// What:
    ///  `committed_lock_text` reads the lockfile text in the last commit.
    /// Why:
    ///  Captured cases check which release the commit recorded.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// await committedFileText({ repository: fixture.repository, name: 'chromapm.lock.json' })
    /// ```
    pub fn committed_lock_text(&self) -> String {
        return plain_git_stdout(
            self.repository.as_path(),
            self.home.as_path(),
            &["show", "HEAD:chromapm.lock.json"],
        );
    }

    /// What:
    ///  `staged_path_names` lists the paths a commit would record from the index.
    /// Why:
    ///  Captured cases check that nothing is left staged.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// await stagedPathNames({ repository: fixture.repository })
    /// ```
    pub fn staged_path_names(&self) -> Vec<String> {
        return plain_git_lines(
            self.repository.as_path(),
            self.home.as_path(),
            &["diff", "--cached", "--name-only"],
        );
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

    /// What:
    ///  `global_lock_text` reads the fixture machine-global lock text when present.
    /// Why:
    ///  Captured cases check whether the repair left the lock untouched or moved its wrapper row.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// await readFile(fixture.globalLockPath, 'utf8')
    /// ```
    pub fn global_lock_text(&self) -> Option<String> {
        if !self.global_lock_path.exists() {
            return None;
        }
        return Some(
            std::fs::read_to_string(self.global_lock_path.as_path())
                .expect("the fixture machine-global lock is readable"),
        );
    }

    /// What:
    ///  `recorded_calls` parses one stand-in call log into JSON values.
    /// Why:
    ///  Captured cases compare recorded arguments and directories.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// await recordedCalls({ directory: fixture.directory, fileName: logName })
    /// ```
    pub fn recorded_calls(
        &self,
        log_name: &str,
    ) -> Vec<Value> {
        // `path` is the fixture call log file.
        let path: PathBuf = self.root.join(log_name);
        if !path.exists() {
            return Vec::new();
        }
        // `text` owns the JSON lines.
        let text: String =
            std::fs::read_to_string(path.as_path()).expect("the fixture call log is readable");
        // `calls` collects each parsed JSON line.
        let mut calls: Vec<Value> = Vec::new();
        for line in text.split('\n') {
            if line.trim().is_empty() {
                continue;
            }
            // `from_str` parses one recorded call.
            let call: Value =
                serde_json::from_str(line).expect("the fixture call log line is JSON");
            calls.push(call);
        }
        return calls;
    }
}
