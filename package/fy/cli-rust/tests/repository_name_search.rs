//! What:
//!     Real-call controls for finding a bare package name in this repository's package manifests.
//! Why:
//!     The repository root has no Cargo workspace,
//!     so the search must find one package,
//!     prefer a workspace match and refuse an ambiguous repository name.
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
///     `fs` creates the workspace and malformed-manifest fixture shapes.
/// Why:
///     Workspace precedence and parse failures need exact manifests.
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
///     `Output` holds the tool's streams and exit status.
/// Why:
///     Every control asserts on stdout,
///     stderr and the exact exit code.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // { status: number | null; stdout: string; stderr: string }
/// ```
use std::process::Output;
/// What:
///     The shared repository and package fixture builders and tool runner.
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
    add_repository_package,
    generate_lockfile,
    make_repository_root,
    repo_root,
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
///     Checks that a bare package name absent from the workspace is found in the repository.
/// Why:
///     This is the owner's requested call from the repository root.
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
///     The tool must not pick an arbitrary crate when the repository name is ambiguous.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// expect(output.status).toBe(1);
/// expect(output.stderr).toContain('more than one package named "duplicate"');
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
}

/// What:
///     Checks that a package in the current Cargo workspace wins over a repository package of that name.
/// Why:
///     The workspace is the caller's own project and keeps its precedence.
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
///     Checks that a malformed repository manifest fails the lookup and names its path.
/// Why:
///     The search must report a manifest it cannot parse instead of silently missing the crate.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// expect(output.stderr).toContain('cannot parse crate manifest');
/// expect(output.stderr).toContain('package/demo/broken/Cargo.toml');
/// ```
#[test]
fn a_malformed_repository_manifest_is_reported_by_path() {
    let repository = make_repository_root("repository-name-malformed");
    let broken_folder: PathBuf = repository.path().join("package/demo/broken");
    fs::create_dir_all(&broken_folder).expect("create the broken package folder");
    let broken_manifest: PathBuf = broken_folder.join("Cargo.toml");
    fs::write(&broken_manifest, "[package\nname = \"broken\"\n")
        .expect("write the malformed manifest");
    let output: Output = run_tool(repository.path(), &["broken", "value"]);
    assert_eq!(output.status.code(), Some(FAILURE_STATUS));
    assert_eq!(String::from_utf8_lossy(&output.stdout), "");
    let stderr: String = String::from_utf8_lossy(&output.stderr).into_owned();
    assert!(
        stderr.contains("cannot parse crate manifest"),
        "the refusal names the parse failure: {stderr}"
    );
    assert!(
        stderr.contains(path_text(&broken_manifest)),
        "the refusal names the malformed manifest: {stderr}"
    );
}

/// What:
///     Checks that a missing bare name from the real repository root is refused plainly.
/// Why:
///     The repository root has no Cargo workspace,
///     so the refusal must come from the skipped workspace lookup without a cargo error.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// expect(runTool(repo, ['missing-repository-package', 'value']).stderr).toContain('not in a readable Cargo workspace');
/// ```
#[test]
fn a_missing_bare_name_at_the_repository_root_is_refused() {
    let output: Output = run_tool(
        &repo_root(),
        &["no-such-repository-package-9f8e7d6c", "value"],
    );
    assert_eq!(output.status.code(), Some(FAILURE_STATUS));
    assert_eq!(String::from_utf8_lossy(&output.stdout), "");
    let stderr: String = String::from_utf8_lossy(&output.stderr).into_owned();
    assert!(
        stderr.contains("no-such-repository-package-9f8e7d6c"),
        "the refusal names the missing package: {stderr}"
    );
    assert!(
        stderr.contains("not in a readable Cargo workspace"),
        "the refusal names the workspace lookup: {stderr}"
    );
    assert!(
        stderr.contains("no Cargo.toml at or above"),
        "the refusal names the skipped workspace lookup: {stderr}"
    );
}
