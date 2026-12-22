//! What:
//!  The disposable case-folder builder shared by removal-force tests.
//! Why:
//!  Every fixture replay and binary caller test needs one target-folder
//!  temporary directory whose removal is automatic and outside real user
//!  state.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! await mkdtemp(join(packageTarget, 'removal-force-case-'));
//! ```

/// Import filesystem and path helpers for the target folder and path values.
/// What:
///     `fs::create_dir_all` makes the target parent and `PathBuf` owns its
///     path (siblings `Path` borrows and `String` loses path handling).
/// Why:
///     The case folder is always created under this package's build target.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { mkdir } from 'node:fs/promises';
/// import { join } from 'node:path';
/// ```
use std::fs;
use std::path::{
    Path,
    PathBuf,
};

/// Import the temporary directory type.
/// What:
///     `tempfile::TempDir` removes its folder when dropped (sibling
///     `TempDir::new` would use the system temporary folder and is banned).
/// Why:
///     Each case gets a unique folder that goes away after its assertions.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { mkdtempDisposable } from 'node:fs/promises';
/// ```
use tempfile::TempDir;

/// What:
///  Create one disposable case folder under this package's target directory.
///  The returned `TempDir` owns and removes the folder.
/// Why:
///  Tests never share a fixed folder or touch the system temporary directory.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const scratch = await mkdtemp(join(packageTarget, 'removal-force-case-'));
/// ```
pub fn fresh_case() -> TempDir {
    let target_parent: PathBuf = Path::new(env!("CARGO_MANIFEST_DIR")).join("target");
    fs::create_dir_all(target_parent.as_path()).expect("target folder exists");
    return tempfile::tempdir_in(target_parent.as_path()).expect("case folder is created");
}
