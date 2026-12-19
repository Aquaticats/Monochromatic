//! What:
//!     Controls for the built binary's path and starting a missing binary.
//! Why:
//!     Debug and release builds sit in separate profile folders under the crate target.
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
/// expect(binaryPathFor(t, false)).toBe('/target-root/debug/rust_cli_fy_call');
/// expect(binaryPathFor(t, true)).toBe('/target-root/release/rust_cli_fy_call');
/// ```
#[test]
fn the_binary_path_follows_the_chosen_profile() {
    assert_eq!(
        binary_path_for(&target(), false),
        PathBuf::from("/target-root/debug").join(SCRIPT_PACKAGE_NAME)
    );
    assert_eq!(
        binary_path_for(&target(), true),
        PathBuf::from("/target-root/release").join(SCRIPT_PACKAGE_NAME)
    );
}

/// What:
///     Checks that starting a missing binary returns a message naming the path.
/// Why:
///     A failed start must report the path instead of panicking.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// expect(() => runGeneratedBinary('/missing/bin', [])).toThrow('cannot run');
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
    let error = run_generated_binary(&missing, &[]).expect_err("the binary does not exist");
    assert!(
        error
            .to_string()
            .contains("cannot run the generated call binary")
    );
    assert!(error.to_string().contains("missing-binary"));
}
