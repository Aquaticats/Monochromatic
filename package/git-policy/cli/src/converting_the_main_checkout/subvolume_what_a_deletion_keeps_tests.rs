//! Controls for what a deletion keeps of a tree it cannot prove the other tree holds.
//!
//! Each control builds two plain directories,
//! so the rule holds on any filesystem and needs no subvolume.

use super::*;
use monochromatic_git_policy_test_fixtures::the_fixtures_a_git_policy_test_starts::git_fixtures_shared_by_the_controls::fixture;
use monochromatic_disposable_test_folders::folders_child_processes_and_sinks_a_test_throws_away::disposable_test_folders::{
    remove,
};
use std::collections::BTreeSet;
use std::path::{
    Path,
    PathBuf,
};

/// Two folders,
/// one named as the tree about to be deleted and one as the tree that is kept,
/// with a folder beside them for what the deletion keeps.
fn trees(name: &str) -> (PathBuf, PathBuf, PathBuf, PathBuf) {
    let parent: PathBuf = fixture(name);
    let deleted: PathBuf = parent.join("deleted");
    let kept: PathBuf = parent.join("kept");
    let folder: PathBuf = parent.join("kept-from-the-deletion");
    std::fs::create_dir_all(deleted.as_path()).expect("deleted");
    std::fs::create_dir_all(kept.as_path()).expect("kept");
    return (parent, deleted, kept, folder);
}

/// What:
///  An entry whose bytes the kept tree does not hold is moved into the folder,
///  under the path it held,
///  and the lines name it.
/// Why:
///   This is the loss of issue 6420:
/// the old tree held bytes the checkout did not,
/// and the deletion took them away with no word.
/// The bytes are kept and the person is told where they are.
#[test]
fn an_entry_the_kept_tree_does_not_hold_is_moved_into_the_folder_and_named() {
    let (parent, deleted, kept, folder) = trees("deletion-keeps-one");
    std::fs::create_dir_all(deleted.join("src")).expect("deleted src");
    std::fs::write(deleted.join("src/restored.rs"), b"the only copy\n").expect("deleted file");
    std::fs::create_dir_all(kept.join("src")).expect("kept src");
    std::fs::write(kept.join("src/restored.rs"), b"the checkout's version\n").expect("kept file");
    let found = keep_what_the_deletion_does_not_prove(
        deleted.as_path(),
        kept.as_path(),
        &BTreeSet::new(),
        folder.as_path(),
        None,
    )
    .expect("the walk");
    assert_eq!(found.entries, vec![PathBuf::from("src/restored.rs")]);
    assert_eq!(
        std::fs::read(folder.join("src/restored.rs")).expect("kept"),
        b"the only copy\n"
    );
    let lines: Vec<String> = what_was_kept(folder.as_path(), &found);
    assert!(
        lines.iter().any(|line: &String| {
            return line.contains("1 entr(ies)") && line.contains(&folder.display().to_string());
        }),
        "{lines:#?}"
    );
    assert!(
        lines
            .iter()
            .any(|line: &String| return line.contains("kept src/restored.rs")),
        "{lines:#?}"
    );
    remove(parent.as_path());
}

/// What:
///  A tree whose every byte the kept tree holds keeps nothing,
///  and says nothing.
/// Why:
///   The ordinary case after a quiet migration is this one,
/// and the folder must not grow a copy of the whole tree.
#[test]
fn a_tree_every_byte_of_which_stands_in_the_kept_tree_keeps_nothing() {
    let (parent, deleted, kept, folder) = trees("deletion-keeps-none");
    std::fs::write(deleted.join("README.md"), b"readme\n").expect("deleted");
    std::fs::write(kept.join("README.md"), b"readme\n").expect("kept");
    std::fs::create_dir_all(deleted.join("empty")).expect("deleted directory");
    let found = keep_what_the_deletion_does_not_prove(
        deleted.as_path(),
        kept.as_path(),
        &BTreeSet::new(),
        folder.as_path(),
        None,
    )
    .expect("the walk");
    assert!(
        found.entries.is_empty() && found.left.is_empty(),
        "{:?} {:?}",
        found.entries,
        found.left
    );
    assert!(!folder.exists(), "no folder is made for nothing");
    assert!(what_was_kept(folder.as_path(), &found).is_empty());
    remove(parent.as_path());
}

/// What:
///  What the person accepted with a flag is neither kept nor refused.
/// Why:
///   `--discard-left-out` and `--discard-unreadable` are the person's word for those paths,
/// and the deletion must take them rather than keep a copy the person did not ask for.
#[test]
fn what_the_person_accepted_is_neither_kept_nor_refused() {
    let (parent, deleted, kept, folder) = trees("deletion-keeps-accepted");
    std::fs::write(deleted.join("gone.txt"), b"deleted in the checkout\n").expect("deleted");
    std::fs::write(deleted.join("secret.log"), b"unreadable\n").expect("deleted");
    let mut accepted: BTreeSet<PathBuf> = BTreeSet::new();
    accepted.insert(PathBuf::from("gone.txt"));
    accepted.insert(PathBuf::from("secret.log"));
    let found = keep_what_the_deletion_does_not_prove(
        deleted.as_path(),
        kept.as_path(),
        &accepted,
        folder.as_path(),
        None,
    )
    .expect("the walk");
    assert!(
        found.entries.is_empty() && found.left.is_empty(),
        "{:?} {:?}",
        found.entries,
        found.left
    );
    remove(parent.as_path());
}

/// What:
///  A name the folder already holds with the same bytes proves the entry,
///  and one it holds with other bytes leaves the entry where it stands.
/// Why:
///   The folder is never replaced by a later run,
/// so an earlier run's copy still names that path's bytes,
/// while a copy holding something else must not be overwritten and the entry its bytes are the only record of may
///  not be deleted.
#[test]
fn what_the_folder_already_holds_is_compared_and_never_replaced() {
    let (parent, deleted, kept, folder) = trees("deletion-keeps-twice");
    std::fs::write(deleted.join("same.txt"), b"kept before\n").expect("deleted");
    std::fs::write(deleted.join("other.txt"), b"kept before\n").expect("deleted");
    std::fs::create_dir_all(folder.as_path()).expect("folder");
    std::fs::write(folder.join("same.txt"), b"kept before\n").expect("folder copy");
    std::fs::write(folder.join("other.txt"), b"a different thing\n").expect("folder copy");
    let found = keep_what_the_deletion_does_not_prove(
        deleted.as_path(),
        kept.as_path(),
        &BTreeSet::new(),
        folder.as_path(),
        None,
    )
    .expect("the walk");
    assert_eq!(found.entries, vec![PathBuf::from("same.txt")]);
    assert_eq!(found.left, vec![PathBuf::from("other.txt")]);
    assert_eq!(
        std::fs::read(folder.join("other.txt")).expect("the folder's own"),
        b"a different thing\n"
    );
    assert!(
        deleted.join("other.txt").exists(),
        "the entry that could not be kept stays where it is"
    );
    remove(parent.as_path());
}

/// What:
///  A directory that cannot be listed is never walked past:
///  its bytes are either moved whole or left where they stand,
///  and the deletion is refused while they stand only there.
/// Why:
///   A copy cannot read what it cannot list either,
/// so nothing below the directory can be judged.
///  The kernel refuses to rename a directory this user cannot search
/// (measured:
/// `rename(2)` of a mode-0000 directory answers `EACCES`,
/// and so does one of mode 0111),
/// so on this filesystem the outcome is the refusal,
/// and the branch that moves the directory is there for a directory whose listing fails for another reason.
///  Either way nothing of it is deleted.
#[test]
fn a_directory_that_cannot_be_listed_is_moved_whole_or_left_where_it_stands() {
    // A root account reads a mode-000 directory, so this control cannot make one; it says so and passes.
    // SAFETY: `geteuid` takes no arguments and cannot fail.
    if unsafe { libc::geteuid() } == 0 {
        eprintln!("CONTROL NOT RUN: a root account can list a mode-000 directory");
        return;
    }
    let (parent, deleted, kept, folder) = trees("deletion-keeps-unlistable");
    std::fs::create_dir_all(deleted.join("closed")).expect("deleted directory");
    std::fs::write(deleted.join("closed/file.txt"), b"unreachable\n").expect("deleted file");
    std::fs::set_permissions(
        deleted.join("closed"),
        std::os::unix::fs::PermissionsExt::from_mode(0o000),
    )
    .expect("close the directory");
    let found = keep_what_the_deletion_does_not_prove(
        deleted.as_path(),
        kept.as_path(),
        &BTreeSet::new(),
        folder.as_path(),
        None,
    )
    .expect("the walk");
    // The entry is either moved into the folder or named as one that could not be kept, and never neither.
    let moved: bool = found.entries == vec![PathBuf::from("closed")];
    let refused: bool = found.left == vec![PathBuf::from("closed")];
    assert!(
        moved || refused,
        "the entry is kept or refused: {:?} {:?}",
        found.entries,
        found.left
    );
    assert!(!(moved && refused), "the entry is named once");
    // Wherever the directory stands, the bytes below it stand somewhere and nothing of them was deleted.
    let below: PathBuf = if moved {
        folder.join("closed/file.txt")
    } else {
        deleted.join("closed/file.txt")
    };
    let directory: PathBuf = if moved {
        folder.join("closed")
    } else {
        deleted.join("closed")
    };
    std::fs::set_permissions(
        directory.as_path(),
        std::os::unix::fs::PermissionsExt::from_mode(0o700),
    )
    .expect("open the directory for the removal");
    assert_eq!(
        std::fs::read(below).expect("the bytes below the directory stand somewhere"),
        b"unreachable\n"
    );
    remove(parent.as_path());
}

/// A rename that answers as the kernel does between two names in different subvolumes.
fn rename_across_subvolumes(
    _from: &Path,
    _to: &Path,
) -> std::io::Result<()> {
    return Err(std::io::Error::from_raw_os_error(libc::EXDEV));
}

/// What:
///  A file a rename cannot carry out of the tree that is deleted,
///  because the two names sit in different subvolumes,
///  is copied into the folder and taken out of that tree.
/// Why:
///   A btrfs subvolume and the directory above it are two names on one filesystem,
/// and the kernel refuses a rename between them with `EXDEV`.
/// The stand-in platform never shows it,
/// and the real-Btrfs arm of issue 6420's controls met it as a rollback that refused and kept nothing.
#[test]
fn a_file_a_rename_cannot_carry_across_subvolumes_is_copied_into_the_folder() {
    let (parent, deleted, _kept, folder) = trees("deletion-keeps-exdev-file");
    std::fs::write(deleted.join("README.md"), b"written in the checkout\n").expect("deleted file");
    let mut found = KeptFromTheDeletion {
        entries: Vec::new(),
        left: Vec::new(),
    };
    move_into_the_folder_with(
        deleted.as_path(),
        folder.as_path(),
        Path::new("README.md"),
        &mut found,
        &rename_across_subvolumes,
    );
    assert_eq!(found.entries, vec![PathBuf::from("README.md")]);
    assert!(found.left.is_empty(), "{:?}", found.left);
    assert_eq!(
        std::fs::read(folder.join("README.md")).expect("the kept bytes"),
        b"written in the checkout\n"
    );
    assert!(
        std::fs::symlink_metadata(deleted.join("README.md")).is_err(),
        "the source went with the keep"
    );
    remove(parent.as_path());
}

/// What:
///  A symbolic link a rename cannot carry across subvolumes is copied as a link,
///  pointing where it pointed.
/// Why:
///   A copy that followed the link would keep the target's bytes as a file,
/// and a person reading the folder would get something the tree never held.
#[test]
fn a_symbolic_link_a_rename_cannot_carry_is_copied_as_a_link() {
    let (parent, deleted, _kept, folder) = trees("deletion-keeps-exdev-link");
    std::fs::write(deleted.join("src.rs"), b"fn main() {}\n").expect("the target");
    std::os::unix::fs::symlink("src.rs", deleted.join("link")).expect("the link");
    let mut found = KeptFromTheDeletion {
        entries: Vec::new(),
        left: Vec::new(),
    };
    move_into_the_folder_with(
        deleted.as_path(),
        folder.as_path(),
        Path::new("link"),
        &mut found,
        &rename_across_subvolumes,
    );
    assert_eq!(found.entries, vec![PathBuf::from("link")]);
    assert_eq!(
        std::fs::read_link(folder.join("link")).expect("the kept link"),
        PathBuf::from("src.rs")
    );
    assert!(
        std::fs::symlink_metadata(deleted.join("link")).is_err(),
        "the source went with the keep"
    );
    remove(parent.as_path());
}

/// What:
///  A directory a rename cannot carry across subvolumes is named as one that could not be kept.
/// Why:
///   A directory is judged by its children and is never copied as one entry,
/// and naming it keeps the deletion from running over bytes nobody has copied.
#[test]
fn a_directory_a_rename_cannot_carry_across_subvolumes_is_left_where_it_stands() {
    let (parent, deleted, _kept, folder) = trees("deletion-keeps-exdev-directory");
    std::fs::create_dir_all(deleted.join("closed")).expect("the directory");
    let mut found = KeptFromTheDeletion {
        entries: Vec::new(),
        left: Vec::new(),
    };
    move_into_the_folder_with(
        deleted.as_path(),
        folder.as_path(),
        Path::new("closed"),
        &mut found,
        &rename_across_subvolumes,
    );
    assert_eq!(found.left, vec![PathBuf::from("closed")]);
    assert!(found.entries.is_empty(), "{:?}", found.entries);
    assert!(deleted.join("closed").exists(), "the directory stands");
    remove(parent.as_path());
}
