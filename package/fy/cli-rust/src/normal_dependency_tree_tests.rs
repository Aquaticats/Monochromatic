//! What:
//!     Controls for parsing `cargo tree` package lines and finding workspace root manifests.
//! Why:
//!     A tab in a path or a proc-macro marker must not drop a local manifest from the cache key.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! import * as normalDependencyTree from './normal_dependency_tree.ts';
//! ```

/// What:
///     Every item in `normal_dependency_tree.rs`.
/// Why:
///     The controls call the tree parser and workspace root lookup directly.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import * as normalDependencyTree from './normal_dependency_tree.ts';
/// ```
use super::*;
/// What:
///     `fs` creates manifest files for parser and workspace root controls.
///     Its sibling `File` would manage a stream instead of writing small fixtures.
/// Why:
///     The parser checks whether a local source path holds a Cargo.toml.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { mkdirSync, writeFileSync } from 'node:fs';
/// ```
use std::fs;

/// What:
///     Creates one disposable folder under this package's target directory.
/// Why:
///     Parser and workspace fixtures need paths whose local manifests exist and clean up on drop.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function fixtureFolder(label: string): TempDir {
///   return mkdtempSync(join(packageTarget, `rust-cli-fy-${label}-`));
/// }
/// ```
fn fixture_folder(label: &str) -> tempfile::TempDir {
    // `target_directory` is this package's target folder used by other unit fixture folders.
    let target_directory = std::path::PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("target");
    std::fs::create_dir_all(&target_directory).expect("create package target folder");
    // `prefix` names this fixture family for cleanup and failure diagnosis.
    let prefix: String = format!("normal-dependency-tree-{label}-");
    return tempfile::Builder::new()
        .prefix(&prefix)
        .tempdir_in(&target_directory)
        .expect("make the normal-dependency-tree fixture folder");
}

/// What:
///     Writes a minimal Cargo package manifest at a chosen folder.
/// Why:
///     The parser and workspace root lookup read the manifest file.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function writeManifest(folder: string, text: string): void {
///   mkdirSync(folder, { recursive: true });
///   writeFileSync(join(folder, 'Cargo.toml'), text);
/// }
/// ```
fn write_manifest(
    folder: &Path,
    text: &str,
) {
    fs::create_dir_all(folder).expect("create fixture folder");
    fs::write(folder.join("Cargo.toml"), text).expect("write fixture manifest");
}

/// What:
///     Checks that a tab inside a local path and a proc-macro marker both keep the local manifest.
/// Why:
///     Splitting at the first tab or before the proc-macro marker would silently drop the manifest from the key.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const path = join(fixture, 'lib\\tb');
/// const [pkg] = parseTreePackages(`fx-pm v0.1.0 (proc-macro) (${path})\\tdefault,rt`)!;
/// expect(pkg.localManifest).toBe(join(path, 'Cargo.toml'));
/// ```
#[test]
fn a_tab_in_a_path_and_a_proc_macro_marker_keep_the_local_manifest() {
    let folder = fixture_folder("tab-path");
    // `dependency_folder` is a local package folder whose name contains a tab.
    let dependency_folder: PathBuf = folder.path().join("lib\tb");
    write_manifest(
        &dependency_folder,
        "[package]\nname = \"fx-pm\"\nversion = \"0.1.0\"\n",
    );
    // `line` is one cargo tree package line with a proc-macro marker, tab path and enabled features.
    let line: String = format!(
        "fx-pm v0.1.0 (proc-macro) ({})\tdefault,rt\n",
        dependency_folder.display()
    );
    // `packages` holds the parsed package line.
    let packages: Vec<TreePackage> = parse_tree_packages(&line).expect("the package line parses");
    assert_eq!(packages.len(), 1);
    assert_eq!(packages[0].name, "fx-pm");
    assert_eq!(packages[0].version, "0.1.0");
    assert_eq!(
        packages[0].features,
        vec![String::from("default"), String::from("rt")]
    );
    assert_eq!(
        packages[0].local_manifest,
        Some(dependency_folder.join("Cargo.toml"))
    );
}

/// What:
///     Checks that a path containing spaces and parentheses stays one source path.
/// Why:
///     Finding the source at the first parenthesis pair would truncate such a path.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const path = join(fixture, 'my crate (copy)');
/// const [pkg] = parseTreePackages(`fx v0.1.0 (${path})\\t`)!;
/// expect(pkg.localManifest).toBe(join(path, 'Cargo.toml'));
/// expect(pkg.features).toEqual([]);
/// ```
#[test]
fn a_path_with_spaces_and_parentheses_keeps_the_local_manifest() {
    let folder = fixture_folder("spaced-path");
    // `dependency_folder` is a local package folder with spaces and parentheses in its name.
    let dependency_folder: PathBuf = folder.path().join("my crate (copy)");
    write_manifest(
        &dependency_folder,
        "[package]\nname = \"fx\"\nversion = \"0.1.0\"\n",
    );
    // `line` is one cargo tree package line with an empty feature field.
    let line: String = format!("fx v0.1.0 ({})\t\n", dependency_folder.display());
    // `packages` holds the parsed package line.
    let packages: Vec<TreePackage> = parse_tree_packages(&line).expect("the package line parses");
    assert_eq!(packages.len(), 1);
    assert!(packages[0].features.is_empty());
    assert_eq!(
        packages[0].local_manifest,
        Some(dependency_folder.join("Cargo.toml"))
    );
}

/// What:
///     Checks the tree parser refuses malformed package lines and keeps registry sources non-local.
/// Why:
///     A malformed tree must be reported instead of turning a missing source into a cache input.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// expect(parseTreePackages('tokio')).toBeUndefined();
/// const [tokio] = parseTreePackages('tokio v1.0.0\\t')!;
/// expect(tokio.localManifest).toBeUndefined();
/// ```
#[test]
fn a_registry_package_has_no_local_manifest_and_malformed_lines_are_refused() {
    assert!(parse_tree_packages("tokio").is_none());
    assert!(parse_tree_packages("tokio v1.0.0 (unclosed").is_none());
    // `packages` holds a registry package with no source parentheses.
    let packages: Vec<TreePackage> = parse_tree_packages("tokio v1.0.0\tdefault,rt\n")
        .expect("the registry package line parses");
    assert_eq!(packages.len(), 1);
    assert_eq!(packages[0].version, "1.0.0");
    assert_eq!(
        packages[0].features,
        vec![String::from("default"), String::from("rt")]
    );
    assert!(packages[0].local_manifest.is_none());
}

/// What:
///     Checks `local_manifest_from_spec` finds only existing absolute local package manifests.
/// Why:
///     A git or registry source text must never become a filesystem cache key input.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const path = join(fixture, 'lib\\tb');
/// expect(localManifestFromSpec(`fx v0.1.0 (${path})`)).toBe(join(path, 'Cargo.toml'));
/// expect(localManifestFromSpec('tokio v1.0.0')).toBeUndefined();
/// expect(localManifestFromSpec('tokio v1.0.0 (https://example.invalid/tokio)')).toBeUndefined();
/// ```
#[test]
fn local_manifest_from_spec_accepts_only_existing_absolute_sources() {
    let folder = fixture_folder("leading-source");
    // `dependency_folder` is a local package folder whose name contains a tab.
    let dependency_folder: PathBuf = folder.path().join("lib\tb");
    write_manifest(
        &dependency_folder,
        "[package]\nname = \"fx\"\nversion = \"0.1.0\"\n",
    );
    // `spec` is a cargo tree package field pointing at the local folder.
    let spec: String = format!("fx v0.1.0 ({})", dependency_folder.display());
    assert_eq!(
        local_manifest_from_spec(&spec),
        Some(dependency_folder.join("Cargo.toml"))
    );
    assert!(local_manifest_from_spec("tokio v1.0.0").is_none());
    assert!(local_manifest_from_spec("tokio v1.0.0 (https://example.invalid/tokio)").is_none());
    assert!(local_manifest_from_spec("fx v0.1.0 (/missing/path/for/normal-tree-test)").is_none());
}

/// What:
///     Checks an explicit `package.workspace` path overrides a nearer ancestor workspace manifest.
/// Why:
///     A package can declare another workspace root,
///     and its manifest must be the workspace key input.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// expect(workspaceRootManifestFor(join(fixture, 'nested/member/Cargo.toml')))
///   .toBe(join(fixture, 'explicit/Cargo.toml'));
/// ```
#[test]
fn an_explicit_package_workspace_override_wins_over_an_ancestor_workspace() {
    let folder = fixture_folder("workspace-override");
    // `ancestor_manifest` is a workspace root above the package.
    let ancestor_manifest: PathBuf = folder.path().join("Cargo.toml");
    write_manifest(folder.path(), "[workspace]\nmembers = [\"nested\"]\n");
    // `explicit_manifest` is the workspace root named by the package's workspace field.
    let explicit_folder: PathBuf = folder.path().join("explicit");
    let explicit_manifest: PathBuf = explicit_folder.join("Cargo.toml");
    write_manifest(&explicit_folder, "[workspace]\nmembers = []\n");
    // `member_folder` holds the package manifest with the explicit relative workspace path.
    let member_folder: PathBuf = folder.path().join("nested").join("member");
    let member_manifest: PathBuf = member_folder.join("Cargo.toml");
    write_manifest(
        &member_folder,
        "[package]\nname = \"member\"\nversion = \"0.1.0\"\nedition = \"2024\"\nworkspace = \"../../explicit\"\n",
    );
    assert_ne!(ancestor_manifest, explicit_manifest);
    // `resolved` and `expected` are canonical paths so the relative workspace spelling matches.
    let resolved = workspace_root_manifest_for(&member_manifest)
        .expect("the explicit workspace root is found");
    let expected = fs::canonicalize(&explicit_manifest).expect("canonicalize the explicit root");
    assert_eq!(
        fs::canonicalize(resolved).expect("canonicalize the resolved root"),
        expected
    );
}

/// What:
///     Checks a standalone package without a workspace table uses its own manifest as root.
/// Why:
///     A standalone crate is its own workspace key input.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// expect(workspaceRootManifestFor(join(fixture, 'standalone/Cargo.toml')))
///   .toBe(join(fixture, 'standalone/Cargo.toml'));
/// ```
#[test]
fn a_standalone_package_is_its_own_workspace_root() {
    // `folder` lives outside this package workspace so no ancestor Cargo.toml governs the fixture.
    let folder = tempfile::Builder::new()
        .prefix("normal-dependency-tree-standalone-")
        .tempdir()
        .expect("make the standalone workspace fixture folder");
    // `standalone_folder` holds a package without a workspace table.
    let standalone_folder: PathBuf = folder.path().join("standalone");
    let standalone_manifest: PathBuf = standalone_folder.join("Cargo.toml");
    write_manifest(
        &standalone_folder,
        "[package]\nname = \"standalone\"\nversion = \"0.1.0\"\nedition = \"2024\"\n",
    );
    assert_eq!(
        workspace_root_manifest_for(&standalone_manifest),
        Some(standalone_manifest)
    );
}
