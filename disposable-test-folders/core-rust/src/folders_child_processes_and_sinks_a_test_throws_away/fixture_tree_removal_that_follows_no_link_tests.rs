//! What:
//!  Controls of the removal in `fixture_tree_removal_that_follows_no_link.rs`.
//! Why:
//!  The removal runs after nearly every test,
//!  so a tree it leaves or a file it takes from outside is noticed here first.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // fixture-tree-removal-that-follows-no-link.unit.test.ts
//! ```

/// What:
///  The removal under test.
/// Why:
///  Both controls call it with a folder of their own.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { removeTheTree } from './fixture-tree-removal-that-follows-no-link.ts';
/// ```
use super::remove_the_tree;
/// What:
///  `fixture` makes a folder of a test's own.
/// Why:
///  A control never works in a folder another test holds.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { fixture } from './disposable-test-folders.ts';
/// ```
use crate::folders_child_processes_and_sinks_a_test_throws_away::disposable_test_folders::fixture;
/// What:
///  `Path` is the borrowed path and `PathBuf` the owned one.
/// Why:
///  The deep path is built up part by part,
///  so it has to own its text.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in: a path is a string there.
/// ```
use std::path::{
    Path,
    PathBuf,
};

/// What:
///  Open files the process may still open under the lowered limit.
/// Why:
///  Enough to list a folder,
///  and far fewer than the levels of the tree.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const ROOM = 8;
/// ```
const ROOM: libc::rlim_t = 8;

/// What:
///  The limit of open files this process has now.
/// Why:
///  The control compares it before and after the removal.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function openFileLimit(): { soft: number; hard: number }
/// ```
fn open_file_limit() -> libc::rlimit {
    let mut limit: libc::rlimit = libc::rlimit {
        rlim_cur: 0,
        rlim_max: 0,
    };
    // SAFETY: the pointer names `limit`, a whole `rlimit` that outlives the call.
    let read: libc::c_int = unsafe { libc::getrlimit(libc::RLIMIT_NOFILE, &raw mut limit) };
    assert_eq!(read, 0, "the limit of open files is readable");
    return limit;
}

/// A tree with more levels than the process may open files goes whole,
/// and the limit afterwards is the one before.
/// nextest gives each test a process of its own,
/// so the lowered limit reaches no other test.
#[test]
fn a_tree_deeper_than_the_open_file_limit_goes_and_the_limit_stays() {
    let root: PathBuf = fixture("deep-removal");
    let tree: PathBuf = root.join("tree");
    let highest_open: libc::rlim_t = std::fs::read_dir("/proc/self/fd")
        .expect("this process's open files")
        .filter_map(|entry| {
            return entry
                .ok()?
                .file_name()
                .to_str()?
                .parse::<libc::rlim_t>()
                .ok();
        })
        .max()
        .expect("a process has open files");
    let lowered: libc::rlimit = libc::rlimit {
        rlim_cur: highest_open + ROOM,
        rlim_max: open_file_limit().rlim_max,
    };
    let mut deepest: PathBuf = tree.clone();
    for _level in 0..=lowered.rlim_cur {
        deepest.push("d");
    }
    std::fs::create_dir_all(deepest.as_path()).expect("a deep tree");
    // SAFETY: the pointer names `lowered`, a whole `rlimit` that outlives the call.
    let set: libc::c_int = unsafe { libc::setrlimit(libc::RLIMIT_NOFILE, &raw const lowered) };
    assert_eq!(set, 0, "a lower limit is always allowed");
    assert_eq!(
        std::fs::remove_dir_all(tree.as_path())
            .expect_err("the standard removal alone runs out of open files")
            .raw_os_error(),
        Some(libc::EMFILE)
    );
    remove_the_tree(tree.as_path()).expect("the tree goes");
    assert!(!tree.exists(), "nothing of the tree is left");
    assert_eq!(open_file_limit().rlim_cur, lowered.rlim_cur);
}

/// A link inside the tree goes,
/// and what it points at stays.
#[test]
fn a_link_in_the_tree_goes_and_its_target_stays() {
    let root: PathBuf = fixture("linked-removal");
    let outside: PathBuf = root.join("outside");
    std::fs::create_dir(outside.as_path()).expect("a folder outside the tree");
    let kept: PathBuf = outside.join("kept.txt");
    std::fs::write(kept.as_path(), "kept").expect("a file outside the tree");
    let tree: PathBuf = root.join("tree");
    std::fs::create_dir(tree.as_path()).expect("the tree");
    std::os::unix::fs::symlink(outside.as_path(), tree.join("link"))
        .expect("a link out of the tree");
    remove_the_tree(tree.as_path()).expect("the tree goes");
    assert!(!tree.exists(), "nothing of the tree is left");
    assert!(Path::new(kept.as_path()).exists(), "the file outside stays");
}
