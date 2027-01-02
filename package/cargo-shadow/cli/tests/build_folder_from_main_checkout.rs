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

use cargo_shadow::lean_cargo_folder::{
    RECORDS_FOLDER,
    cargo_folder,
    cargo_folder_key,
};
use cargo_shadow::lean_keyed_folder::{
    LEDGER_FILE,
    keyed_build_dir,
};
use cargo_shadow::lean_removal::TRASH_DIRECTORY_NAME;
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
use std::os::unix::process::CommandExt;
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
use std::time::{
    Duration,
    Instant,
    UNIX_EPOCH,
};

mod paths_of_a_replayed_build;

use paths_of_a_replayed_build::{
    built_executable,
    scratch_root,
};

/// The toolchain name the shadow uses for its keyed folder.
const TOOLCHAIN: &str = "fixture-toolchain";

/// The claim file the shadow holds beside a build folder while it copies.
const CLAIM_SUFFIX: &str = ".cargo-shadow-copy-claim";

/// A file time older than every build unit the fixtures make.
const OLD_TIME_SECONDS: u64 = 946_684_800;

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
if [ \"$1\" = clean ] && [ -n \"$FAKE_CARGO_HOLD_CLEAN_UNTIL\" ]; then\n\
  : > \"$FAKE_CARGO_HOLD_CLEAN_STARTED\"\n\
  i=0\n\
  while [ ! -e \"$FAKE_CARGO_HOLD_CLEAN_UNTIL\" ] && [ \"$i\" -lt 200 ]; do sleep 0.05; i=$((i+1)); done\n\
fi\n\
if [ \"$1\" = clean ] && [ -n \"$FAKE_CARGO_CLEAN_MARK\" ]; then : > \"$FAKE_CARGO_CLEAN_MARK\"; fi\n\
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

/// The folder Cargo names for one workspace in a base.
fn cargo_named_folder(
    base: &Path,
    workspace: &Path,
) -> PathBuf {
    let canonical: PathBuf = fs::canonicalize(workspace).expect("canonical workspace");
    return cargo_folder(base, &canonical.join("Cargo.toml"));
}

/// The state record of one workspace's Cargo-named folder.
fn cargo_named_record(
    state_home: &Path,
    workspace: &Path,
) -> PathBuf {
    let canonical: PathBuf = fs::canonicalize(workspace).expect("canonical workspace");
    let manifest: PathBuf = canonical.join("Cargo.toml");
    let key: String = cargo_folder_key(&manifest);
    return state_home
        .join("cargo-shadow")
        .join(RECORDS_FOLDER)
        .join(key);
}

/// Start the stand-in-Cargo shadow in `cwd` with no toolchain named,
/// as a person does.
fn ordinary_fake_shadow_command(
    world: &FakeWorld,
    cwd: &Path,
    arguments: &[&str],
) -> Command {
    let mut command: Command = shadow_command(world, cwd, arguments);
    command.env_remove("RUSTUP_TOOLCHAIN");
    return command;
}

/// Run the stand-in-Cargo shadow with no toolchain named.
fn run_ordinary_shadow(
    world: &FakeWorld,
    cwd: &Path,
    arguments: &[&str],
) -> Output {
    return ordinary_fake_shadow_command(world, cwd, arguments)
        .output()
        .expect("start the shadow");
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
        .env(
            "GIT_CONFIG_GLOBAL",
            monochromatic_empty_home::FIXTURE_GLOBAL_CONFIG,
        )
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
    fs::write(
        main.join("src/main.rs"),
        "fn main() { println!(\"{}\", app::answer()); }\n",
    )
    .expect("app program");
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

/// Set one file's modification time to `seconds` from the epoch.
fn set_file_time(
    path: &Path,
    seconds: u64,
) {
    let file: fs::File = fs::File::open(path).expect("open to set its time");
    file.set_modified(UNIX_EPOCH + Duration::from_secs(seconds))
        .expect("set the file time");
}

/// Wait until `path` exists,
/// with a deadline.
fn wait_for_file(
    path: &Path,
    bound: Duration,
) {
    let started: Instant = Instant::now();
    while !path.exists() {
        assert!(
            started.elapsed() < bound,
            "{} did not appear within {bound:?}",
            path.display()
        );
        std::thread::sleep(Duration::from_millis(20));
    }
}

/// Build the main checkout and a worktree at its path,
/// then replace the worktree with new sources dated older than the build units its keyed folder holds.
fn reused_worktree_with_older_sources() -> RealWorld {
    let world: RealWorld = real_world();
    let main_output: Output = real_shadow_command(&world, &world.main, &["build", "--offline"])
        .output()
        .expect("start the shadow in the main checkout");
    assert!(
        main_output.status.success(),
        "the main build failed: {}",
        String::from_utf8_lossy(&main_output.stderr)
    );
    git(&world.main, &["add", "Cargo.lock"]);
    git(&world.main, &["commit", "-q", "-m", "lock"]);
    let worktree: String = world.worktree.to_str().expect("worktree path").to_string();
    git(
        &world.main,
        &["worktree", "add", "--quiet", "--detach", &worktree, "HEAD"],
    );
    let first: Output = real_shadow_command(&world, &world.worktree, &["build", "--offline"])
        .output()
        .expect("start the shadow in the worktree");
    assert!(
        first.status.success(),
        "the worktree's first build failed: {}",
        String::from_utf8_lossy(&first.stderr)
    );
    let canonical_worktree: PathBuf =
        fs::canonicalize(&world.worktree).expect("canonical worktree");
    let folder: PathBuf = keyed_build_dir(&world.base, TOOLCHAIN, &canonical_worktree);
    set_file_time(&folder.join(LEDGER_FILE), OLD_TIME_SECONDS);
    git(&world.main, &["worktree", "remove", "--force", &worktree]);
    git(
        &world.main,
        &["worktree", "add", "--quiet", "--detach", &worktree, "HEAD"],
    );
    fs::write(
        world.worktree.join("src/lib.rs"),
        "pub fn answer() -> u32 { shared_dep::shared() + 1 }\n",
    )
    .expect("new library source");
    fs::write(
        world.worktree.join("src/main.rs"),
        "fn main() { println!(\"{}\", app::answer()); }\n",
    )
    .expect("new program source");
    set_file_time(&world.worktree.join("src/lib.rs"), OLD_TIME_SECONDS);
    set_file_time(&world.worktree.join("src/main.rs"), OLD_TIME_SECONDS);
    return world;
}

/// Start the real-Cargo world's shadow in `cwd` with no toolchain named,
/// as a person does.
fn ordinary_real_shadow_command(
    world: &RealWorld,
    cwd: &Path,
    arguments: &[&str],
) -> Command {
    let mut command: Command = real_shadow_command(world, cwd, arguments);
    command.env_remove("RUSTUP_TOOLCHAIN");
    return command;
}

/// Build the main checkout and a worktree at its path without a toolchain named,
/// then replace the worktree with new sources dated older than the build units its Cargo-named folder holds.
fn reused_worktree_with_older_sources_and_no_toolchain() -> RealWorld {
    let world: RealWorld = real_world();
    let main_output: Output =
        ordinary_real_shadow_command(&world, &world.main, &["build", "--offline"])
            .output()
            .expect("start the shadow in the main checkout");
    assert!(
        main_output.status.success(),
        "the main build failed: {}",
        String::from_utf8_lossy(&main_output.stderr)
    );
    git(&world.main, &["add", "Cargo.lock"]);
    git(&world.main, &["commit", "-q", "-m", "lock"]);
    let worktree: String = world.worktree.to_str().expect("worktree path").to_string();
    git(
        &world.main,
        &["worktree", "add", "--quiet", "--detach", &worktree, "HEAD"],
    );
    let first: Output =
        ordinary_real_shadow_command(&world, &world.worktree, &["build", "--offline"])
            .output()
            .expect("start the shadow in the worktree");
    assert!(
        first.status.success(),
        "the worktree's first build failed: {}",
        String::from_utf8_lossy(&first.stderr)
    );
    let record: PathBuf = cargo_named_record(&world.state_home, &world.worktree);
    set_file_time(&record, OLD_TIME_SECONDS);
    git(&world.main, &["worktree", "remove", "--force", &worktree]);
    git(
        &world.main,
        &["worktree", "add", "--quiet", "--detach", &worktree, "HEAD"],
    );
    fs::write(
        world.worktree.join("src/lib.rs"),
        "pub fn answer() -> u32 { shared_dep::shared() + 1 }\n",
    )
    .expect("new library source");
    fs::write(
        world.worktree.join("src/main.rs"),
        "fn main() { println!(\"{}\", app::answer()); }\n",
    )
    .expect("new program source");
    set_file_time(&world.worktree.join("src/lib.rs"), OLD_TIME_SECONDS);
    set_file_time(&world.worktree.join("src/main.rs"), OLD_TIME_SECONDS);
    return world;
}

/// Put an old record in the fake world's Cargo-named folder so the worktree is newer than it and the folder holds state.
fn stale_cargo_named_folder_of_fake_world(world: &FakeWorld) -> PathBuf {
    let folder: PathBuf = cargo_named_folder(&world.base, &world.worktree);
    let canonical: PathBuf = fs::canonicalize(&world.worktree).expect("canonical worktree");
    let manifest: PathBuf = canonical.join("Cargo.toml");
    put(&folder.join("debug/deps/old.rlib"), b"old");
    let record: PathBuf = cargo_named_record(&world.state_home, &world.worktree);
    put(
        &record,
        format!("{}\n{}\n", manifest.display(), canonical.display()).as_bytes(),
    );
    set_file_time(&record, OLD_TIME_SECONDS);
    return folder;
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
fn a_reused_path_with_older_sources_compiles_the_worktrees_own_crate_again() {
    let world: RealWorld = reused_worktree_with_older_sources();
    let output: Output = real_shadow_command(&world, &world.worktree, &["build", "--offline"])
        .output()
        .expect("start the shadow at the reused path");
    let stderr: String = String::from_utf8_lossy(&output.stderr).to_string();
    assert!(output.status.success(), "the build failed: {stderr}");
    assert!(
        !stderr.contains("Compiling shared-dep"),
        "the build compiled the registry dependency again: {stderr}"
    );
    assert!(
        stderr.contains("Compiling app"),
        "the build reused the earlier worktree's own crate: {stderr}"
    );
    let run: Output = Command::new(world.worktree.join("target/debug/app"))
        .env_clear()
        .output()
        .expect("run the program");
    assert_eq!(
        String::from_utf8_lossy(&run.stdout),
        "8\n",
        "the program ran the earlier source"
    );
}

#[test]
fn two_builds_starting_together_at_a_reused_path_both_leave_the_new_source() {
    let world: RealWorld = reused_worktree_with_older_sources();
    let first: Child = real_shadow_command(&world, &world.worktree, &["build", "--offline"])
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .expect("start the first build");
    let second: Child = real_shadow_command(&world, &world.worktree, &["build", "--offline"])
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .expect("start the second build");
    let first_output: Output = first.wait_with_output().expect("wait for the first build");
    let second_output: Output = second
        .wait_with_output()
        .expect("wait for the second build");
    assert!(
        first_output.status.success(),
        "the first build failed: {}",
        String::from_utf8_lossy(&first_output.stderr)
    );
    assert!(
        second_output.status.success(),
        "the second build failed: {}",
        String::from_utf8_lossy(&second_output.stderr)
    );
    let all_stderr: String = format!(
        "{}{}",
        String::from_utf8_lossy(&first_output.stderr),
        String::from_utf8_lossy(&second_output.stderr)
    );
    assert!(
        all_stderr.contains("Compiling app"),
        "neither build compiled the new source: {all_stderr}"
    );
    assert!(
        !all_stderr.contains("Compiling shared-dep"),
        "a build compiled the registry dependency again: {all_stderr}"
    );
    let run: Output = Command::new(world.worktree.join("target/debug/app"))
        .env_clear()
        .output()
        .expect("run the program");
    assert_eq!(
        String::from_utf8_lossy(&run.stdout),
        "8\n",
        "the program ran the earlier source"
    );
}

/// Put an old record in the fake world's keyed folder so the worktree is newer than it and the folder holds state.
fn stale_keyed_folder_of_fake_world(world: &FakeWorld) -> PathBuf {
    let folder: PathBuf = keyed_folder(world, &world.worktree);
    let workspace: PathBuf = fs::canonicalize(&world.worktree).expect("canonical worktree");
    put(
        &folder.join(LEDGER_FILE),
        format!("{}\n", workspace.display()).as_bytes(),
    );
    set_file_time(&folder.join(LEDGER_FILE), OLD_TIME_SECONDS);
    return folder;
}

#[test]
fn a_killed_clean_is_done_again_by_the_next_build_and_an_ordinary_build_starts_no_cargo_early() {
    let world: FakeWorld = fake_world();
    let folder: PathBuf = stale_keyed_folder_of_fake_world(&world);
    let started: PathBuf = world.root.join("clean-started");
    let never: PathBuf = world.root.join("clean-release-never");
    let mark: PathBuf = world.root.join("cleaned");
    let mut command: Command = shadow_command(&world, &world.worktree, &["build"]);
    command
        .env("FAKE_CARGO_HOLD_CLEAN_UNTIL", &never)
        .env("FAKE_CARGO_HOLD_CLEAN_STARTED", &started)
        .env("FAKE_CARGO_CLEAN_MARK", &mark)
        .process_group(0)
        .stdout(Stdio::null())
        .stderr(Stdio::null());
    let mut killed: Child = command.spawn().expect("start the build that is killed");
    wait_for_file(&started, Duration::from_secs(10));
    assert_eq!(
        unsafe { libc::kill(-(killed.id() as i32), libc::SIGKILL) },
        0,
        "kill the build's group"
    );
    let _reaped = killed.wait().expect("reap the killed build");
    assert!(!mark.exists(), "the killed clean reached its end");
    let next: Output = shadow_command(&world, &world.worktree, &["build"])
        .env("FAKE_CARGO_CLEAN_MARK", &mark)
        .output()
        .expect("start the next build");
    let next_stderr: String = String::from_utf8_lossy(&next.stderr).to_string();
    assert!(
        next.status.success(),
        "the next build failed: {next_stderr}"
    );
    assert!(
        mark.exists(),
        "the next build did not clean the keyed folder"
    );
    assert!(
        String::from_utf8_lossy(&next.stdout).contains("fake-cargo-ran build"),
        "the next build did not run cargo: {next_stderr}"
    );
    let before: String = fs::read_to_string(&world.log).expect("the stand-in log");
    let again: Output = shadow_command(&world, &world.worktree, &["build"])
        .output()
        .expect("start an ordinary build");
    assert!(
        again.status.success(),
        "the ordinary build failed: {}",
        String::from_utf8_lossy(&again.stderr)
    );
    let after: String = fs::read_to_string(&world.log).expect("the stand-in log");
    let added: Vec<&str> = after[before.len()..].lines().collect();
    assert_eq!(
        added,
        ["build"],
        "an ordinary build started cargo more than once"
    );
    let claim: PathBuf = PathBuf::from(format!("{}{CLAIM_SUFFIX}", folder.display()));
    assert!(!claim.exists(), "the claim of the killed clean stayed");
}

#[test]
fn two_builds_starting_together_wait_for_one_clean_and_both_build() {
    let world: FakeWorld = fake_world();
    let _folder: PathBuf = stale_keyed_folder_of_fake_world(&world);
    let started: PathBuf = world.root.join("clean-started");
    let release: PathBuf = world.root.join("clean-release");
    let mark: PathBuf = world.root.join("cleaned");
    let mut first: Child = shadow_command(&world, &world.worktree, &["build"])
        .env("FAKE_CARGO_HOLD_CLEAN_UNTIL", &release)
        .env("FAKE_CARGO_HOLD_CLEAN_STARTED", &started)
        .env("FAKE_CARGO_CLEAN_MARK", &mark)
        .stdout(Stdio::null())
        .stderr(Stdio::null())
        .spawn()
        .expect("start the first build");
    wait_for_file(&started, Duration::from_secs(10));
    let mut second: Child = shadow_command(&world, &world.worktree, &["build"])
        .stdout(Stdio::null())
        .stderr(Stdio::piped())
        .spawn()
        .expect("start the second build");
    let stderr: std::process::ChildStderr =
        second.stderr.take().expect("the second build's stderr");
    let (sender, receiver) = mpsc::channel::<String>();
    let reader = std::thread::spawn(move || {
        for line in BufReader::new(stderr).lines().map_while(Result::ok) {
            let _sent = sender.send(line);
        }
    });
    let waiting_line: String = receiver
        .recv_timeout(Duration::from_secs(10))
        .expect("the second build did not say it waits");
    assert!(
        waiting_line.contains("waiting"),
        "the second build did not wait for the clean: {waiting_line}"
    );
    put(&release, b"");
    let first_status = first.wait().expect("wait for the first build");
    let second_status = second.wait().expect("wait for the second build");
    let _joined = reader.join();
    assert!(first_status.success(), "the first build failed");
    assert!(second_status.success(), "the second build failed");
    assert!(mark.exists(), "the clean did not finish");
    let log: String = fs::read_to_string(&world.log).expect("the stand-in log");
    let cleans: usize = log
        .lines()
        .filter(|entry| return entry.starts_with("clean"))
        .count();
    let builds: usize = log.lines().filter(|entry| return *entry == "build").count();
    assert_eq!(
        cleans, 1,
        "the keyed folder was cleaned more than once: {log}"
    );
    assert_eq!(builds, 2, "both builds did not run cargo: {log}");
}

#[test]
fn an_ordinary_repository_build_after_a_git_change_cleans_nothing_and_compiles_nothing() {
    let world: RealWorld = real_world();
    let first: Output = real_shadow_command(&world, &world.main, &["build", "--offline"])
        .output()
        .expect("start the shadow in the ordinary repository");
    assert!(
        first.status.success(),
        "the first build failed: {}",
        String::from_utf8_lossy(&first.stderr)
    );
    fs::write(world.main.join(".git/made-and-removed"), b"x").expect("file in .git");
    fs::remove_file(world.main.join(".git/made-and-removed")).expect("remove the file in .git");
    let second: Output = real_shadow_command(&world, &world.main, &["build", "--offline"])
        .output()
        .expect("start the second build in the ordinary repository");
    let stderr: String = String::from_utf8_lossy(&second.stderr).to_string();
    assert!(second.status.success(), "the second build failed: {stderr}");
    assert!(
        !stderr.contains("Compiling"),
        "the second build compiled after a change in .git: {stderr}"
    );
}

#[test]
fn a_package_outside_any_repository_cleans_nothing_after_a_file_in_its_folder_changes() {
    let world: FakeWorld = fake_world();
    fs::remove_file(world.worktree.join(".git")).expect("remove the worktree's .git file");
    let first: Output = run_shadow(&world, &world.worktree, &["build"]);
    assert!(
        first.status.success(),
        "the first build failed: {}",
        String::from_utf8_lossy(&first.stderr)
    );
    fs::write(world.worktree.join("made-and-removed"), b"x").expect("file in the package folder");
    fs::remove_file(world.worktree.join("made-and-removed")).expect("remove the file");
    let second: Output = run_shadow(&world, &world.worktree, &["build"]);
    assert!(
        second.status.success(),
        "the second build failed: {}",
        String::from_utf8_lossy(&second.stderr)
    );
    let log: String = fs::read_to_string(&world.log).expect("the stand-in log");
    let lines: Vec<&str> = log.lines().collect();
    assert_eq!(
        lines,
        ["build", "build"],
        "a package outside a repository cleaned after a file in its folder changed: {log}"
    );
}

#[test]
fn a_clean_that_cannot_finish_drops_the_keyed_folder_and_builds_the_new_source() {
    let world: FakeWorld = fake_world();
    let worktree: &Path = &world.worktree;
    fs::write(
        worktree.join("src/lib.rs"),
        "pub fn answer() -> u32 { 1 }\n",
    )
    .expect("old library source");
    fs::write(
        worktree.join("src/main.rs"),
        "fn main() { println!(\"old source\"); }\n",
    )
    .expect("old program source");
    let canonical: PathBuf = fs::canonicalize(worktree).expect("canonical worktree");
    let folder: PathBuf = keyed_build_dir(&world.base, TOOLCHAIN, &canonical);
    let toolchain_directory: PathBuf = Path::new(env!("CARGO"))
        .parent()
        .expect("toolchain folder")
        .to_path_buf();
    let path: String = format!("{}:/usr/bin:/bin", toolchain_directory.display());
    let built: Output = Command::new(env!("CARGO"))
        .args(["build", "--offline"])
        .current_dir(worktree)
        .env_clear()
        .env("PATH", path)
        .env("HOME", &world.root)
        .env("CARGO_HOME", &world.cargo_home)
        .env("CARGO_BUILD_BUILD_DIR", &folder)
        .output()
        .expect("compile the old source into the keyed folder");
    assert!(
        built.status.success(),
        "the old build failed: {}",
        String::from_utf8_lossy(&built.stderr)
    );
    let old_run: Output = Command::new(worktree.join("target/debug/app"))
        .env_clear()
        .output()
        .expect("run the old program");
    assert_eq!(String::from_utf8_lossy(&old_run.stdout), "old source\n");
    fs::write(
        worktree.join("src/lib.rs"),
        "pub fn answer() -> u32 { 2 }\n",
    )
    .expect("new library source");
    fs::write(
        worktree.join("src/main.rs"),
        "fn main() { println!(\"new source\"); }\n",
    )
    .expect("new program source");
    set_file_time(&worktree.join("src/lib.rs"), OLD_TIME_SECONDS);
    set_file_time(&worktree.join("src/main.rs"), OLD_TIME_SECONDS);
    put(
        &folder.join(LEDGER_FILE),
        format!("{}\n", canonical.display()).as_bytes(),
    );
    set_file_time(&folder.join(LEDGER_FILE), OLD_TIME_SECONDS);
    let fake: PathBuf = world.fake_directory.join("cargo");
    fs::write(
        &fake,
        format!(
            "#!/bin/sh\nprintf '%s\\n' \"$*\" >> \"$FAKE_CARGO_LOG\"\nif [ \"$1\" = metadata ]; then\n  printf '{{\"packages\":[{{\"name\":\"app\",\"source\":null}}]}}'\n  exit 0\nfi\nif [ \"$1\" = clean ]; then exit 1; fi\nunset RUSTUP_TOOLCHAIN\nPATH='{}':\"$PATH\"\nexport PATH\nexec '{}' \"$@\"\n",
            toolchain_directory.display(),
            env!("CARGO")
        ),
    )
    .expect("fake cargo failing the clean and running real cargo for the build");
    fs::set_permissions(&fake, fs::Permissions::from_mode(0o755)).expect("executable fake cargo");
    let output: Output = shadow_command(&world, worktree, &["build", "--offline"])
        .output()
        .expect("start the shadow with a clean that fails");
    let stderr: String = String::from_utf8_lossy(&output.stderr).to_string();
    assert!(output.status.success(), "the build failed: {stderr}");
    let run: Output = Command::new(worktree.join("target/debug/app"))
        .env_clear()
        .output()
        .expect("run the program built after the failed clean");
    assert_eq!(
        String::from_utf8_lossy(&run.stdout),
        "new source\n",
        "the build did not run the new source"
    );
    assert!(
        world
            .base
            .join(TRASH_DIRECTORY_NAME)
            .read_dir()
            .is_ok_and(|mut entries| return entries.next().is_some()),
        "the keyed folder was not moved beside its base into the trash from {}",
        folder.display()
    );
}

#[test]
fn a_build_stops_when_the_folder_that_failed_its_clean_cannot_be_taken_away() {
    let world: FakeWorld = fake_world();
    let folder: PathBuf = stale_keyed_folder_of_fake_world(&world);
    fs::write(world.base.join(TRASH_DIRECTORY_NAME), b"not a folder").expect("block the trash");
    let output: Output = shadow_command(&world, &world.worktree, &["build"])
        .env("FAKE_CARGO_FAIL_CLEAN", "1")
        .output()
        .expect("start the shadow with a clean that fails");
    let stderr: String = String::from_utf8_lossy(&output.stderr).to_string();
    assert_eq!(
        output.status.code(),
        Some(1),
        "the build did not stop: {stderr}"
    );
    assert!(
        stderr.contains(&folder.display().to_string()),
        "the stop did not name the folder: {stderr}"
    );
    assert!(
        stderr.contains("what to do") && stderr.contains("rm -rf"),
        "the stop did not give the command that helps: {stderr}"
    );
    assert!(
        !String::from_utf8_lossy(&output.stdout).contains("fake-cargo-ran"),
        "the build ran cargo after it could not take the folder away: {stderr}"
    );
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

#[test]
fn an_ordinary_worktree_build_copies_the_main_checkouts_build_folder() {
    let world: RealWorld = real_world();
    let main_folder: PathBuf = cargo_named_folder(&world.base, &world.main);
    assert!(
        !main_folder.exists(),
        "the main checkout has no build folder yet"
    );
    let main_output: Output =
        ordinary_real_shadow_command(&world, &world.main, &["build", "--offline"])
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
        main_folder.join(".rustc_info.json").is_file(),
        "the computed folder {} is not the one the real Cargo made",
        main_folder.display()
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
    let worktree_folder: PathBuf = cargo_named_folder(&world.base, &world.worktree);
    assert_ne!(main_folder, worktree_folder);
    assert!(
        !worktree_folder.exists(),
        "the worktree has no build folder yet"
    );
    let worktree_output: Output =
        ordinary_real_shadow_command(&world, &world.worktree, &["build", "--offline"])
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
fn an_ordinary_reused_worktree_path_compiles_its_own_crates_and_a_commit_changes_nothing() {
    let world: RealWorld = reused_worktree_with_older_sources_and_no_toolchain();
    let output: Output =
        ordinary_real_shadow_command(&world, &world.worktree, &["build", "--offline"])
            .output()
            .expect("start the shadow at the reused path");
    let stderr: String = String::from_utf8_lossy(&output.stderr).to_string();
    assert!(output.status.success(), "the build failed: {stderr}");
    assert!(
        !stderr.contains("Compiling shared-dep"),
        "the build compiled the registry dependency again: {stderr}"
    );
    assert!(
        stderr.contains("Compiling app"),
        "the build reused the earlier worktree's own crate: {stderr}"
    );
    let run: Output = Command::new(world.worktree.join("target/debug/app"))
        .env_clear()
        .output()
        .expect("run the program");
    assert_eq!(
        String::from_utf8_lossy(&run.stdout),
        "8\n",
        "the program ran the earlier source"
    );
    fs::write(world.main.join("a.txt"), b"x").expect("a file for a commit in the main checkout");
    git(&world.main, &["add", "a.txt"]);
    git(&world.main, &["commit", "-q", "-m", "three"]);
    let ordinary: Output =
        ordinary_real_shadow_command(&world, &world.main, &["build", "--offline"])
            .output()
            .expect("start the shadow in the ordinary repository");
    let ordinary_stderr: String = String::from_utf8_lossy(&ordinary.stderr).to_string();
    assert!(
        ordinary.status.success(),
        "the ordinary repository build failed: {ordinary_stderr}"
    );
    assert!(
        !ordinary_stderr.contains("Compiling"),
        "the ordinary repository compiled after a commit: {ordinary_stderr}"
    );
}

#[test]
fn an_ordinary_call_from_below_or_with_a_manifest_path_gets_the_copy() {
    let below: FakeWorld = fake_world();
    let source: PathBuf = cargo_named_folder(&below.base, &below.main);
    put(&source.join("debug/deps/libdep.rlib"), b"dependency");
    let output: Output = run_ordinary_shadow(&below, &below.worktree.join("src"), &["build"]);
    let stderr: String = String::from_utf8_lossy(&output.stderr).to_string();
    assert!(output.status.success(), "the shadow failed: {stderr}");
    let destination: PathBuf = cargo_named_folder(&below.base, &below.worktree);
    assert_eq!(
        fs::read(destination.join("debug/deps/libdep.rlib")).expect("the copied file"),
        b"dependency",
        "a call from below the workspace did not get the copy"
    );

    let manifest: FakeWorld = fake_world();
    let manifest_source: PathBuf = cargo_named_folder(&manifest.base, &manifest.main);
    put(
        &manifest_source.join("debug/deps/libdep.rlib"),
        b"dependency",
    );
    let manifest_output: Output = ordinary_fake_shadow_command(
        &manifest,
        &manifest.root,
        &["run", "--manifest-path", "worktree/Cargo.toml"],
    )
    .output()
    .expect("start the shadow");
    let manifest_stderr: String = String::from_utf8_lossy(&manifest_output.stderr).to_string();
    assert!(
        manifest_output.status.success(),
        "the shadow failed: {manifest_stderr}"
    );
    let manifest_destination: PathBuf = cargo_named_folder(&manifest.base, &manifest.worktree);
    assert_eq!(
        fs::read(manifest_destination.join("debug/deps/libdep.rlib")).expect("the copied file"),
        b"dependency",
        "a call with --manifest-path did not get the copy"
    );
}

#[test]
fn an_ordinary_clean_that_cannot_finish_drops_the_cargo_named_folder() {
    let world: FakeWorld = fake_world();
    let folder: PathBuf = stale_cargo_named_folder_of_fake_world(&world);
    let output: Output = ordinary_fake_shadow_command(&world, &world.worktree, &["build"])
        .env("FAKE_CARGO_FAIL_CLEAN", "1")
        .output()
        .expect("start the shadow with a clean that fails");
    let stderr: String = String::from_utf8_lossy(&output.stderr).to_string();
    assert!(output.status.success(), "the shadow failed: {stderr}");
    assert!(
        !folder.exists(),
        "the Cargo-named folder a failed clean left is still in use at {}",
        folder.display()
    );
    assert!(
        world
            .base
            .join(TRASH_DIRECTORY_NAME)
            .read_dir()
            .is_ok_and(|mut entries| return entries.next().is_some()),
        "the Cargo-named folder was not moved beside its base into the trash"
    );
    assert!(
        String::from_utf8_lossy(&output.stdout).contains("fake-cargo-ran build"),
        "Cargo did not run after the failed clean: {stderr}"
    );
    let log: String = fs::read_to_string(&world.log).expect("the stand-in log");
    assert!(
        log.lines().any(|entry| return entry.starts_with("clean")),
        "the shadow never tried to clean the Cargo-named folder: {log}"
    );
}

#[test]
fn two_ordinary_builds_starting_together_wait_for_one_clean_and_both_build() {
    let world: FakeWorld = fake_world();
    let _folder: PathBuf = stale_cargo_named_folder_of_fake_world(&world);
    let started: PathBuf = world.root.join("clean-started");
    let release: PathBuf = world.root.join("clean-release");
    let mark: PathBuf = world.root.join("cleaned");
    let mut first: Child = ordinary_fake_shadow_command(&world, &world.worktree, &["build"])
        .env("FAKE_CARGO_HOLD_CLEAN_UNTIL", &release)
        .env("FAKE_CARGO_HOLD_CLEAN_STARTED", &started)
        .env("FAKE_CARGO_CLEAN_MARK", &mark)
        .stdout(Stdio::null())
        .stderr(Stdio::null())
        .spawn()
        .expect("start the first build");
    wait_for_file(&started, Duration::from_secs(10));
    let mut second: Child = ordinary_fake_shadow_command(&world, &world.worktree, &["build"])
        .stdout(Stdio::null())
        .stderr(Stdio::piped())
        .spawn()
        .expect("start the second build");
    let stderr: std::process::ChildStderr =
        second.stderr.take().expect("the second build's stderr");
    let (sender, receiver) = mpsc::channel::<String>();
    let reader = std::thread::spawn(move || {
        for line in BufReader::new(stderr).lines().map_while(Result::ok) {
            let _sent = sender.send(line);
        }
    });
    let waiting_line: String = receiver
        .recv_timeout(Duration::from_secs(10))
        .expect("the second build did not say it waits");
    assert!(
        waiting_line.contains("waiting"),
        "the second build did not wait for the clean: {waiting_line}"
    );
    put(&release, b"");
    let first_status = first.wait().expect("wait for the first build");
    let second_status = second.wait().expect("wait for the second build");
    let _joined = reader.join();
    assert!(first_status.success(), "the first build failed");
    assert!(second_status.success(), "the second build failed");
    assert!(mark.exists(), "the clean did not finish");
    let log: String = fs::read_to_string(&world.log).expect("the stand-in log");
    let cleans: usize = log
        .lines()
        .filter(|entry| return entry.starts_with("clean"))
        .count();
    let builds: usize = log.lines().filter(|entry| return *entry == "build").count();
    assert_eq!(
        cleans, 1,
        "the Cargo-named folder was cleaned more than once: {log}"
    );
    assert_eq!(builds, 2, "both builds did not run cargo: {log}");
}
