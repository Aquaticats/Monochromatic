//! What the tests of this crate share.

/// What:
/// `use tempfile::TempDir;` imports a folder that is removed when its value goes out of scope.
/// Why:
/// Each test gets one of its own.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { mkdtempSync } from 'node:fs';
/// ```
use tempfile::TempDir;

/// One day in seconds.
pub const DAY: i64 = 86_400;

/// A moment well after the epoch so ages are positive.
pub const NOW: i64 = 1_800_000_000;

/// A folder of this test's own,
/// removed when the value is dropped.
pub fn scratch() -> TempDir {
    // What: `concat!(env!("CARGO_MANIFEST_DIR"), "/target")` is this package's build folder, joined when the tests are built.
    // Why: the device behind `/tmp` cannot be known, so test folders lie under the build folder.
    let root: &str = concat!(env!("CARGO_MANIFEST_DIR"), "/target/test-folders");
    std::fs::create_dir_all(root).expect("make the root of the test folders");
    return tempfile::tempdir_in(root).expect("make a test folder");
}
