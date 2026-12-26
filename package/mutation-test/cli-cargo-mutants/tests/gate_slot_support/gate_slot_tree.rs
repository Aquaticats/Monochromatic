//! What:
//!  Disposable fixture directory creation under the package build directory.
//! Why:
//!  Tests never touch the system temporary directory or real gate state.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! await mkdtemp(join(packageRoot, 'target/test-fixtures/gate-slot-case-'));
//! ```

use std::fs;
use std::path::{
    Path,
    PathBuf,
};
use tempfile::{
    Builder,
    TempDir,
};

/// Creates one disposable directory under the package build directory.
pub fn disposable_tree(prefix: &str) -> TempDir {
    let base: PathBuf = Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("target")
        .join("test-fixtures");
    fs::create_dir_all(base.as_path()).expect("fixture base directory");
    return Builder::new()
        .prefix(prefix)
        .tempdir_in(base.as_path())
        .expect("disposable fixture directory");
}
