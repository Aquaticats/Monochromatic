//! What:
//!  Ported unit tests of wrapper selection parsing and executable verification.
//! Why:
//!  Mirrors every named case of the TypeScript `wrapper-selection.unit.test.ts`.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // wrapper-selection.unit.test.ts
//! ```

/// Import the production functions and values under test.
/// What:
///     `WRAPPER_NATIVE_BIN_DIRECTORY`, `WrapperKind`, `parse_wrapper_kind`,
///     `verify_wrapper_executable` and `wrapper_bin` are the module's public
///     selection API.
/// Why:
///     The named TypeScript cases call these exact operations.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { parseWrapperKind, verifyWrapperExecutable, WRAPPER_BINS } from './wrapper-selection-fixture.ts';
/// ```
use super::{
    WRAPPER_NATIVE_BIN_DIRECTORY,
    WrapperKind,
    parse_wrapper_kind,
    verify_wrapper_executable,
    wrapper_bin,
};

/// Import filesystem helpers for the disposable ELF and script fixtures.
/// What:
///     `std::fs` creates the fixture directories and writes the fake `git` files.
/// Why:
///     Verification reads real files from disposable directories.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { mkdir, writeFile } from 'node:fs/promises';
/// ```
use std::fs;

/// Import the borrowed and owned path types.
/// What:
///     `Path` names the temporary parent and `PathBuf` owns fixture paths.
/// Why:
///     The fixture directory comes from a temporary handle and is joined by name.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { join } from 'node:path';
/// ```
use std::path::{
    Path,
    PathBuf,
};

/// Import the temporary directory builder for disposable fixture folders.
/// What:
///     `tempfile::Builder` makes a directory that is removed when its handle
///     drops and its sibling `tempfile::tempdir` creates under the disallowed
///     system temporary directory.
/// Why:
///     The test's ELF and script fixtures must live in the build directory.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// await using root = await mkdtempDisposable(join(scratchRoot(), 'wrapper-selection-'));
/// ```
use tempfile::TempDir;

/// Create one disposable directory under the package build directory.
/// What:
///  `fresh_fixture_root` makes `target/tmp` and inserts a uniquely named
///  temporary directory there.
/// Why:
///  Wrapper verification fixtures must live under the build directory rather than
///  in the host's system temporary directory.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const root = await mkdtempDisposable(join(scratchRoot(), 'wrapper-selection-'));
/// ```
fn fresh_fixture_root() -> TempDir {
    let build_root: PathBuf = Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("target")
        .join("tmp");
    fs::create_dir_all(&build_root).expect("the build fixture root is made");
    return tempfile::Builder::new()
        .prefix("concurrent-repository-wrapper-selection-")
        .tempdir_in(&build_root)
        .expect("the wrapper selection fixture directory is made");
}

/// What:
///  Check that empty text selects the native executable.
/// Why:
///  Mirrors the TypeScript case
///  `selects the native executable for an empty value, the only wrapper there is`.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// expect(parseWrapperKind('')).toBe('native');
/// ```
#[test]
fn parse_wrapper_kind_selects_native_for_empty_value_the_only_wrapper_there_is() {
    let kind: WrapperKind = parse_wrapper_kind("").expect("empty selects native");
    assert_eq!(kind, WrapperKind::Native);
    assert_eq!(kind.as_str(), "native");
}

/// What:
///  Check that the word `native` selects the native executable.
/// Why:
///  Mirrors the TypeScript case `selects the native executable by name`.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// expect(parseWrapperKind('native')).toBe('native');
/// ```
#[test]
fn parse_wrapper_kind_selects_native_by_name() {
    let kind: WrapperKind = parse_wrapper_kind("native").expect("native selects native");
    assert_eq!(kind, WrapperKind::Native);
}

/// What:
///  Check that other words including the retired incumbent are rejected.
/// Why:
///  Mirrors the TypeScript case
///  `rejects other values, including the retired incumbent, instead of falling back to a default`.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// expect(() => parseWrapperKind('Native')).toThrow(WrapperSelectionError);
/// expect(() => parseWrapperKind('incumbent')).toThrow(WrapperSelectionError);
/// expect(() => parseWrapperKind('shell')).toThrow(WrapperSelectionError);
/// ```
#[test]
fn parse_wrapper_kind_rejects_other_values_including_retired_incumbent() {
    for word in ["Native", "incumbent", "shell"] {
        let error: String = parse_wrapper_kind(word)
            .expect_err("a non-native wrapper word is rejected");
        assert_eq!(
            error,
            format!(
                "E2E_WRAPPER {word:?} is not native (empty selects native; the TypeScript wrapper is retired)"
            )
        );
    }
}

/// What:
///  Check that the native wrapper kind maps to its image bin directory.
/// Why:
///  Mirrors the TypeScript case `maps the native kind to its directory`.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// expect(WRAPPER_BINS.native).toBe('/opt/native/bin');
/// ```
#[test]
fn wrapper_bins_maps_native_to_its_directory() {
    assert_eq!(wrapper_bin(WrapperKind::Native), "/opt/native/bin");
    assert_eq!(WRAPPER_NATIVE_BIN_DIRECTORY, "/opt/native/bin");
}

/// What:
///  Check that an ELF `git` is accepted and a script or absent `git` is rejected.
/// Why:
///  Mirrors the TypeScript case
///  `accepts an ELF git as native, and rejects a script git and an absent git`.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// expect(await verifyWrapperExecutable({ kind: 'native', bin: elf })).toBe(`wrapper=native ${join(elf, 'git')} (ELF executable)`);
/// await expect(verifyWrapperExecutable({ kind: 'native', bin: script })).rejects.toThrow(WrapperSelectionError);
/// await expect(verifyWrapperExecutable({ kind: 'native', bin: absent })).rejects.toThrow(WrapperSelectionError);
/// ```
#[tokio::test]
async fn verify_wrapper_executable_accepts_elf_git_and_rejects_script_git_and_absent_git() {
    let root: TempDir = fresh_fixture_root();
    let elf: PathBuf = root.path().join("elf");
    let script: PathBuf = root.path().join("script");
    fs::create_dir_all(&elf).expect("the ELF fixture directory is made");
    fs::create_dir_all(&script).expect("the script fixture directory is made");
    fs::write(elf.join("git"), b"\x7FELF\0\0").expect("the ELF fixture is written");
    fs::write(script.join("git"), "#!/usr/bin/env node\n")
        .expect("the script fixture is written");
    let accepted: String = verify_wrapper_executable(WrapperKind::Native, &elf)
        .await
        .expect("an ELF git is accepted");
    assert_eq!(
        accepted,
        format!(
            "wrapper=native {} (ELF executable)",
            elf.join("git").display()
        )
    );
    assert!(
        verify_wrapper_executable(WrapperKind::Native, &script)
            .await
            .is_err()
    );
    assert!(
        verify_wrapper_executable(WrapperKind::Native, &root.path().join("absent"))
            .await
            .is_err()
    );
}
