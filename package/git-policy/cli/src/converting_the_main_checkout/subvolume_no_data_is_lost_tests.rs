//! Controls for issue 6420:
//! the four ways the released checkout migration lost a person's data,
//! and the three faults the same issue names beside them.
//!
//! Each control reaches its state through the command's own seam for a change made during a pass
//! (`subvolume_sync::watch_entries`),
//! or through a plain write between two commands,
//! and each asserts the bytes themselves:
//! a person's content is either where the command says it kept it or it is lost,
//! so no assertion here rests on a modification time,
//! on the code's own bookkeeping or on a count.
//! They run on the stand-in platform,
//! which copies a tree on a plain directory and exchanges two names with the kernel's own rename,
//! so none of them needs a btrfs subvolume.

use crate::converting_the_main_checkout::subvolume_arguments::{
    MigrateArguments,
    MigrateMode,
};
use crate::converting_the_main_checkout::subvolume_error::Interrupt;
use crate::converting_the_main_checkout::subvolume_platform::Platform;
use crate::extra_working_folders_for_one_project::walking_one_directory_of_a_copy_pass::subvolume_sync_directory_visit::watch_entries;
use crate::converting_the_main_checkout::subvolume_test_support_fixtures::{
    make_checkout,
    migrate_arguments,
    run_command,
};
use crate::converting_the_main_checkout::subvolume_test_support_plain_platform::PlainPlatform;
use crate::the_real_git_and_the_stand_ins_a_control_starts::git_fixtures_shared_by_the_controls::fixture;
use monochromatic_disposable_test_folders::folders_child_processes_and_sinks_a_test_throws_away::disposable_test_folders::{
    remove,
};
use crate::the_real_git_and_the_stand_ins_a_control_starts::git_fixtures_shared_by_the_controls::fixture_git_commands::with_no_account_setting::git;
use crate::the_real_git_and_the_stand_ins_a_control_starts::git_fixtures_shared_by_the_controls::git_text;
use std::os::unix::fs::MetadataExt;
use std::path::{
    Path,
    PathBuf,
};

/// The exit status of a finished run.
const DONE: i32 = 0;

/// The exit status of a failure after the journal began.
const FAILED: i32 = 2;

/// How many bytes of one file a search for a needle reads,
/// so a file of a fixture cannot decide how much memory a control holds.
const READ_LIMIT: u64 = 1 << 20;

/// The arguments of the deletion of the old tree.
fn remove_old_arguments() -> MigrateArguments {
    return MigrateArguments {
        mode: MigrateMode::RemoveOld,
        ..migrate_arguments()
    };
}

/// The arguments of a rollback.
fn rollback_arguments() -> MigrateArguments {
    return MigrateArguments {
        mode: MigrateMode::Rollback,
        ..migrate_arguments()
    };
}

/// What:
///  Set the modification and access time of a path to whole seconds after the epoch,
///  a link's own time included.
/// Why:
///   A control whose subject is what a pass decides from a modification time states that time,
/// instead of hoping the clock moved between two of its own calls
/// (`AGENTS.md`'s MGN,
/// and the crate's own rule that a control states the difference it needs).
///
/// In TS you'd write (pseudocode):
/// ```ts
/// utimesSync(path, seconds, seconds, { noFollow: true });
/// ```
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

/// What:
///  Whether any regular file anywhere below `below` holds `needle`,
///  read through a bound per file.
/// Why:
///   This is the question the issue asks:
///  do the person's bytes still exist anywhere the command could have put them?
///  It is asked without knowing where the command keeps what it cannot place,
///  so the control passes only when the bytes survive and never because the answer was named in advance.
///  A file this cannot read is skipped:
/// a fixture's files are this user's own.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const stands = (below, needle) => walk(below).some((file) => readFile(file).includes(needle));
/// ```
fn the_bytes_stand_below(
    below: &Path,
    needle: &[u8],
) -> bool {
    let mut pending: Vec<PathBuf> = vec![below.to_path_buf()];
    while let Some(directory) = pending.pop() {
        let Ok(listing) = std::fs::read_dir(&directory) else {
            continue;
        };
        for item in listing.flatten() {
            let path: PathBuf = item.path();
            let Ok(kind) = item.file_type() else {
                continue;
            };
            if kind.is_dir() {
                pending.push(path);
                continue;
            }
            if !kind.is_file() {
                continue;
            }
            let Ok(bytes) = std::fs::read(&path) else {
                continue;
            };
            if bytes.len() as u64 <= READ_LIMIT
                && bytes
                    .windows(needle.len())
                    .any(|part| return part == needle)
            {
                return true;
            }
        }
    }
    return false;
}

/// A checkout migrated to the end,
/// on the stand-in platform.
fn migrated(
    name: &str,
    platform: &dyn Platform,
) -> (PathBuf, PathBuf) {
    let parent: PathBuf = fixture(name);
    let root: PathBuf = make_checkout(parent.as_path(), "repo");
    let (code, lines) = run_command(
        platform,
        &migrate_arguments(),
        root.as_path(),
        &Interrupt::never(),
    );
    assert_eq!(code, DONE, "{lines:#?}");
    return (parent, root);
}

/// What:
///  The ordinary case the other controls are paired with:
///  a quiet tree's original is deleted at status 0,
///  and nothing is kept beside the checkout but the checkout.
/// Why:
///   A proof that kept something of every tree would pass every control here while making the command useless,
/// so the plain deletion is asserted to finish and to leave nothing beside the checkout.
#[test]
fn a_quiet_tree_is_deleted_with_nothing_kept() {
    let platform: PlainPlatform = PlainPlatform::new();
    let (parent, root) = migrated("no-loss-quiet", &platform);
    let (code, lines) = run_command(
        &platform,
        &remove_old_arguments(),
        root.as_path(),
        &Interrupt::never(),
    );
    assert_eq!(code, DONE, "{lines:#?}");
    // The claim file a command leaves beside the checkout records who owns it and needs no cleanup, so only the folders
    //  are compared: what a deletion keeps is a folder, and a quiet tree leaves none.
    let mut beside: Vec<String> = Vec::new();
    for item in std::fs::read_dir(parent.as_path())
        .expect("listing")
        .flatten()
    {
        if item.file_type().expect("type").is_dir() {
            beside.push(item.file_name().to_string_lossy().to_string());
        }
    }
    assert_eq!(beside, vec![String::from("repo")], "{lines:#?}");
    assert_eq!(
        std::fs::read(root.join("README.md")).expect("the checkout"),
        b"readme\n"
    );
    remove(parent.as_path());
}

/// What:
///  A file the original tree holds with an older modification time and newer bytes is not lost
///  when the original tree is deleted.
/// Why:
///   This is the first loss of issue 6420:
/// the carry takes the checkout's copy for the newer one because its own time is later,
/// so the original tree's bytes reached neither tree and the deletion took them away at status 0.
#[test]
fn a_file_of_the_old_tree_with_an_older_time_and_newer_bytes_is_not_lost() {
    let platform: PlainPlatform = PlainPlatform::new();
    let (parent, root) = migrated("no-loss-older-time", &platform);
    let layout =
        crate::converting_the_main_checkout::subvolume_preflight_paths::layout_of(root.as_path())
            .expect("layout");
    std::fs::write(
        layout.old_path.join("README.md"),
        b"put back from a backup\n",
    )
    .expect("old tree");
    set_seconds(layout.old_path.join("README.md").as_path(), 1_000_000_000);
    let (code, lines) = run_command(
        &platform,
        &remove_old_arguments(),
        root.as_path(),
        &Interrupt::never(),
    );
    assert_eq!(code, DONE, "{lines:#?}");
    assert!(
        the_bytes_stand_below(parent.as_path(), b"put back from a backup\n"),
        "the bytes the checkout did not hold are gone: {lines:#?}"
    );
    assert_eq!(
        std::fs::read(root.join("README.md")).expect("the checkout's own"),
        b"readme\n",
        "the checkout's copy is not replaced by an older time"
    );
    remove(parent.as_path());
}

/// What:
///  A write into the original tree that keeps the size and the modification time of its copy is not lost.
/// Why:
///   The carry compares size,
/// modification time and mode,
/// so a write that keeps all three makes the two files equal to it while their bytes differ,
/// and the write went with the old tree (issue 6420).
#[test]
fn a_write_that_keeps_the_size_and_the_time_of_its_copy_is_not_lost() {
    let platform: PlainPlatform = PlainPlatform::new();
    let (parent, root) = migrated("no-loss-same-size", &platform);
    let layout =
        crate::converting_the_main_checkout::subvolume_preflight_paths::layout_of(root.as_path())
            .expect("layout");
    let copy: std::fs::Metadata = std::fs::metadata(root.join("README.md")).expect("the copy");
    std::fs::write(layout.old_path.join("README.md"), b"WEIRD!\n").expect("the same size");
    set_seconds(layout.old_path.join("README.md").as_path(), copy.mtime());
    let (code, lines) = run_command(
        &platform,
        &remove_old_arguments(),
        root.as_path(),
        &Interrupt::never(),
    );
    assert_eq!(code, DONE, "{lines:#?}");
    assert!(
        the_bytes_stand_below(parent.as_path(), b"WEIRD!\n"),
        "the write the carry took for an unchanged copy is gone: {lines:#?}"
    );
    remove(parent.as_path());
}

/// What:
///  A file written into the original tree while the carry runs is not lost,
///  though the carry read its size and time before the write landed.
/// Why:
///   This is the second loss of issue 6420:
/// the pass lists a folder and then judges each entry by the metadata of that listing,
/// so a write that lands in between leaves the entry looking equal to its copy while its bytes are not there.
/// The write is planted at the seam between the listing and the entry's own turn.
#[test]
fn a_file_written_into_the_old_tree_while_the_carry_runs_is_not_lost() {
    let platform: PlainPlatform = PlainPlatform::new();
    let (parent, root) = migrated("no-loss-write-in-window", &platform);
    let layout =
        crate::converting_the_main_checkout::subvolume_preflight_paths::layout_of(root.as_path())
            .expect("layout");
    let watched: PathBuf = layout.old_path.join("src/main.rs");
    let written: PathBuf = watched.clone();
    let mut done: bool = false;
    watch_entries(Some(Box::new(move |path: &Path| {
        if path != watched || done {
            return;
        }
        done = true;
        std::fs::write(&written, b"written while the carry ran\n").expect("the write");
    })));
    let answer = run_command(
        &platform,
        &remove_old_arguments(),
        root.as_path(),
        &Interrupt::never(),
    );
    watch_entries(None);
    let (code, lines) = answer;
    assert_eq!(code, DONE, "{lines:#?}");
    assert!(
        the_bytes_stand_below(parent.as_path(), b"written while the carry ran\n"),
        "the write that landed in the window is gone: {lines:#?}"
    );
    remove(parent.as_path());
}

/// What:
///  The bytes of a file with several names,
/// written while the carry runs,
/// are not lost.
/// Why:
///   This is the third loss of issue 6420:
/// the two names share one inode,
/// so the write lands under both,
/// and a pass that judged each name equal to its copy lost the same bytes under two names at once.
#[test]
fn the_bytes_of_a_hard_link_written_while_the_carry_runs_are_not_lost() {
    let platform: PlainPlatform = PlainPlatform::new();
    let (parent, root) = migrated("no-loss-hard-link-window", &platform);
    let layout =
        crate::converting_the_main_checkout::subvolume_preflight_paths::layout_of(root.as_path())
            .expect("layout");
    let first: PathBuf = layout.old_path.join("src/main.rs");
    let second: PathBuf = layout.old_path.join("ignored/main-link.rs");
    assert_eq!(
        std::fs::metadata(&first).expect("first").ino(),
        std::fs::metadata(&second).expect("second").ino(),
        "the fixture holds one file under two names"
    );
    let watched: PathBuf = first.clone();
    let written: PathBuf = first.clone();
    let mut done: bool = false;
    watch_entries(Some(Box::new(move |path: &Path| {
        if path != watched || done {
            return;
        }
        done = true;
        std::fs::write(&written, b"written under both names\n").expect("the write");
    })));
    let answer = run_command(
        &platform,
        &remove_old_arguments(),
        root.as_path(),
        &Interrupt::never(),
    );
    watch_entries(None);
    let (code, lines) = answer;
    assert_eq!(code, DONE, "{lines:#?}");
    assert!(
        the_bytes_stand_below(parent.as_path(), b"written under both names\n"),
        "the bytes under the two names are gone: {lines:#?}"
    );
    remove(parent.as_path());
}

/// What:
///  A file the checkout holds with other bytes than the original tree's copy,
///  and an older time,
///  is not lost when a rollback deletes the subvolume that holds it.
/// Why:
///   This is the first loss as `--rollback` makes it (issue 6420):
/// the carry-back takes the original tree's copy for the newer one because its time is later,
/// so the checkout's bytes reached neither tree and the rollback deleted the subvolume at status 0.
#[test]
fn a_file_of_the_checkout_the_original_tree_holds_with_other_bytes_is_not_lost_by_the_rollback() {
    let platform: PlainPlatform = PlainPlatform::new();
    let (parent, root) = migrated("no-loss-rollback-older-time", &platform);
    std::fs::write(root.join("README.md"), b"written in the checkout\n").expect("the checkout");
    set_seconds(root.join("README.md").as_path(), 1_000_000_000);
    let (code, lines) = run_command(
        &platform,
        &rollback_arguments(),
        root.as_path(),
        &Interrupt::never(),
    );
    assert_eq!(code, DONE, "{lines:#?}");
    assert!(
        the_bytes_stand_below(parent.as_path(), b"written in the checkout\n"),
        "the checkout's bytes went with the subvolume: {lines:#?}"
    );
    assert_eq!(
        std::fs::read(root.join("README.md")).expect("the restored tree"),
        b"readme\n"
    );
    remove(parent.as_path());
}

/// What:
///  A file turned into a named pipe after the folder listing does not wait for a writer,
///  and the migration finishes with no index lock left.
/// Why:
///   This is the fourth loss of issue 6420:
/// the listing said the name held a regular file,
/// the name holds a pipe by the time the copy opens it,
/// and opening a pipe for reading waits for a writer that never comes while the migration holds `.git/index.lock`,
/// so every Git command in the checkout was blocked with nothing said and no end
/// (the round that met it reported 3 h 44 min,
/// which is why this control is run under a bound by its caller).
#[test]
fn a_file_turned_into_a_named_pipe_after_the_listing_is_not_waited_for() {
    let platform: PlainPlatform = PlainPlatform::new();
    let parent: PathBuf = fixture("no-loss-named-pipe");
    let root: PathBuf = make_checkout(parent.as_path(), "repo");
    let layout =
        crate::converting_the_main_checkout::subvolume_preflight_paths::layout_of(root.as_path())
            .expect("layout");
    // A file of one name, because a file with several names is hard-linked to the pass's earlier copy of the same inode
    //  and never opened at all, and the wait this control is about sits inside that open.
    let watched: PathBuf = root.join("README.md");
    let planted: PathBuf = watched.clone();
    // The copy the last delta would take for unchanged is taken away too, because a pass that finds the destination's
    //  entry equal to the listing never opens the source either.
    let copy_taken_away: PathBuf = layout.new_path.join("README.md");
    let lock: PathBuf = root.join(".git/index.lock");
    let lock_in_the_seam: PathBuf = lock.clone();
    let mut done: bool = false;
    watch_entries(Some(Box::new(move |path: &Path| {
        // Only the last delta runs under the lock, and only there is the pipe planted: the passes before it copy the file.
        if path != watched || done || !lock_in_the_seam.exists() {
            return;
        }
        done = true;
        std::fs::remove_file(&copy_taken_away).expect("take the copy away");
        std::fs::remove_file(&planted).expect("take the file away");
        crate::converting_the_main_checkout::subvolume_sync_attrs_fifo::make_fifo(
            planted.as_path(),
            0o600,
        )
        .expect("the pipe");
    })));
    let answer = run_command(
        &platform,
        &migrate_arguments(),
        root.as_path(),
        &Interrupt::never(),
    );
    watch_entries(None);
    let (code, lines) = answer;
    assert_eq!(code, DONE, "{lines:#?}");
    assert!(
        !lock.exists(),
        "the migration gave the index lock back: {lines:#?}"
    );
    remove(parent.as_path());
}

/// What:
///  A pass that fails while the migration holds the index lock gives the lock back.
/// Why:
///   A lock left in `.git` makes real Git answer "Unable to create index.lock" for every index write
///   until a person removes a file this program made (issue 6420).
///  The failure planted here is a real one,
/// a directory the pass cannot list,
/// and not a simulated kill.
#[test]
fn a_failure_while_the_migration_holds_the_index_lock_gives_the_lock_back() {
    // A root account lists every directory, so the failure this control plants cannot be made by one.
    // SAFETY: `geteuid` takes no arguments and cannot fail.
    if unsafe { libc::geteuid() } == 0 {
        eprintln!("CONTROL NOT RUN: a root account can list a mode-000 directory");
        return;
    }
    let platform: PlainPlatform = PlainPlatform::new();
    let parent: PathBuf = fixture("no-loss-lock-on-failure");
    let root: PathBuf = make_checkout(parent.as_path(), "repo");
    let lock: PathBuf = root.join(".git/index.lock");
    let lock_in_the_seam: PathBuf = lock.clone();
    let closed: PathBuf = root.join("src/deep/er");
    let watched: PathBuf = closed.clone();
    let doomed: PathBuf = closed.clone();
    let mut done: bool = false;
    watch_entries(Some(Box::new(move |path: &Path| {
        if path != watched || done || !lock_in_the_seam.exists() {
            return;
        }
        done = true;
        std::fs::set_permissions(&doomed, std::os::unix::fs::PermissionsExt::from_mode(0o000))
            .expect("close the directory");
    })));
    let answer = run_command(
        &platform,
        &migrate_arguments(),
        root.as_path(),
        &Interrupt::never(),
    );
    watch_entries(None);
    let (code, lines) = answer;
    assert_eq!(code, FAILED, "{lines:#?}");
    std::fs::set_permissions(
        closed.as_path(),
        std::os::unix::fs::PermissionsExt::from_mode(0o700),
    )
    .expect("open the directory for the removal");
    assert!(
        !lock.exists(),
        "the index lock of a failed pass is given back: {lines:#?}"
    );
    remove(parent.as_path());
}

/// What:
///  A rollback says which entries the restored tree holds that the checkout no longer does.
/// Why:
///   A rollback restores the original directory as it was and deletes nothing from it,
/// so every file deleted from the checkout since the migration is there again,
/// and putting it back without a word is what issue 6420 names.
#[test]
fn the_rollback_says_which_entries_it_puts_back_that_the_checkout_deleted() {
    let platform: PlainPlatform = PlainPlatform::new();
    let (parent, root) = migrated("no-loss-rollback-says", &platform);
    std::fs::remove_file(root.join("src/main.rs")).expect("deleted in the checkout");
    let (code, lines) = run_command(
        &platform,
        &rollback_arguments(),
        root.as_path(),
        &Interrupt::never(),
    );
    assert_eq!(code, DONE, "{lines:#?}");
    let said: bool = lines.iter().any(|line: &String| {
        return line.contains("src/main.rs") && line.contains("restored tree");
    });
    assert!(said, "the rollback names what it puts back: {lines:#?}");
    assert!(
        root.join("src/main.rs").exists(),
        "the rollback restores the directory as it was"
    );
    remove(parent.as_path());
}

/// What:
///  A rollback reads the ref the checkout packed instead of the loose file the original tree kept,
///  so a branch that moved since the migration is at its new commit afterwards.
/// Why:
///   `git pack-refs` writes the value into `.git/packed-refs` and removes the loose file,
/// and Git reads a loose file before the packed value.
/// The carry-back copies the checkout's `packed-refs` and never deletes,
/// so the original tree's loose file would keep the value the branch had at the migration (issue 6420).
#[test]
fn a_rollback_reads_the_ref_the_checkout_packed() {
    let platform: PlainPlatform = PlainPlatform::new();
    let (parent, root) = migrated("no-loss-packed-refs", &platform);
    let layout =
        crate::converting_the_main_checkout::subvolume_preflight_paths::layout_of(root.as_path())
            .expect("layout");
    git(
        root.as_path(),
        &[
            "commit",
            "--quiet",
            "--allow-empty",
            "--message=after the migration",
        ],
    );
    let moved: String = git_text(root.as_path(), &["rev-parse", "HEAD"]);
    git(root.as_path(), &["pack-refs", "--all"]);
    let branch: String = git_text(root.as_path(), &["symbolic-ref", "--short", "HEAD"]);
    let loose_in_the_checkout: PathBuf = root.join(".git/refs/heads").join(&branch);
    let loose_in_the_original: PathBuf = layout.old_path.join(".git/refs/heads").join(&branch);
    assert!(
        !loose_in_the_checkout.exists(),
        "packing the refs leaves no loose file in the checkout"
    );
    assert!(
        is_a_loose_ref_file(&loose_in_the_original),
        "the original tree keeps the loose file of the migration's commit"
    );
    let (code, lines) = run_command(
        &platform,
        &rollback_arguments(),
        root.as_path(),
        &Interrupt::never(),
    );
    assert_eq!(code, DONE, "{lines:#?}");
    assert_eq!(
        git_text(root.as_path(), &["rev-parse", "HEAD"]),
        moved,
        "the restored tree reads the commit the checkout packed: {lines:#?}"
    );
    assert!(
        !loose_in_the_checkout.exists(),
        "the loose file the checkout packed no longer shadows the packed value: {lines:#?}"
    );
    remove(parent.as_path());
}

/// Whether the path holds a loose ref file,
/// which is one regular file and not a directory.
fn is_a_loose_ref_file(path: &Path) -> bool {
    return std::fs::symlink_metadata(path)
        .map(|found| return found.is_file())
        .unwrap_or(false);
}
