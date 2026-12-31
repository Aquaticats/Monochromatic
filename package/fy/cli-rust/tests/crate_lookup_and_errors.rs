//! What:
//!     Real-call controls for crate lookup,
//!     lock policy and reported tool failures.
//! Why:
//!     Workspace names,
//!     missing paths,
//!     missing locks,
//!     changed dependency versions,
//!     and refusal paths all fail before a call can run,
//!     with a plain nonzero answer.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // crate-lookup-and-errors.test.ts: spawn the built rust-cli-fy against fixtures and check refusals
//! ```

use monochromatic_empty_home as _;

/// What:
///     Fixture builders and the tool runner shared by the integration tests.
/// Why:
///     Every control needs a disposable crate or workspace and a real process invocation.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import * as support from './support/mod.ts';
/// ```
mod support;

/// What:
///     `fs` writes hand-built fixture manifests and sources in error cases.
/// Why:
///     Missing locks,
///     missing manifests and stale dependency versions need exact fixture shapes.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { mkdirSync, writeFileSync } from 'node:fs';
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
///     `Output` holds a process's streams and status.
/// Why:
///     Every refusal is checked through the real exit code,
///     stdout and stderr.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // { status: number | null; stdout: string; stderr: string }
/// ```
use std::process::Output;
/// What:
///     The shared fixture builders,
///     statuses and tool runner.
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
    make_binary_only_crate,
    make_standalone_crate,
    make_workspace_with_member,
    run_tool,
};

/// What:
///     Runs the tool with fixture paths converted to UTF-8 strings.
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
///     Checks that a bare package name is looked up in the current Cargo workspace.
/// Why:
///     Cargo metadata of the workspace must still answer before repository search runs.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// expect(runTool(workspace, ['workspace-member', 'answer']).stdout).toBe('11\n');
/// ```
#[test]
fn a_bare_package_name_is_found_in_the_current_workspace() {
    let workspace = make_workspace_with_member(
        "workspace-member",
        "workspace-member",
        "pub fn answer() -> u32 {\n    return 11;\n}\n",
    );
    let output: Output = run_tool(workspace.path(), &["workspace-member", "answer"]);
    assert_eq!(
        output.status.code(),
        Some(SUCCESS_STATUS),
        "rust-cli-fy failed: {}",
        String::from_utf8_lossy(&output.stderr)
    );
    assert_eq!(String::from_utf8_lossy(&output.stdout), "11\n");
    assert_eq!(String::from_utf8_lossy(&output.stderr), "");
}

/// What:
///     Checks that a bare package name absent from the current workspace is refused.
/// Why:
///     A missing package must name the workspace and the requested name.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// expect(output.status).toBe(1);
/// expect(output.stderr).toContain('no package named "missing-package"');
/// ```
#[test]
fn a_missing_bare_package_name_is_refused() {
    let workspace = make_workspace_with_member(
        "workspace-member-missing",
        "workspace-member",
        "pub fn answer() -> u32 {\n    return 11;\n}\n",
    );
    let output: Output = run_tool(workspace.path(), &["missing-package", "answer"]);
    assert_eq!(output.status.code(), Some(FAILURE_STATUS));
    assert_eq!(String::from_utf8_lossy(&output.stdout), "");
    let stderr: String = String::from_utf8_lossy(&output.stderr).into_owned();
    assert!(
        stderr.contains("no package named \"missing-package\""),
        "the refusal names the missing package: {stderr}"
    );
}

/// What:
///     Checks that bare-name lookup explains a Cargo workspace metadata failure.
/// Why:
///     A broken or absent workspace manifest must be reported instead of treated as no match.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// expect(output.stderr).toContain('not in a readable Cargo workspace');
/// ```
#[test]
fn a_bare_name_where_cargo_metadata_fails_is_refused() {
    let folder = fixture_folder("broken-workspace");
    fs::write(
        folder.path().join("Cargo.toml"),
        "[package\nname = \"broken\"\n",
    )
    .expect("write the malformed manifest");
    let output: Output = run_tool(folder.path(), &["plain-name", "answer"]);
    assert_eq!(output.status.code(), Some(FAILURE_STATUS));
    assert_eq!(String::from_utf8_lossy(&output.stdout), "");
    let stderr: String = String::from_utf8_lossy(&output.stderr).into_owned();
    assert!(
        stderr.contains("not in a readable Cargo workspace"),
        "the refusal names the workspace lookup failure: {stderr}"
    );
}

/// What:
///     Checks that a missing manifest path is refused with its path.
/// Why:
///     A path-shaped crate word must not fall through to package-name lookup.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// expect(output.stderr).toContain('cannot read crate manifest');
/// ```
#[test]
fn a_missing_crate_path_is_refused() {
    let folder = fixture_folder("missing-path");
    let missing = folder.path().join("missing").join("Cargo.toml");
    let output: Output = run_tool(folder.path(), &[path_text(&missing), "value"]);
    assert_eq!(output.status.code(), Some(FAILURE_STATUS));
    assert_eq!(String::from_utf8_lossy(&output.stdout), "");
    let stderr: String = String::from_utf8_lossy(&output.stderr).into_owned();
    assert!(
        stderr.contains("cannot read crate manifest"),
        "the refusal names the manifest read: {stderr}"
    );
    assert!(
        stderr.contains("missing/Cargo.toml"),
        "the refusal names the missing path: {stderr}"
    );
}

/// What:
///     Checks that an existing folder with no Cargo.toml is refused.
/// Why:
///     A crate folder must hold a manifest,
///     and the refusal must name Cargo.toml.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// expect(output.stderr).toContain('Cargo.toml');
/// ```
#[test]
fn a_folder_without_a_manifest_is_refused() {
    let folder = fixture_folder("empty-folder");
    let output: Output = run_tool(folder.path(), &[path_text(folder.path()), "value"]);
    assert_eq!(output.status.code(), Some(FAILURE_STATUS));
    let stderr: String = String::from_utf8_lossy(&output.stderr).into_owned();
    assert!(
        stderr.contains("Cargo.toml"),
        "the refusal names the missing manifest: {stderr}"
    );
}

/// What:
///     Checks that a package with only a binary target is refused.
/// Why:
///     A callable function lives in a library target named by Cargo metadata.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// expect(output.stderr).toContain('has no library target to call');
/// ```
#[test]
fn a_crate_without_library_target_is_refused() {
    let folder = make_binary_only_crate("binary-only");
    let manifest: PathBuf = folder.path().join("Cargo.toml");
    let output: Output = run_tool(folder.path(), &[path_text(&manifest), "main"]);
    assert_eq!(output.status.code(), Some(FAILURE_STATUS));
    assert_eq!(String::from_utf8_lossy(&output.stdout), "");
    let stderr: String = String::from_utf8_lossy(&output.stderr).into_owned();
    assert!(
        stderr.contains("has no library target to call"),
        "the refusal names the missing library target: {stderr}"
    );
}

/// What:
///     Checks that a virtual workspace root manifest is refused rather than calling a member.
/// Why:
///     The manifest path must name a package that owns the requested library.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// expect(output.stderr).toContain('does not name a package');
/// ```
#[test]
fn a_workspace_root_manifest_without_a_package_is_refused() {
    let workspace = make_workspace_with_member(
        "workspace-root-manifest",
        "workspace-member",
        "pub fn answer() -> u32 {\n    return 11;\n}\n",
    );
    let root_manifest: PathBuf = workspace.path().join("Cargo.toml");
    let output: Output = run_tool(workspace.path(), &[path_text(&root_manifest), "answer"]);
    assert_eq!(output.status.code(), Some(FAILURE_STATUS));
    let stderr: String = String::from_utf8_lossy(&output.stderr).into_owned();
    assert!(
        stderr.contains("does not name a package"),
        "the refusal names the non-package manifest: {stderr}"
    );
}

/// What:
///     Checks that an invalid function path is refused before any entry is created.
/// Why:
///     Bad characters must not reach generated Rust source or start a build.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// expect(output.stderr).toContain('invalid function path');
/// expect(existsSync(join(folder, 'target/rust-cli-fy'))).toBe(false);
/// ```
#[test]
fn an_invalid_function_path_is_refused_before_building() {
    let folder = make_standalone_crate(
        "invalid-function",
        "invalid-function",
        None,
        "pub fn greet() -> u32 {\n    return 1;\n}\n",
    );
    let manifest: PathBuf = folder.path().join("Cargo.toml");
    let output: Output = run_tool(folder.path(), &[path_text(&manifest), "greet;bad"]);
    assert_eq!(output.status.code(), Some(FAILURE_STATUS));
    assert_eq!(String::from_utf8_lossy(&output.stdout), "");
    let stderr: String = String::from_utf8_lossy(&output.stderr).into_owned();
    assert!(
        stderr.contains("invalid function path"),
        "the refusal names the invalid function path: {stderr}"
    );
    assert!(
        !folder.path().join("target/rust-cli-fy").exists(),
        "no generated entry was created before path validation"
    );
}

/// What:
///     Checks that a package with no Cargo.lock is refused with the missing lock named.
/// Why:
///     The tool copies the called crate's lock;
///     a missing lock cannot pin dependency versions.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// expect(output.stderr).toContain('has no Cargo.lock');
/// expect(output.stderr).toContain('cargo generate-lockfile');
/// expect(existsSync(join(folder, 'target/rust-cli-fy'))).toBe(false);
/// ```
#[test]
fn a_crate_without_a_cargo_lock_is_refused() {
    let folder = fixture_folder("missing-lock");
    let manifest: String = String::from(
        "[package]\nname = \"missing-lock\"\nversion = \"0.1.0\"\nedition = \"2024\"\n\n[workspace]\n",
    );
    fs::write(folder.path().join("Cargo.toml"), manifest).expect("write the fixture manifest");
    fs::create_dir_all(folder.path().join("src")).expect("create the fixture src folder");
    fs::write(
        folder.path().join("src/lib.rs"),
        "pub fn value() -> u32 { return 1; }\n",
    )
    .expect("write the fixture library source");
    let manifest_path: PathBuf = folder.path().join("Cargo.toml");
    let output: Output = run_tool(folder.path(), &[path_text(&manifest_path), "value"]);
    assert_eq!(output.status.code(), Some(FAILURE_STATUS));
    assert_eq!(String::from_utf8_lossy(&output.stdout), "");
    let stderr: String = String::from_utf8_lossy(&output.stderr).into_owned();
    assert!(
        stderr.contains("has no Cargo.lock"),
        "the refusal names the missing lockfile: {stderr}"
    );
    assert!(
        stderr.contains("cargo generate-lockfile"),
        "the refusal gives the lockfile fix: {stderr}"
    );
    assert!(
        !folder.path().join("target/rust-cli-fy").exists(),
        "no entry guard was created before the lock check"
    );
}

/// What:
///     Checks that a dependency version changed outside the crate's lock is refused before the call runs.
/// Why:
///     Generated resolution must not run the function with a version the crate's lock does not pin.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// expect(output.status).toBe(1);
/// expect(output.stdout).toBe('');
/// expect(output.stderr).toContain('not pinned in the called crate\'s Cargo.lock');
/// ```
#[test]
fn a_changed_dependency_version_is_refused_by_the_lock_policy() {
    let root = fixture_folder("changed-dependency");
    let dependency_folder: PathBuf = root.path().join("dep-lib");
    fs::create_dir_all(dependency_folder.join("src")).expect("create the dependency source folder");
    fs::write(
        dependency_folder.join("Cargo.toml"),
        "[package]\nname = \"dep-lib\"\nversion = \"0.1.0\"\nedition = \"2024\"\n\n[workspace]\n",
    )
    .expect("write the dependency manifest");
    fs::write(
        dependency_folder.join("src/lib.rs"),
        "pub fn value() -> u32 {\n    return 3;\n}\n",
    )
    .expect("write the dependency source");
    let caller_folder: PathBuf = root.path().join("caller-lib");
    fs::create_dir_all(caller_folder.join("src")).expect("create the caller source folder");
    fs::write(
        caller_folder.join("Cargo.toml"),
        "[package]\nname = \"caller-lib\"\nversion = \"0.1.0\"\nedition = \"2024\"\n\n[workspace]\n\n[dependencies]\ndep-lib = { path = \"../dep-lib\" }\n",
    )
    .expect("write the caller manifest");
    fs::write(
        caller_folder.join("src/lib.rs"),
        "pub fn value() -> u32 {\n    return dep_lib::value();\n}\n",
    )
    .expect("write the caller source");
    let caller_manifest: PathBuf = caller_folder.join("Cargo.toml");
    generate_lockfile(&caller_manifest);
    fs::write(
        dependency_folder.join("Cargo.toml"),
        "[package]\nname = \"dep-lib\"\nversion = \"0.1.1\"\nedition = \"2024\"\n\n[workspace]\n",
    )
    .expect("move the dependency manifest to a newer version than the caller lock");
    let output: Output = run_tool(root.path(), &[path_text(&caller_manifest), "value"]);
    assert_eq!(output.status.code(), Some(FAILURE_STATUS));
    assert_eq!(String::from_utf8_lossy(&output.stdout), "");
    let stderr: String = String::from_utf8_lossy(&output.stderr).into_owned();
    assert!(
        stderr.contains("not pinned in the called crate's Cargo.lock"),
        "the refusal names the lock policy: {stderr}"
    );
    assert!(
        stderr.contains("dep-lib 0.1.1"),
        "the refusal names the changed package and version: {stderr}"
    );
}

/// What:
///     Checks that a wrong function name reaches the compiler and its diagnostic is reported.
/// Why:
///     Rustc names the missing function;
///     the tool must surface the build failure and exit nonzero.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// expect(output.status).toBe(1);
/// expect(output.stderr).toContain('cannot find function');
/// ```
#[test]
fn a_missing_function_name_is_a_compiler_error() {
    let folder = make_standalone_crate(
        "missing-function",
        "missing-function",
        None,
        "pub fn present() -> u32 {\n    return 1;\n}\n",
    );
    let manifest: PathBuf = folder.path().join("Cargo.toml");
    let output: Output = run_tool(folder.path(), &[path_text(&manifest), "missing_function"]);
    assert_eq!(output.status.code(), Some(FAILURE_STATUS));
    assert_eq!(String::from_utf8_lossy(&output.stdout), "");
    let stderr: String = String::from_utf8_lossy(&output.stderr).into_owned();
    assert!(
        stderr.contains("cannot find function"),
        "the compiler diagnostic reaches standard error: {stderr}"
    );
    assert!(
        stderr.contains("missing_function"),
        "the diagnostic names the missing function: {stderr}"
    );
}
