//! Where tests make their files:
//! beside the test program,
//! never the system temporary folder.

/// A path for one test's files,
/// under the folder the running test program is in.
pub(crate) fn base(name: &str) -> std::path::PathBuf {
    let program = std::env::current_exe().expect("the test program has a path");
    return program
        .parent()
        .expect("a program is inside a folder")
        .join("test-files")
        .join(name);
}
