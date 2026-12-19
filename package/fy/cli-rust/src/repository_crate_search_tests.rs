//! What:
//!     Controls for the monorepo-root marker and the `package/*/*/Cargo.toml` name search.
//! Why:
//!     A bare package name must walk to the TypeScript `MISE_MONOREPO` root marker,
//!     find every matching manifest,
//!     skip unreadable or unparsable manifests,
//!     and report them for the final not-found message.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! import * as repositoryCrateSearch from './repository_crate_search.ts';
//! ```

/// What:
///     Every item in `repository_crate_search.rs`.
/// Why:
///     The controls call the root finder,
///     header matcher,
///     sorter and manifest search directly.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import * as repositoryCrateSearch from './repository_crate_search.ts';
/// ```
use super::*;
/// What:
///     `PermissionsExt` adds `from_mode` to the standard permissions value.
/// Why:
///     Unreadable manifest and folder controls set modes that refuse this user.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { chmodSync } from 'node:fs';
/// ```
use std::os::unix::fs::PermissionsExt;
/// What:
///     `symlink` creates a symbolic link between two fixture paths.
/// Why:
///     The search must not count a symbolic link to a package as a second package.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { symlinkSync } from 'node:fs';
/// ```
use std::os::unix::fs::symlink;
/// What:
///     `Builder` names the prefix of a disposable folder and `TempDir` removes it on drop.
/// Why:
///     Search controls need real folders inside Cargo's build directory.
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
///     Places a readable marker at one fixture repository root.
/// Why:
///     Each fixture repository stops the upward root walk inside Cargo's build directory.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function writeMarker(repo: string): void { writeFileSync(join(repo, 'mise.toml'), '[monorepo]\n'); }
/// ```
fn write_marker(repository: &Path) {
    fs::write(repository.join(MONOREPO_MANIFEST_NAME), "[monorepo]\n")
        .expect("write the repository marker");
}

/// What:
///     Changes one path's mode and returns the previous permissions.
/// Why:
///     Permission controls must restore the mode before the fixture folder is removed.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function setMode(path: string, mode: number): number { const previous = statSync(path).mode; chmodSync(path, mode); return previous; }
/// ```
fn set_mode(
    path: &Path,
    mode: u32,
) -> fs::Permissions {
    let previous: fs::Permissions = fs::metadata(path)
        .expect("read the fixture metadata")
        .permissions();
    let mode_value: fs::Permissions = fs::Permissions::from_mode(mode);
    fs::set_permissions(path, mode_value).expect("set the fixture mode");
    return previous;
}

/// What:
///     Checks every accepted and refused `[monorepo]` header shape.
/// Why:
///     The matcher must agree with the TypeScript `MISE_MONOREPO` root marker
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
///     Repository search must report no root outside this repository instead of failing.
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
/// expect(searchRepositoryForPackage(join(repo, 'package/demo/alpha'), 'alpha').matches).toEqual([manifest]);
/// ```
#[test]
fn manifest_search_matches_only_exact_names_at_two_levels_below_package() {
    let fixture = fixture_folder("manifest-search");
    write_marker(fixture.path());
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
    let result: RepositorySearch = search_repository_for_package(&start, "alpha");
    assert_eq!(result.repository_root, Some(fixture.path().to_path_buf()));
    assert_eq!(result.matches, vec![alpha]);
    assert!(result.skipped.is_empty());
}

/// What:
///     Checks that two matching manifests in different categories are both listed in sorted order.
/// Why:
///     The caller refuses an ambiguous name and must name every matching manifest.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// expect(searchRepositoryForPackage(repo, 'duplicate').matches).toEqual([second, first]);
/// ```
#[test]
fn manifest_search_lists_every_duplicate_in_sorted_order() {
    let fixture = fixture_folder("duplicate-search");
    write_marker(fixture.path());
    let first = write_manifest(fixture.path(), "package/z/dup", "duplicate");
    let second = write_manifest(fixture.path(), "package/a/dup", "duplicate");
    let result: RepositorySearch = search_repository_for_package(fixture.path(), "duplicate");
    assert_eq!(result.matches, vec![second, first]);
}

/// What:
///     Checks that the sorter orders an explicitly unsorted list of paths.
/// Why:
///     A sorted folder listing cannot prove that the sort runs.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// expect(sortManifestPaths(['/repo/package/z/Cargo.toml', '/repo/package/a/Cargo.toml'])).toEqual(['/repo/package/a/Cargo.toml', '/repo/package/z/Cargo.toml']);
/// ```
#[test]
fn sorting_manifest_paths_orders_unsorted_input() {
    let later: PathBuf = PathBuf::from("/repo/package/z/dup/Cargo.toml");
    let earlier: PathBuf = PathBuf::from("/repo/package/a/dup/Cargo.toml");
    let sorted: Vec<PathBuf> = sort_manifest_paths(vec![later.clone(), earlier.clone()]);
    assert_eq!(sorted, vec![earlier, later]);
}

/// What:
///     Checks that a symbolic link to a package is not listed as a second matching package.
/// Why:
///     One crate reached through a link must not make its own name ambiguous.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// symlinkSync(join(repo, 'package/a/dup'), join(repo, 'package/b/dup-link'));
/// expect(searchRepositoryForPackage(repo, 'dup').matches).toEqual([realManifest]);
/// ```
#[test]
fn a_symbolic_link_to_a_package_is_not_a_second_match() {
    let fixture = fixture_folder("symlink-package");
    write_marker(fixture.path());
    let real_manifest = write_manifest(fixture.path(), "package/a/dup", "dup");
    fs::create_dir_all(fixture.path().join("package/b")).expect("create the link category");
    symlink(
        fixture.path().join("package/a/dup"),
        fixture.path().join("package/b/dup-link"),
    )
    .expect("make the symbolic link to the package");
    let result: RepositorySearch = search_repository_for_package(fixture.path(), "dup");
    assert_eq!(result.matches, vec![real_manifest]);
    assert!(result.skipped.is_empty());
}

/// What:
///     Checks that a repository with no `package` folder or a file named `package` has no matches.
/// Why:
///     A missing package folder is an empty repository,
///     not a filesystem error.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// expect(searchRepositoryForPackage(repo, 'missing').matches).toEqual([]);
/// ```
#[test]
fn manifest_search_returns_empty_without_a_package_folder() {
    let fixture = fixture_folder("no-package-folder");
    write_marker(fixture.path());
    let result: RepositorySearch = search_repository_for_package(fixture.path(), "missing");
    assert!(result.matches.is_empty());
    assert!(result.skipped.is_empty());
    let file_fixture = fixture_folder("package-folder-is-file");
    write_marker(file_fixture.path());
    fs::write(file_fixture.path().join("package"), "not a folder")
        .expect("write a file named package");
    let file_result: RepositorySearch =
        search_repository_for_package(file_fixture.path(), "missing");
    assert!(file_result.matches.is_empty());
    assert!(file_result.skipped.is_empty());
}

/// What:
///     Checks that a manifest with invalid UTF-8 bytes is skipped and recorded by path.
/// Why:
///     The search must not fail a lookup for a manifest it cannot read as text.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// writeFileSync(join(repo, 'package/demo/invalid-bytes/Cargo.toml'), Buffer.from([0xff]));
/// expect(searchRepositoryForPackage(repo, 'x').skipped).toContainEqual({ path: manifest, problem: /cannot read/ });
/// ```
#[test]
fn manifest_search_skips_a_manifest_with_invalid_utf8() {
    let fixture = fixture_folder("invalid-utf8-manifest");
    write_marker(fixture.path());
    let folder: PathBuf = fixture.path().join("package/demo/invalid-bytes");
    fs::create_dir_all(&folder).expect("create the invalid manifest folder");
    let manifest_path: PathBuf = folder.join(CARGO_MANIFEST_NAME);
    fs::write(&manifest_path, [0xffu8, 0xfeu8]).expect("write invalid UTF-8 bytes");
    let result: RepositorySearch = search_repository_for_package(fixture.path(), "x");
    assert!(result.matches.is_empty());
    assert_eq!(result.skipped.len(), 1);
    assert_eq!(result.skipped[0].path, manifest_path);
    assert!(
        result.skipped[0]
            .problem
            .contains("cannot read crate manifest")
    );
}

/// What:
///     Checks that a manifest with mode 000 is skipped and recorded by path.
/// Why:
///     Permission refusal while reading one manifest must not block another crate.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// chmodSync(manifest, 0o000);
/// expect(searchRepositoryForPackage(repo, 'valid').matches).toEqual([validManifest]);
/// ```
#[test]
fn manifest_search_skips_an_unreadable_manifest_by_permission() {
    let fixture = fixture_folder("unreadable-manifest");
    write_marker(fixture.path());
    let valid = write_manifest(fixture.path(), "package/demo/valid", "valid");
    let unreadable = write_manifest(fixture.path(), "package/demo/closed", "closed");
    let previous: fs::Permissions = set_mode(&unreadable, 0o000);
    let result: RepositorySearch = search_repository_for_package(fixture.path(), "valid");
    fs::set_permissions(&unreadable, previous).expect("restore the manifest mode");
    assert_eq!(result.matches, vec![valid]);
    assert_eq!(result.skipped.len(), 1);
    assert_eq!(result.skipped[0].path, unreadable);
    assert!(
        result.skipped[0]
            .problem
            .contains("cannot read crate manifest")
    );
}

/// What:
///     Checks that a manifest inside a package folder with mode 000 is skipped and recorded.
/// Why:
///     An unreadable package folder must not become a hard failure for an unrelated lookup.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// chmodSync(join(repo, 'package/demo/closed'), 0o000);
/// expect(searchRepositoryForPackage(repo, 'valid').skipped[0].path).toContain('closed/Cargo.toml');
/// ```
#[test]
fn manifest_search_skips_a_manifest_inside_an_unreadable_package_folder() {
    let fixture = fixture_folder("unreadable-package-folder");
    write_marker(fixture.path());
    let valid = write_manifest(fixture.path(), "package/demo/valid", "valid");
    let closed_folder: PathBuf = fixture.path().join("package/demo/closed");
    let closed_manifest = write_manifest(fixture.path(), "package/demo/closed", "closed");
    let previous: fs::Permissions = set_mode(&closed_folder, 0o000);
    let result: RepositorySearch = search_repository_for_package(fixture.path(), "valid");
    fs::set_permissions(&closed_folder, previous).expect("restore the package folder mode");
    assert_eq!(result.matches, vec![valid]);
    assert_eq!(result.skipped.len(), 1);
    assert_eq!(result.skipped[0].path, closed_manifest);
    assert!(
        result.skipped[0]
            .problem
            .contains("cannot read crate manifest")
    );
}

/// What:
///     Checks that an unreadable `package` folder is recorded instead of failing the scan.
/// Why:
///     A failed directory listing must produce the final not-found details,
///     not block lookup.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// chmodSync(join(repo, 'package'), 0o000);
/// expect(searchRepositoryForPackage(repo, 'x').skipped[0].path).toBe(join(repo, 'package'));
/// ```
#[test]
fn manifest_search_records_an_unreadable_package_folder() {
    let fixture = fixture_folder("unreadable-package-dir");
    write_marker(fixture.path());
    let package_folder: PathBuf = fixture.path().join("package");
    fs::create_dir_all(&package_folder).expect("create the package folder");
    let previous: fs::Permissions = set_mode(&package_folder, 0o000);
    let result: RepositorySearch = search_repository_for_package(fixture.path(), "x");
    fs::set_permissions(&package_folder, previous).expect("restore the package folder mode");
    assert!(result.matches.is_empty());
    assert_eq!(result.skipped.len(), 1);
    assert_eq!(result.skipped[0].path, package_folder);
    assert!(
        result.skipped[0]
            .problem
            .contains("cannot read package folder")
    );
}

/// What:
///     Checks that an unreadable category folder is recorded instead of failing the scan.
/// Why:
///     A failed category listing must produce the final not-found details,
///     not block lookup.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// chmodSync(join(repo, 'package/demo'), 0o000);
/// expect(searchRepositoryForPackage(repo, 'x').skipped[0].path).toBe(join(repo, 'package/demo'));
/// ```
#[test]
fn manifest_search_records_an_unreadable_category_folder() {
    let fixture = fixture_folder("unreadable-category-dir");
    write_marker(fixture.path());
    let category_folder: PathBuf = fixture.path().join("package/demo");
    fs::create_dir_all(&category_folder).expect("create the category folder");
    let previous: fs::Permissions = set_mode(&category_folder, 0o000);
    let result: RepositorySearch = search_repository_for_package(fixture.path(), "x");
    fs::set_permissions(&category_folder, previous).expect("restore the category folder mode");
    assert!(result.matches.is_empty());
    assert_eq!(result.skipped.len(), 1);
    assert_eq!(result.skipped[0].path, category_folder);
    assert!(
        result.skipped[0]
            .problem
            .contains("cannot read package category folder")
    );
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
///     Checks that a manifest without a package name is skipped and a malformed one is recorded.
/// Why:
///     A non-package manifest cannot match,
///     and a broken manifest must not block another crate's lookup.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// writeFileSync(join(repo, 'package/demo/unparsable/Cargo.toml'), '[package\n');
/// expect(searchRepositoryForPackage(repo, 'valid').skipped[0].path).toContain('unparsable');
/// ```
#[test]
fn manifest_search_skips_a_nameless_manifest_and_records_a_malformed_one() {
    let fixture = fixture_folder("malformed-manifest");
    write_marker(fixture.path());
    let nameless_folder: PathBuf = fixture.path().join("package/demo/nameless");
    fs::create_dir_all(&nameless_folder).expect("create the nameless package folder");
    fs::write(
        nameless_folder.join(CARGO_MANIFEST_NAME),
        "[package]\nversion = \"0.1.0\"\n",
    )
    .expect("write the nameless manifest");
    let valid = write_manifest(fixture.path(), "package/demo/valid", "valid");
    let malformed_folder: PathBuf = fixture.path().join("package/demo/malformed");
    fs::create_dir_all(&malformed_folder).expect("create the malformed package folder");
    let malformed_manifest: PathBuf = malformed_folder.join(CARGO_MANIFEST_NAME);
    fs::write(&malformed_manifest, "[package\nname = \"broken\"\n")
        .expect("write the malformed manifest");
    let result: RepositorySearch = search_repository_for_package(fixture.path(), "valid");
    assert_eq!(result.matches, vec![valid]);
    assert_eq!(result.skipped.len(), 1);
    assert_eq!(result.skipped[0].path, malformed_manifest);
    assert!(
        result.skipped[0]
            .problem
            .contains("cannot parse crate manifest")
    );
}

/// What:
///     Checks that the search returns no root and no matches outside a repository marker.
/// Why:
///     A folder with no repository root must report that no repository root was found.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// expect(searchRepositoryForPackage('/nonexistent-rust-cli-fy-root/child', 'x').repositoryRoot).toBeUndefined();
/// ```
#[test]
fn manifest_search_returns_empty_without_a_repository_root() {
    let start = Path::new("/nonexistent-rust-cli-fy-root-for-tests/child");
    let result: RepositorySearch = search_repository_for_package(start, "missing");
    assert_eq!(result.repository_root, None);
    assert!(result.matches.is_empty());
    assert!(result.skipped.is_empty());
}
