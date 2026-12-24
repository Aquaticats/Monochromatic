//! The folder the tests make their own folders in.

/// Import the borrowed and the owned path type.
/// What:
///     `Path` borrows a path and `PathBuf` owns one.
/// Why:
///     The test program's own path is walked up,
/// and the folder is handed to the tests.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Paths are strings, so there is nothing to import.
/// ```
use std::path::{
    Path,
    PathBuf,
};

/// What:
///     `pub(crate) fn scratch_root() -> PathBuf` makes and names `test-scratch` three levels above the running test
///     program,
///     which is the build folder.
/// Why:
///     The system's temporary folder is shared memory with a quota,
///     which tests that leave folders behind fill up.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function scratchRoot(): string
/// ```
pub(crate) fn scratch_root() -> PathBuf {
    // `current_exe().ok()` turns "the path, or why not" into "the path, or none"; `and_then` asks a second question of
    // it, `ancestors().nth(3)` is the third folder above, and `to_path_buf` copies it into an owned path.
    let build: Option<PathBuf> = std::env::current_exe().ok().and_then(|program| {
        return program.ancestors().nth(3).map(Path::to_path_buf);
    });
    // `unwrap_or_else` takes the value, or runs the closure `|| ..` for one; `env!` is the package's folder, fixed
    // while compiling, and `join` adds a name to a path.
    let root: PathBuf = build
        .unwrap_or_else(|| {
            return PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("target");
        })
        .join("test-scratch");
    // `&root` lends the path; `expect` ends the test with this text when the folder cannot be made.
    std::fs::create_dir_all(&root).expect("make the scratch root");
    return root;
}
