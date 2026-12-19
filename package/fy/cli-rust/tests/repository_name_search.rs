//! What:
//!     Real-call controls for finding a bare package name in this repository's package manifests.
//! Why:
//!     The repository root has no Cargo workspace,
//!     so the search must find one package,
//!     prefer a workspace match,
//!     skip bad manifests,
//!     and refuse an ambiguous repository name.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // repository-name-search.test.ts: spawn the built rust-cli-fy against fixture repositories
//! ```

/// What:
///     Fixture builders and the tool runner shared by the integration tests.
/// Why:
///     Every control needs a disposable repository and a real process invocation.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import * as support from './support/mod.ts';
/// ```
mod support;

/// What:
///     `fs` creates fixture repository and workspace shapes.
/// Why:
///     Workspace failure,
///     broken manifests and folder fallback need exact files.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { mkdirSync, writeFileSync } from 'node:fs';
/// ```
use std::fs;
/// What:
///     `CommandExt` adds `pre_exec` to start the tool with a removed working directory.
/// Why:
///     The current-directory failure branch needs a process whose folder is gone before it runs.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in: spawn with a custom setup before exec.
/// ```
use std::os::unix::process::CommandExt;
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
///     `Command` starts the tool directly for the removed-folder control,
///     and `Output` holds its streams and status.
/// Why:
///     Every control asserts on stdout,
///     stderr and the exact exit code.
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
///     The shared repository and package fixture builders,
///     tool runner and inherited-target helper.
/// Why:
///     The controls use one fixture shape and one process helper.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { ... } from './support/mod.ts';
/// ```
use support::{
    BIN,
    FAILURE_STATUS,
    SUCCESS_STATUS,
    add_repository_package,
    clear_inherited_target_directory,
    fixture_folder,
    generate_lockfile,
    make_repository_root,
    make_standalone_crate_at,
    run_tool,
};

/// What:
///     Converts a UTF-8 fixture path to text for the command line.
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
///     Writes one fixture workspace with a member manifest and its Cargo.lock.
/// Why:
///     Workspace failure controls need a valid leader member and a chosen broken state.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function writeWorkspaceMember(workspace: string, folder: string, manifest: string): void {
///   mkdirSync(join(workspace, folder, 'src'), { recursive: true });
///   writeFileSync(join(workspace, folder, 'Cargo.toml'), manifest);
///   writeFileSync(join(workspace, folder, 'src/lib.rs'), 'pub fn value() -> u32 { return 5; }\n');
/// }
/// ```
fn write_workspace_member(
    workspace: &Path,
    folder: &str,
    manifest: &str,
) {
    let member_folder: PathBuf = workspace.join(folder);
    fs::create_dir_all(member_folder.join("src")).expect("create the workspace member folder");
    fs::write(member_folder.join("Cargo.toml"), manifest)
        .expect("write the workspace member manifest");
    fs::write(
        member_folder.join("src/lib.rs"),
        "pub fn value() -> u32 {\n    return 5;\n}\n",
    )
    .expect("write the workspace member source");
}

/// What:
///     Checks that a bare package name absent from the workspace is found in the repository.
/// Why:
///     This is the owner's requested call from a repository with no workspace manifest.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// expect(runTool(repo, ['repository-answer', 'value']).stdout).toBe('21\n');
/// ```
#[test]
fn a_bare_package_name_is_found_in_the_repository() {
    let repository = make_repository_root("repository-name-found");
    let manifest = add_repository_package(
        repository.path(),
        "demo",
        "answer",
        "repository-answer",
        "pub fn value() -> u32 {\n    return 21;\n}\n",
    );
    assert!(manifest.is_file());
    let output: Output = run_tool(repository.path(), &["repository-answer", "value"]);
    assert_eq!(
        output.status.code(),
        Some(SUCCESS_STATUS),
        "rust-cli-fy failed: {}",
        String::from_utf8_lossy(&output.stderr)
    );
    assert_eq!(String::from_utf8_lossy(&output.stdout), "21\n");
    assert_eq!(String::from_utf8_lossy(&output.stderr), "");
}

/// What:
///     Checks that a repository package name wins over a same-named folder in the current directory.
/// Why:
///     Repository lookup sits between workspace lookup and the existing folder fallback.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// mkdirSync(join(repo, 'work/shadow'), { recursive: true });
/// expect(runTool(join(repo, 'work'), ['shadow', 'value']).stdout).toBe('from repo\n');
/// ```
#[test]
fn a_repository_package_name_wins_over_a_same_named_folder() {
    let repository = make_repository_root("repository-name-shadow");
    add_repository_package(
        repository.path(),
        "demo",
        "shadow",
        "shadow",
        "pub fn value() -> String {\n    return String::from(\"from repo\");\n}\n",
    );
    let work: PathBuf = repository.path().join("work");
    let folder_crate: PathBuf = work.join("shadow");
    fs::create_dir_all(folder_crate.join("src")).expect("create the same-named folder");
    fs::write(
        folder_crate.join("Cargo.toml"),
        "[package]\nname = \"shadow\"\nversion = \"0.1.0\"\nedition = \"2024\"\n\n[workspace]\n",
    )
    .expect("write the same-named folder manifest");
    fs::write(
        folder_crate.join("src/lib.rs"),
        "pub fn value() -> String {\n    return String::from(\"from folder\");\n}\n",
    )
    .expect("write the same-named folder source");
    let output: Output = run_tool(&work, &["shadow", "value"]);
    assert_eq!(
        output.status.code(),
        Some(SUCCESS_STATUS),
        "rust-cli-fy failed: {}",
        String::from_utf8_lossy(&output.stderr)
    );
    assert_eq!(String::from_utf8_lossy(&output.stdout), "from repo\n");
}

/// What:
///     Checks that two repository packages with one name are refused and both paths are named.
/// Why:
///     The tool must not pick an arbitrary crate when the repository name is ambiguous,
///     and it must tell the caller to pass one listed path.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// expect(output.status).toBe(1);
/// expect(output.stderr).toContain('pass one of these paths');
/// ```
#[test]
fn two_repository_packages_with_one_name_are_refused() {
    let repository = make_repository_root("repository-name-duplicate");
    let first: PathBuf = add_repository_package(
        repository.path(),
        "first",
        "dup",
        "duplicate",
        "pub fn value() -> u32 {\n    return 1;\n}\n",
    );
    let second: PathBuf = add_repository_package(
        repository.path(),
        "second",
        "dup",
        "duplicate",
        "pub fn value() -> u32 {\n    return 2;\n}\n",
    );
    let output: Output = run_tool(repository.path(), &["duplicate", "value"]);
    assert_eq!(output.status.code(), Some(FAILURE_STATUS));
    assert_eq!(String::from_utf8_lossy(&output.stdout), "");
    let stderr: String = String::from_utf8_lossy(&output.stderr).into_owned();
    assert!(
        stderr.contains("more than one package named \"duplicate\""),
        "the refusal names the ambiguous package: {stderr}"
    );
    assert!(
        stderr.contains(path_text(&first)),
        "the refusal names the first manifest: {stderr}"
    );
    assert!(
        stderr.contains(path_text(&second)),
        "the refusal names the second manifest: {stderr}"
    );
    assert!(
        stderr.contains("pass one of these paths"),
        "the refusal tells the caller to pass one of the listed paths: {stderr}"
    );
}

/// What:
///     Checks that a package in the current Cargo workspace wins over a repository package of that name.
/// Why:
///     The workspace is the caller's own project and keeps its precedence when Cargo loads it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// expect(runTool(repo, ['shared', 'value']).stdout).toBe('11\n');
/// ```
#[test]
fn a_current_workspace_package_wins_over_a_repository_package() {
    let repository = make_repository_root("repository-name-workspace-wins");
    add_repository_package(
        repository.path(),
        "demo",
        "shared",
        "shared",
        "pub fn value() -> u32 {\n    return 99;\n}\n",
    );
    let member: PathBuf = repository.path().join("member-shared");
    fs::create_dir_all(member.join("src")).expect("create the workspace member folder");
    fs::write(
        member.join("Cargo.toml"),
        "[package]\nname = \"shared\"\nversion = \"0.1.0\"\nedition = \"2024\"\n",
    )
    .expect("write the workspace member manifest");
    fs::write(
        member.join("src/lib.rs"),
        "pub fn value() -> u32 {\n    return 11;\n}\n",
    )
    .expect("write the workspace member source");
    fs::write(
        repository.path().join("Cargo.toml"),
        "[workspace]\nmembers = [\"member-shared\"]\nresolver = \"3\"\n",
    )
    .expect("write the fixture workspace manifest");
    generate_lockfile(&repository.path().join("Cargo.toml"));
    let output: Output = run_tool(repository.path(), &["shared", "value"]);
    assert_eq!(
        output.status.code(),
        Some(SUCCESS_STATUS),
        "rust-cli-fy failed: {}",
        String::from_utf8_lossy(&output.stderr)
    );
    assert_eq!(String::from_utf8_lossy(&output.stdout), "11\n");
}

/// What:
///     Checks that a Cargo metadata failure stops the lookup and shows Cargo's error.
/// Why:
///     A workspace Cargo cannot load must not fall through to a same-named repository crate.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// expect(runTool(workspace, ['alpha-x', 'value']).status).toBe(1);
/// expect(runTool(workspace, ['alpha-x', 'value']).stderr).toContain('not in a readable Cargo workspace');
/// ```
#[test]
fn a_workspace_metadata_failure_stops_before_repository_search() {
    let repository = make_repository_root("repository-name-broken-workspace");
    add_repository_package(
        repository.path(),
        "demo",
        "alpha-x",
        "alpha-x",
        "pub fn value() -> u32 {\n    return 1;\n}\n",
    );
    let workspace: PathBuf = repository.path().join("workspace");
    fs::create_dir_all(&workspace).expect("create the broken workspace folder");
    fs::write(
        workspace.join("Cargo.toml"),
        "[workspace]\nmembers = [\"alpha-x\", \"broken\"]\nresolver = \"3\"\n",
    )
    .expect("write the broken workspace manifest");
    write_workspace_member(
        &workspace,
        "alpha-x",
        "[package]\nname = \"alpha-x\"\nversion = \"0.1.0\"\nedition = \"2024\"\n",
    );
    let broken: PathBuf = workspace.join("broken");
    fs::create_dir_all(&broken).expect("create the broken member folder");
    fs::write(broken.join("Cargo.toml"), "[package\nname = \"broken\"\n")
        .expect("write the broken member manifest");
    let output: Output = run_tool(&workspace, &["alpha-x", "value"]);
    assert_eq!(output.status.code(), Some(FAILURE_STATUS));
    assert_eq!(String::from_utf8_lossy(&output.stdout), "");
    let stderr: String = String::from_utf8_lossy(&output.stderr).into_owned();
    assert!(
        stderr.contains("cannot find package \"alpha-x\""),
        "the refusal names the requested package: {stderr}"
    );
    assert!(
        stderr.contains("not in a readable Cargo workspace"),
        "the refusal names the workspace lookup: {stderr}"
    );
    assert!(
        stderr.contains("Cargo.toml"),
        "the refusal shows Cargo's manifest error: {stderr}"
    );
}

/// What:
///     Checks that two workspace members with one name stop the lookup with Cargo's error.
/// Why:
///     Cargo refuses duplicate workspace names,
///     and that refusal must not fall through to the repository.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// expect(runTool(workspace, ['same', 'value']).stderr).toContain('same');
/// ```
#[test]
fn duplicate_workspace_names_stop_before_repository_search() {
    let repository = make_repository_root("repository-name-duplicate-workspace");
    add_repository_package(
        repository.path(),
        "demo",
        "same",
        "same",
        "pub fn value() -> u32 {\n    return 1;\n}\n",
    );
    let workspace: PathBuf = repository.path().join("workspace");
    fs::create_dir_all(&workspace).expect("create the duplicate workspace folder");
    fs::write(
        workspace.join("Cargo.toml"),
        "[workspace]\nmembers = [\"one\", \"two\"]\nresolver = \"3\"\n",
    )
    .expect("write the duplicate workspace manifest");
    for folder in ["one", "two"] {
        write_workspace_member(
            &workspace,
            folder,
            "[package]\nname = \"same\"\nversion = \"0.1.0\"\nedition = \"2024\"\n",
        );
    }
    let output: Output = run_tool(&workspace, &["same", "value"]);
    assert_eq!(output.status.code(), Some(FAILURE_STATUS));
    assert_eq!(String::from_utf8_lossy(&output.stdout), "");
    let stderr: String = String::from_utf8_lossy(&output.stderr).into_owned();
    assert!(
        stderr.contains("same"),
        "the refusal names the duplicated package: {stderr}"
    );
    assert!(
        stderr.contains("not in a readable Cargo workspace"),
        "the refusal names the workspace lookup: {stderr}"
    );
}

/// What:
///     Checks that a malformed manifest elsewhere does not block a repository lookup or hide the typo.
/// Why:
///     A half-written sibling manifest must be skipped and named only in the final not-found message.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// expect(runTool(repo, ['good-x', 'value']).stdout).toBe('7\n');
/// const missing = runTool(repo, ['goood-x', 'value']);
/// expect(missing.stderr).toContain('package/zz/bad/Cargo.toml');
/// ```
#[test]
fn a_malformed_manifest_elsewhere_is_skipped_and_named_when_nothing_matches() {
    let repository = make_repository_root("repository-name-malformed-sibling");
    add_repository_package(
        repository.path(),
        "demo",
        "good-x",
        "good-x",
        "pub fn value() -> u32 {\n    return 7;\n}\n",
    );
    let broken_folder: PathBuf = repository.path().join("package/zz/bad");
    fs::create_dir_all(&broken_folder).expect("create the broken package folder");
    let broken_manifest: PathBuf = broken_folder.join("Cargo.toml");
    fs::write(&broken_manifest, "garbage\n").expect("write the malformed manifest");
    let found: Output = run_tool(repository.path(), &["good-x", "value"]);
    assert_eq!(
        found.status.code(),
        Some(SUCCESS_STATUS),
        "rust-cli-fy failed: {}",
        String::from_utf8_lossy(&found.stderr)
    );
    assert_eq!(String::from_utf8_lossy(&found.stdout), "7\n");
    let missing: Output = run_tool(repository.path(), &["goood-x", "value"]);
    assert_eq!(missing.status.code(), Some(FAILURE_STATUS));
    assert_eq!(String::from_utf8_lossy(&missing.stdout), "");
    let stderr: String = String::from_utf8_lossy(&missing.stderr).into_owned();
    assert!(
        stderr.contains("no package named \"goood-x\""),
        "the refusal names the requested package: {stderr}"
    );
    assert!(
        stderr.contains(path_text(repository.path())) && stderr.contains("package/*/*"),
        "the refusal names the repository root and the searched package depth: {stderr}"
    );
    assert!(
        stderr.contains("searched the current Cargo workspace"),
        "the refusal names the current workspace look: {stderr}"
    );
    assert!(
        stderr.contains(path_text(&broken_manifest)),
        "the refusal names the skipped manifest: {stderr}"
    );
    assert!(
        stderr.contains("cannot parse crate manifest"),
        "the refusal names why the manifest was skipped: {stderr}"
    );
    assert!(
        stderr.contains("crate folder or its Cargo.toml"),
        "the refusal gives the path workaround: {stderr}"
    );
    assert!(
        stderr.contains("always works"),
        "the refusal says the path workaround always works: {stderr}"
    );
}

/// What:
///     Checks that a bare folder still resolves when another manifest in the repository is malformed.
/// Why:
///     A broken sibling manifest must not make the existing folder fallback unreachable.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// expect(runTool(join(repo, 'work'), ['folder-good', 'value']).stdout).toBe('8\n');
/// ```
#[test]
fn a_folder_fallback_works_when_a_repository_manifest_is_malformed() {
    let repository = make_repository_root("repository-name-folder-fallback");
    let broken_folder: PathBuf = repository.path().join("package/zz/bad");
    fs::create_dir_all(&broken_folder).expect("create the broken package folder");
    fs::write(broken_folder.join("Cargo.toml"), "garbage\n").expect("write the malformed manifest");
    let work: PathBuf = repository.path().join("work");
    make_standalone_crate_at(
        &work.join("folder-good"),
        "folder-good",
        None,
        "pub fn value() -> u32 {\n    return 8;\n}\n",
    );
    let output: Output = run_tool(&work, &["folder-good", "value"]);
    assert_eq!(
        output.status.code(),
        Some(SUCCESS_STATUS),
        "rust-cli-fy failed: {}",
        String::from_utf8_lossy(&output.stderr)
    );
    assert_eq!(String::from_utf8_lossy(&output.stdout), "8\n");
}

/// What:
///     Checks that a missing bare name names every place looked and the path workaround.
/// Why:
///     Rule `DGT` asks the not-found message to say what was searched and how to choose a path.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const missing = runTool(repo, ['no-such-name', 'value']);
/// expect(missing.stderr).toContain('no package named "no-such-name"');
/// ```
#[test]
fn a_missing_bare_name_names_workspace_repository_and_path_hint() {
    let repository = make_repository_root("repository-name-missing");
    add_repository_package(
        repository.path(),
        "demo",
        "present",
        "present",
        "pub fn value() -> u32 {\n    return 1;\n}\n",
    );
    let output: Output = run_tool(repository.path(), &["no-such-name", "value"]);
    assert_eq!(output.status.code(), Some(FAILURE_STATUS));
    assert_eq!(String::from_utf8_lossy(&output.stdout), "");
    let stderr: String = String::from_utf8_lossy(&output.stderr).into_owned();
    assert!(
        stderr.contains("no package named \"no-such-name\""),
        "the refusal names the requested package: {stderr}"
    );
    assert!(
        stderr.contains(path_text(repository.path())) && stderr.contains("package/*/*"),
        "the refusal names the repository root and searched depth: {stderr}"
    );
    assert!(
        stderr.contains("no repository manifests were skipped"),
        "the refusal says no manifest was skipped: {stderr}"
    );
    assert!(
        stderr.contains("crate folder or its Cargo.toml"),
        "the refusal gives the path workaround: {stderr}"
    );
}

/// What:
///     Checks that a process whose working folder was removed reports the current-directory failure.
/// Why:
///     The current-directory error branch must be reachable and clear before any lookup runs.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// expect(runToolInRemovedFolder().stderr).toContain('cannot read the current directory');
/// ```
#[test]
fn a_removed_current_directory_is_reported() {
    let folder = fixture_folder("removed-cwd");
    let cwd: PathBuf = folder.path().to_path_buf();
    let mut command = Command::new(BIN);
    // What: remove an inherited target folder so the fixture keeps its own.
    // Why: the refusal is checked before any generated entry is written in the fixture.
    clear_inherited_target_directory(&mut command);
    // `pre_exec` runs after fork and before exec, so the child enters the folder and removes it.
    unsafe {
        command.pre_exec(move || {
            std::env::set_current_dir(&cwd)?;
            std::fs::remove_dir(&cwd)?;
            return Ok(());
        });
    }
    let output: Output = command
        .args(["missing-name", "value"])
        .env("CARGO_NET_OFFLINE", "true")
        .output()
        .expect("start the built rust-cli-fy program");
    assert_eq!(output.status.code(), Some(FAILURE_STATUS));
    assert_eq!(String::from_utf8_lossy(&output.stdout), "");
    let stderr: String = String::from_utf8_lossy(&output.stderr).into_owned();
    assert!(
        stderr.contains("cannot read the current directory"),
        "the refusal names the current-directory failure: {stderr}"
    );
}
