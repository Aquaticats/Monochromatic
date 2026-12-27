//! What:
//! A folder for one test,
//! which is deleted when the test ends.
//! Why:
//! Every test writes start files and fake programs of its own,
//! and nothing of this computer is touched.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! import { mkdtempDisposable } from 'node:fs/promises';
//! ```

/// What:
/// The standard library's files.
/// Why:
/// The folder holding every test's folder is made once per call.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { mkdirSync } from 'node:fs';
/// ```
use std::fs;

/// What:
/// The `Deref` trait.
/// Why:
/// A test uses its folder as a plain path without calling a method first.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in: a class can act as a string through `toString`.
/// ```
use std::ops::Deref;

/// What:
/// The path types.
/// `Path` borrows a path and `PathBuf` owns one.
/// Why:
/// The folder root is owned and the folder itself is handed out as a borrowed path.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in: a path is a string.
/// ```
use std::path::{
    Path,
    PathBuf,
};

/// What:
/// The builder and the auto-deleting folder of the `tempfile` crate.
/// `TempDir` removes its folder when it is dropped.
/// Why:
/// The repository already uses `tempfile` for cross-system test folders,
/// and it deletes the folder even when a test fails.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { mkdtempDisposable } from 'node:fs/promises';
/// ```
use tempfile::{
    Builder,
    TempDir,
};

/// What:
/// One folder of a test.
/// Why:
/// The folder is deleted when this value is dropped at the end of the test.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// class TestFolder { readonly path: string; [Symbol.dispose](): void; }
/// ```
pub struct TestFolder {
    /// What:
    /// The folder that deletes itself when this value is dropped.
    /// Why:
    /// A failed test leaves no folder behind.
    folder: TempDir,
}

/// What:
/// Lets a test use this value as a borrowed path.
/// Why:
/// The functions under test take a plain `&Path`.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in: pass the folder's path string where a string is expected.
/// ```
impl Deref for TestFolder {
    /// What:
    /// The borrowed path type that dereferencing gives.
    /// Why:
    /// Every function under test takes a path.
    type Target = Path;

    /// What:
    /// Borrows the path of the folder.
    /// Why:
    /// The caller only looks at it,
    /// so it needs no copy.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// get path(): string { return this.folderPath; }
    /// ```
    fn deref(&self) -> &Path {
        return self.folder.path();
    }
}

/// What:
/// Makes a folder for one test under the package's build output.
/// Why:
/// Rule `ATH` forbids scratch under `/tmp`,
/// and the folder is removed when the test ends.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function fixture(name: string): TestFolder
/// ```
pub fn fixture(name: &str) -> TestFolder {
    // What:
    // `env!` reads the package folder while the test is built.
    // Why:
    // The folder lives in the package's own build output.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const root = join(packageDir, 'target', 'test-fixtures');
    // ```
    let root: PathBuf = PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .join("target")
        .join("test-fixtures");
    // What:
    // `create_dir_all` makes the root and every folder above it that is missing.
    // Why:
    // The build output may not hold the test folder root yet.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // mkdirSync(root, { recursive: true });
    // ```
    fs::create_dir_all(&root).expect("makes the fixture root");
    // What:
    // `tempdir_in` makes a fresh folder inside the root and deletes it on drop.
    // Why:
    // Two tests of one run never share a folder.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return mkdtempSync(join(root, name + '-'));
    // ```
    let folder: TempDir = Builder::new()
        .prefix(name)
        .tempdir_in(&root)
        .expect("makes a folder for this test");
    return TestFolder {
        folder,
    };
}
