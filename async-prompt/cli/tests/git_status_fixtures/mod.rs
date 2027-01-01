#![allow(dead_code)]
//! What:
//! Shared fixtures for the Git status tests:
//! disposable folders under the build directory,
//! throwaway repositories made with plain `git`,
//! and an environment where each `git` run has its own `HOME` and runtime folder
//! and no session bus address.
//! Why:
//! No test may write under `/tmp` or touch a real home,
//! and the Git status child needs the same disposable environment as the fixture commands.

/// Stop the service while the test repository still names it.
#[path = "../finish_fixture_commit/mod.rs"]
mod finish_fixture_commit;

/// Import the sorted map of environment variables.
/// What:
/// `BTreeMap` owns its keys and keeps them sorted;
/// its siblings `HashMap` has no order and `Vec<(K, V)>` repeats keys.
/// Why:
/// Each fixture keeps the complete environment of its child processes in one map.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const environment = new Map<string, string>();
/// ```
use std::collections::BTreeMap;

/// Import the operating system's owned text type.
/// What:
/// `OsString` is owned text whose bytes need not be UTF-8;
/// its sibling `String` is always UTF-8.
/// Why:
/// Environment variable names and values are passed as the operating system gave them.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in, so there is nothing to import: environment values are plain strings in TS.
/// ```
use std::ffi::OsString;

/// Import the file functions.
/// What:
/// `fs` is the standard library part that creates folders and writes files.
/// Why:
/// Each fixture builds its disposable folders and working-tree files through it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { mkdirSync, writeFileSync, rmSync } from 'node:fs';
/// ```
use std::fs;

/// Import the borrowed and owned path types.
/// What:
/// `Path` is a file path lent to a function,
/// and `PathBuf` is one that owns its text and can grow.
/// Why:
/// Helpers borrow working folders and return owned paths they made.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in, so there is nothing to import: a path is a plain string in TS.
/// ```
use std::path::{
    Path,
    PathBuf,
};

/// Import the way to start another program.
/// What:
/// `Command` describes a program,
/// its arguments and its environment;
/// `Output` holds a finished program's status and streams;
/// `Stdio` selects what a child's streams connect to.
/// Why:
/// Fixture repositories are made with plain `git` and the tests also run `mkfifo`.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { spawnSync } from 'node:child_process';
/// ```
use std::process::{
    Command,
    Output,
    Stdio,
};

/// Import the clock.
/// What:
/// `SystemTime` is the computer's wall clock,
/// and `UNIX_EPOCH` is the moment it counts from.
/// Why:
/// A folder name adds the current time so parallel tests do not collide.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const now = Date.now();
/// ```
use std::time::{
    SystemTime,
    UNIX_EPOCH,
};

/// Import the parsed status record.
/// What:
/// `GitStatus` is the branch headers,
/// stash count and entry counts one status call returns.
/// Why:
/// The fixture wrapper hands `Option<GitStatus>` to each test.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import type { GitStatus } from '@monochromatic-dev/async-prompt/reading_git_status/git_status_of_a_folder.ts';
/// ```
use async_prompt::reading_git_status::git_status_of_a_folder::GitStatus;

/// Import the child runner and its handle.
/// What:
/// `RunningGitStatus` is a started Git status child and `start_git_status_with_environment` starts one.
/// Why:
/// Tests use the real child call with a disposable environment and end it mid-run.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { RunningGitStatus, startGitStatusWithEnvironment } from '@monochromatic-dev/async-prompt/reading_git_status/running_the_git_status_child.ts';
/// ```
use async_prompt::reading_git_status::running_the_git_status_child::{
    RunningGitStatus,
    read_git_status_with_environment,
    start_git_status_with_environment,
};

/// The folder under the package's build directory that holds all Git status test folders.
const TEST_SCRATCH_FOLDER: &str = "test-scratch";

/// The name below that folder for this piece's fixtures.
const GIT_STATUS_FIXTURE_FOLDER: &str = "git-status";

/// The commit author name used by throwaway repositories.
const TEST_AUTHOR_NAME: &str = "Test";

/// The commit author address used by throwaway repositories.
const TEST_AUTHOR_EMAIL: &str = "test@example.com";

/// The initial file name every fixture repository commits.
const INITIAL_FILE_NAME: &str = "file.txt";

/// The initial file contents,
/// ending with the single line feed the wrapper's final-newline policy expects.
const INITIAL_FILE_CONTENT: &str = "initial\n";

/// Creates the root folder for Git status fixtures under the package's build directory.
pub fn scratch_root() -> PathBuf {
    // `CARGO_MANIFEST_DIR` is the package folder Cargo built this test in.
    let root: PathBuf = PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .join("target")
        .join(TEST_SCRATCH_FOLDER)
        .join(GIT_STATUS_FIXTURE_FOLDER);
    // `create_dir_all` makes the folder and any missing parents.
    fs::create_dir_all(&root).expect("make git status test scratch root");
    return root;
}

/// One disposable test folder with its own home,
/// runtime folder and child environment.
pub struct GitStatusScratch {
    /// The root of this test's disposable files.
    path: PathBuf,
    /// The disposable `HOME` every fixture Git run sees.
    home: PathBuf,
    /// The disposable `XDG_RUNTIME_DIR` every fixture Git run sees.
    xdg_runtime: PathBuf,
    /// The complete environment handed to every fixture Git run and status child.
    environment: BTreeMap<OsString, OsString>,
}

impl GitStatusScratch {
    /// What:
    /// Makes a fresh folder with its own home and runtime folder.
    /// Why:
    /// Parallel tests must not share a home or repository,
    /// and every Git run must avoid the real home and session bus.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// constructor(name: string) { ... }
    /// ```
    pub fn new(name: &str) -> GitStatusScratch {
        // The process number and clock together keep parallel test folders apart.
        let time_number: u128 = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .expect("clock after epoch")
            .as_nanos();
        // `format!` puts the test name and both unique numbers into one folder name.
        let folder_name: String = format!("{name}-{}-{time_number}", std::process::id());
        // `join` adds the unique folder below the shared fixture root.
        let path: PathBuf = scratch_root().join(folder_name);
        // The disposable home and runtime folders live inside this scratch folder.
        let home: PathBuf = path.join("home");
        let xdg_runtime: PathBuf = path.join("xdg-runtime");
        fs::create_dir_all(&home).expect("make scratch home");
        fs::create_dir_all(&xdg_runtime).expect("make scratch xdg runtime");
        // What:
        // `std::env::vars_os().collect()` starts the environment from this test process's variables.
        // Why:
        // The child still needs `PATH` and the toolchain variables while its home and Git variables are replaced.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const environment = new Map(Object.entries(process.env));
        // ```
        let mut environment: BTreeMap<OsString, OsString> = std::env::vars_os().collect();
        // Collect every Git variable name first so removing them does not borrow the map while it changes.
        let git_names: Vec<OsString> = environment
            .keys()
            // What:
            // `to_string_lossy()` reads a variable name as text even if some bytes are not UTF-8.
            // Why:
            // Only names starting with `GIT_` are removed; other names are left untouched.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // const text = String(name);
            // ```
            .filter(|key| {
                // The closure returns whether this variable name starts with `GIT_`.
                return key.to_string_lossy().starts_with("GIT_");
            })
            // What:
            // `.cloned()` makes owned copies of the borrowed keys so they can outlive the borrow of the map.
            // Why:
            // Removing a key needs an owned lookup value while the key list is separate.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // // strings are already owned copies in TS
            // ```
            .cloned()
            .collect();
        for key in git_names {
            environment.remove(&key);
        }
        // The session bus address must be absent, not inherited from the test process.
        environment.remove(&OsString::from("DBUS_SESSION_BUS_ADDRESS"));
        // Every fixture Git run gets its own home.
        environment.insert(OsString::from("HOME"), home.clone().into_os_string());
        // Every fixture Git run gets its own runtime folder.
        environment.insert(
            OsString::from("XDG_RUNTIME_DIR"),
            xdg_runtime.clone().into_os_string(),
        );
        // The system Git configuration is not read.
        environment.insert(OsString::from("GIT_CONFIG_NOSYSTEM"), OsString::from("1"));
        // What:
        // `CARGO_TARGET_DIR` names this test's folder so the wrapper exempts its throwaway repositories
        // from the worktree guards;
        // the wrapper's README documents that repositories inside this directory are exempt.
        // Why:
        // Stash and branch fixtures need those commands allowed inside disposable repositories.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // environment.set('CARGO_TARGET_DIR', path);
        // ```
        environment.insert(
            OsString::from("CARGO_TARGET_DIR"),
            path.clone().into_os_string(),
        );
        // Git discovery stops at this test's folder instead of walking into the package above it.
        environment.insert(
            OsString::from("GIT_CEILING_DIRECTORIES"),
            scratch_root().into_os_string(),
        );
        // What:
        // A struct literal puts the paths and environment together as this fixture's value.
        // Why:
        // Every helper reads the same disposable environment.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // return new GitStatusScratch(path, home, xdgRuntime, environment);
        // ```
        return GitStatusScratch {
            path,
            home,
            xdg_runtime,
            environment,
        };
    }

    /// The root of this test's disposable folder.
    pub fn path(&self) -> &Path {
        return &self.path;
    }

    /// The disposable home this fixture's Git runs see.
    pub fn home(&self) -> &Path {
        return &self.home;
    }

    /// The disposable runtime folder this fixture's Git runs see.
    pub fn xdg_runtime(&self) -> &Path {
        return &self.xdg_runtime;
    }

    /// The complete environment this fixture's Git runs and status child see.
    pub fn environment(&self) -> &BTreeMap<OsString, OsString> {
        return &self.environment;
    }

    /// Makes a folder below this scratch root and returns its path.
    pub fn dir(
        &self,
        relative: &str,
    ) -> PathBuf {
        // `join` adds the relative path components below the disposable root.
        let folder: PathBuf = self.path.join(relative);
        // `create_dir_all` makes every missing component.
        fs::create_dir_all(&folder).expect("make scratch folder");
        return folder;
    }

    /// Runs plain `git` in one folder with this fixture's disposable environment and returns its output
    /// without asserting success.
    pub fn git_raw(
        &self,
        working_folder: &Path,
        arguments: &[&str],
    ) -> Output {
        // Reuse this fixture's environment when asking a commit service to retire.
        return finish_fixture_commit::run(arguments, |words| {
            // `Command::new("git")` finds plain `git` first on the inherited `PATH`.
            let mut command: Command = Command::new("git");
            // The arguments are passed directly; no shell reads them.
            command
                .args(words)
                .current_dir(working_folder)
                .stdin(Stdio::null())
                .env_clear()
                .envs(&self.environment);
            // `.output()` waits for the command and collects both output streams.
            return command.output().expect("run plain git");
        });
    }

    /// Adds one stash entry holding the change to `file.txt` and puts the committed text back.
    ///
    /// The repository's Git policy wrapper refuses `git stash push` in a main worktree,
    /// and allows `git stash create`,
    /// which makes the stash commit and stores no ref.
    /// `update-ref` then records the entry as `git stash push` would.
    pub fn stash_file(
        &self,
        repository: &Path,
        message: &str,
    ) {
        // `create` prints the new stash commit's id.
        let created: Output = self.git(repository, &["stash", "create", message]);
        let commit: String = String::from_utf8_lossy(&created.stdout).trim().to_owned();
        // The reflog is what `git status --show-stash` counts.
        self.git(
            repository,
            &[
                "update-ref",
                "--create-reflog",
                "-m",
                message,
                "refs/stash",
                &commit,
            ],
        );
        // `show` reads the committed text, which replaces the stashed change.
        let committed: Output = self.git(repository, &["show", "HEAD:file.txt"]);
        self.write_file(
            &repository.join("file.txt"),
            &String::from_utf8_lossy(&committed.stdout),
        );
    }

    /// Runs plain `git` in one folder with this fixture's disposable environment,
    /// failing the test with Git's own words when it exits nonzero.
    pub fn git(
        &self,
        working_folder: &Path,
        arguments: &[&str],
    ) -> Output {
        // The raw helper runs the command; this helper adds the failure check.
        let output: Output = self.git_raw(working_folder, arguments);
        // A failed fixture command must fail the test with its words.
        assert!(
            output.status.success(),
            "git {arguments:?} failed in {}: {}",
            working_folder.display(),
            String::from_utf8_lossy(&output.stderr)
        );
        return output;
    }

    /// Runs plain `git` in one folder and returns its standard output as trimmed UTF-8 text.
    pub fn git_stdout(
        &self,
        working_folder: &Path,
        arguments: &[&str],
    ) -> String {
        // The checked helper gives the output whose standard output is read here.
        let output: Output = self.git(working_folder, arguments);
        // `String::from_utf8` converts the bytes; `trim` removes the trailing line feed.
        return String::from_utf8(output.stdout)
            .expect("git stdout is UTF-8")
            .trim()
            .to_string();
    }

    /// Makes a repository with one commit and returns its path.
    pub fn repository(
        &self,
        relative: &str,
        extra_init_arguments: &[&str],
    ) -> PathBuf {
        // The repository lives in a fresh folder below the scratch root.
        let repository_folder: PathBuf = self.dir(relative);
        // `git init` takes the caller's extra words after the subcommand.
        let mut init_arguments: Vec<&str> = Vec::from(["init"]);
        init_arguments.extend_from_slice(extra_init_arguments);
        self.git(&repository_folder, &init_arguments);
        // A throwaway commit needs an author and committer identity.
        self.git(
            &repository_folder,
            &["config", "user.email", TEST_AUTHOR_EMAIL],
        );
        self.git(
            &repository_folder,
            &["config", "user.name", TEST_AUTHOR_NAME],
        );
        // Write one file, add it explicitly and commit it with an explicit path.
        let initial_file: PathBuf = repository_folder.join(INITIAL_FILE_NAME);
        fs::write(&initial_file, INITIAL_FILE_CONTENT).expect("write repository file");
        self.git(&repository_folder, &["add", INITIAL_FILE_NAME]);
        self.git(
            &repository_folder,
            &[
                "commit",
                "--quiet",
                "--message",
                "initial",
                "--",
                INITIAL_FILE_NAME,
            ],
        );
        return repository_folder;
    }

    /// Makes an empty repository with no commit and returns its path.
    pub fn empty_repository(
        &self,
        relative: &str,
        extra_init_arguments: &[&str],
    ) -> PathBuf {
        // The repository lives in a fresh folder below the scratch root.
        let repository_folder: PathBuf = self.dir(relative);
        // `git init` takes the caller's extra words after the subcommand.
        let mut init_arguments: Vec<&str> = Vec::from(["init"]);
        init_arguments.extend_from_slice(extra_init_arguments);
        self.git(&repository_folder, &init_arguments);
        // Identity settings are needed by the first fixture commit in this repository.
        self.git(
            &repository_folder,
            &["config", "user.email", TEST_AUTHOR_EMAIL],
        );
        self.git(
            &repository_folder,
            &["config", "user.name", TEST_AUTHOR_NAME],
        );
        return repository_folder;
    }

    /// Adds a linked worktree on a new branch and returns the worktree's path.
    pub fn worktree_on_new_branch(
        &self,
        repository: &Path,
        branch_name: &str,
        relative_path: &str,
    ) -> PathBuf {
        // The worktree sits under this test's scratch folder.
        let worktree_path: PathBuf = self.path.join(relative_path);
        // `to_str` gives the path text Git receives as one argument, with no shell involved.
        let worktree_text: &str = worktree_path.to_str().expect("worktree path is UTF-8");
        // `git worktree add -b` is the wrapper-approved way to create a branch and its checkout.
        self.git(
            repository,
            &[
                "worktree",
                "add",
                "--quiet",
                "-b",
                branch_name,
                worktree_text,
                "HEAD",
            ],
        );
        return worktree_path;
    }

    /// Runs one Git status call with this fixture's disposable environment.
    pub fn git_status(
        &self,
        folder: &Path,
    ) -> Option<GitStatus> {
        return read_git_status_with_environment(folder, &self.environment);
    }

    /// Starts one Git status child with this fixture's disposable environment.
    pub fn start_git_status(
        &self,
        folder: &Path,
    ) -> RunningGitStatus {
        // `.expect` ends the test with its message only when spawning itself failed.
        return start_git_status_with_environment(folder, &self.environment)
            .expect("spawn git status child");
    }

    /// Writes a file below the fixture folder,
    /// making its parent folders first.
    pub fn write_file(
        &self,
        path: &Path,
        content: &str,
    ) {
        // The parent folder must exist before the file is created.
        if let Some(parent) = path.parent() {
            fs::create_dir_all(parent).expect("make parent folder");
        }
        fs::write(path, content).expect("write test file");
    }

    /// Makes a named pipe at a path for a test that needs a blocked Git child.
    pub fn make_fifo(
        &self,
        path: &Path,
    ) {
        // `Command::new("mkfifo")` starts the standard pipe-making program with one path argument.
        let mut command: Command = Command::new("mkfifo");
        command.arg(path);
        // `.status()` waits for the program and reports its exit status.
        let status: std::process::ExitStatus = command.status().expect("run mkfifo");
        assert!(status.success(), "mkfifo failed at {}", path.display());
    }
}

impl Drop for GitStatusScratch {
    /// Removes the disposable folder when the test ends.
    fn drop(&mut self) {
        // A cleanup failure leaves only a folder under the build directory.
        if let Err(_error) = fs::remove_dir_all(&self.path) {}
    }
}
