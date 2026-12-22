//! Repository,
//! fixture and disposable scratch locations for the controls.

use std::fs;
use std::path::{
    Path,
    PathBuf,
};

use tempfile::TempDir;

/// The repository checkout root,
/// three folders above this crate's manifest.
pub fn repository_root() -> PathBuf {
    return Path::new(env!("CARGO_MANIFEST_DIR"))
        .ancestors()
        .nth(3)
        .expect("crate sits three folders below the repository root")
        .to_path_buf();
}

/// One added Rust source path of this crate.
pub fn crate_file(relative: &str) -> PathBuf {
    return Path::new(env!("CARGO_MANIFEST_DIR")).join(relative);
}

/// The committed fixture folder of this suite.
pub fn fixture_directory() -> PathBuf {
    return Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("fixtures/assert-guest-gate-program-results");
}

/// One disposable scratch folder under this crate's build target.
pub fn scratch_dir(prefix: &str) -> TempDir {
    let base: PathBuf = Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("target/assert-guest-gate-program-results-tests");
    fs::create_dir_all(base.as_path()).expect("scratch base is made");
    let safe: String = prefix.replace('/', "-");
    return tempfile::Builder::new()
        .prefix(safe.as_str())
        .tempdir_in(base.as_path())
        .expect("scratch folder is made");
}
