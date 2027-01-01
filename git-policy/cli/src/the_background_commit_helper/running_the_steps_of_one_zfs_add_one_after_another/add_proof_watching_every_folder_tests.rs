//! Controls of the walk that watches every folder of a clone and reads every entry's change time.
//! The clone is an ordinary folder:
//! the walk asks nothing of ZFS.

use super::ChangeTime;
use crate::extra_working_folders_for_one_project::what_one_zfs_add_asks_the_pool_proves_and_writes_down::add_proof_when_a_clone_was_made::read_when_now;
use crate::the_background_commit_helper::running_the_steps_of_one_zfs_add_one_after_another::add_proof_writes_after_the_comparison::WritesAfterTheComparison;
use monochromatic_disposable_test_folders::folders_child_processes_and_sinks_a_test_throws_away::disposable_test_folders::{
    fixture,
    remove,
};
use std::os::unix::fs::{
    MetadataExt as _,
    PermissionsExt as _,
};
use std::path::{
    Path,
    PathBuf,
};
use std::time::{
    Duration,
    Instant,
};

/// The longest the control waits for the coarse clock to pass the tree's newest change.
const CLOCK_WAIT: Duration = Duration::from_secs(10);

/// The coarse clock as a change time.
fn now() -> ChangeTime {
    let realtime: i128 = read_when_now().expect("the clocks answer").realtime;
    return (
        i64::try_from(realtime / 1_000_000_000).expect("seconds"),
        i64::try_from(realtime % 1_000_000_000).expect("nanoseconds"),
    );
}

/// A tree of one folder with one file in it,
/// and a time every entry of it is older than and every later change is not.
fn a_tree(name: &str) -> (PathBuf, ChangeTime) {
    let root: PathBuf = fixture(name);
    std::fs::create_dir_all(root.join("folder/inner")).expect("the folders");
    std::fs::write(root.join("folder/inner/file"), b"first").expect("the file");
    let newest: std::fs::Metadata =
        std::fs::metadata(root.join("folder/inner/file")).expect("facts");
    let started: Instant = Instant::now();
    loop {
        let since: ChangeTime = now();
        if since > (newest.ctime(), newest.ctime_nsec()) {
            return (root, since);
        }
        assert!(started.elapsed() < CLOCK_WAIT, "the clock did not move on");
        std::thread::yield_now();
    }
}

/// The one changed path the walk answers.
fn changed_in(
    root: &Path,
    since: ChangeTime,
) -> Option<Vec<u8>> {
    let (_watch, changed) =
        WritesAfterTheComparison::watch_every_folder_reading_change_times(root, since)
            .expect("the tree is walked");
    return changed;
}

#[test]
fn a_tree_nobody_touched_answers_no_changed_entry() {
    let (root, since) = a_tree("change-times-untouched");
    let _read: Vec<u8> = std::fs::read(root.join("folder/inner/file")).expect("a read");
    assert_eq!(changed_in(root.as_path(), since), None);
    remove(root.as_path());
}

#[test]
fn each_kind_of_change_answers_a_changed_entry() {
    let changes: &[(&str, fn(&Path), &[&str])] = &[
        ("added", add, &["folder/inner", "folder/inner/note"]),
        ("changed", change, &["folder/inner/file"]),
        ("renamed", rename, &["folder/inner", "folder/inner/renamed"]),
        ("executable", make_executable, &["folder/inner/file"]),
        ("attribute", give_an_attribute, &["folder/inner/file"]),
        ("removed", take_away, &["folder/inner"]),
    ];
    for (name, act, answers) in changes {
        let (root, since) = a_tree(format!("change-times-{name}").as_str());
        act(root.as_path());
        let changed: Vec<u8> = changed_in(root.as_path(), since)
            .unwrap_or_else(|| panic!("the walk missed the {name} change"));
        let shown: String = String::from_utf8_lossy(changed.as_slice()).into_owned();
        assert!(answers.contains(&shown.as_str()), "{name}: {shown}");
        remove(root.as_path());
    }
}

/// A change made once the walk is over is in the watch the walk left.
#[test]
fn the_watch_the_walk_leaves_holds_a_later_change() {
    let (root, since) = a_tree("change-times-late");
    let (watch, changed) =
        WritesAfterTheComparison::watch_every_folder_reading_change_times(root.as_path(), since)
            .expect("the tree is walked");
    assert_eq!(changed, None);
    change(root.as_path());
    let late = watch
        .what_changed_since_it_was_armed()
        .expect("the watch reads")
        .expect("the change is queued");
    assert_eq!(late.path, Some(b"folder/inner/file".to_vec()));
    remove(root.as_path());
}

fn add(root: &Path) {
    std::fs::write(root.join("folder/inner/note"), b"a note").expect("the added file");
}

fn change(root: &Path) {
    std::fs::write(root.join("folder/inner/file"), b"other").expect("the changed file");
}

fn rename(root: &Path) {
    std::fs::rename(
        root.join("folder/inner/file"),
        root.join("folder/inner/renamed"),
    )
    .expect("the rename");
}

fn make_executable(root: &Path) {
    std::fs::set_permissions(
        root.join("folder/inner/file"),
        std::fs::Permissions::from_mode(0o755),
    )
    .expect("the mode");
}

fn give_an_attribute(root: &Path) {
    use std::os::unix::ffi::OsStrExt as _;
    let path: std::ffi::CString =
        std::ffi::CString::new(root.join("folder/inner/file").as_os_str().as_bytes())
            .expect("a path without NUL");
    let value: &[u8] = b"a note";
    // SAFETY: both strings are NUL-terminated and the value's length is its own.
    let answer: libc::c_int = unsafe {
        libc::setxattr(
            path.as_ptr(),
            c"user.a-note".as_ptr(),
            value.as_ptr().cast(),
            value.len(),
            0,
        )
    };
    assert_eq!(answer, 0, "{}", std::io::Error::last_os_error());
}

fn take_away(root: &Path) {
    std::fs::remove_file(root.join("folder/inner/file")).expect("the removal");
}
