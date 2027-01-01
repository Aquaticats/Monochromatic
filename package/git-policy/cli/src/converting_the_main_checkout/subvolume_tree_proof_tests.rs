//! Controls for the proof that an entry of a tree about to be deleted stands in the tree that is kept.
//!
//! Each control builds two plain directories,
//! so the proof is held on any filesystem and needs no subvolume.

use super::*;
use monochromatic_git_policy_test_fixtures::the_fixtures_a_git_policy_test_starts::make_fifo;
use monochromatic_git_policy_test_fixtures::the_fixtures_a_git_policy_test_starts::git_fixtures_shared_by_the_controls::fixture;
use monochromatic_disposable_test_folders::folders_child_processes_and_sinks_a_test_throws_away::disposable_test_folders::remove;
use std::os::unix::fs::symlink;
use std::path::{
    Path,
    PathBuf,
};

/// Set the modification time of a path to whole seconds after the epoch.
fn set_seconds(
    path: &Path,
    seconds: i64,
) {
    let times: [libc::timespec; 2] = [
        libc::timespec {
            tv_sec: seconds,
            tv_nsec: 0,
        },
        libc::timespec {
            tv_sec: seconds,
            tv_nsec: 0,
        },
    ];
    let name = std::ffi::CString::new(path.as_os_str().as_encoded_bytes()).expect("path text");
    // SAFETY: `name` is NUL-terminated and `times` holds two values; both outlive the call.
    let result: libc::c_int = unsafe {
        libc::utimensat(
            libc::AT_FDCWD,
            name.as_ptr(),
            times.as_ptr(),
            libc::AT_SYMLINK_NOFOLLOW,
        )
    };
    assert_eq!(result, 0, "set the time of {}", path.display());
}

/// The kind of the entry at `path`,
/// as a walk of a tree reads it.
fn kind_of(path: &Path) -> std::fs::FileType {
    return std::fs::symlink_metadata(path)
        .expect("the entry")
        .file_type();
}

/// Two folders,
/// one named as the tree about to be deleted and one as the tree that is kept.
fn trees(name: &str) -> (PathBuf, PathBuf, PathBuf) {
    let parent: PathBuf = fixture(name);
    let deleted: PathBuf = parent.join("deleted");
    let kept: PathBuf = parent.join("kept");
    std::fs::create_dir_all(deleted.as_path()).expect("deleted");
    std::fs::create_dir_all(kept.as_path()).expect("kept");
    return (parent, deleted, kept);
}

/// What:
///  A file whose modification time is older than its copy's,
///  and whose bytes are the same,
///  is proved to stand in the tree that is kept.
/// Why:
///   The proof asks the bytes and never the clock,
/// so an entry a `touch` made look old is still proved when the bytes are there,
/// and the deletion of the other tree is not held back by every timestamp a copy rewrote.
#[test]
fn a_file_whose_time_is_older_but_whose_bytes_are_equal_is_proved() {
    let (parent, deleted, kept) = trees("tree-proof-equal");
    std::fs::write(deleted.join("README.md"), b"the same bytes\n").expect("deleted");
    std::fs::write(kept.join("README.md"), b"the same bytes\n").expect("kept");
    set_seconds(deleted.join("README.md").as_path(), 1_000_000_000);
    set_seconds(kept.join("README.md").as_path(), 2_000_000_000);
    assert!(proved_to_stand(
        deleted.as_path(),
        kept.as_path(),
        Path::new("README.md"),
        kind_of(deleted.join("README.md").as_path())
    ));
    remove(parent.as_path());
}

/// What:
///  A file whose size and modification time equal its copy's but whose bytes differ is not proved.
/// Why:
///   That is the shape a write that keeps the size and the time makes,
/// and taking it for the same file is how the migration deleted a person's bytes with the old tree (issue 6420).
#[test]
fn a_file_of_the_same_size_and_time_whose_bytes_differ_is_not_proved() {
    let (parent, deleted, kept) = trees("tree-proof-same-size");
    std::fs::write(deleted.join("notes.txt"), b"AAAA\n").expect("deleted");
    std::fs::write(kept.join("notes.txt"), b"BBBB\n").expect("kept");
    set_seconds(deleted.join("notes.txt").as_path(), 1_500_000_000);
    set_seconds(kept.join("notes.txt").as_path(), 1_500_000_000);
    assert!(!proved_to_stand(
        deleted.as_path(),
        kept.as_path(),
        Path::new("notes.txt"),
        kind_of(deleted.join("notes.txt").as_path())
    ));
    remove(parent.as_path());
}

/// What:
///  A file the kept tree does not hold,
///  and one it holds as another kind of entry,
///  are both unproved.
/// Why:
///   The bytes of the first stand nowhere else,
/// and the second's do not stand there either,
/// and both are what a deletion must keep.
#[test]
fn an_entry_the_kept_tree_lacks_or_holds_as_another_kind_is_not_proved() {
    let (parent, deleted, kept) = trees("tree-proof-lacking");
    std::fs::write(deleted.join("absent.txt"), b"only here\n").expect("deleted");
    std::fs::write(deleted.join("replaced.txt"), b"a file\n").expect("deleted");
    std::fs::create_dir_all(kept.join("replaced.txt")).expect("kept");
    for name in ["absent.txt", "replaced.txt"] {
        assert!(
            !proved_to_stand(
                deleted.as_path(),
                kept.as_path(),
                Path::new(name),
                kind_of(deleted.join(name).as_path())
            ),
            "{name}"
        );
    }
    remove(parent.as_path());
}

/// What:
///  A symbolic link is proved by the name it holds and by nothing else.
/// Why:
///   A link holds no bytes of its own,
/// so a link whose target changed is the entry that changed,
/// and one whose target is the same is the entry the copy carries.
#[test]
fn a_symbolic_link_is_proved_by_the_name_it_holds() {
    let (parent, deleted, kept) = trees("tree-proof-links");
    symlink("src/main.rs", deleted.join("link")).expect("deleted link");
    symlink("src/main.rs", kept.join("link")).expect("kept link");
    assert!(proved_to_stand(
        deleted.as_path(),
        kept.as_path(),
        Path::new("link"),
        kind_of(deleted.join("link").as_path())
    ));
    std::fs::remove_file(kept.join("link")).expect("kept link");
    symlink("src/other.rs", kept.join("link")).expect("kept link");
    assert!(!proved_to_stand(
        deleted.as_path(),
        kept.as_path(),
        Path::new("link"),
        kind_of(deleted.join("link").as_path())
    ));
    remove(parent.as_path());
}

/// What:
///  A name the tree holds as a named pipe is not proved against a plain file,
///  and the proof returns instead of waiting for a writer.
/// Why:
///   A file turned into a pipe after the listing is the fourth loss of issue 6420:
/// opening it for reading waits for a writer that never comes,
/// and the read here goes through the plain-file open that refuses the pipe instead.
#[test]
fn a_named_pipe_where_a_file_stood_is_not_proved_and_is_not_waited_for() {
    let (parent, deleted, kept) = trees("tree-proof-pipe");
    make_fifo(deleted.join("changed.txt").as_path(), 0o600).expect("pipe");
    std::fs::write(kept.join("changed.txt"), b"a file\n").expect("kept");
    let started: std::time::Instant = std::time::Instant::now();
    assert!(!proved_to_stand(
        deleted.as_path(),
        kept.as_path(),
        Path::new("changed.txt"),
        kind_of(deleted.join("changed.txt").as_path())
    ));
    assert!(
        started.elapsed() < std::time::Duration::from_secs(5),
        "the proof returned at once instead of waiting for a writer"
    );
    remove(parent.as_path());
}

/// What:
///  What this program writes while it builds a tree is its own bookkeeping,
///  and a person's file that merely shares a part of those names is not.
/// Why:
///   The migration rewrites the index's stat fields on purpose,
/// so an index that differs between the two trees is no loss,
/// while a branch called `index` and a person's own `mine.lock` are the person's bytes.
#[test]
fn only_the_names_this_program_writes_are_its_own() {
    for name in [
        ".git/index",
        ".git/index.lock",
        ".git/worktrees/wt/index",
        ".git/worktrees/wt/index.lock",
        ".git/cli-git-lock-holders/26296.0123456789abcdef0123456789abcdef",
        ".cli-git-migrate-partial",
    ] {
        assert!(
            is_bookkeeping_of_this_program(Path::new(name)),
            "{name} is this program's own"
        );
    }
    for name in [
        "index",
        "refs/heads/index",
        ".git/refs/heads/index",
        ".git/refs/heads/index.lock",
        ".git/mine.lock",
        "notes.txt",
    ] {
        assert!(
            !is_bookkeeping_of_this_program(Path::new(name)),
            "{name} is the person's"
        );
    }
}
