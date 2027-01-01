//! Controls for walking a folder's program files without looping on links.

/// Import what `folder_walk.rs` defines.
/// What:
///     `super::*` brings the walk through a folder and what it returns about files and unreadable places.
/// Why:
///     The tests build folders with links that lead back into themselves
///     and call the walk on them.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import * as folderWalk from './folder_walk';
/// ```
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

/// Returns only the found paths of a search result list.
fn found_paths(files: &[FoundFile]) -> Vec<PathBuf> {
    return files
        .iter()
        .map(|file| return file.found_path.clone())
        .collect();
}

/// Returns only the real paths of a search result list.
#[cfg(unix)]
fn real_paths(files: &[FoundFile]) -> Vec<PathBuf> {
    return files
        .iter()
        .map(|file| return file.real_path.clone())
        .collect();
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
    let found: Vec<FoundFile> =
        program_files_in_folder(root.as_path()).expect("folder is readable");
    assert_eq!(
        found_paths(found.as_slice()),
        vec![
            root.join("sub").join("child.EXE"),
            root.join("sub").join("deeper").join("leaf.exe"),
            root.join("top.exe"),
        ]
    );
    #[cfg(unix)]
    assert!(
        found
            .iter()
            .all(|file| return file.found_path == file.real_path)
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
    let found: Vec<FoundFile> =
        program_files_in_folder(root.as_path()).expect("folder is readable");
    assert_eq!(found_paths(found.as_slice()), vec![root.join("app.exe")]);
    std::fs::remove_dir_all(root.as_path()).expect("scratch folder is removed");
}

/// A link to a folder outside the root is followed once,
/// and its program carries the link path as found and the target as real path.
#[cfg(unix)]
#[test]
fn link_to_another_folder_is_followed() {
    let root: PathBuf = scratch_folder("linked-root");
    let target: PathBuf = scratch_folder("linked-target");
    write_file(target.join("outside.exe").as_path(), "outside");
    std::os::unix::fs::symlink(target.as_path(), root.join("link").as_path())
        .expect("folder link is made");
    let found: Vec<FoundFile> =
        program_files_in_folder(root.as_path()).expect("folder is readable");
    assert_eq!(
        found_paths(found.as_slice()),
        vec![root.join("link").join("outside.exe")]
    );
    assert_eq!(
        real_paths(found.as_slice()),
        vec![target.join("outside.exe")]
    );
    std::fs::remove_dir_all(root.as_path()).expect("scratch root is removed");
    std::fs::remove_dir_all(target.as_path()).expect("scratch target is removed");
}

/// A link to a whole drive inside the searched folder is not gone through:
/// its programs would all get the decision about one folder.
#[cfg(unix)]
#[test]
fn link_to_a_whole_drive_is_not_followed() {
    let root: PathBuf = scratch_folder("linked-drive");
    write_file(root.join("app.exe").as_path(), "app");
    std::os::unix::fs::symlink("/", root.join("everything").as_path()).expect("drive link is made");
    let found: Vec<FoundFile> =
        program_files_in_folder(root.as_path()).expect("folder is readable");
    assert_eq!(found_paths(found.as_slice()), vec![root.join("app.exe")]);
    std::fs::remove_file(root.join("everything").as_path()).expect("drive link is removed");
    std::fs::remove_dir_all(root.as_path()).expect("scratch folder is removed");
}

/// A junction to a folder of Windows inside the searched folder is not gone through,
/// while a junction to an ordinary folder is.
#[cfg(windows)]
#[test]
fn junction_into_the_folder_of_windows_is_not_followed() {
    // `mklink` takes a `/` in a path for the start of an option, and the real path has none.
    let real = |folder: PathBuf| return canonical_real(folder.as_path()).expect("folder is there");
    let root: PathBuf = real(scratch_folder("junction-windows"));
    let store: PathBuf = real(scratch_folder("junction-store"));
    write_file(root.join("app.exe").as_path(), "app");
    write_file(store.join("tool.exe").as_path(), "tool");
    let system: PathBuf =
        crate::firewall_netsh_windows::system_directory().expect("Windows names its system folder");
    for (name, target) in [("system", &system), ("store", &store)] {
        let made = std::process::Command::new(system.join("cmd.exe"))
            .args(["/c", "mklink", "/J"])
            .arg(root.join(name))
            .arg(target)
            .output()
            .expect("mklink runs");
        assert!(made.status.success(), "{name}: {made:?}");
    }
    let found: Vec<FoundFile> =
        program_files_in_folder(root.as_path()).expect("folder is readable");
    let paths: Vec<PathBuf> = found_paths(found.as_slice());
    let at_places: FolderWalk =
        program_files_at_places(root.as_path(), &[root.join("system"), root.join("store")])
            .expect("folder is readable");
    // `remove_dir` takes the junction away and leaves what it leads to.
    std::fs::remove_dir(root.join("system")).expect("junction is removed");
    std::fs::remove_dir(root.join("store")).expect("junction is removed");
    std::fs::remove_dir_all(root.as_path()).expect("scratch root is removed");
    std::fs::remove_dir_all(store.as_path()).expect("scratch store is removed");
    assert_eq!(
        paths,
        vec![root.join("app.exe"), root.join("store").join("tool.exe")]
    );
    assert_eq!(
        found_paths(at_places.files.as_slice()),
        vec![root.join("store").join("tool.exe")]
    );
}

/// Turns an empty file into the kind of placeholder Windows makes for an app from the Store.
/// It cannot be opened afterwards,
/// only looked at.
#[cfg(windows)]
fn make_app_placeholder(path: &Path) {
    use std::os::windows::fs::OpenOptionsExt;
    use std::os::windows::io::AsRawHandle;
    // These three numbers are from `winioctl.h`, `winbase.h` and `winnt.h`.
    const FSCTL_SET_REPARSE_POINT: u32 = 0x0009_00A4;
    const FILE_FLAG_OPEN_REPARSE_POINT: u32 = 0x0020_0000;
    const IO_REPARSE_TAG_APPEXECLINK: u32 = 0x8000_001B;
    std::fs::write(path, "").expect("empty file is made");
    // Version 3, then the package, the app, its program and its kind, each ended by a zero.
    let mut content: Vec<u8> = Vec::from(3_u32.to_le_bytes());
    for text in ["Test_1", "Test_1!App", r"C:\nowhere\app.exe", "0"] {
        // `.chain` adds the zero after the letters of this text.
        for unit in text.encode_utf16().chain(std::iter::once(0)) {
            content.extend_from_slice(&unit.to_le_bytes());
        }
    }
    let mut buffer: Vec<u8> = Vec::from(IO_REPARSE_TAG_APPEXECLINK.to_le_bytes());
    let length: u16 = u16::try_from(content.len()).expect("content is short");
    buffer.extend_from_slice(&length.to_le_bytes());
    buffer.extend_from_slice(&0_u16.to_le_bytes());
    buffer.extend_from_slice(content.as_slice());
    let file: std::fs::File = std::fs::OpenOptions::new()
        .write(true)
        .custom_flags(FILE_FLAG_OPEN_REPARSE_POINT)
        .open(path)
        .expect("empty file opens");
    // SAFETY: the handle is open and the buffer lives until the call returns.
    unsafe {
        windows::Win32::System::IO::DeviceIoControl(
            windows::Win32::Foundation::HANDLE(file.as_raw_handle()),
            FSCTL_SET_REPARSE_POINT,
            Some(buffer.as_ptr().cast()),
            u32::try_from(buffer.len()).expect("buffer is short"),
            None,
            0,
            None,
            None,
        )
    }
    .expect("placeholder is made");
}

/// The empty files under `WindowsApps` are no programs and nothing is missing without them,
/// so they are neither found nor reported.
#[cfg(windows)]
#[test]
fn placeholders_of_store_apps_are_passed_over() {
    let root: PathBuf = scratch_folder("app-placeholder");
    write_file(root.join("real.exe").as_path(), "real");
    let placeholder: PathBuf = root.join("winget.exe");
    make_app_placeholder(placeholder.as_path());
    assert!(
        std::fs::File::open(placeholder.as_path()).is_err(),
        "the placeholder cannot be opened, as on a real PC"
    );
    let report: FolderWalk =
        program_files_in_folder_report(root.as_path(), |_found| {}, &|| return false)
            .expect("folder is readable");
    std::fs::remove_dir_all(root.as_path()).expect("scratch folder is removed");
    assert_eq!(
        found_paths(report.files.as_slice()),
        vec![root.join("real.exe")]
    );
    assert!(report.unreadable.is_empty(), "{:?}", report.unreadable);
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
        let found: Vec<FoundFile> =
            program_files_in_folder(root.as_path()).expect("root is readable");
        assert_eq!(found_paths(found.as_slice()), vec![root.join("kept.exe")]);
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
    let found: Vec<FoundFile> =
        program_files_in_folder(root.as_path()).expect("folder is readable");
    assert_eq!(
        found_paths(found.as_slice()),
        vec![root.join("app.exe"), root.join("sub").join("child.exe")]
    );
    std::fs::remove_dir_all(root.as_path()).expect("scratch folder is removed");
}

/// Measure the time to walk the real Windows folder twice,
/// printing each run in milliseconds.
#[cfg(windows)]
#[test]
#[ignore]
fn measure_windows_folder_search_time() {
    let folder: PathBuf = PathBuf::from(r"C:\Windows");
    for run in 1..=2 {
        let started = std::time::Instant::now();
        let found = program_files_in_folder(folder.as_path()).expect("C:\\Windows is readable");
        let elapsed = started.elapsed();
        println!(
            "measure_windows_folder_search_time run={} count={} ms={:.3}",
            run,
            found.len(),
            elapsed.as_secs_f64() * 1000.0
        );
    }
}

/// The one search reports found counts and stops when cancelled.
#[test]
fn report_walk_reports_progress_and_cancels() {
    let root: PathBuf = scratch_folder("report-walk");
    write_file(root.join("a.exe").as_path(), "a");
    write_file(root.join("b.exe").as_path(), "b");
    let mut last: u32 = 0;
    let report: FolderWalk =
        program_files_in_folder_report(root.as_path(), |found| last = found, &|| return false)
            .expect("folder is readable");
    assert_eq!(report.files.len(), 2);
    assert!(last >= 2);
    let cancelled: FolderWalk =
        program_files_in_folder_report(root.as_path(), |_found| {}, &|| return true)
            .expect("folder is readable");
    assert!(cancelled.cancelled);
    std::fs::remove_dir_all(root.as_path()).expect("scratch folder is removed");
}

/// Only the named places are looked at,
/// a folder with everything below it.
/// A place that is gone is nothing,
/// and one inside another is found once.
#[test]
fn places_are_looked_at_and_nothing_else() {
    let root: PathBuf = scratch_folder("places");
    for name in [
        "named.exe",
        "other.exe",
        "new/deep/inner.exe",
        "new/notes.txt",
    ] {
        write_file(root.join(name).as_path(), "text");
    }
    let places: Vec<PathBuf> = ["named.exe", "new/deep", "new", "gone.exe"]
        .iter()
        .map(|name| return root.join(name))
        .collect();
    let report: FolderWalk =
        program_files_at_places(root.as_path(), places.as_slice()).expect("the folder is there");
    std::fs::remove_dir_all(root.as_path()).expect("scratch folder is removed");
    let inner: PathBuf = root.join("new").join("deep").join("inner.exe");
    assert_eq!(
        found_paths(report.files.as_slice()),
        vec![root.join("named.exe"), inner]
    );
    assert_eq!(report.unreadable, Vec::<PathBuf>::new());
}

/// When the folder is gone nobody can say anything about places in it.
#[test]
fn places_in_a_missing_folder_are_an_error() {
    let root: PathBuf = scratch_root().join("never-made");
    assert!(program_files_at_places(root.as_path(), &[root.join("app.exe")]).is_err());
}

/// A new link is treated as in a search of the whole folder:
/// one to another folder is gone through,
/// and one to a whole drive is not.
#[cfg(unix)]
#[test]
fn a_link_at_a_place_follows_the_rule_of_the_whole_search() {
    let root: PathBuf = scratch_folder("place-links");
    let target: PathBuf = scratch_folder("place-target");
    write_file(target.join("outside.exe").as_path(), "outside");
    std::os::unix::fs::symlink(target.as_path(), root.join("link")).expect("folder link is made");
    std::os::unix::fs::symlink("/", root.join("everything")).expect("drive link is made");
    let report: FolderWalk = program_files_at_places(
        root.as_path(),
        &[root.join("link"), root.join("everything")],
    )
    .expect("the folder is there");
    std::fs::remove_file(root.join("everything")).expect("drive link is removed");
    std::fs::remove_dir_all(root.as_path()).expect("scratch root is removed");
    std::fs::remove_dir_all(target.as_path()).expect("scratch target is removed");
    assert_eq!(
        real_paths(report.files.as_slice()),
        vec![target.join("outside.exe")]
    );
}
