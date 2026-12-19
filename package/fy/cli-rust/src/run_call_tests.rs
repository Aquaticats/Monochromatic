//! What:
//!     Controls for the built binary's path and starting a missing binary.
//! Why:
//!     Debug and release builds sit in separate profile folders under the crate target,
//!     and each entry's script stem names its own binary.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! import * as runCall from './run_call.ts';
//! ```

/// What:
///     Every item in `run_call.rs`.
/// Why:
///     The controls call the binary path helper and the start helper directly.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import * as runCall from './run_call.ts';
/// ```
use super::*;
/// What:
///     `TempDir` supplies a missing binary path inside a disposable folder.
/// Why:
///     A missing path reads the same in any folder and leaves nothing behind.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { mkdtempSync } from 'node:fs';
/// ```
use tempfile::{
    Builder,
    TempDir,
};

/// What:
///     Builds a minimal crate target record for binary path checks.
/// Why:
///     The binary path comes from the target directory,
///     profile and script package name.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function target(): CrateTarget { return { targetDirectory: '/target', ... }; }
/// ```
fn target() -> CrateTarget {
    // `PathBuf::from` wraps the fixed path text in an owned path.
    let root: PathBuf = PathBuf::from("/target-root");
    return CrateTarget {
        manifest_path: PathBuf::from("/crate/Cargo.toml"),
        package_name: String::from("crate"),
        library_name: String::from("crate"),
        crate_directory: PathBuf::from("/crate"),
        workspace_lock_path: PathBuf::from("/crate/Cargo.lock"),
        target_directory: root,
        build_directory: None,
    };
}

/// What:
///     Checks that debug and release binaries sit under their profile folders.
/// Why:
///     `--release` must run the release binary rather than the debug one.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// expect(binaryPathFor(t, p, false)).toBe('/target-root/debug/rust_cli_fy_call_<hash>');
/// expect(binaryPathFor(t, p, true)).toBe('/target-root/release/rust_cli_fy_call_<hash>');
/// ```
#[test]
fn the_binary_path_follows_the_chosen_profile() {
    let crate_target = target();
    let paths = entry_paths(&crate_target);
    let binary_name: String = format!(
        "{}{}",
        paths.script_package_name,
        std::env::consts::EXE_SUFFIX
    );
    assert_eq!(
        binary_path_for(&crate_target, &paths, false),
        PathBuf::from("/target-root/debug").join(&binary_name)
    );
    assert_eq!(
        binary_path_for(&crate_target, &paths, true),
        PathBuf::from("/target-root/release").join(binary_name)
    );
}

/// What:
///     Checks that starting a missing binary returns a message naming the path.
/// Why:
///     A failed start must report the path instead of panicking.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// expect(() => runGeneratedBinary('/missing/bin', [], guard)).toThrow('cannot run');
/// ```
#[test]
fn starting_a_missing_binary_reports_its_path() {
    let target_directory: PathBuf = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("target");
    std::fs::create_dir_all(&target_directory).expect("create the package target folder");
    let folder: TempDir = Builder::new()
        .prefix("rust-cli-fy-missing-binary-")
        .tempdir_in(&target_directory)
        .expect("make the fixture folder");
    let missing: PathBuf = folder.path().join("missing-binary");
    let guard_path: PathBuf = folder.path().join("guard");
    let guard = std::fs::File::create(&guard_path).expect("create the guard file");
    let error = run_generated_binary(&missing, &[], guard).expect_err("the binary does not exist");
    assert!(
        error
            .to_string()
            .contains("cannot run the generated call binary")
    );
    assert!(error.to_string().contains("missing-binary"));
}
