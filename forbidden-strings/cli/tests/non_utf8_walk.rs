//! Binary-boundary control that `--all` scans a file whose name is not valid UTF-8.
//!
//! What:
//! the working tree and the tracked-file index both keep native path bytes,
//! so a secret in a file with such a name is found like any other.
//! Why:
//! dropping the entry silently leaves a false-clean hole in the gate.
//! Where the build directory refuses such a name on this host's home file system,
//! the shared support re-runs this control inside a user and mount namespace with a tmpfs there.

// Only Unix file systems hold a name that is not valid UTF-8, so on any other target this binary is empty.
#![cfg(unix)]

use monochromatic_empty_home as _;

/// Imports ordinary filesystem operations for isolated fixtures.
use std::fs;
/// Imports the absolute path type for disposable fixtures.
use std::path::PathBuf;
/// Imports the process runner to exercise the actual CLI.
use std::process::Command;

#[path = "support/fixture_root_taking_any_name.rs"]
mod fixture_root_taking_any_name;

/// Binary artifact built by Cargo for this integration test.
const BIN: &str = env!("CARGO_BIN_EXE_forbidden-strings");

/// The literal the fixture rules file forbids.
const SENTINEL: &str = "NONUTF8_WALK_NEEDLE_LONG";

/// Runs the scanner from the fixture root with its own cache outside the walked tree.
fn scan(root: &std::path::Path) -> std::process::Output {
    let cache = root.with_file_name(format!(
        "{}-cache",
        root.file_name().expect("fixture name").to_string_lossy()
    ));
    return Command::new(BIN)
        .current_dir(root)
        .env("FORBIDDEN_STRINGS_CACHE_DIR", &cache)
        .env_remove("FORBIDDEN_STRINGS_RULES")
        .args(["--rules", "rules.txt", "--all"])
        .output()
        .expect("run scanner");
}

/// A non-UTF-8 file name is scanned by `--all` and reports its content finding.
#[test]
fn non_utf8_named_file_is_scanned_in_all_mode() {
    let fixture_root = PathBuf::from(env!("CARGO_TARGET_TMPDIR"));
    if !fixture_root_taking_any_name::in_a_fixture_root_taking_any_name(
        fixture_root.as_path(),
        "non_utf8_named_file_is_scanned_in_all_mode",
    ) {
        return;
    }
    use std::ffi::OsString;
    use std::os::unix::ffi::OsStringExt;
    let root = fixture_root.join(format!("non-utf8-walk-{}", std::process::id()));
    let _ = fs::remove_dir_all(&root);
    fs::create_dir_all(&root).expect("create fixture root");
    // Give the fixture its own repository root so an enclosing checkout is never the walk root.
    fs::create_dir_all(root.join(".git")).expect("create repository marker");
    fs::write(root.join("rules.txt"), format!("{SENTINEL}\n")).expect("write rules");
    let filename = OsString::from_vec(b"secret-\xff.txt".to_vec());
    fs::write(root.join(&filename), format!("{SENTINEL}\n")).expect("write non-utf8 name");
    let output = scan(&root);
    let stderr = String::from_utf8_lossy(&output.stderr);
    assert_eq!(output.status.code(), Some(1), "{stderr}");
    assert!(
        stderr.contains("secret-\\xff.txt:1 rule=0"),
        "the non-UTF-8 name's content finding is reported: {stderr}"
    );
    let cache = root.with_file_name(format!(
        "{}-cache",
        root.file_name().expect("fixture name").to_string_lossy()
    ));
    let _ = fs::remove_dir_all(cache);
    fs::remove_dir_all(&root).expect("remove fixture");
}
