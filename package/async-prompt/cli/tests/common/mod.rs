#![allow(dead_code)]
//! What:
//! Shared fixtures for the at-once reader tests:
//! disposable folders under the build folder,
//! fake machine roots and throwaway Git repositories.
//! Why:
//! No test may write under `/tmp`,
//! and every Git command runs with its own `HOME` and `XDG_RUNTIME_DIR`.

/// Stop the service while the test repository still names it.
#[path = "../finish_fixture_commit/mod.rs"]
mod finish_fixture_commit;

/// Import the sorted map.
/// What:
/// `BTreeMap` is a map that owns its keys and keeps them sorted.
/// Why:
/// The machine view stores environment variables in one.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const environment = new Map<string, string>();
/// ```
use std::collections::BTreeMap;

/// Import the operating system text type.
/// What:
/// `OsString` is an owned string whose bytes may be any the operating system allows.
/// Its sibling `String` is always valid UTF-8.
/// Why:
/// The machine view keeps variables as the operating system gave them.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type OsString = string;
/// ```
use std::ffi::OsString;

/// Import the file functions.
/// What:
/// `fs` is the standard library part that reads,
/// writes and removes files.
/// Why:
/// Tests build fake roots,
/// marker files and scratch folders.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { mkdirSync, readFileSync, writeFileSync, rmSync } from 'node:fs';
/// ```
use std::fs;

/// Import the path that is only lent.
/// What:
/// `Path` is a file path borrowed by a function.
/// Its sibling `PathBuf` owns its text.
/// Why:
/// Helper functions take borrowed folders.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in, so there is nothing to import: a path is a plain string in TS.
/// ```
use std::path::Path;

/// Import the path that can be kept.
/// What:
/// `PathBuf` is an owned file path.
/// Its sibling `Path` is only lent.
/// Why:
/// Scratch folders and repository paths are kept by tests.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { join } from 'node:path';
/// ```
use std::path::PathBuf;

/// Import the way to start another program.
/// What:
/// `Command` describes a program,
/// its arguments and its variables.
/// Why:
/// Tests create repositories with plain `git`.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { spawnSync } from 'node:child_process';
/// ```
use std::process::Command;

/// Import the result of a finished program.
/// What:
/// `Output` holds a program's exit status and both output streams.
/// Why:
/// The repository helper checks that each `git` command succeeded.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { type SpawnSyncReturns } from 'node:child_process';
/// ```
use std::process::Output;

/// Import the clock.
/// What:
/// `SystemTime` is the computer's wall clock.
/// Why:
/// A scratch folder name adds the current time so parallel tests do not collide.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const now = Date.now();
/// ```
use std::time::SystemTime;

/// Import the epoch constant.
/// What:
/// `UNIX_EPOCH` is the moment from which `SystemTime` counts.
/// Why:
/// Converting the current time to a number needs it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Date.now() already counts from the epoch.
/// ```
use std::time::UNIX_EPOCH;

/// Import the machine view.
/// What:
/// `MachineThePromptRunsOn` holds a root path and environment variables.
/// Why:
/// Every reader test supplies a fake one.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { MachineThePromptRunsOn } from '@monochromatic-dev/async-prompt/reading_what_is_known_at_once/the_machine_the_prompt_runs_on.ts';
/// ```
use async_prompt::reading_what_is_known_at_once::the_machine_the_prompt_runs_on::MachineThePromptRunsOn;

/// The scratch root beside the build output,
/// never the system temporary directory.
pub fn scratch_root() -> PathBuf {
    // `CARGO_MANIFEST_DIR` is the package folder Cargo built this test in.
    let root: PathBuf = PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .join("target")
        .join("test-scratch");
    // `create_dir_all` makes the folder and any missing parents.
    fs::create_dir_all(&root).expect("make scratch root");
    return root;
}

/// One disposable scratch folder under the build output.
pub struct ScratchFolder {
    path: PathBuf,
    home: PathBuf,
    xdg_runtime: PathBuf,
}

impl ScratchFolder {
    /// Makes a fresh scratch folder with its own `home` and `xdg-runtime` folders.
    pub fn new() -> ScratchFolder {
        // The process id and the clock together keep parallel runs apart.
        let time_number: u128 = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .expect("clock after epoch")
            .as_nanos();
        // `format!` builds the unique folder name.
        let name: String = format!("run-{}-{time_number}", std::process::id());
        // `join` adds the folder name below the scratch root.
        let path: PathBuf = scratch_root().join(name);
        // The fixture folders live inside the scratch folder.
        let home: PathBuf = path.join("home");
        let xdg_runtime: PathBuf = path.join("xdg-runtime");
        fs::create_dir_all(&home).expect("make scratch home");
        fs::create_dir_all(&xdg_runtime).expect("make scratch xdg runtime");
        return ScratchFolder {
            path,
            home,
            xdg_runtime,
        };
    }

    /// The root of this disposable folder.
    pub fn path(&self) -> &Path {
        return &self.path;
    }

    /// The disposable `HOME` for `git` runs.
    pub fn home(&self) -> &Path {
        return &self.home;
    }

    /// Makes a folder below the scratch root and returns its path.
    pub fn dir(
        &self,
        relative: &str,
    ) -> PathBuf {
        // `join` adds the relative path components.
        let folder: PathBuf = self.path.join(relative);
        // `create_dir_all` makes every missing component.
        fs::create_dir_all(&folder).expect("make test folder");
        return folder;
    }

    /// Runs plain `git` in one folder with this scratch folder's own `HOME` and runtime directory.
    pub fn git(
        &self,
        working_folder: &Path,
        arguments: &[&str],
    ) -> Output {
        // Reuse this fixture's environment when asking a commit service to retire.
        let output: Output = finish_fixture_commit::run(arguments, |words| {
            // `Command::new("git")` finds the plain `git` on `PATH`.
            let mut command: Command = Command::new("git");
            command
                .args(words)
                .current_dir(working_folder)
                .env("HOME", &self.home)
                .env("XDG_RUNTIME_DIR", &self.xdg_runtime)
                .env_remove("DBUS_SESSION_BUS_ADDRESS")
                .env_remove("GIT_DIR")
                .env_remove("GIT_WORK_TREE")
                .env_remove("GIT_COMMON_DIR")
                .env_remove("GIT_CEILING_DIRECTORIES")
                .env_remove("GIT_DISCOVERY_ACROSS_FILESYSTEM");
            // `.output()` waits for the command and collects its output.
            return command.output().expect("run plain git");
        });
        // A failed fixture command must fail the test with its words.
        assert!(
            output.status.success(),
            "git {arguments:?} failed in {}: {}",
            working_folder.display(),
            String::from_utf8_lossy(&output.stderr)
        );
        return output;
    }

    /// Makes a repository with one commit and returns its path.
    pub fn repository(
        &self,
        relative: &str,
        extra_init_arguments: &[&str],
    ) -> PathBuf {
        // The repository lives in a fresh folder below the scratch root.
        let repository_folder: PathBuf = self.dir(relative);
        // Build the `git init` argument list with the caller's extra words.
        let mut init_arguments: Vec<&str> = Vec::from(["init"]);
        init_arguments.extend_from_slice(extra_init_arguments);
        self.git(&repository_folder, &init_arguments);
        // A throwaway commit needs an author and committer identity.
        self.git(
            &repository_folder,
            &["config", "user.email", "test@example.com"],
        );
        self.git(&repository_folder, &["config", "user.name", "Test"]);
        // Write one file, add it and commit it with an explicit path.
        fs::write(repository_folder.join("file.txt"), "initial\n")
            .expect("write repository file");
        self.git(&repository_folder, &["add", "file.txt"]);
        self.git(
            &repository_folder,
            &["commit", "--message", "initial", "--", "file.txt"],
        );
        return repository_folder;
    }
}

impl Drop for ScratchFolder {
    /// Removes the disposable folder when the test ends.
    fn drop(&mut self) {
        // A failed cleanup leaves only a folder under the build folder.
        if let Err(_error) = fs::remove_dir_all(&self.path) {
            // The next test run does not depend on this folder being gone.
        }
    }
}

/// Builds a machine view with a fake root and the given UTF-8 variables.
pub fn machine_in(
    root: &Path,
    variables: &[(&str, &str)],
) -> MachineThePromptRunsOn {
    // The map starts empty and is filled with the test's variables.
    let mut environment: BTreeMap<OsString, OsString> = BTreeMap::new();
    for (name, value) in variables {
        // `OsString::from` owns a copy of the UTF-8 text.
        environment.insert(OsString::from(*name), OsString::from(*value));
    }
    // The struct literal puts the root and environment together.
    return MachineThePromptRunsOn {
        root: root.to_path_buf(),
        environment,
    };
}

/// Writes a text file,
/// making its parent folders first.
pub fn write_file(
    path: &Path,
    content: &str,
) {
    // The parent folder must exist before the file is created.
    if let Some(parent) = path.parent() {
        fs::create_dir_all(parent).expect("make parent folder");
    }
    fs::write(path, content).expect("write test file");
}

/// Reads a text file for a test's expected value.
pub fn read_file(path: &Path) -> String {
    return fs::read_to_string(path).expect("read test file");
}
