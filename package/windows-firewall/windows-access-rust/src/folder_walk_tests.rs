//! Controls for walking a folder's program files without looping on links.

/// Everything in the file under test,
/// its private names included.
use super::*;

/// What:
///     `std::sync::atomic::{ Ordering, AtomicU64 }` gives each test a unique scratch folder name.
///     Its sibling `Mutex` would serialize tests that could run in parallel.
/// Why:
///     Parallel tests must not share a folder under the build directory.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // `crypto.randomUUID()` names a unique folder.
/// ```
use std::sync::atomic::{
    AtomicU64,
    Ordering,
};

/// Counter that makes every test's scratch folder unique.
static NEXT_SCRATCH: AtomicU64 = AtomicU64::new(0);

/// What:
///     `SCRATCH_ROOT` is the folder under the crate's build directory where test fixtures are made.
/// Why:
///     The repository forbids scratch under the system temporary directory.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const SCRATCH_ROOT = `${import.meta.dirname}/../target/test-scratch`;
/// ```
fn scratch_root() -> PathBuf {
    return Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("target")
        .join("test-scratch");
}

/// Make a fresh scratch folder and return its path.
fn scratch_folder(label: &str) -> PathBuf {
    let number: u64 = NEXT_SCRATCH.fetch_add(1, Ordering::SeqCst);
    let path: PathBuf = scratch_root().join(format!("{label}-{}-{number}", std::process::id()));
    std::fs::create_dir_all(path.as_path()).expect("scratch folder is made");
    return path;
}

/// Write a file with the given text inside a folder,
/// creating parent folders.
fn write_file(
    path: &Path,
    source: &str,
) {
    if let Some(parent) = path.parent() {
        std::fs::create_dir_all(parent).expect("parent folder is made");
    }
    std::fs::write(path, source).expect("fixture file is written");
}

/// A folder with nested subfolders lists every program file,
/// ignoring case and other files.
#[test]
fn nested_program_files_are_listed() {
    let root: PathBuf = scratch_folder("nested");
    write_file(root.join("top.exe").as_path(), "top");
    write_file(root.join("readme.txt").as_path(), "text");
    write_file(root.join("sub").join("child.EXE").as_path(), "child");
    write_file(
        root.join("sub").join("deeper").join("leaf.exe").as_path(),
        "leaf",
    );
    let found: Vec<PathBuf> = program_files_in_folder(root.as_path()).expect("folder is readable");
    assert_eq!(
        found,
        vec![
            root.join("sub").join("child.EXE"),
            root.join("sub").join("deeper").join("leaf.exe"),
            root.join("top.exe"),
        ]
    );
    std::fs::remove_dir_all(root.as_path()).expect("scratch folder is removed");
}

/// A symlink loop back to the root does not make the walk repeat or fail.
#[cfg(unix)]
#[test]
fn symbolic_link_loop_is_not_followed_forever() {
    let root: PathBuf = scratch_folder("loop");
    write_file(root.join("app.exe").as_path(), "app");
    std::os::unix::fs::symlink(root.as_path(), root.join("again").as_path())
        .expect("loop link is made");
    let found: Vec<PathBuf> = program_files_in_folder(root.as_path()).expect("folder is readable");
    assert_eq!(found, vec![root.join("app.exe")]);
    std::fs::remove_dir_all(root.as_path()).expect("scratch folder is removed");
}

/// A link to a folder outside the root is followed once and its program listed under the link path.
#[cfg(unix)]
#[test]
fn link_to_another_folder_is_followed() {
    let root: PathBuf = scratch_folder("linked-root");
    let target: PathBuf = scratch_folder("linked-target");
    write_file(target.join("outside.exe").as_path(), "outside");
    std::os::unix::fs::symlink(target.as_path(), root.join("link").as_path())
        .expect("folder link is made");
    let found: Vec<PathBuf> = program_files_in_folder(root.as_path()).expect("folder is readable");
    assert_eq!(found, vec![root.join("link").join("outside.exe")]);
    std::fs::remove_dir_all(root.as_path()).expect("scratch root is removed");
    std::fs::remove_dir_all(target.as_path()).expect("scratch target is removed");
}

/// A missing root returns the system's own message,
/// while an unreadable child is skipped.
#[test]
fn missing_root_is_an_error_and_unreadable_child_is_skipped() {
    let root: PathBuf = scratch_folder("missing-child");
    write_file(root.join("kept.exe").as_path(), "kept");
    let missing: PathBuf = root.join("does-not-exist");
    let expected: String = std::fs::read_dir(missing.as_path())
        .expect_err("missing folder cannot be read")
        .to_string();
    let error: AccessError =
        program_files_in_folder(missing.as_path()).expect_err("missing root fails");
    assert_eq!(error.message(), expected);
    #[cfg(unix)]
    {
        let blocked: PathBuf = root.join("blocked");
        std::fs::create_dir_all(blocked.as_path()).expect("blocked folder is made");
        write_file(blocked.join("hidden.exe").as_path(), "hidden");
        std::fs::set_permissions(
            blocked.as_path(),
            std::os::unix::fs::PermissionsExt::from_mode(0o0),
        )
        .expect("permissions are changed");
        let found: Vec<PathBuf> =
            program_files_in_folder(root.as_path()).expect("root is readable");
        assert_eq!(found, vec![root.join("kept.exe")]);
        std::fs::set_permissions(
            blocked.as_path(),
            std::os::unix::fs::PermissionsExt::from_mode(0o700),
        )
        .expect("permissions are restored");
    }
    std::fs::remove_dir_all(root.as_path()).expect("scratch folder is removed");
}

/// A real Windows folder is walked with the same result.
#[cfg(windows)]
#[test]
fn windows_folder_is_walked() {
    let root: PathBuf = scratch_folder("windows-walk");
    write_file(root.join("app.exe").as_path(), "app");
    write_file(root.join("sub").join("child.exe").as_path(), "child");
    let found: Vec<PathBuf> = program_files_in_folder(root.as_path()).expect("folder is readable");
    assert_eq!(
        found,
        vec![root.join("app.exe"), root.join("sub").join("child.exe")]
    );
    std::fs::remove_dir_all(root.as_path()).expect("scratch folder is removed");
}
