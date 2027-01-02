//! What:
//!  Controls that a rented try with `--commit` tests the named pushed commit,
//!  whatever uncommitted files the worktree holds,
//!  and hands that full hash to `mvm run-commit`.
//! Why:
//!  whoever starts a try need not leave the worktree alone while the machine gets its checkout.

use monochromatic_empty_home as _;

/// Import the shared bounded runner that ends a child at its deadline.
/// What:
///     `output_of_within_bound` starts one program and returns its status and captured output.
///     Its sibling `Command::output` waits with no ceiling.
/// Why:
///     every fixture command here ends at a bound instead of hanging the test.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { outputOfWithinBound } from './captured_child_run_to_its_end.ts';
/// ```
use monochromatic_starting_and_watching_programs::starting_programs_catching_signals_and_keeping_their_output::captured_child_run_to_its_end::output_of_within_bound;
/// Import the file reading and writing calls the fixture uses.
/// What:
///     `std::fs` holds the functions that create folders and read and write files.
///     Its sibling `std::process::Command` starts programs instead.
/// Why:
///     the fixture writes its Git repository and its stand-in `mvm`.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import * as fs from 'node:fs';
/// ```
use std::fs;
/// Import the Unix permission mode for the stand-in program.
/// What:
///     `PermissionsExt` adds `from_mode` to file permissions;
///     its sibling `set_permissions` is a method rather than a trait.
/// Why:
///     the stand-in `mvm` must be executable.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // fs.chmodSync(path, 0o755);
/// ```
use std::os::unix::fs::PermissionsExt;
/// Import the owned path type.
/// What:
///     `PathBuf` owns one filesystem path;
///     its sibling `Path` only borrows one.
/// Why:
///     the fixture builds its folders and program paths by joining.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { join } from 'node:path';
/// ```
use std::path::PathBuf;
/// Import the child process builder and the captured outcome type.
/// What:
///     `Command` describes a program to start and `Output` holds its status and streams;
///     their sibling `Child` is an already-started process.
/// Why:
///     the tests start Git and the try program once each and read what they printed.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { spawnSync } from 'node:child_process';
/// ```
use std::process::{
    Command,
    Output,
};
/// Import the span type for the command deadline.
/// What:
///     `Duration` holds a span of time;
///     its sibling `Instant` holds a clock reading.
/// Why:
///     the shared bounded runner takes a ceiling span.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const timeout = 60_000;
/// ```
use std::time::Duration;

/// The bound one fixture program may take.
const COMMAND_BOUND_SECONDS: u64 = 60;
/// The committed Clippy argument that tells the commit's BUILD file from a dirty one.
const COMMITTED_CLIPPY_ARGUMENT: &str = "--from-commit";
/// The dirty Clippy argument a dirty worktree's BUILD file holds instead.
const DIRTY_CLIPPY_ARGUMENT: &str = "--from-dirty-worktree";
/// The many changed files the growth check compares with one.
const MANY_CHANGED_FILES: usize = 32;

/// The program under test.
fn try_binary() -> &'static str {
    return env!("CARGO_BIN_EXE_run_remote_try");
}

/// The folder under this crate's ignored target folder that holds each test's scratch.
fn scratch_base() -> PathBuf {
    let base: PathBuf = PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .join("target")
        .join("rented-try-named-commit-tests");
    fs::create_dir_all(base.as_path()).expect("scratch base is made");
    return base;
}

/// Run one Git command and answer its captured output.
fn git_output(arguments: &[&str]) -> Output {
    let output: Output = Command::new("git")
        .args(arguments)
        .env_remove("DBUS_SESSION_BUS_ADDRESS")
        .output()
        .expect("git starts");
    assert!(
        output.status.success(),
        "git {:?} failed: {}",
        arguments,
        String::from_utf8_lossy(output.stderr.as_slice())
    );
    return output;
}

/// Run one Git command in the fixture repository and answer its trimmed standard output.
fn git_text(arguments: &[&str]) -> String {
    return String::from_utf8_lossy(git_output(arguments).stdout.as_slice())
        .trim()
        .to_owned();
}

/// One fixture repository,
/// its bare origin and the stand-in `mvm`.
struct TryFixture {
    /// The temporary folder that removes itself after the test.
    scratch: tempfile::TempDir,
    /// The worktree the try is asked about.
    worktree: PathBuf,
    /// The folder holding the stand-in `mvm`.
    bin: PathBuf,
    /// The file where the stand-in `mvm` writes its arguments.
    mvm_arguments: PathBuf,
    /// The folder the try writes its log into.
    log_dir: PathBuf,
    /// The disposable home the child program reads.
    home: PathBuf,
    /// The full hash of the commit the try should test.
    commit: String,
}

impl TryFixture {
    /// Build a repository whose feature commit changes one package and is pushed to origin.
    fn new(name: &str) -> Self {
        return Self::with_changed_files(name, 1);
    }

    /// Build a repository whose feature commit changes the named number of files in one package.
    fn with_changed_files(
        name: &str,
        changed_files: usize,
    ) -> Self {
        let scratch: tempfile::TempDir = tempfile::Builder::new()
            .prefix(name)
            .tempdir_in(scratch_base().as_path())
            .expect("fixture scratch folder");
        let worktree: PathBuf = scratch.path().join("worktree");
        let origin: PathBuf = scratch.path().join("origin.git");
        let bin: PathBuf = scratch.path().join("bin");
        let log_dir: PathBuf = scratch.path().join("logs");
        let home: PathBuf = scratch.path().join("home");
        let temporary: PathBuf = scratch.path().join("tmp");
        for directory in [&bin, &log_dir, &home, &temporary] {
            fs::create_dir_all(directory.as_path()).expect("fixture folder is made");
        }
        let origin_text: String = origin.to_string_lossy().into_owned();
        let worktree_text: String = worktree.to_string_lossy().into_owned();
        git_output(&["init", "--bare", origin_text.as_str()]);
        git_output(&["init", worktree_text.as_str()]);
        git_output(&[
            "-C",
            worktree_text.as_str(),
            "symbolic-ref",
            "HEAD",
            "refs/heads/main",
        ]);
        let package: PathBuf = worktree.join("package").join("demo");
        fs::create_dir_all(package.join("src").as_path()).expect("package folders are made");
        fs::write(worktree.join("README.md"), "base\n").expect("README is written");
        fs::write(package.join("Cargo.toml"), "[package]\nname = \"demo\"\n")
            .expect("manifest is written");
        fs::write(
            package.join("BUILD"),
            format!(
                "adhoc_tool(\n    name=\"lint.clippy\",\n    runnable=\"//:cargo\",\n    args=[\"clippy\", \"--all-targets\", \"{COMMITTED_CLIPPY_ARGUMENT}\", \"--\", \"-D\", \"warnings\"],\n)\n"
            ),
        )
        .expect("BUILD is written");
        fs::write(
            package.join("src").join("lib.rs"),
            "pub fn value() -> u8 { 1 }\n",
        )
        .expect("source is written");
        git_output(&[
            "-C",
            worktree_text.as_str(),
            "add",
            "README.md",
            "package/demo/Cargo.toml",
            "package/demo/BUILD",
            "package/demo/src/lib.rs",
        ]);
        git_output(&[
            "-C",
            worktree_text.as_str(),
            "-c",
            "user.name=Try Test",
            "-c",
            "user.email=try@example.invalid",
            "commit",
            "--message",
            "base",
        ]);
        git_output(&[
            "-C",
            worktree_text.as_str(),
            "remote",
            "add",
            "origin",
            origin_text.as_str(),
        ]);
        git_output(&["-C", worktree_text.as_str(), "push", "origin", "main"]);
        git_output(&["-C", worktree_text.as_str(), "fetch", "origin"]);
        fs::write(
            package.join("src").join("lib.rs"),
            "pub fn value() -> u8 { 2 }\n",
        )
        .expect("changed source is written");
        for index in 1..changed_files {
            fs::write(
                package.join("src").join(format!("extra_{index:03}.rs")),
                format!("pub fn extra_{index}() -> u8 {{ {index} }}\n"),
            )
            .expect("extra changed source is written");
        }
        git_output(&["-C", worktree_text.as_str(), "add", "package/demo/src"]);
        git_output(&[
            "-C",
            worktree_text.as_str(),
            "-c",
            "user.name=Try Test",
            "-c",
            "user.email=try@example.invalid",
            "commit",
            "--message",
            "change",
        ]);
        git_output(&[
            "-C",
            worktree_text.as_str(),
            "push",
            "origin",
            "HEAD:refs/heads/feature",
        ]);
        let commit: String = git_text(&["-C", worktree_text.as_str(), "rev-parse", "HEAD"]);
        let mvm_arguments: PathBuf = scratch.path().join("mvm-arguments.txt");
        let stand_in: PathBuf = bin.join("mvm");
        fs::write(
            stand_in.as_path(),
            "#!/bin/sh\nprintf '%s\\n' \"$@\" > \"$FAKE_MVM_ARGS\"\nif [ -n \"${TRY_PROGRAM_LOG:-}\" ]; then printf 'mvm\\n' >> \"$TRY_PROGRAM_LOG\"; fi\nprintf 'END 0\\n'\n",
        )
        .expect("stand-in mvm is written");
        let mut permissions = fs::metadata(stand_in.as_path())
            .expect("stand-in metadata")
            .permissions();
        permissions.set_mode(0o755);
        fs::set_permissions(stand_in.as_path(), permissions).expect("stand-in is executable");
        return Self {
            scratch,
            worktree,
            bin,
            mvm_arguments,
            log_dir,
            home,
            commit,
        };
    }

    /// Run the try program with these arguments and the stand-in `mvm` first on its path.
    fn try_command(
        &self,
        arguments: &[&str],
    ) -> Output {
        let temporary: PathBuf = self.scratch.path().join("tmp");
        fs::create_dir_all(temporary.as_path()).expect("fixture tmp folder");
        let path_text: String = format!("{}:/usr/bin:/bin", self.bin.to_string_lossy());
        let mut command = Command::new(try_binary());
        command
            .args(arguments)
            .current_dir(self.scratch.path())
            .env("PATH", path_text)
            .env("HOME", self.home.as_path())
            .env("TMPDIR", temporary.as_path())
            .env("FAKE_MVM_ARGS", self.mvm_arguments.as_path())
            .env("TRY_PROGRAM_LOG", self.scratch.path().join("programs.txt"))
            .env_remove("DBUS_SESSION_BUS_ADDRESS");
        return output_of_within_bound(&mut command, Duration::from_secs(COMMAND_BOUND_SECONDS))
            .expect("the try program ends within its bound");
    }

    /// The arguments the stand-in `mvm` was handed,
    /// when it ran.
    fn mvm_arguments_text(&self) -> String {
        return fs::read_to_string(self.mvm_arguments.as_path()).unwrap_or_default();
    }

    /// The first line of the try's one log file.
    fn first_log_line(&self) -> String {
        let entry = fs::read_dir(self.log_dir.as_path())
            .expect("log folder reads")
            .next()
            .expect("a log file stands")
            .expect("log entry reads");
        let text: String = fs::read_to_string(entry.path()).expect("log reads");
        return text.lines().next().unwrap_or_default().to_owned();
    }

    /// Make the worktree dirty by editing a tracked file.
    fn dirty(&self) {
        fs::write(self.worktree.join("README.md"), "dirty\n").expect("dirty file is written");
    }

    /// Run a compile try and count the programs it started.
    fn programs_started_by_compile_try(&self) -> usize {
        let stand_in: PathBuf = self.bin.join("git");
        fs::write(
            stand_in.as_path(),
            "#!/bin/sh\nprintf 'git\\n' >> \"$TRY_PROGRAM_LOG\"\nPATH=\"${PATH#*:}\"\nexport PATH\nexec git \"$@\"\n",
        )
        .expect("stand-in git is written");
        let mut permissions = fs::metadata(stand_in.as_path())
            .expect("stand-in metadata")
            .permissions();
        permissions.set_mode(0o755);
        fs::set_permissions(stand_in.as_path(), permissions).expect("stand-in is executable");
        let worktree: String = self.worktree.to_string_lossy().into_owned();
        let log_dir: String = self.log_dir.to_string_lossy().into_owned();
        let output: Output = self.try_command(&[
            "--worktree",
            worktree.as_str(),
            "--name",
            "try-programs",
            "--log-dir",
            log_dir.as_str(),
            "compile",
        ]);
        let stdout: String = String::from_utf8_lossy(output.stdout.as_slice()).into_owned();
        let stderr: String = String::from_utf8_lossy(output.stderr.as_slice()).into_owned();
        assert!(
            stdout.contains("provider: beam"),
            "stdout: {stdout}\nstderr: {stderr}"
        );
        let text: String = fs::read_to_string(self.scratch.path().join("programs.txt"))
            .expect("the program log reads");
        let lines: Vec<&str> = text.lines().collect();
        assert!(lines.contains(&"mvm"), "{text}");
        return lines.len();
    }
}

/// What:
///  With `--commit` a dirty worktree is accepted,
///  the full hash goes to `mvm`,
///  and the log's first line names the tested commit.
/// Why:
///  this is the whole result:
///  the worktree may hold unfinished files while a pushed commit is tried.
#[test]
fn a_commit_try_accepts_a_dirty_worktree_and_hands_the_full_hash_to_mvm() {
    let fixture: TryFixture = TryFixture::new("dirty-with-commit");
    fixture.dirty();
    let worktree: String = fixture.worktree.to_string_lossy().into_owned();
    let log_dir: String = fixture.log_dir.to_string_lossy().into_owned();
    let output: Output = fixture.try_command(&[
        "--worktree",
        worktree.as_str(),
        "--commit",
        "HEAD",
        "--name",
        "try-commit",
        "--log-dir",
        log_dir.as_str(),
        "compile",
    ]);
    let stderr: String = String::from_utf8_lossy(output.stderr.as_slice()).into_owned();
    assert!(!stderr.contains("unfinished files"), "{stderr}");
    let arguments: String = fixture.mvm_arguments_text();
    assert!(arguments.contains("run-commit"), "{arguments}");
    assert!(arguments.contains("--commit"), "{arguments}");
    assert!(arguments.contains(fixture.commit.as_str()), "{arguments}");
    assert_eq!(
        fixture.first_log_line().as_str(),
        format!("COMMIT {}", fixture.commit).as_str()
    );
}

/// What:
///  Without `--commit` a dirty worktree is refused and no provider is asked.
/// Why:
///  the option must be what allows a dirty worktree,
///  not a change to the default.
#[test]
fn a_try_without_commit_refuses_a_dirty_worktree() {
    let fixture: TryFixture = TryFixture::new("dirty-without-commit");
    fixture.dirty();
    let worktree: String = fixture.worktree.to_string_lossy().into_owned();
    let log_dir: String = fixture.log_dir.to_string_lossy().into_owned();
    let output: Output = fixture.try_command(&[
        "--worktree",
        worktree.as_str(),
        "--name",
        "try-commit",
        "--log-dir",
        log_dir.as_str(),
        "compile",
    ]);
    let stderr: String = String::from_utf8_lossy(output.stderr.as_slice()).into_owned();
    assert!(stderr.contains("unfinished files"), "{stderr}");
    assert!(!fixture.mvm_arguments.exists());
}

/// What:
///  Without `--commit` a clean worktree hands no commit option to `mvm`.
/// Why:
///  everything without the option stays as it was.
#[test]
fn a_try_without_commit_hands_no_commit_option_to_mvm() {
    let fixture: TryFixture = TryFixture::new("clean-without-commit");
    let worktree: String = fixture.worktree.to_string_lossy().into_owned();
    let log_dir: String = fixture.log_dir.to_string_lossy().into_owned();
    let output: Output = fixture.try_command(&[
        "--worktree",
        worktree.as_str(),
        "--name",
        "try-commit",
        "--log-dir",
        log_dir.as_str(),
        "compile",
    ]);
    let stderr: String = String::from_utf8_lossy(output.stderr.as_slice()).into_owned();
    let arguments: String = fixture.mvm_arguments_text();
    assert!(arguments.contains("run-commit"), "{stderr}: {arguments}");
    assert!(!arguments.contains("--commit"), "{arguments}");
}

/// What:
///  With `--commit` the changed packages and their BUILD rules come from that commit,
///  not from the dirty worktree.
/// Why:
///  a deleted manifest or edited BUILD file in the worktree must not change what is tested.
#[test]
fn a_commit_try_reads_changed_packages_and_their_build_rules_from_that_commit() {
    let fixture: TryFixture = TryFixture::new("reads-from-commit");
    let package: PathBuf = fixture.worktree.join("package").join("demo");
    fs::remove_file(package.join("Cargo.toml")).expect("dirty manifest is removed");
    fs::write(
        package.join("BUILD"),
        format!(
            "adhoc_tool(\n    name=\"lint.clippy\",\n    runnable=\"//:cargo\",\n    args=[\"clippy\", \"{DIRTY_CLIPPY_ARGUMENT}\"],\n)\n"
        ),
    )
    .expect("dirty BUILD is written");
    let worktree: String = fixture.worktree.to_string_lossy().into_owned();
    let log_dir: String = fixture.log_dir.to_string_lossy().into_owned();
    let output: Output = fixture.try_command(&[
        "--worktree",
        worktree.as_str(),
        "--commit",
        "HEAD",
        "--name",
        "try-commit",
        "--log-dir",
        log_dir.as_str(),
        "compile",
    ]);
    let stderr: String = String::from_utf8_lossy(output.stderr.as_slice()).into_owned();
    let arguments: String = fixture.mvm_arguments_text();
    assert!(arguments.contains("run-commit"), "{stderr}: {arguments}");
    assert!(arguments.contains(COMMITTED_CLIPPY_ARGUMENT), "{arguments}");
    assert!(!arguments.contains(DIRTY_CLIPPY_ARGUMENT), "{arguments}");
    assert!(arguments.contains("CLIPPY $s package/demo"), "{arguments}");
}

/// What:
///  A compile try of a branch with many changed files starts the same number of programs as one with few.
/// Why:
///  the packages of changed files must come from one Git question,
///  not one program per changed file.
#[test]
fn a_compile_try_starts_the_same_number_of_programs_for_few_and_for_many_changed_files() {
    let few: TryFixture = TryFixture::with_changed_files("few-changed-files", 1);
    let many: TryFixture = TryFixture::with_changed_files("many-changed-files", MANY_CHANGED_FILES);
    let few_programs: usize = few.programs_started_by_compile_try();
    let many_programs: usize = many.programs_started_by_compile_try();
    assert_eq!(
        few_programs, many_programs,
        "few changed files started {few_programs} programs and many started {many_programs}"
    );
}
