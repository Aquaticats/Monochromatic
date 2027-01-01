//! What:
//! The build folder cargo-shadow fills from the main checkout at a package's first build,
//! with the real Cargo and with a stand-in Cargo,
//! the file another process wrote through a memory map,
//! the waiting of a second copy,
//! a filling a killed command left half done,
//! and the lines a missing source or a failed copy prints.
//! Why:
//! The copy is what lets a new worktree reuse a dependency's build,
//! and nothing about it may stop Cargo.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! test('a dependency built in the main checkout is not compiled again in the worktree', () => {});
//! ```

#![cfg(target_os = "linux")]

use cargo_shadow::lean_keyed_folder::keyed_build_dir;
use monochromatic_cargo_build_folder_copy::copying_a_build_folder::the_names_a_filling_works_in::{
    MARKER_TEXT,
    marker_of,
    staging_of,
    target_of,
};
use monochromatic_empty_home as _;
use std::fs;
use std::io::{
    BufRead,
    BufReader,
};
use std::os::unix::fs::{
    OpenOptionsExt,
    PermissionsExt,
    symlink,
};
use std::os::unix::io::AsRawFd;
use std::path::{
    Path,
    PathBuf,
};
use std::process::{
    Child,
    Command,
    Output,
    Stdio,
};
use std::sync::mpsc;
use std::time::Duration;

mod paths_of_a_replayed_build;

use paths_of_a_replayed_build::{
    built_executable,
    scratch_root,
};

/// The toolchain name the shadow uses for its keyed folder.
const TOOLCHAIN: &str = "fixture-toolchain";

/// The claim file the shadow holds beside a build folder while it copies.
const CLAIM_SUFFIX: &str = ".cargo-shadow-copy-claim";

/// A world with a main checkout,
/// a linked worktree and a stand-in Cargo.
struct FakeWorld {
    /// Keeps the scratch directory alive.
    _guard: tempfile::TempDir,
    /// The folder all fixture paths lie in,
    /// canonical.
    root: PathBuf,
    /// The main checkout.
    main: PathBuf,
    /// The linked worktree.
    worktree: PathBuf,
    /// The base of the toolchain-keyed build folders.
    base: PathBuf,
    /// The Cargo home holding the build-dir configuration.
    cargo_home: PathBuf,
    /// The folder the shadow keeps records in.
    state_home: PathBuf,
    /// The folder whose `cargo` is the shadow.
    shadow_directory: PathBuf,
    /// The folder whose `cargo` is the stand-in.
    fake_directory: PathBuf,
    /// The log the stand-in appends every call to.
    log: PathBuf,
}

/// What the shadow is started with in both worlds.
fn path_with(world: &FakeWorld) -> String {
    return format!(
        "{}:{}:/usr/bin",
        world.shadow_directory.display(),
        world.fake_directory.display()
    );
}

/// Make the fixture directories,
/// mirrors and Cargo configuration of one world.
fn fixture_folders(
    root: &Path
) -> (
    PathBuf,
    PathBuf,
    PathBuf,
    PathBuf,
    PathBuf,
    PathBuf,
    PathBuf,
) {
    let main: PathBuf = root.join("main");
    let worktree: PathBuf = root.join("worktree");
    let base: PathBuf = root.join("build");
    let cargo_home: PathBuf = root.join("cargo-home");
    let state_home: PathBuf = root.join("state");
    let shadow_directory: PathBuf = root.join("shadow");
    let fake_directory: PathBuf = root.join("fake");
    for folder in [
        &main.join("src"),
        &main.join(".cargo"),
        &worktree.join("src"),
        &worktree.join(".cargo"),
        &cargo_home,
        &state_home,
        &shadow_directory,
        &fake_directory,
    ] {
        fs::create_dir_all(folder).expect("fixture folder");
    }
    let setting: String = format!(
        "[build]\nbuild-dir = \"{}/{{workspace-path-hash}}\"\n",
        base.display()
    );
    for folder in [&cargo_home, &main.join(".cargo"), &worktree.join(".cargo")] {
        fs::write(folder.join("config.toml"), &setting).expect("configuration");
    }
    return (
        main,
        worktree,
        base,
        cargo_home,
        state_home,
        shadow_directory,
        fake_directory,
    );
}

/// Write the two manifests and library sources of the fixture workspace.
fn write_workspace(workspace: &Path) {
    fs::write(
        workspace.join("Cargo.toml"),
        "[package]\nname = \"app\"\nversion = \"0.1.0\"\nedition = \"2024\"\n[workspace]\n",
    )
    .expect("manifest");
    fs::write(
        workspace.join("src/lib.rs"),
        "pub fn answer() -> u32 { 42 }\n",
    )
    .expect("source");
}

/// Make a fake Cargo that answers metadata and records every call.
fn write_fake_cargo(fake_directory: &Path) {
    let fake: PathBuf = fake_directory.join("cargo");
    fs::write(
        &fake,
        "#!/bin/sh\n\
printf '%s\\n' \"$*\" >> \"$FAKE_CARGO_LOG\"\n\
if [ \"$1\" = metadata ]; then\n\
  printf '{\"packages\":[{\"name\":\"app\",\"source\":null}]}'\n\
  exit 0\n\
fi\n\
if [ \"$1\" = clean ] && [ -n \"$FAKE_CARGO_FAIL_CLEAN\" ]; then exit 1; fi\n\
printf 'fake-cargo-ran %s\\n' \"$*\"\n\
exit \"${FAKE_CARGO_EXIT:-0}\"\n",
    )
    .expect("fake cargo");
    fs::set_permissions(&fake, fs::Permissions::from_mode(0o755)).expect("executable fake cargo");
}

/// A world with a manual linked worktree and a stand-in Cargo.
fn fake_world() -> FakeWorld {
    let guard: tempfile::TempDir = tempfile::tempdir_in(scratch_root()).expect("scratch");
    let root: PathBuf = fs::canonicalize(guard.path()).expect("canonical scratch");
    let (main, worktree, base, cargo_home, state_home, shadow_directory, fake_directory) =
        fixture_folders(&root);
    write_workspace(&main);
    write_workspace(&worktree);
    let own_git: PathBuf = main.join(".git/worktrees/linked");
    fs::create_dir_all(&own_git).expect("worktree git dir");
    fs::write(own_git.join("commondir"), "../..\n").expect("commondir");
    fs::write(
        worktree.join(".git"),
        format!("gitdir: {}\n", own_git.display()),
    )
    .expect("worktree git file");
    write_fake_cargo(&fake_directory);
    symlink(built_executable(), shadow_directory.join("cargo")).expect("shadow as cargo");
    let log: PathBuf = root.join("fake-cargo.log");
    return FakeWorld {
        _guard: guard,
        root,
        main,
        worktree,
        base,
        cargo_home,
        state_home,
        shadow_directory,
        fake_directory,
        log,
    };
}

/// Start the shadow in `cwd` with the world's isolated environment.
fn shadow_command(
    world: &FakeWorld,
    cwd: &Path,
    arguments: &[&str],
) -> Command {
    let mut command: Command = Command::new(world.shadow_directory.join("cargo"));
    command
        .args(arguments)
        .current_dir(cwd)
        .env_clear()
        .env("PATH", path_with(world))
        .env("HOME", &world.root)
        .env("CARGO_HOME", &world.cargo_home)
        .env("XDG_STATE_HOME", &world.state_home)
        .env("RUSTUP_TOOLCHAIN", TOOLCHAIN)
        .env("FAKE_CARGO_LOG", &world.log);
    return command;
}

/// Run the shadow to its end and return its output.
fn run_shadow(
    world: &FakeWorld,
    cwd: &Path,
    arguments: &[&str],
) -> Output {
    return shadow_command(world, cwd, arguments)
        .output()
        .expect("start the shadow");
}

/// The toolchain-keyed folder of one workspace in the world's base.
fn keyed_folder(
    world: &FakeWorld,
    workspace: &Path,
) -> PathBuf {
    let canonical: PathBuf = fs::canonicalize(workspace).expect("canonical workspace");
    return keyed_build_dir(&world.base, TOOLCHAIN, &canonical);
}

/// Write one file,
/// making its folder first.
fn put(
    path: &Path,
    bytes: &[u8],
) {
    if let Some(parent) = path.parent() {
        fs::create_dir_all(parent).expect("file parent");
    }
    fs::write(path, bytes).expect("file");
}

/// Git run in one fixture folder.
fn git(
    cwd: &Path,
    arguments: &[&str],
) {
    let status = Command::new("git")
        .args(arguments)
        .current_dir(cwd)
        .env("GIT_CONFIG_GLOBAL", "/dev/null")
        .env("GIT_CONFIG_SYSTEM", "/dev/null")
        .status()
        .expect("start git");
    assert!(status.success(), "git {arguments:?}");
}

/// The main checkout with a real Cargo workspace and a path dependency beside both checkouts.
struct RealWorld {
    /// Keeps the scratch directory alive.
    _guard: tempfile::TempDir,
    /// The folder all fixture paths lie in,
    /// canonical.
    root: PathBuf,
    /// The main checkout.
    main: PathBuf,
    /// The linked worktree.
    worktree: PathBuf,
    /// The base of the toolchain-keyed build folders.
    base: PathBuf,
    /// The Cargo home holding the build-dir configuration.
    cargo_home: PathBuf,
    /// The folder the shadow keeps records in.
    state_home: PathBuf,
    /// The folder whose `cargo` is the shadow.
    shadow_directory: PathBuf,
    /// The toolchain folder holding the real Cargo.
    toolchain_directory: PathBuf,
}

/// A world whose main checkout is a real Git repository.
fn real_world() -> RealWorld {
    let guard: tempfile::TempDir = tempfile::tempdir_in(scratch_root()).expect("scratch");
    let root: PathBuf = fs::canonicalize(guard.path()).expect("canonical scratch");
    let main: PathBuf = root.join("main");
    let worktree: PathBuf = root.join("worktree");
    let vendor: PathBuf = root.join("vendor");
    let vendored: PathBuf = vendor.join("shared-dep-0.1.0");
    let base: PathBuf = root.join("build");
    let cargo_home: PathBuf = root.join("cargo-home");
    let state_home: PathBuf = root.join("state");
    let shadow_directory: PathBuf = root.join("shadow");
    for folder in [
        &main.join("src"),
        &main.join(".cargo"),
        &vendored.join("src"),
        &cargo_home,
        &state_home,
        &shadow_directory,
    ] {
        fs::create_dir_all(folder).expect("fixture folder");
    }
    fs::write(vendored.join(".cargo-checksum.json"), "{\"files\":{}}\n")
        .expect("vendored checksums");
    fs::write(
        vendored.join("Cargo.toml"),
        "[package]\nname = \"shared-dep\"\nversion = \"0.1.0\"\nedition = \"2024\"\n",
    )
    .expect("dependency manifest");
    fs::write(
        vendored.join("src/lib.rs"),
        "pub fn shared() -> u32 { 7 }\n",
    )
    .expect("dependency source");
    let setting: String = format!(
        "[build]\nbuild-dir = \"{}/{{workspace-path-hash}}\"\n[source.crates-io]\nreplace-with = \"vendored\"\n[source.vendored]\ndirectory = \"{}\"\n",
        base.display(),
        vendor.display()
    );
    for folder in [&cargo_home, &main.join(".cargo")] {
        fs::write(folder.join("config.toml"), &setting).expect("configuration");
    }
    fs::write(
        main.join("Cargo.toml"),
        "[package]\nname = \"app\"\nversion = \"0.1.0\"\nedition = \"2024\"\n[workspace]\n\n[dependencies]\nshared-dep = \"0.1.0\"\n",
    )
    .expect("app manifest");
    fs::write(
        main.join("src/lib.rs"),
        "pub fn answer() -> u32 { shared_dep::shared() }\n",
    )
    .expect("app source");
    let toolchain_directory: PathBuf = Path::new(env!("CARGO"))
        .parent()
        .expect("toolchain folder")
        .to_path_buf();
    symlink(built_executable(), shadow_directory.join("cargo")).expect("shadow as cargo");
    git(&main, &["init", "-q"]);
    git(&main, &["config", "user.name", "Fixture"]);
    git(&main, &["config", "user.email", "fixture@example.invalid"]);
    git(&main, &["config", "commit.gpgsign", "false"]);
    git(&main, &["add", "."]);
    git(&main, &["commit", "-q", "-m", "fixture"]);
    return RealWorld {
        _guard: guard,
        root,
        main,
        worktree,
        base,
        cargo_home,
        state_home,
        shadow_directory,
        toolchain_directory,
    };
}

/// Start the real-Cargo world's shadow in `cwd`.
fn real_shadow_command(
    world: &RealWorld,
    cwd: &Path,
    arguments: &[&str],
) -> Command {
    let path: String = format!(
        "{}:{}:/usr/bin",
        world.shadow_directory.display(),
        world.toolchain_directory.display()
    );
    let mut command: Command = Command::new(world.shadow_directory.join("cargo"));
    command
        .args(arguments)
        .current_dir(cwd)
        .env_clear()
        .env("PATH", path)
        .env("HOME", &world.root)
        .env("CARGO_HOME", &world.cargo_home)
        .env("XDG_STATE_HOME", &world.state_home)
        .env("RUSTUP_TOOLCHAIN", TOOLCHAIN);
    return command;
}

#[test]
fn a_dependency_built_in_the_main_checkout_is_not_compiled_again_in_the_worktree() {
    let world: RealWorld = real_world();
    let source: PathBuf = keyed_build_dir(
        &world.base,
        TOOLCHAIN,
        &fs::canonicalize(&world.main).expect("canonical main"),
    );
    let main_output: Output = real_shadow_command(&world, &world.main, &["build", "--offline"])
        .output()
        .expect("start the shadow in the main checkout");
    let main_stderr: String = String::from_utf8_lossy(&main_output.stderr).to_string();
    assert!(
        main_output.status.success(),
        "the main build failed: {main_stderr}"
    );
    assert!(
        main_stderr.contains("Compiling shared-dep"),
        "the main build did not compile the dependency first: {main_stderr}"
    );
    assert!(
        source.is_dir(),
        "the main build folder {}",
        source.display()
    );
    git(&world.main, &["add", "Cargo.lock"]);
    git(&world.main, &["commit", "-q", "-m", "lock"]);
    git(
        &world.main,
        &[
            "worktree",
            "add",
            "--quiet",
            "--detach",
            world.worktree.to_str().expect("worktree path"),
            "HEAD",
        ],
    );
    let worktree_output: Output =
        real_shadow_command(&world, &world.worktree, &["build", "--offline"])
            .output()
            .expect("start the shadow in the worktree");
    let worktree_stderr: String = String::from_utf8_lossy(&worktree_output.stderr).to_string();
    let worktree_stdout: String = String::from_utf8_lossy(&worktree_output.stdout).to_string();
    assert!(
        worktree_output.status.success(),
        "the worktree build failed: {worktree_stderr}"
    );
    assert!(
        !worktree_stderr.contains("Compiling shared-dep"),
        "the worktree compiled the dependency again: {worktree_stderr}"
    );
    assert!(
        worktree_stderr.contains("Compiling app") || worktree_stdout.contains("Compiling app"),
        "the worktree did not build its own package: {worktree_stderr}"
    );
}

#[test]
fn a_file_written_through_a_shared_memory_map_arrives_whole_in_the_copy() {
    let world: FakeWorld = fake_world();
    let source: PathBuf = keyed_folder(&world, &world.main);
    let destination: PathBuf = keyed_folder(&world, &world.worktree);
    let file: PathBuf = source.join("debug/deps/mapped.bin");
    fs::create_dir_all(file.parent().expect("parent")).expect("source folders");
    let bytes: Vec<u8> = (0..65_536)
        .map(|index| return (index % 251) as u8 ^ 0x5a)
        .collect();
    let mapped: fs::File = fs::OpenOptions::new()
        .create(true)
        .truncate(true)
        .write(true)
        .read(true)
        .open(&file)
        .expect("mapped file");
    mapped.set_len(bytes.len() as u64).expect("length");
    let address: *mut libc::c_void = unsafe {
        libc::mmap(
            std::ptr::null_mut(),
            bytes.len(),
            libc::PROT_READ | libc::PROT_WRITE,
            libc::MAP_SHARED,
            mapped.as_raw_fd(),
            0,
        )
    };
    assert_ne!(address, libc::MAP_FAILED, "mmap");
    unsafe { std::ptr::copy_nonoverlapping(bytes.as_ptr(), address.cast::<u8>(), bytes.len()) };
    assert_eq!(unsafe { libc::munmap(address, bytes.len()) }, 0, "munmap");
    drop(mapped);
    let output: Output = run_shadow(&world, &world.worktree, &["build"]);
    let stderr: String = String::from_utf8_lossy(&output.stderr).to_string();
    assert!(output.status.success(), "the shadow failed: {stderr}");
    let copied: Vec<u8> =
        fs::read(destination.join("debug/deps/mapped.bin")).expect("the copied file");
    assert_eq!(copied, bytes);
    let claim: PathBuf = PathBuf::from(format!("{}{CLAIM_SUFFIX}", destination.display()));
    assert!(!claim.exists(), "the claim file stayed after a copy");
}

#[test]
fn a_missing_source_folder_says_so_and_cargo_runs() {
    let world: FakeWorld = fake_world();
    let output: Output = run_shadow(&world, &world.worktree, &["build"]);
    let stderr: String = String::from_utf8_lossy(&output.stderr).to_string();
    assert!(output.status.success(), "the shadow failed: {stderr}");
    assert!(
        stderr
            .lines()
            .any(|line| return line.contains("not copying a build folder")),
        "the shadow did not say that it had no source folder: {stderr}"
    );
    assert!(
        String::from_utf8_lossy(&output.stdout).contains("fake-cargo-ran build"),
        "Cargo did not run: {stderr}"
    );
}

#[test]
fn a_failed_copy_says_so_and_cargo_runs() {
    let world: FakeWorld = fake_world();
    let source: PathBuf = keyed_folder(&world, &world.main);
    put(&source.join("debug/deps/libdep.rlib"), b"dependency");
    let destination: PathBuf = keyed_folder(&world, &world.worktree);
    let claim: PathBuf = PathBuf::from(format!("{}{CLAIM_SUFFIX}", destination.display()));
    fs::create_dir_all(claim.parent().expect("claim parent")).expect("shard folder");
    fs::create_dir(&claim).expect("block the claim name");
    let output: Output = run_shadow(&world, &world.worktree, &["build"]);
    let stderr: String = String::from_utf8_lossy(&output.stderr).to_string();
    assert!(output.status.success(), "the shadow failed: {stderr}");
    assert!(
        stderr
            .lines()
            .any(|line| return line.contains("could not copy the build folder")),
        "the shadow did not say that the copy failed: {stderr}"
    );
    assert_eq!(
        stderr
            .lines()
            .filter(|line| return line.contains("build folder"))
            .count(),
        1,
        "more than one line about the copy: {stderr}"
    );
    assert!(
        String::from_utf8_lossy(&output.stdout).contains("fake-cargo-ran build"),
        "Cargo did not run: {stderr}"
    );
}

#[test]
fn a_failed_copy_removes_its_claim_file() {
    let world: FakeWorld = fake_world();
    let source: PathBuf = keyed_folder(&world, &world.main);
    put(&source.join("debug/deps/libdep.rlib"), b"dependency");
    let destination: PathBuf = keyed_folder(&world, &world.worktree);
    let claim: PathBuf = PathBuf::from(format!("{}{CLAIM_SUFFIX}", destination.display()));
    let output: Output = shadow_command(&world, &world.worktree, &["build"])
        .env("FAKE_CARGO_FAIL_CLEAN", "1")
        .output()
        .expect("start the shadow");
    let stderr: String = String::from_utf8_lossy(&output.stderr).to_string();
    assert!(output.status.success(), "the shadow failed: {stderr}");
    assert!(
        stderr
            .lines()
            .any(|line| return line.contains("could not copy the build folder")),
        "the shadow did not say that the copy failed: {stderr}"
    );
    assert!(!claim.exists(), "the claim file stayed after a failed copy");
}

#[test]
fn a_second_copy_waits_for_the_claim_and_says_so_in_one_line() {
    let world: FakeWorld = fake_world();
    let source: PathBuf = keyed_folder(&world, &world.main);
    put(&source.join("debug/deps/libdep.rlib"), b"dependency");
    let destination: PathBuf = keyed_folder(&world, &world.worktree);
    let claim: PathBuf = PathBuf::from(format!("{}{CLAIM_SUFFIX}", destination.display()));
    fs::create_dir_all(claim.parent().expect("claim parent")).expect("shard folder");
    let held: fs::File = fs::OpenOptions::new()
        .create(true)
        .write(true)
        .custom_flags(libc::O_CLOEXEC)
        .mode(0o600)
        .open(&claim)
        .expect("claim file");
    assert_eq!(
        unsafe { libc::flock(held.as_raw_fd(), libc::LOCK_EX | libc::LOCK_NB) },
        0,
        "hold the claim"
    );
    let mut child: Child = shadow_command(&world, &world.worktree, &["build"])
        .stdout(Stdio::null())
        .stderr(Stdio::piped())
        .spawn()
        .expect("start shadow");
    let stderr: std::process::ChildStderr = child.stderr.take().expect("stderr");
    let (sender, receiver) = mpsc::channel::<String>();
    let reader = std::thread::spawn(move || {
        for line in BufReader::new(stderr).lines().map_while(Result::ok) {
            let _sent = sender.send(line);
        }
    });
    let first: Result<String, mpsc::RecvTimeoutError> =
        receiver.recv_timeout(Duration::from_secs(10));
    assert_eq!(unsafe { libc::flock(held.as_raw_fd(), libc::LOCK_UN) }, 0);
    drop(held);
    let status = child.wait().expect("wait for shadow");
    let _joined = reader.join();
    let line: String = match first {
        Ok(line) => line,
        Err(error) => panic!("the shadow did not print the waiting line: {error}"),
    };
    assert!(
        line.contains("waiting") && line.contains("copy"),
        "the shadow did not say it waits for another copy: {line}"
    );
    assert!(status.success(), "the shadow failed");
    assert!(
        destination.join("debug/deps/libdep.rlib").is_file(),
        "the copy did not publish after the claim was released"
    );
    assert!(
        !claim.exists(),
        "the claim file stayed after the copy finished"
    );
}

#[test]
fn a_filling_a_killed_command_left_half_done_does_not_count_as_a_build_folder() {
    let world: FakeWorld = fake_world();
    let source: PathBuf = keyed_folder(&world, &world.main);
    put(&source.join("debug/deps/libdep.rlib"), b"whole dependency");
    let destination: PathBuf = keyed_folder(&world, &world.worktree);
    let staging: PathBuf = staging_of(&destination);
    let target: PathBuf = target_of(&staging);
    let marker: PathBuf = marker_of(&staging);
    put(&staging.join("debug/deps/libdep.rlib"), b"half");
    fs::create_dir_all(&target).expect("target folder");
    put(&marker, MARKER_TEXT);
    let output: Output = run_shadow(&world, &world.worktree, &["build"]);
    let stderr: String = String::from_utf8_lossy(&output.stderr).to_string();
    assert!(output.status.success(), "the shadow failed: {stderr}");
    assert_eq!(
        fs::read(destination.join("debug/deps/libdep.rlib")).expect("published file"),
        b"whole dependency"
    );
    assert!(!staging.exists(), "the half-done staging copy stayed");
    assert!(!target.exists(), "the clean's target folder stayed");
    assert!(!marker.exists(), "the marker of the killed filling stayed");
}
