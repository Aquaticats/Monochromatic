//! What:
//!     Controls for reading Cargo.lock files and checking a generated lock against its crate's lock.
//! Why:
//!     The generated program may add only its own root package,
//!     never another dependency version.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! import * as lockfilePolicy from './lockfile_policy.ts';
//! ```

/// What:
///     Every item in `lockfile_policy.rs`.
/// Why:
///     The controls build package records and call the parser and verifier directly.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import * as lockfilePolicy from './lockfile_policy.ts';
/// ```
use super::*;
/// What:
///     `Path` names the lockfile in parser errors.
/// Why:
///     The parser takes a path for its messages.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // A plain string.
/// ```
use std::path::Path;

/// What:
///     A real Cargo.lock captured from package/fs-id/core-rust.
/// Why:
///     The parser is checked against a lockfile Cargo actually wrote.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const realLock = readFileSync('package/fs-id/core-rust/Cargo.lock', 'utf8');
/// ```
const REAL_LOCK: &str = include_str!("../../../fs-id/core-rust/Cargo.lock");

/// What:
///     Builds one lock package record for verifier controls.
/// Why:
///     The verifier compares name,
///     version and source without reading files.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function package(name: string, version: string, source?: string): LockPackage {
///   return { name, version, source };
/// }
/// ```
fn package(
    name: &str,
    version: &str,
    source: Option<&str>,
) -> LockPackage {
    return LockPackage {
        name: String::from(name),
        version: String::from(version),
        source: source.map(String::from),
    };
}

/// What:
///     Checks that parsing the real fs-id lockfile finds its path package and a registry dependency.
/// Why:
///     The parser must read both records with no source and records with a registry source.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const packages = parseLockfile(realLock, 'Cargo.lock');
/// expect(packages).toContainEqual({ name: 'monochromatic-fs-id', version: '0.1.0', source: undefined });
/// expect(packages.some(p => p.source !== undefined)).toBe(true);
/// ```
#[test]
fn a_real_cargo_lock_parses_path_and_registry_packages() {
    let packages =
        parse_lockfile(REAL_LOCK, Path::new("Cargo.lock")).expect("the real Cargo.lock parses");
    assert!(packages.iter().any(|entry| {
        return entry.name == "monochromatic-fs-id"
            && entry.version == "0.1.0"
            && entry.source.is_none();
    }));
    assert!(packages.iter().any(|entry| return entry.source.is_some()));
}

/// What:
///     Checks that an empty lock parses to no packages and malformed entries are refused.
/// Why:
///     A lockfile with no package array is empty;
///     wrong shapes must report the lockfile path instead of panicking.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// expect(parseLockfile('', 'Cargo.lock')).toEqual([]);
/// expect(() => parseLockfile('package = 1', 'Cargo.lock')).toThrow();
/// ```
#[test]
fn an_empty_lock_is_empty_and_malformed_records_are_refused() {
    assert!(
        parse_lockfile("", Path::new("Cargo.lock"))
            .expect("an empty lock parses")
            .is_empty()
    );
    let error = parse_lockfile("package = 1", Path::new("Cargo.lock"))
        .expect_err("a non-array package value is refused");
    assert!(error.to_string().contains("Cargo.lock"));
    assert!(parse_lockfile("package = [1]", Path::new("Cargo.lock")).is_err());
    assert!(parse_lockfile("[[package]]\nversion = \"1\"", Path::new("Cargo.lock")).is_err());
    assert!(parse_lockfile("[[package]]\nname = \"x\"", Path::new("Cargo.lock")).is_err());
    assert!(
        parse_lockfile(
            "[[package]]\nname = \"x\"\nversion = \"1\"\nsource = 1",
            Path::new("Cargo.lock")
        )
        .is_err()
    );
}

/// What:
///     Checks that the generated root plus a subset of the source packages passes.
/// Why:
///     Cargo adds the script root and may omit packages the call's graph does not use.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// expect(() => verifyGeneratedLockMatchesSource([a, b], [root, a], 'root')).not.toThrow();
/// ```
#[test]
fn the_generated_root_and_a_subset_of_pinned_packages_pass() {
    let source = vec![
        package("a", "1.0.0", None),
        package("b", "2.0.0", Some("registry+x")),
    ];
    let generated = vec![package("root", "0.0.0", None), package("a", "1.0.0", None)];
    verify_generated_lock_matches_source(&source, &generated, "root")
        .expect("the root and a pinned subset pass");
}

/// What:
///     Checks that an extra package,
///     a changed version and a changed source are refused.
/// Why:
///     A dependency outside the called crate's lock must stop the call before it runs.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// expect(() => verifyGeneratedLockMatchesSource([a], [root, b], 'root')).toThrow();
/// expect(() => verifyGeneratedLockMatchesSource([a], [root, aV2], 'root')).toThrow();
/// ```
#[test]
fn an_unpinned_or_changed_dependency_is_refused() {
    let source = vec![package("a", "1.0.0", Some("registry+x"))];
    let extra = vec![
        package("root", "0.0.0", None),
        package("b", "1.0.0", Some("registry+x")),
    ];
    let error = verify_generated_lock_matches_source(&source, &extra, "root")
        .expect_err("an extra package is refused");
    assert!(error.to_string().contains("b 1.0.0"));
    let changed_version = vec![
        package("root", "0.0.0", None),
        package("a", "1.0.1", Some("registry+x")),
    ];
    assert!(verify_generated_lock_matches_source(&source, &changed_version, "root").is_err());
    let changed_source = vec![
        package("root", "0.0.0", None),
        package("a", "1.0.0", Some("registry+y")),
    ];
    assert!(verify_generated_lock_matches_source(&source, &changed_source, "root").is_err());
}

/// What:
///     Checks that the fast-path root check recognizes only a record with the script's name and version.
/// Why:
///     An old entry lock with a different script root must force Cargo resolution again.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// expect(lockfileHasGeneratedRoot(rootLock, 'root', [])).toBe(true);
/// expect(lockfileHasGeneratedRoot(oldRootLock, 'root', [])).toBe(false);
/// ```
#[test]
fn the_fast_root_check_names_the_scripts_root_record() {
    let root_lock: String =
        String::from("version = 4\n\n[[package]]\nname = \"root\"\nversion = \"0.0.0\"\n");
    assert!(lockfile_has_generated_root(
        &root_lock,
        Path::new("Cargo.lock"),
        "root",
        &[],
    ));
    assert!(!lockfile_has_generated_root(
        &root_lock,
        Path::new("Cargo.lock"),
        "other_root",
        &[],
    ));
    assert!(!lockfile_has_generated_root(
        "version = 4\n",
        Path::new("Cargo.lock"),
        "root",
        &[],
    ));
}

/// What:
///     Checks that the fast root check compares the root dependency names with the generated manifest.
/// Why:
///     An entry lock made before the generated program added Tokio must re-resolve on the next call.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// expect(lockfileHasGeneratedRoot(tokioRootLock, 'root', ['called', 'tokio'])).toBe(true);
/// expect(lockfileHasGeneratedRoot(calledOnlyRootLock, 'root', ['called', 'tokio'])).toBe(false);
/// ```
#[test]
fn the_fast_root_check_requires_the_expected_root_dependencies() {
    let tokio_root_lock: String = String::from(
        "version = 4\n\n[[package]]\nname = \"root\"\nversion = \"0.0.0\"\ndependencies = [\n \"called\",\n \"tokio\",\n]\n",
    );
    assert!(lockfile_has_generated_root(
        &tokio_root_lock,
        Path::new("Cargo.lock"),
        "root",
        &["called", "tokio"],
    ));
    let called_only_root_lock: String = String::from(
        "version = 4\n\n[[package]]\nname = \"root\"\nversion = \"0.0.0\"\ndependencies = [\n \"called\",\n]\n",
    );
    assert!(!lockfile_has_generated_root(
        &called_only_root_lock,
        Path::new("Cargo.lock"),
        "root",
        &["called", "tokio"],
    ));
}

/// What:
///     Checks that the locked dependency version helper matches the requirement and refuses ambiguous locks.
/// Why:
///     The generated program needs the one locked Tokio version the called crate's manifest allows.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// expect(lockedDependencyVersion(lock, 'Cargo.lock', 'tokio', '^1.54.2')).toBe('1.54.2');
/// expect(lockedDependencyVersion(lock, 'Cargo.lock', 'tokio', '^2')).toBeUndefined();
/// expect(() => lockedDependencyVersion(twoVersions, 'Cargo.lock', 'tokio', '^1')).toThrow();
/// ```
#[test]
fn the_locked_dependency_version_matches_its_requirement() {
    let lock: String = String::from(
        "version = 4\n\n[[package]]\nname = \"tokio\"\nversion = \"1.54.2\"\nsource = \"registry+x\"\n",
    );
    let matching = cargo_metadata::semver::VersionReq::parse("^1.54.2").expect("parse req");
    assert_eq!(
        locked_dependency_version(&lock, Path::new("Cargo.lock"), "tokio", &matching)
            .expect("the lock parses"),
        Some(String::from("1.54.2"))
    );
    let other = cargo_metadata::semver::VersionReq::parse("^2").expect("parse req");
    assert_eq!(
        locked_dependency_version(&lock, Path::new("Cargo.lock"), "tokio", &other)
            .expect("the lock parses"),
        None
    );
    let two_versions: String = String::from(
        "version = 4\n\n[[package]]\nname = \"tokio\"\nversion = \"1.54.2\"\nsource = \"registry+x\"\n\n[[package]]\nname = \"tokio\"\nversion = \"1.55.0\"\nsource = \"registry+x\"\n",
    );
    assert!(locked_dependency_version(
        &two_versions,
        Path::new("Cargo.lock"),
        "tokio",
        &matching
    )
    .is_err());
}

/// What:
///     Checks that a generated lock without exactly one root record is refused.
/// Why:
///     The verifier must know which generated record is the script's own package.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// expect(() => verifyGeneratedLockMatchesSource([], [], 'root')).toThrow();
/// expect(() => verifyGeneratedLockMatchesSource([], [root, root], 'root')).toThrow();
/// ```
#[test]
fn a_missing_or_repeated_root_record_is_refused() {
    let missing_root: Vec<LockPackage> = vec![package("a", "1.0.0", None)];
    assert!(
        verify_generated_lock_matches_source(&[package("a", "1.0.0", None)], &missing_root, "root")
            .is_err()
    );
    let two_roots = vec![
        package("root", "0.0.0", None),
        package("root", "0.0.0", None),
    ];
    assert!(verify_generated_lock_matches_source(&[], &two_roots, "root").is_err());
}
