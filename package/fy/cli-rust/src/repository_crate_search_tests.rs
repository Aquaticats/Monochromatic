//! What:
//!     Controls for the monorepo-root marker and the `package/*/*/Cargo.toml` name search.
//! Why:
//!     A bare package name must walk to the same root marker this repository's tools use,
//!     find every matching manifest and refuse malformed manifests by path.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! import * as repositoryCrateSearch from './repository_crate_search.ts';
//! ```

/// What:
///     Every item in `repository_crate_search.rs`.
/// Why:
///     The controls call the root finder,
///     header matcher and manifest search directly.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import * as repositoryCrateSearch from './repository_crate_search.ts';
/// ```
use super::*;
/// What:
///     `TempDir` creates a disposable repository folder and `Builder` names its prefix.
/// Why:
///     Root and manifest search controls need real folders inside Cargo's build directory.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { mkdtempSync, rmSync } from 'node:fs';
/// ```
use tempfile::{
    Builder,
    TempDir,
};

/// What:
///     Makes a disposable folder under this package's target directory.
/// Why:
///     Every control leaves no fixture behind and stays inside the build directory.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function fixtureFolder(label: string): TempDir {
///   return mkdtempSync(join(process.env.CARGO_MANIFEST_DIR!, 'target', `rust-cli-fy-${label}-`));
/// }
/// ```
fn fixture_folder(label: &str) -> TempDir {
    let target_directory: PathBuf = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("target");
    fs::create_dir_all(&target_directory).expect("create the package target folder");
    return Builder::new()
        .prefix(&format!("rust-cli-fy-{label}-"))
        .tempdir_in(&target_directory)
        .expect("make the fixture folder");
}

/// What:
///     Writes a repository marker file and a package manifest for one fixture folder.
/// Why:
///     The search controls need real manifests at the repository's fixed package depth.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function writeManifest(repo: string, relative: string, packageName: string): string {
///   const folder = join(repo, relative);
///   mkdirSync(folder, { recursive: true });
///   writeFileSync(join(folder, 'Cargo.toml'), `[package]\nname = "${packageName}"\nversion = "0.1.0"\n`);
///   return join(folder, 'Cargo.toml');
/// }
/// ```
fn write_manifest(
    repository: &Path,
    relative_folder: &str,
    package_name: &str,
) -> PathBuf {
    let folder: PathBuf = repository.join(relative_folder);
    fs::create_dir_all(&folder).expect("create the fixture package folder");
    let manifest_path: PathBuf = folder.join(CARGO_MANIFEST_NAME);
    fs::write(
        &manifest_path,
        format!("[package]\nname = \"{package_name}\"\nversion = \"0.1.0\"\n"),
    )
    .expect("write the fixture Cargo.toml");
    return manifest_path;
}

/// What:
///     Checks every accepted and refused `[monorepo]` header shape.
/// Why:
///     The matcher must agree with this repository's monorepo root marker
///     and refuse headers quoted in values or naming other tables.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// for (const line of accepted) expect(isMonorepoHeaderLine(line)).toBe(true);
/// for (const line of refused) expect(isMonorepoHeaderLine(line)).toBe(false);
/// ```
#[test]
fn the_monorepo_header_accepts_table_shapes_and_refuses_values() {
    let accepted: [&str; 8] = [
        "[monorepo]",
        "[monorepo]\r",
        "[ monorepo ]",
        "[\tmonorepo\t]",
        "  [monorepo]   ",
        "[monorepo] # workspace root",
        "[monorepo]# workspace root",
        "[monorepo ]",
    ];
    for line in accepted {
        assert!(is_monorepo_header_line(line), "accepted line: {line:?}");
    }
    let refused: [&str; 8] = [
        "[[monorepo]]",
        "[monorepo.tools]",
        "description = \"[monorepo] later\"",
        "[monorepo] extra",
        "[monorepository]",
        "[tools]",
        "",
        "[monorepo",
    ];
    for line in refused {
        assert!(!is_monorepo_header_line(line), "refused line: {line:?}");
    }
}

/// What:
///     Checks that root discovery finds the nearest `mise.toml` carrying `[monorepo]`.
/// Why:
///     A nearer `mise.toml` without the table belongs to another folder and must be skipped.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// writeFileSync(join(repo, 'mise.toml'), '[monorepo]\n');
/// writeFileSync(join(repo, 'a/b/mise.toml'), '[tools]\n');
/// expect(findRepositoryRoot(join(repo, 'a/b'))).toBe(repo);
/// ```
#[test]
fn root_discovery_skips_nearer_manifests_without_the_monorepo_table() {
    let fixture = fixture_folder("root-discovery");
    fs::write(
        fixture.path().join(MONOREPO_MANIFEST_NAME),
        "[monorepo]\r\nroot = true\r\n",
    )
    .expect("write the repository marker");
    let nested: PathBuf = fixture.path().join("a").join("b");
    fs::create_dir_all(&nested).expect("create nested fixture folders");
    fs::write(
        nested.join(MONOREPO_MANIFEST_NAME),
        "[tools]\nnode = \"24\"\n",
    )
    .expect("write the nearer non-monorepo manifest");
    assert_eq!(
        find_repository_root(&nested),
        Some(fixture.path().to_path_buf())
    );
    assert_eq!(
        find_repository_root(fixture.path()),
        Some(fixture.path().to_path_buf())
    );
}

/// What:
///     Checks that a path with no `mise.toml` marker above it has no repository root.
/// Why:
///     Repository search must report no matches outside this repository instead of failing.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// expect(findRepositoryRoot('/nonexistent-rust-cli-fy-root/child')).toBeUndefined();
/// ```
#[test]
fn root_discovery_returns_none_when_no_marker_stands_above_the_start() {
    // This path is never created; it exists only to have ancestors with no marker.
    let start = Path::new("/nonexistent-rust-cli-fy-root-for-tests/child");
    assert_eq!(find_repository_root(start), None);
}

/// What:
///     Checks that the manifest search finds only exact package names at `package/*/*/Cargo.toml`.
/// Why:
///     The repository layout is fixed at that depth,
///     and a same-prefix name or a deeper folder must not match.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// writeManifest(repo, 'package/demo/alpha', 'alpha');
/// writeManifest(repo, 'package/demo/alpha-extra', 'alpha-extra');
/// writeManifest(repo, 'package/demo/alpha/nested/deep', 'alpha');
/// writeFileSync(join(repo, 'mise.toml'), '[monorepo]\n');
/// expect(findPackageManifestsInRepository(join(repo, 'package/demo/alpha'), 'alpha')).toEqual([manifest]);
/// ```
#[test]
fn manifest_search_matches_only_exact_names_at_two_levels_below_package() {
    let fixture = fixture_folder("manifest-search");
    fs::write(fixture.path().join(MONOREPO_MANIFEST_NAME), "[monorepo]\n")
        .expect("write the repository marker");
    let alpha = write_manifest(fixture.path(), "package/demo/alpha", "alpha");
    write_manifest(fixture.path(), "package/demo/alpha-extra", "alpha-extra");
    write_manifest(fixture.path(), "package/demo/alpha/nested/deep", "alpha");
    fs::write(
        fixture.path().join("package/plain-category-file"),
        "not a folder",
    )
    .expect("write a file at category depth");
    fs::write(
        fixture.path().join("package/demo/plain-file"),
        "not a folder",
    )
    .expect("write a file at package depth");
    fs::create_dir_all(fixture.path().join("package/demo/no-manifest"))
        .expect("create a package folder without a manifest");
    let start: PathBuf = fixture.path().join("package").join("demo").join("alpha");
    let matches: Vec<PathBuf> = find_package_manifests_in_repository(&start, "alpha")
        .expect("the repository manifests parse");
    assert_eq!(matches, vec![alpha]);
}

/// What:
///     Checks that two matching manifests in different categories are both listed in sorted order.
/// Why:
///     The caller refuses an ambiguous name and must name every matching manifest.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const first = writeManifest(repo, 'package/z/dup', 'duplicate');
/// const second = writeManifest(repo, 'package/a/dup', 'duplicate');
/// expect(findPackageManifestsInRepository(repo, 'duplicate')).toEqual([second, first].sort());
/// ```
#[test]
fn manifest_search_lists_every_duplicate_in_sorted_order() {
    let fixture = fixture_folder("duplicate-search");
    fs::write(fixture.path().join(MONOREPO_MANIFEST_NAME), "[monorepo]\n")
        .expect("write the repository marker");
    let first = write_manifest(fixture.path(), "package/z/dup", "duplicate");
    let second = write_manifest(fixture.path(), "package/a/dup", "duplicate");
    let matches: Vec<PathBuf> = find_package_manifests_in_repository(fixture.path(), "duplicate")
        .expect("the repository manifests parse");
    assert_eq!(matches, vec![second, first]);
}

/// What:
///     Checks that a repository with no `package` folder has no matches.
/// Why:
///     A missing package folder is an empty repository,
///     not a filesystem error.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// expect(findPackageManifestsInRepository(repo, 'missing')).toEqual([]);
/// ```
#[test]
fn manifest_search_returns_empty_without_a_package_folder() {
    let fixture = fixture_folder("no-package-folder");
    fs::write(fixture.path().join(MONOREPO_MANIFEST_NAME), "[monorepo]\n")
        .expect("write the repository marker");
    let matches: Vec<PathBuf> = find_package_manifests_in_repository(fixture.path(), "missing")
        .expect("a missing package folder is not an error");
    assert!(matches.is_empty());
    let file_fixture = fixture_folder("package-folder-is-file");
    fs::write(
        file_fixture.path().join(MONOREPO_MANIFEST_NAME),
        "[monorepo]\n",
    )
    .expect("write the repository marker");
    fs::write(file_fixture.path().join("package"), "not a folder")
        .expect("write a file named package");
    let file_matches: Vec<PathBuf> =
        find_package_manifests_in_repository(file_fixture.path(), "missing")
            .expect("a non-folder package path is not an error");
    assert!(file_matches.is_empty());
}

/// What:
///     Checks that a manifest with invalid UTF-8 bytes is reported by path.
/// Why:
///     The search must not silently skip a manifest it cannot read as text.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// writeFileSync(join(repo, 'package/demo/invalid-bytes/Cargo.toml'), Buffer.from([0xff]));
/// expect(() => findPackageManifestsInRepository(repo, 'x')).toThrow(/invalid-bytes/);
/// ```
#[test]
fn manifest_search_reports_a_manifest_with_invalid_utf8() {
    let fixture = fixture_folder("invalid-utf8-manifest");
    fs::write(fixture.path().join(MONOREPO_MANIFEST_NAME), "[monorepo]\n")
        .expect("write the repository marker");
    let folder: PathBuf = fixture.path().join("package/demo/invalid-bytes");
    fs::create_dir_all(&folder).expect("create the invalid manifest folder");
    let manifest_path: PathBuf = folder.join(CARGO_MANIFEST_NAME);
    fs::write(&manifest_path, [0xffu8, 0xfeu8]).expect("write invalid UTF-8 bytes");
    let error = find_package_manifests_in_repository(fixture.path(), "x")
        .expect_err("the invalid UTF-8 manifest is refused");
    assert!(error.to_string().contains("cannot read crate manifest"));
    assert!(error.to_string().contains("invalid-bytes"));
}

/// What:
///     Checks that only a string `[package] name` is read from a parsed manifest.
/// Why:
///     A workspace table,
///     a missing name and a non-string name all yield no package name.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// expect(manifestPackageName(parseToml('[workspace]\n'))).toBeUndefined();
/// expect(manifestPackageName(parseToml('[package]\nversion="0.1.0"\n'))).toBeUndefined();
/// expect(manifestPackageName(parseToml('[package]\nname=42\n'))).toBeUndefined();
/// expect(manifestPackageName(parseToml('[package]\nname="alpha"\n'))).toBe('alpha');
/// ```
#[test]
fn manifest_package_name_reads_only_a_string_package_name() {
    let workspace: toml::Value =
        toml::from_str("[workspace]\n").expect("the workspace table parses");
    assert_eq!(manifest_package_name(&workspace), None);
    let missing: toml::Value =
        toml::from_str("[package]\nversion = \"0.1.0\"\n").expect("the package table parses");
    assert_eq!(manifest_package_name(&missing), None);
    let numeric: toml::Value =
        toml::from_str("[package]\nname = 42\n").expect("the numeric name parses");
    assert_eq!(manifest_package_name(&numeric), None);
    let named: toml::Value =
        toml::from_str("[package]\nname = \"alpha\"\n").expect("the named package parses");
    assert_eq!(manifest_package_name(&named), Some("alpha"));
}

/// What:
///     Checks that a manifest without a package name is skipped and a malformed one is refused by path.
/// Why:
///     A non-package manifest cannot match,
///     while a broken manifest must be reported instead of silently hiding a crate.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// writeFileSync(join(repo, 'package/demo/unparsable/Cargo.toml'), '[package\n');
/// expect(() => findPackageManifestsInRepository(repo, 'x')).toThrow(/package\/demo\/unparsable/);
/// ```
#[test]
fn manifest_search_skips_a_nameless_manifest_and_reports_a_malformed_one() {
    let fixture = fixture_folder("malformed-manifest");
    fs::write(fixture.path().join(MONOREPO_MANIFEST_NAME), "[monorepo]\n")
        .expect("write the repository marker");
    let nameless_folder: PathBuf = fixture.path().join("package/demo/nameless");
    fs::create_dir_all(&nameless_folder).expect("create the nameless package folder");
    fs::write(
        nameless_folder.join(CARGO_MANIFEST_NAME),
        "[package]\nversion = \"0.1.0\"\n",
    )
    .expect("write the nameless manifest");
    let valid = write_manifest(fixture.path(), "package/demo/valid", "valid");
    let matches: Vec<PathBuf> = find_package_manifests_in_repository(fixture.path(), "valid")
        .expect("a nameless manifest is skipped");
    assert_eq!(matches, vec![valid]);
    let malformed_folder: PathBuf = fixture.path().join("package/demo/malformed");
    fs::create_dir_all(&malformed_folder).expect("create the malformed package folder");
    let malformed_manifest: PathBuf = malformed_folder.join(CARGO_MANIFEST_NAME);
    fs::write(&malformed_manifest, "[package\nname = \"broken\"\n")
        .expect("write the malformed manifest");
    let error = find_package_manifests_in_repository(fixture.path(), "valid")
        .expect_err("the malformed manifest is refused");
    assert!(error.to_string().contains("cannot parse crate manifest"));
    assert!(error.to_string().contains("malformed"));
}

/// What:
///     Checks that the search returns no matches outside a repository marker.
/// Why:
///     A folder with no repository root must behave like a repository with no matching package.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// expect(findPackageManifestsInRepository('/nonexistent-rust-cli-fy-root/child', 'x')).toEqual([]);
/// ```
#[test]
fn manifest_search_returns_empty_without_a_repository_root() {
    let start = Path::new("/nonexistent-rust-cli-fy-root-for-tests/child");
    let matches: Vec<PathBuf> =
        find_package_manifests_in_repository(start, "missing").expect("no root is no error");
    assert!(matches.is_empty());
}
