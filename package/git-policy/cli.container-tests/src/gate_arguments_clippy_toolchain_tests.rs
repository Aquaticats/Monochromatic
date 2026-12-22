//! Sidecar unit controls for the Clippy toolchain helpers.

use super::{
    CLIPPY_TOOLCHAIN_PROGRAMS,
    GateClippyToolchainError,
    missing_clippy_toolchain_programs,
};
use crate::gate_arguments_error::NativeVerificationError;
use std::fs;
use std::os::unix::fs::PermissionsExt;
use std::path::Path;
use std::path::PathBuf;

/// Create one disposable sysroot directory under the package target.
fn scratch_sysroot() -> tempfile::TempDir {
    let base: PathBuf = Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("target")
        .join("gate-arguments-unit-tests");
    fs::create_dir_all(&base).expect("the scratch base exists");
    return tempfile::Builder::new()
        .prefix("clippy-")
        .tempdir_in(base)
        .expect("the scratch sysroot is made");
}

/// Missing programs keep the gate's order and ignore non-runnable entries.
#[test]
fn missing_programs_keep_order_and_check_runnability() {
    let scratch = scratch_sysroot();
    let bin_dir: PathBuf = scratch.path().join("bin");
    fs::create_dir_all(&bin_dir).expect("the bin directory exists");
    for program in CLIPPY_TOOLCHAIN_PROGRAMS {
        if program == "cargo" {
            continue;
        }
        let path: PathBuf = bin_dir.join(program);
        fs::write(&path, "").expect("the program is written");
        let mode: u32 = if program == "cargo-clippy" {
            0o600
        } else {
            0o700
        };
        fs::set_permissions(&path, fs::Permissions::from_mode(mode))
            .expect("the program mode is set");
    }
    let sysroot: String = scratch.path().to_string_lossy().into_owned();
    let missing: Vec<String> =
        missing_clippy_toolchain_programs(sysroot.as_str()).expect("the bin directory is read");
    assert_eq!(missing, vec!["cargo", "cargo-clippy"]);
    let all_present_dir: PathBuf = scratch.path().join("all");
    let all_bin: PathBuf = all_present_dir.join("bin");
    fs::create_dir_all(&all_bin).expect("the complete bin directory exists");
    for program in CLIPPY_TOOLCHAIN_PROGRAMS {
        let path: PathBuf = all_bin.join(program);
        fs::write(&path, "").expect("the complete program is written");
        fs::set_permissions(&path, fs::Permissions::from_mode(0o700))
            .expect("the complete program mode is set");
    }
    let complete_root: String = all_present_dir.to_string_lossy().into_owned();
    assert!(
        missing_clippy_toolchain_programs(complete_root.as_str())
            .expect("the complete sysroot is read")
            .is_empty()
    );
}

/// The error names expected refusals and filesystem failures apart.
#[test]
fn error_names_refusal_and_filesystem_variants() {
    let refusal = GateClippyToolchainError::Refusal(NativeVerificationError::new(
        "the toolchain refused",
    ));
    assert_eq!(refusal.name(), "NativeVerificationError");
    assert_eq!(refusal.message(), "the toolchain refused");
    assert_eq!(format!("{refusal}"), "the toolchain refused");
    assert!(std::error::Error::source(&refusal).is_some());
    let filesystem =
        GateClippyToolchainError::Filesystem(std::io::Error::other("disk refused"));
    assert_eq!(filesystem.name(), "Error");
    assert_eq!(filesystem.message(), "disk refused");
    assert_eq!(format!("{filesystem}"), "disk refused");
    assert!(std::error::Error::source(&filesystem).is_some());
}
