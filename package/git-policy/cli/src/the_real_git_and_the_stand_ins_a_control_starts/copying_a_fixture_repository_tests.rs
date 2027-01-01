//! What:
//!  The controls of the one way a control copies a fixture's Git repository:
//!  that a file which goes between the listing of its directory and its own read costs the copy nothing,
//!  and that the copy keeps the modes,
//!  the times and the links of what it copied.
//! Why:
//!  Issue 6685 is the first of the two:
//!  `cp --archive` failed a control's whole copy on `.git/objects/maintenance.lock`,
//!  which the fixture's own `git maintenance run --auto` held and then removed while the copy stood over it.
//!  The second is what such a copy is for:
//!  the tree a control compares against has to be the tree the fixture's Git made.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! expect(() => copyAFixtureRepository(repo, copy)).not.toThrow(); expect(readStats(copy)).toEqual(readStats(repo));
//! ```

/// What:
///  `CString` is a byte string ending in a zero byte,
///  which is the one shape a C function takes a path in;
///  its siblings are `String` (UTF-8 only) and `&[u8]`.
/// Why:
///   This control says when a fixture file was last written through a C call,
///  so the copy has a time to keep that no clock of this host happens to hold.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // no separate type: a string is a string
/// ```
use std::ffi::CString;

/// What:
///  `Path` is a borrowed file-system path (TS's `string` when it names a file),
///  and `PathBuf` is the owned form this control builds and keeps;
///  the siblings are `OsStr` for a bare name and `OsString` for an owned one.
/// Why:
///  Each control makes a fixture folder and keeps the owned path of the repository inside it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // type Path = string
/// ```
use std::path::{
    Path,
    PathBuf,
};

/// What:
///  `MetadataExt` adds `mode`,
///  `mtime` and their nanoseconds to `Metadata`;
///  `PermissionsExt` builds a mode to set,
///  and `symlink` makes a symbolic link,
///  whose siblings are `hard_link` and `rename`.
/// Why:
///  The copy is judged on the mode and the modification time of every entry it copied,
///  and on a link staying a link.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // const mode = stats.mode; const mtime = stats.mtimeNs; await symlink(target, path);
/// ```
use std::os::unix::ffi::OsStrExt;

/// What:
///  `MetadataExt` adds `mode`,
///  `mtime` and `mtime_nsec` to `Metadata`,
///  and `PermissionsExt` builds the mode this control states;
///  the siblings are `std::fs::Permissions` (which holds a mode without the unix trait) and `Metadata::modified`
///  (which answers a `SystemTime` at the host's resolution).
/// Why:
///  The copy is judged on the exact permission bits and the exact modification time of every entry it copied,
///  which only these two traits read.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // const mode = stats.mode; const mtime = stats.mtimeNs; await chmod(path, 0o640);
/// ```
use std::os::unix::fs::MetadataExt;

/// What:
///  The one way a control copies a fixture's repository,
///  under the subject of these controls.
/// Why:
///  A control of that copy calls the same function every fixture copy calls.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { copyAFixtureRepository } from './fixture-repository-copy';
/// ```
use monochromatic_disposable_test_folders::folders_child_processes_and_sinks_a_test_throws_away::fixture_repository_copy::copy_a_fixture_repository;

/// What:
///  The fixture folder maker,
///  the repository helper that makes one with an empty commit,
///  the real Git a fixture commits through,
///  and the removal that ends a fixture.
/// Why:
///  Both controls make a tree of their own and remove it however they end.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const root = fixture('name'); const repo = repository(root, 'repo'); git(repo, ['status']); remove(root);
/// ```
use monochromatic_git_policy_test_fixtures::the_fixtures_a_git_policy_test_starts::git_fixtures_shared_by_the_controls::fixture;
use monochromatic_disposable_test_folders::folders_child_processes_and_sinks_a_test_throws_away::disposable_test_folders::{
    remove,
};
use monochromatic_git_policy_test_fixtures::the_fixtures_a_git_policy_test_starts::git_fixtures_shared_by_the_controls::fixture_git_commands::with_no_account_setting::git;

/// What:
///  `metadata` in `std::fs` reads one entry's mode and times without opening it,
///  and `read_link` reads where a symbolic link points;
///  the siblings of `metadata` are `symlink_metadata` (which does not follow a link) and `read_dir`.
/// Why:
///  The control compares the copy's entry against the original's after the copy is finished.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // const stats = await lstat(path); const target = await readlink(link);
/// ```
use std::fs::read_link;

/// What:
///  `fixture_repository_copy::copy_a_fixture_repository` reads a directory's listing and then each entry,
///  and this control is the one caller that acts in between.
/// Why:
///  The runner's failure was exactly that window,
///  so a control that reproduces it must reach into the same place,
///  with no clock and no sleep anywhere in it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// copyAFixtureRepository(repo, copy, (listed) => { if (listed === objects) unlink(lock); });
/// ```
#[test]
fn a_file_that_goes_between_the_listing_and_the_read_is_left_out() {
    let root: PathBuf = fixture("repository-copy-a-file-that-goes");
    let repo: PathBuf = root.join("repo");
    std::fs::create_dir(repo.as_path()).expect("the repository's folder");
    git(
        repo.as_path(),
        &["init", "--quiet", "--initial-branch=main"],
    );
    // Automatic maintenance is off in this fixture before its first commit, so no child of its own Git can remove the
    // lock this control plants:
    // measured 2026-11-28, the control failed once with `No such file or directory` at that removal because the commit
    // it had just made started `git maintenance run --auto`, whose run ended and took a lock the control had written
    // while it held the path.
    git(repo.as_path(), &["config", "maintenance.auto", "false"]);
    std::fs::write(repo.join("tracked.txt"), b"one\n").expect("a tracked file");
    git(repo.as_path(), &["add", "--", "tracked.txt"]);
    git(repo.as_path(), &["commit", "--quiet", "--message=base"]);
    // The file a fixture's own maintenance run holds while it works, at the path Git's source builds:
    // `<object database>/maintenance` with the lock API's `.lock` after it (`builtin/gc.c:1398` and `:1401`),
    // which the probe of 2026-11-28T19:04:57-05:00 opened as `O_RDWR|O_CREAT|O_EXCL, 0666` and then unlinked.
    let lock: PathBuf = repo.join(".git/objects/maintenance.lock");
    std::fs::write(lock.as_path(), b"").expect("the lock a maintenance run holds");
    let objects: PathBuf = repo.join(".git/objects");
    let copy: PathBuf = root.join("copy");
    let mut stepped: bool = false;
    let mut step = |listed: &Path| {
        if listed == objects.as_path() {
            std::fs::remove_file(lock.as_path())
                .expect("the maintenance run ends and takes its lock");
            stepped = true;
        }
    };
    copy_a_fixture_repository(repo.as_path(), copy.as_path(), Some(&mut step));
    assert!(
        stepped,
        "the control acted between the listing of {} and the reading of its entries",
        objects.display()
    );
    assert!(
        !copy.join(".git/objects/maintenance.lock").exists(),
        "the entry that went is in no copy"
    );
    assert!(
        !lock.exists(),
        "the entry that went is gone from the fixture too, so the copy left it out rather than reading it"
    );
    for kept in [
        ".git/HEAD",
        ".git/index",
        ".git/config",
        ".git/refs/heads/main",
        ".git/logs/HEAD",
        "tracked.txt",
    ] {
        assert_eq!(
            std::fs::read(repo.join(kept)).expect("the original entry"),
            std::fs::read(copy.join(kept)).expect("the copied entry"),
            "{kept} came through the copy byte for byte"
        );
    }
    // The copy is a repository its own Git works in, and it reads clean, which a copy missing an object would not.
    let status: std::process::Output = git(copy.as_path(), &["status", "--porcelain"]);
    assert!(
        status.stdout.is_empty(),
        "the copy has nothing to report: {}",
        String::from_utf8_lossy(status.stdout.as_slice())
    );
    remove(root.as_path());
}

/// What:
///  `std::fs::set_permissions` writes a mode a copy has to keep,
///  `create_dir_all` makes the tree the control copies,
///  and `utimensat` writes the time the control states,
///  which no clock of this host supplies.
/// Why:
///  A stated mode and a stated time are facts the control can compare exactly,
///  where a time taken from the clock could match by accident.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// await chmod(path, 0o640); await utimes(path, seconds, nanos);
/// ```
#[test]
fn the_copy_keeps_the_modes_the_times_and_the_links() {
    let root: PathBuf = fixture("repository-copy-keeps-its-attributes");
    let repo: PathBuf = root.join("repo");
    std::fs::create_dir(repo.as_path()).expect("the tree");
    std::fs::create_dir(repo.join("sub")).expect("a directory");
    std::fs::create_dir(repo.join("empty")).expect("a directory that holds nothing");
    std::fs::write(repo.join("plain.txt"), b"kept\n").expect("a file");
    std::fs::write(repo.join("run.sh"), b"#!/bin/sh\n").expect("an executable");
    std::fs::write(repo.join("sub/inner.txt"), b"inner\n").expect("a nested file");
    std::os::unix::fs::symlink("plain.txt", repo.join("link")).expect("a link");
    set_the_mode(repo.join("plain.txt").as_path(), 0o640);
    set_the_mode(repo.join("run.sh").as_path(), 0o755);
    set_the_mode(repo.join("sub").as_path(), 0o750);
    set_the_mode(repo.join("sub/inner.txt").as_path(), 0o600);
    set_the_time(repo.join("plain.txt").as_path(), 1_600_000_000, 123_456_789);
    set_the_time(repo.join("sub").as_path(), 1_600_000_100, 987_654_321);
    let copy: PathBuf = root.join("copy");
    copy_a_fixture_repository(repo.as_path(), copy.as_path(), None);
    for kept in ["plain.txt", "run.sh", "sub/inner.txt"] {
        assert_eq!(
            std::fs::read(repo.join(kept)).expect("the original file"),
            std::fs::read(copy.join(kept)).expect("the copied file"),
            "{kept} came through the copy byte for byte"
        );
    }
    for mode_kept in [
        ("plain.txt", 0o640),
        ("run.sh", 0o755),
        ("sub", 0o750),
        ("sub/inner.txt", 0o600),
    ] {
        let (entry, mode) = mode_kept;
        assert_eq!(
            std::fs::metadata(copy.join(entry))
                .expect("the copied entry")
                .mode()
                & 0o7777,
            mode,
            "{entry} kept its permission bits"
        );
    }
    assert_eq!(
        read_link(copy.join("link")).expect("the copied link"),
        PathBuf::from("plain.txt"),
        "the link points where the original pointed, as the relative path it holds"
    );
    let copied_file: std::fs::Metadata =
        std::fs::metadata(copy.join("plain.txt")).expect("the file");
    assert_eq!(
        (copied_file.mtime(), copied_file.mtime_nsec()),
        (1_600_000_000, 123_456_789),
        "the file kept its modification time to the nanosecond"
    );
    let copied_directory: std::fs::Metadata =
        std::fs::metadata(copy.join("sub")).expect("the folder");
    assert_eq!(
        (copied_directory.mtime(), copied_directory.mtime_nsec()),
        (1_600_000_100, 987_654_321),
        "the folder kept the modification time it had once its entries were in it"
    );
    assert!(
        std::fs::metadata(copy.join("empty"))
            .expect("the copied folder")
            .is_dir(),
        "a folder that held nothing is a folder in the copy"
    );
    remove(root.as_path());
}

/// What:
///  Set one entry's permission bits,
///  named by its path.
/// Why:
///  The control states the mode the copy has to keep,
///  so no umask of this host decides what the comparison is about.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// await chmod(path, mode);
/// ```
fn set_the_mode(
    path: &Path,
    mode: u32,
) {
    use std::os::unix::fs::PermissionsExt;
    std::fs::set_permissions(path, std::fs::Permissions::from_mode(mode))
        .expect("set the permission bits of a fixture entry");
}

/// What:
///  Set one entry's access and modification times to a stated second and nanosecond.
/// Why:
///  The copy is judged on keeping a modification time exactly,
///  and a time read from the clock could be the same before and after the copy by accident.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// await utimes(path, { sec: seconds, nsec: nanos }, { sec: seconds, nsec: nanos });
/// ```
fn set_the_time(
    path: &Path,
    seconds: i64,
    nanoseconds: i64,
) {
    // The path as the bytes a C function takes; a path holds no zero byte, so this never fails.
    let name: CString =
        CString::new(path.as_os_str().as_bytes()).expect("a path without a zero byte");
    let times: [libc::timespec; 2] = [
        libc::timespec {
            tv_sec: seconds,
            tv_nsec: nanoseconds,
        },
        libc::timespec {
            tv_sec: seconds,
            tv_nsec: nanoseconds,
        },
    ];
    // SAFETY: `name` is a zero-terminated path alive for the call and `times` holds two values alive for it.
    let outcome: libc::c_int =
        unsafe { libc::utimensat(libc::AT_FDCWD, name.as_ptr(), times.as_ptr(), 0) };
    assert_eq!(
        outcome,
        0,
        "the fixture entry {path:?} took the stated time: {}",
        std::io::Error::last_os_error()
    );
}
