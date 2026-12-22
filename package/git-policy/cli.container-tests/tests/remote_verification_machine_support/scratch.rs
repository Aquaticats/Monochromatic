//! Disposable scratch folders for the remote verification machine tests.

use std::fs;
use std::path::{
    Path,
    PathBuf,
};

use tempfile::TempDir;

/// Make one disposable scratch folder under the crate target folder.
pub fn scratch_dir(prefix: &str) -> TempDir {
    let base: PathBuf = Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("target")
        .join("remote-verification-machine-tests");
    fs::create_dir_all(base.as_path()).expect("scratch base is made");
    let safe: String = prefix.replace('/', "-");
    return tempfile::Builder::new()
        .prefix(safe.as_str())
        .tempdir_in(base.as_path())
        .expect("scratch folder is made");
}
