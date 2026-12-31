//! What:
//!     Real-call controls for distinct member binaries,
//!     lock cleanup,
//!     build directories and crate config.
//! Why:
//!     A call must not run another call's program,
//!     refused locks must leave nothing trusted,
//!     and Cargo's config and build directories must be wired as documented.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // lock-and-build-environment.test.ts: spawn the built rust-cli-fy against fixture crates
//! ```

use monochromatic_empty_home as _;

/// What:
///     Fixture builders and the tool runner shared by the integration tests.
/// Why:
///     Every control needs a disposable crate and a real process invocation.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import * as support from './support/mod.ts';
/// ```
mod support;

/// What:
///     `HashSet` collects the answers printed by the distinct member binaries.
/// Why:
///     The member binary controls compare the set of printed answers with the expected set.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in: Set<string>.
/// ```
use std::collections::HashSet;
/// What:
///     `fs` writes fixture manifests,
///     reads locks and lists target binaries.
/// Why:
///     The lock and build-directory controls inspect files the tool wrote.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { existsSync, mkdirSync, readdirSync, readFileSync, writeFileSync } from 'node:fs';
/// ```
use std::fs;
/// What:
///     `Path` is a borrowed path and `PathBuf` owns one.
/// Why:
///     Fixture paths are joined and passed to the tool.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Plain strings.
/// ```
use std::path::{
    Path,
    PathBuf,
};
/// What:
///     `Command` runs the discovered member binaries and `Output` holds their streams and status.
/// Why:
///     Running each stored binary directly checks that member binaries coexist and keep their answers.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { spawnSync } from 'node:child_process';
/// ```
use std::process::{
    Command,
    Output,
};
/// What:
///     `thread` runs two member calls at the same time.
/// Why:
///     Concurrent member calls must each run their own program and print their own answer.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // worker_threads
/// ```
use std::thread;
/// What:
///     The shared fixture builders and process helper.
/// Why:
///     The controls use one fixture shape and one process helper.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { ... } from './support/mod.ts';
/// ```
use support::{
    FAILURE_STATUS,
    SUCCESS_STATUS,
    fixture_folder,
    generate_lockfile,
    make_standalone_crate,
    make_workspace_with_member,
    make_workspace_with_members,
    run_tool,
    run_tool_with_environment,
    write_crate_at,
};

/// What:
///     Runs the tool with one UTF-8 fixture path converted to text.
/// Why:
///     Test fixture paths live under Cargo's UTF-8 target directory.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function pathText(path: string): string { return path; }
/// ```
fn path_text(path: &Path) -> &str {
    // `to_str` succeeds for UTF-8 paths, which all Cargo target fixture paths are.
    return path.to_str().expect("the fixture path is UTF-8");
}

/// What:
///     Finds the single generated entry folder under a crate's target directory.
/// Why:
///     Lock controls need the entry's lock and snapshot files by path.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function entryDirectory(crateRoot: string): string {
///   const dirs = readdirSync(join(crateRoot, 'target/rust-cli-fy'));
///   return join(crateRoot, 'target/rust-cli-fy', dirs[0]);
/// }
/// ```
fn entry_directory(crate_root: &Path) -> PathBuf {
    let parent: PathBuf = crate_root.join("target/rust-cli-fy");
    let mut entries = fs::read_dir(&parent).expect("list the generated entry folders");
    let entry = entries
        .next()
        .expect("one generated entry folder exists")
        .expect("read the generated entry folder");
    assert!(
        entries.next().is_none(),
        "only one generated entry folder exists"
    );
    return entry.path();
}

/// What:
///     Writes a path-dependency fixture with dep-lib,
///     caller-lib and a caller Cargo.lock.
/// Why:
///     Lock-policy controls need a dependency whose version can be bumped without updating the lock.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function writeDependencyFixture(root: string): { depManifest: string; callerManifest: string }
/// ```
fn write_dependency_fixture(root: &Path) -> (PathBuf, PathBuf) {
    let dependency_folder: PathBuf = root.join("dep-lib");
    fs::create_dir_all(dependency_folder.join("src")).expect("create dependency source folder");
    fs::write(
        dependency_folder.join("Cargo.toml"),
        "[package]\nname = \"dep-lib\"\nversion = \"0.1.0\"\nedition = \"2024\"\n\n[workspace]\n",
    )
    .expect("write dependency manifest");
    fs::write(
        dependency_folder.join("src/lib.rs"),
        "pub fn value() -> u32 {\n    return 3;\n}\n",
    )
    .expect("write dependency source");
    let caller_folder: PathBuf = root.join("caller-lib");
    fs::create_dir_all(caller_folder.join("src")).expect("create caller source folder");
    fs::write(
        caller_folder.join("Cargo.toml"),
        "[package]\nname = \"caller-lib\"\nversion = \"0.1.0\"\nedition = \"2024\"\n\n[workspace]\n\n[dependencies]\ndep-lib = { path = \"../dep-lib\" }\n",
    )
    .expect("write caller manifest");
    fs::write(
        caller_folder.join("src/lib.rs"),
        "pub fn value() -> u32 {\n    return dep_lib::value();\n}\n",
    )
    .expect("write caller source");
    let caller_manifest: PathBuf = caller_folder.join("Cargo.toml");
    generate_lockfile(&caller_manifest);
    return (dependency_folder.join("Cargo.toml"), caller_manifest);
}

/// What:
///     Checks that two workspace members keep distinct binaries and run their own answers concurrently.
/// Why:
///     Sharing one binary path lets a member call replace another member's program.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const [first, second] = await Promise.all([runTool(ws, ['alpha','name']), runTool(ws, ['beta','name'])]);
/// expect(first.stdout).toBe('from alpha\n');
/// expect(second.stdout).toBe('from beta\n');
/// expect(memberBinaries).toHaveLength(2);
/// ```
#[test]
fn workspace_members_keep_distinct_binaries_and_answers() {
    let workspace = make_workspace_with_members(
        "member-binaries",
        &[
            (
                "alpha",
                "pub fn name() -> String {\n    return String::from(\"from alpha\");\n}\n",
            ),
            (
                "beta",
                "pub fn name() -> String {\n    return String::from(\"from beta\");\n}\n",
            ),
        ],
    );
    let (alpha_output, beta_output) = thread::scope(|scope| {
        let alpha = scope.spawn(|| return run_tool(workspace.path(), &["alpha", "name"]));
        let beta = scope.spawn(|| return run_tool(workspace.path(), &["beta", "name"]));
        return (
            alpha.join().expect("alpha call thread ends"),
            beta.join().expect("beta call thread ends"),
        );
    });
    assert_eq!(
        alpha_output.status.code(),
        Some(SUCCESS_STATUS),
        "alpha failed: {}",
        String::from_utf8_lossy(&alpha_output.stderr)
    );
    assert_eq!(
        String::from_utf8_lossy(&alpha_output.stdout),
        "from alpha\n"
    );
    assert_eq!(
        beta_output.status.code(),
        Some(SUCCESS_STATUS),
        "beta failed: {}",
        String::from_utf8_lossy(&beta_output.stderr)
    );
    assert_eq!(String::from_utf8_lossy(&beta_output.stdout), "from beta\n");
    let debug_directory: PathBuf = workspace.path().join("target/debug");
    let mut outputs: HashSet<String> = HashSet::new();
    for entry in fs::read_dir(&debug_directory).expect("list workspace target binaries") {
        let path: PathBuf = entry.expect("read target entry").path();
        let name: String = path
            .file_name()
            .expect("binary has a name")
            .to_string_lossy()
            .into_owned();
        if !name.starts_with("rust_cli_fy_call_") || name.ends_with(".d") || !path.is_file() {
            continue;
        }
        let binary_output: Output = Command::new(&path)
            .output()
            .expect("run a generated member binary");
        assert!(binary_output.status.success());
        outputs.insert(String::from_utf8_lossy(&binary_output.stdout).into_owned());
    }
    let expected: HashSet<String> = [String::from("from alpha\n"), String::from("from beta\n")]
        .into_iter()
        .collect();
    assert_eq!(
        outputs, expected,
        "both member binaries coexist with their own answers"
    );
}

/// What:
///     Checks that a refused lock leaves neither copied lock nor snapshot and recovers after revert.
/// Why:
///     A later call must not trust a refused entry lock,
///     and reverting the dependency must not wedge.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// expect(refused.stderr).toContain('not pinned');
/// expect(existsSync(entryLock)).toBe(false);
/// expect(existsSync(snapshot)).toBe(false);
/// expect(restored.stdout).toBe('3\n');
/// ```
#[test]
fn a_refused_lock_leaves_nothing_trusted_and_recovers() {
    let root = fixture_folder("refused-lock-cleanup");
    let (dependency_manifest, caller_manifest) = write_dependency_fixture(root.path());
    let caller_folder: PathBuf = caller_manifest
        .parent()
        .expect("caller manifest has a folder")
        .to_path_buf();
    let baseline: Output = run_tool(root.path(), &[path_text(&caller_manifest), "value"]);
    assert_eq!(
        baseline.status.code(),
        Some(SUCCESS_STATUS),
        "baseline failed: {}",
        String::from_utf8_lossy(&baseline.stderr)
    );
    assert_eq!(String::from_utf8_lossy(&baseline.stdout), "3\n");
    let entry: PathBuf = entry_directory(&caller_folder);
    let entry_lock: PathBuf = entry.join("Cargo.lock");
    let snapshot: PathBuf = entry.join("source-Cargo.lock");
    assert!(entry_lock.exists(), "baseline wrote the copied lock");
    assert!(snapshot.exists(), "baseline wrote the snapshot");
    let source_lock_path: PathBuf = caller_folder.join("Cargo.lock");
    let original_lock: Vec<u8> = fs::read(&source_lock_path).expect("read baseline source lock");
    fs::write(
        dependency_manifest.as_path(),
        "[package]\nname = \"dep-lib\"\nversion = \"0.1.1\"\nedition = \"2024\"\n\n[workspace]\n",
    )
    .expect("bump dependency version");
    let mut changed_lock: Vec<u8> = original_lock.clone();
    changed_lock.extend_from_slice(b"\n# touched\n");
    fs::write(&source_lock_path, &changed_lock).expect("change source lock bytes");
    let refused: Output = run_tool(root.path(), &[path_text(&caller_manifest), "value"]);
    assert_eq!(refused.status.code(), Some(FAILURE_STATUS));
    let refused_stderr: String = String::from_utf8_lossy(&refused.stderr).into_owned();
    assert!(refused_stderr.contains("not pinned"), "{refused_stderr}");
    assert!(!entry_lock.exists(), "refused lock left no copied lock");
    assert!(!snapshot.exists(), "refused lock left no snapshot");
    fs::write(&source_lock_path, &original_lock).expect("restore source lock bytes");
    let repeated: Output = run_tool(root.path(), &[path_text(&caller_manifest), "value"]);
    assert_eq!(
        repeated.status.code(),
        Some(FAILURE_STATUS),
        "restored lock is re-verified"
    );
    assert!(String::from_utf8_lossy(&repeated.stderr).contains("not pinned"));
    assert!(
        !entry_lock.exists() && !snapshot.exists(),
        "second refusal left nothing trusted"
    );
    fs::write(
        dependency_manifest.as_path(),
        "[package]\nname = \"dep-lib\"\nversion = \"0.1.0\"\nedition = \"2024\"\n\n[workspace]\n",
    )
    .expect("restore dependency version");
    let restored: Output = run_tool(root.path(), &[path_text(&caller_manifest), "value"]);
    assert_eq!(
        restored.status.code(),
        Some(SUCCESS_STATUS),
        "restored call failed: {}",
        String::from_utf8_lossy(&restored.stderr)
    );
    assert_eq!(String::from_utf8_lossy(&restored.stdout), "3\n");
}

/// What:
///     Checks that a changed manifest with an unchanged lock is refused with the plain fix.
/// Why:
///     Cargo's own refusal names a flag the user never typed;
///     the tool must name the stale lock and fix.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// expect(output.stderr).toContain('does not match its Cargo.toml');
/// expect(output.stderr).toContain('cargo generate-lockfile');
/// expect(output.stderr).toContain('this call is refused');
/// expect(output.stderr).toContain('--locked --edges normal,no-proc-macro');
/// ```
#[test]
fn a_changed_manifest_without_an_updated_lock_names_the_fix() {
    let root = fixture_folder("stale-manifest-lock");
    let (_, caller_manifest) = write_dependency_fixture(root.path());
    let extra_folder: PathBuf = root.path().join("extra-lib");
    fs::create_dir_all(extra_folder.join("src")).expect("create extra dependency source folder");
    fs::write(
        extra_folder.join("Cargo.toml"),
        "[package]\nname = \"extra-lib\"\nversion = \"0.1.0\"\nedition = \"2024\"\n\n[workspace]\n",
    )
    .expect("write extra dependency manifest");
    fs::write(
        extra_folder.join("src/lib.rs"),
        "pub fn value() -> u32 {\n    return 4;\n}\n",
    )
    .expect("write extra dependency source");
    let baseline: Output = run_tool(root.path(), &[path_text(&caller_manifest), "value"]);
    assert_eq!(baseline.status.code(), Some(SUCCESS_STATUS));
    let mut manifest: String = fs::read_to_string(&caller_manifest).expect("read caller manifest");
    manifest.push_str("extra-lib = { path = \"../extra-lib\" }\n");
    fs::write(&caller_manifest, manifest).expect("add extra dependency without updating the lock");
    let output: Output = run_tool_with_environment(
        root.path(),
        &[path_text(&caller_manifest), "value"],
        &[("CARGO_TERM_COLOR", "always")],
    );
    assert_eq!(output.status.code(), Some(FAILURE_STATUS));
    assert_eq!(String::from_utf8_lossy(&output.stdout), "");
    let stderr: String = String::from_utf8_lossy(&output.stderr).into_owned();
    assert!(stderr.contains("does not match its Cargo.toml"), "{stderr}");
    assert!(stderr.contains("cargo generate-lockfile"), "{stderr}");
    let first_line: &str = stderr.lines().next().unwrap_or("");
    assert!(
        first_line.contains("this call is refused")
            && first_line.contains("--package caller-lib --locked --edges normal,no-proc-macro")
            && first_line.contains("and retry"),
        "the stale-lock diagnostic is one line that says the call is refused and carries --locked: {stderr}"
    );
    let diagnostic_lines: Vec<&str> = stderr
        .lines()
        .filter(|line| return line.contains("cannot read the normal dependency graph"))
        .collect();
    assert_eq!(
        diagnostic_lines.len(),
        1,
        "the stale-lock graph diagnostic is one line: {stderr}"
    );
}

/// What:
///     Checks that a stale lock with only removed entries runs the call on the standard executor.
/// Why:
///     Removing a manifest dependency leaves orphan lock entries;
///     the call still runs and the diagnostic must not claim it is refused.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// expect(output.status.code()).toBe(SUCCESS_STATUS);
/// expect(output.stdout).toBe('sync\n');
/// expect(output.stderr).toContain('will run on the standard executor until the lock is updated');
/// expect(output.stderr).not.toContain('this call is refused');
/// expect(lockAfter).toEqual(lockBefore);
/// ```
#[test]
fn a_stale_lock_that_only_lost_entries_runs_on_the_standard_executor() {
    let folder = fixture_folder("stale-lock-removed-dependency");
    // `manifest` starts with a normal Tokio dependency and one extra dependency.
    let manifest: PathBuf = write_crate_at(
        folder.path(),
        "[package]\nname = \"stale-removed\"\nversion = \"0.1.0\"\nedition = \"2024\"\n\n[workspace]\n\n[dependencies]\ntokio = { version = \"1\", features = [\"rt\", \"time\"] }\nitoa = \"1\"\n",
        "pub fn plain() -> String {\n    return String::from(\"sync\");\n}\n",
    );
    // `lock_path` holds the source lock whose removed-entry state stays unchanged.
    let lock_path: PathBuf = folder.path().join("Cargo.lock");
    let lock_before: Vec<u8> = fs::read(&lock_path).expect("read fixture lock");
    fs::write(
        &manifest,
        "[package]\nname = \"stale-removed\"\nversion = \"0.1.0\"\nedition = \"2024\"\n\n[workspace]\n\n[dependencies]\ntokio = { version = \"1\", features = [\"rt\", \"time\"] }\n",
    )
    .expect("remove the extra dependency without updating the lock");
    let output: Output = run_tool(folder.path(), &[path_text(&manifest), "plain"]);
    assert_eq!(
        output.status.code(),
        Some(SUCCESS_STATUS),
        "the removed-dependency call failed: {}",
        String::from_utf8_lossy(&output.stderr)
    );
    assert_eq!(String::from_utf8_lossy(&output.stdout), "sync\n");
    let stderr: String = String::from_utf8_lossy(&output.stderr).into_owned();
    assert_eq!(stderr.lines().count(), 1, "one diagnostic line: {stderr}");
    assert!(
        stderr.contains("will run on the standard executor until the lock is updated"),
        "the diagnostic says the call runs on the standard executor: {stderr}"
    );
    assert!(
        !stderr.contains("this call is refused"),
        "the diagnostic does not claim refusal: {stderr}"
    );
    assert!(
        stderr.contains("--package stale-removed --locked --edges normal,no-proc-macro"),
        "the suggested cargo tree command carries --locked: {stderr}"
    );
    assert_eq!(
        fs::read(&lock_path).expect("read fixture lock after call"),
        lock_before,
        "the call does not rewrite the called crate's lock"
    );
}

/// What:
///     Checks that the snapshot fast path leaves the copied lock and snapshot untouched on a repeated call.
/// Why:
///     A matching snapshot must skip lock resolution and its atomic rewrites.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const before = [statSync(lock).ino, statSync(snapshot).ino];
/// runTool(folder, [manifest, 'value']);
/// expect([statSync(lock).ino, statSync(snapshot).ino]).toEqual(before);
/// ```
#[cfg(unix)]
#[test]
fn the_snapshot_fast_path_does_not_rewrite_lock_files() {
    let folder = make_standalone_crate(
        "snapshot-fast-path",
        "snapshot-fast-path",
        None,
        "pub fn value() -> u32 {\n    return 1;\n}\n",
    );
    let manifest: PathBuf = folder.path().join("Cargo.toml");
    let first: Output = run_tool(folder.path(), &[path_text(&manifest), "value"]);
    assert_eq!(first.status.code(), Some(SUCCESS_STATUS));
    let entry: PathBuf = entry_directory(folder.path());
    let entry_lock: PathBuf = entry.join("Cargo.lock");
    let snapshot: PathBuf = entry.join("source-Cargo.lock");
    let lock_inode: u64 = inode_of(&entry_lock);
    let snapshot_inode: u64 = inode_of(&snapshot);
    let second: Output = run_tool(folder.path(), &[path_text(&manifest), "value"]);
    assert_eq!(second.status.code(), Some(SUCCESS_STATUS));
    assert_eq!(
        inode_of(&entry_lock),
        lock_inode,
        "fast path kept the entry lock"
    );
    assert_eq!(
        inode_of(&snapshot),
        snapshot_inode,
        "fast path kept the snapshot"
    );
}

/// What:
///     `inode_of` reads the inode number of one Unix file.
/// Why:
///     Atomic rewrites replace the inode,
///     while an untouched file keeps it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function inodeOf(path: string): number { return statSync(path).ino; }
/// ```
#[cfg(unix)]
fn inode_of(path: &Path) -> u64 {
    // `MetadataExt` adds the Unix inode field to `Metadata`.
    use std::os::unix::fs::MetadataExt as _;
    return fs::metadata(path).expect("read the file metadata").ino();
}

/// What:
///     Checks that the metadata build directory overrides a crate's own build-dir config.
/// Why:
///     Build output must go where Cargo metadata names,
///     not an unrelated crate config setting.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// expect(output.stdout).toBe('1\n');
/// expect(existsSync(customBuildDir)).toBe(false);
/// ```
#[test]
fn metadata_build_directory_overrides_the_crates_build_dir_config() {
    let crate_folder = make_standalone_crate(
        "build-dir-config",
        "build-dir-config",
        None,
        "pub fn value() -> u32 {\n    return 1;\n}\n",
    );
    let custom_build: PathBuf = crate_folder.path().join("custom-build-dir");
    let cargo_config: PathBuf = crate_folder.path().join(".cargo/config.toml");
    fs::create_dir_all(crate_folder.path().join(".cargo")).expect("create crate .cargo folder");
    fs::write(
        &cargo_config,
        format!("[build]\nbuild-dir = \"{}\"\n", custom_build.display()),
    )
    .expect("write crate cargo config");
    let runner = fixture_folder("build-dir-runner");
    let manifest: PathBuf = crate_folder.path().join("Cargo.toml");
    let output: Output = run_tool(runner.path(), &[path_text(&manifest), "value"]);
    assert_eq!(
        output.status.code(),
        Some(SUCCESS_STATUS),
        "rust-cli-fy failed: {}",
        String::from_utf8_lossy(&output.stderr)
    );
    assert_eq!(String::from_utf8_lossy(&output.stdout), "1\n");
    assert!(
        !custom_build.exists(),
        "the metadata build directory overrides the crate build-dir config"
    );
}

/// What:
///     Checks that the called crate's Cargo config environment reaches its build.
/// Why:
///     The tool runs Cargo from the called crate directory so its `.cargo/config.toml` applies.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// expect(runTool(runner, [manifest, 'value']).stdout).toBe('from-config\n');
/// ```
#[test]
fn the_called_crates_cargo_config_env_is_loaded() {
    let crate_folder = make_standalone_crate(
        "crate-config-env",
        "crate-config-env",
        None,
        "pub fn value() -> &'static str {\n    return env!(\"FIXTURE_CONFIG_VALUE\");\n}\n",
    );
    fs::create_dir_all(crate_folder.path().join(".cargo")).expect("create crate .cargo folder");
    fs::write(
        crate_folder.path().join(".cargo/config.toml"),
        "[env]\nFIXTURE_CONFIG_VALUE = \"from-config\"\n",
    )
    .expect("write crate cargo config env");
    let runner = fixture_folder("crate-config-runner");
    let manifest: PathBuf = crate_folder.path().join("Cargo.toml");
    let output: Output = run_tool(runner.path(), &[path_text(&manifest), "value"]);
    assert_eq!(
        output.status.code(),
        Some(SUCCESS_STATUS),
        "rust-cli-fy failed: {}",
        String::from_utf8_lossy(&output.stderr)
    );
    assert_eq!(String::from_utf8_lossy(&output.stdout), "from-config\n");
}

/// What:
///     Checks that a workspace package name wins over a same-named folder in the current directory.
/// Why:
///     A bare package word looks in the workspace first and only falls back to path lookup.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// mkdirSync(join(workspace, 'zed'));
/// expect(runTool(workspace, ['zed', 'value']).stdout).toBe('4\n');
/// ```
#[test]
fn a_workspace_package_name_wins_over_a_same_named_folder() {
    let workspace = make_workspace_with_member(
        "bare-name-shadow",
        "zed",
        "pub fn value() -> u32 {\n    return 4;\n}\n",
    );
    fs::create_dir_all(workspace.path().join("zed")).expect("create the same-named folder");
    let output: Output = run_tool(workspace.path(), &["zed", "value"]);
    assert_eq!(
        output.status.code(),
        Some(SUCCESS_STATUS),
        "rust-cli-fy failed: {}",
        String::from_utf8_lossy(&output.stderr)
    );
    assert_eq!(String::from_utf8_lossy(&output.stdout), "4\n");
}
