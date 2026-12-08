//! Controls for reading `Cargo.lock` before a clean and putting it back afterwards,
//! and for the bytes a clean displaced:
//! a lock another command wrote must never be overwritten without a copy of it being kept,
//! and a lock no clean touched must not be written again.

use super::*;
use crate::repair::package_repair_cargo_lock_keeping_the_bytes::ExclusiveWrite;
use crate::repair::package_repair_cargo_lock_names::{
    LOCK_FILE,
    STAGING_SUFFIX,
};
#[cfg(test)]
use crate::repair::package_repair_cargo_lock_names::STAGING_SUFFIX;
#[cfg(test)]
use crate::repair::package_repair_cargo_lock_names::copies_directory;
#[cfg(test)]
use crate::repair::package_repair_cargo_lock_never_replacing::BETWEEN_THE_READING_AND_THE_RESTORE;
#[cfg(test)]
use crate::repair::package_repair_cargo_lock_never_replacing::THE_NEXT_EXCHANGE_FINDS_ANOTHER_FILESYSTEM;
use crate::testing::disposable_test_folders::{
    fixture,
    remove,
};
use std::path::PathBuf;

/// The bytes the checkout left,
/// which the person reads as the lock.
const CHECKED_OUT: &[u8] = b"# the checked-out lock\n";

/// The bytes a command that is not the clean wrote while the clean ran.
const ANOTHER_COMMAND: &[u8] = b"# a lock another command wrote\n";

/// What:
///  The paths this thread's control write was handed,
///  in the order it was handed them.
/// Why:
///   A control proves that each copy the repair makes is made by the write it was handed,
///  and the record is per thread so controls running beside each other never read one another's.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const written: string[] = []; // per thread
/// ```
thread_local! {
    /// The paths the control write of this thread was handed.
    static WRITTEN_PATHS: std::cell::RefCell<Vec<PathBuf>> = const {
        std::cell::RefCell::new(Vec::new())
    };
}

/// What:
///  The exclusive,
///  synced write a control hands the repair:
///  the path and the bytes go in,
///  the name is made once and never replaced,
///  the bytes are synced,
///  and the path is recorded so a control can read which copies were made.
/// Why:
///   The program hands `foundation/private_storage::write_exclusive_synced` in a release,
///  which this crate may not reach from the library's own test,
///  and this write has the two properties the repair reads:
///  a taken name answers `AlreadyExists`,
///  and the bytes are on the disk before the caller goes on.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const writeExclusivelyInAControl = (path: string, bytes: Uint8Array) => { written.push(path); const file = openSync(path, 'wx'); writeSync(file, bytes); fsyncSync(file); };
/// ```
fn write_exclusively_in_a_control(
    path: &Path,
    bytes: &[u8],
) -> std::io::Result<()> {
    WRITTEN_PATHS.with(|paths| return paths.borrow_mut().push(path.to_path_buf()));
    let mut file: std::fs::File = std::fs::OpenOptions::new()
        .write(true)
        .create_new(true)
        .open(path)?;
    std::io::Write::write_all(&mut file, bytes)?;
    return file.sync_all();
}

/// What:
///  A write that answers the refusal of a disk that has neither a rename that refuses to replace nor hard links,
///  which no fixture root on this host holds.
/// Why:
///   It is the state the owner kept the program's fallback for,
///  so the repair's answer to it is a control's to read.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const refuseTheWrite = () => { throw Object.assign(new Error('not supported'), { code: 'ENOTSUP' }); };
/// ```
fn refuse_the_write(
    _path: &Path,
    _bytes: &[u8],
) -> std::io::Result<()> {
    return Err(std::io::Error::from_raw_os_error(libc::ENOTSUP));
}

/// What:
///  The paths the control write of this thread was handed since the last call,
///  taken and forgotten.
/// Why:
///   Each control asks what one restore wrote,
///  so the list starts empty at the question rather than at the start of a test.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const pathsWrittenHere = () => written.splice(0);
/// ```
fn paths_written_here() -> Vec<PathBuf> {
    return WRITTEN_PATHS.with(|paths| return std::mem::take(&mut *paths.borrow_mut()));
}

/// What:
///  `restore_lock` with this control's own write handed in,
///  as the program hands its own in a release.
/// Why:
///   Every control but the two about the write itself reads the restore's answer,
///  and one name for the writer keeps them read as the release's call.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const restoreWithTheControlsWrite = (root, before, keptIn) => restoreLock(root, before, keptIn, writeExclusivelyInAControl);
/// ```
fn restore_with_the_controls_write(
    root: &Path,
    before: Option<&[u8]>,
    kept_in: Option<&Path>,
) -> Option<String> {
    return restore_lock(root, before, kept_in, write_exclusively_in_a_control);
}

/// What:
///  The Git directory these controls keep displaced bytes in.
/// Why:
///   The repair is handed the Git directory of the worktree it repairs,
/// and a copy kept there is outside the worktree,
///  so the checked-out tree stays clean and the copy still belongs to it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const gitDir = join(root, 'git');
/// ```
fn git_directory(root: &Path) -> PathBuf {
    return root.join("git");
}

/// What:
///  The copy of a displaced lock,
///  which is the only one a single displacement makes.
/// Why:
///   The directory is the one the product names the lock's path by,
/// and one displacement puts one file in it,
///  so a control that reads the directory's only entry reads the copy the product made.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const copies = readdirSync(copiesDirectory(gitDir, lock)); assert.equal(copies.length, 1); return join(directory, copies[0]);
/// ```
fn the_kept_copy(
    git_dir: &Path,
    lock: &Path,
) -> PathBuf {
    let directory: PathBuf = copies_directory(git_dir, lock);
    let mut entries: Vec<PathBuf> = std::fs::read_dir(directory.as_path())
        .expect("the copies directory")
        .flatten()
        .map(|entry| {
            return entry.path();
        })
        .collect();
    assert_eq!(
        entries.len(),
        1,
        "one displacement makes one copy: {entries:?}"
    );
    return entries.remove(0);
}

/// What is kept when the clean displaced bytes nobody can attribute to it:
/// the bytes themselves,
/// and the checked-out lock back in the worktree.
/// Why:
///   A comparison at restoration time cannot tell Cargo's own rewrite of a lock that no longer matches
/// its manifest from a command or person's newer write,
///  so the bytes that stand there are kept before the checked-out ones are put back:
/// nothing of the person's is discarded,
///  and the worktree is not left dirty by a clean.
/// The line names the copy,
/// because a person looking for a lock their own command wrote has to be able to find it.
#[test]
fn a_lock_another_command_wrote_is_kept_before_the_checked_out_one_comes_back() {
    let root: PathBuf = fixture("cargo-lock-displaced-by-another-command");
    let lock: PathBuf = root.join(LOCK_FILE);
    let git_dir: PathBuf = git_directory(root.as_path());
    std::fs::write(lock.as_path(), CHECKED_OUT).expect("the checked-out lock");
    let before: Option<Vec<u8>> = read_lock(root.as_path());
    // A command that is not this clean writes the lock while the clean runs.
    std::fs::write(lock.as_path(), ANOTHER_COMMAND).expect("a newer lock");
    let said: Option<String> =
        restore_with_the_controls_write(root.as_path(), before.as_deref(), Some(git_dir.as_path()));
    assert_eq!(
        std::fs::read(lock.as_path()).expect("the lock"),
        CHECKED_OUT,
        "the lock is back as checked out"
    );
    let kept: PathBuf = the_kept_copy(git_dir.as_path(), lock.as_path());
    assert_eq!(
        std::fs::read(kept.as_path()).expect("the kept bytes"),
        ANOTHER_COMMAND,
        "the bytes that stood there are kept whole"
    );
    let words: String = said.expect("the person is told what was kept and where");
    assert!(
        words.contains(kept.display().to_string().as_str()),
        "{words}: the line names the copy the person can read"
    );
    remove(root.as_path());
}

/// What a clean that changed nothing does:
/// nothing,
/// and says nothing.
/// Why:
///   An untouched lock keeps its file time,
/// and a worktree whose build state needed no rewrite is not written to by the repair at all.
#[test]
fn a_lock_no_clean_touched_is_not_written_again() {
    let root: PathBuf = fixture("cargo-lock-untouched");
    let lock: PathBuf = root.join(LOCK_FILE);
    std::fs::write(lock.as_path(), CHECKED_OUT).expect("the checked-out lock");
    let before: Option<Vec<u8>> = read_lock(root.as_path());
    let time: std::time::SystemTime = std::fs::metadata(lock.as_path())
        .expect("the lock")
        .modified()
        .expect("a change time");
    assert_eq!(
        restore_with_the_controls_write(
            root.as_path(),
            before.as_deref(),
            Some(git_directory(root.as_path()).as_path())
        ),
        None,
        "nothing changed, so nothing is said"
    );
    assert_eq!(
        std::fs::metadata(lock.as_path())
            .expect("the lock")
            .modified()
            .expect("a change time"),
        time,
        "the file keeps its time"
    );
    remove(root.as_path());
}

/// What a clean that removed the lock does:
/// puts the checked-out lock back,
/// and says nothing,
/// because no bytes of anyone's were displaced.
/// Why:
///   A lock the checkout had must come back after a clean that removed it,
/// and there is nothing to keep when nothing stood there.
#[test]
fn a_lock_the_clean_removed_is_put_back_as_checked_out() {
    let root: PathBuf = fixture("cargo-lock-removed-by-the-clean");
    let lock: PathBuf = root.join(LOCK_FILE);
    std::fs::write(lock.as_path(), CHECKED_OUT).expect("the checked-out lock");
    let before: Option<Vec<u8>> = read_lock(root.as_path());
    std::fs::remove_file(lock.as_path()).expect("a clean that removed the lock");
    let said: Option<String> = restore_with_the_controls_write(
        root.as_path(),
        before.as_deref(),
        Some(git_directory(root.as_path()).as_path()),
    );
    assert_eq!(
        std::fs::read(lock.as_path()).expect("the lock"),
        CHECKED_OUT,
        "the checked-out lock is back"
    );
    assert!(
        said.is_none(),
        "no bytes were displaced, so the person has nothing to be told"
    );
    remove(root.as_path());
}

/// The names left in the directory a lock's displaced bytes are kept in.
/// Why:
///  A control tells the copy the repair kept from the staging name the exchange never reached,
///  and both live in that one directory.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const names = readdirSync(copiesDirectory(gitDir, lock));
/// ```
fn names_beside_the_lock(
    git_dir: &Path,
    lock: &Path,
) -> Vec<PathBuf> {
    let copies: PathBuf = copies_directory(git_dir, lock);
    let Ok(entries) = std::fs::read_dir(copies.as_path()) else {
        return Vec::new();
    };
    return entries
        .filter_map(|listed| return listed.ok().map(|entry| return entry.path()))
        .collect();
}

/// What:
///  A lock whose displaced directory is on another filesystem than the worktree is
///  written over with the checked-out bytes,
///  and nothing is left staged beside it.
/// Why:
///   `RENAME_EXCHANGE` across two filesystems answers `EXDEV`,
///  which is the shape of a linked worktree whose Git directory the main
///  checkout's dataset holds:
/// there is no exchange to make,
///  so the checked-out bytes go back by the plain write this repair has always
///  used,
///  and the copy staged for the exchange is taken away instead of staying in the
///  Git directory.
///  A host fixture root is one filesystem,
///  so the refusal is planted at the seam the window controls beside this one use,
///  and the guest arm proves the kernel answers `EXDEV` across the two datasets.
#[test]
fn a_lock_whose_displaced_directory_is_on_another_filesystem_is_written_over() {
    let root: PathBuf = fixture("cargo-lock-another-filesystem");
    let lock: PathBuf = root.join(LOCK_FILE);
    let git_dir: PathBuf = git_directory(root.as_path());
    std::fs::write(lock.as_path(), CHECKED_OUT).expect("the checked-out lock");
    let before: Option<Vec<u8>> = read_lock(root.as_path());
    std::fs::write(lock.as_path(), ANOTHER_COMMAND).expect("a newer lock");
    THE_NEXT_EXCHANGE_FINDS_ANOTHER_FILESYSTEM.with(|flag| {
        flag.set(true);
    });
    let said: Option<String> =
        restore_with_the_controls_write(root.as_path(), before.as_deref(), Some(git_dir.as_path()));
    assert_eq!(
        std::fs::read(lock.as_path()).expect("the lock"),
        CHECKED_OUT,
        "the checked-out bytes are written over the lock"
    );
    let words: String = said.expect("the person is told where the bytes that stood there are kept");
    assert!(words.contains("back as checked out"), "{words}");
    let kept: PathBuf = the_kept_copy(git_dir.as_path(), lock.as_path());
    assert_eq!(
        std::fs::read(kept.as_path()).expect("the kept bytes"),
        ANOTHER_COMMAND,
        "the bytes that stood there are kept whole"
    );
    for path in names_beside_the_lock(git_dir.as_path(), lock.as_path()).iter() {
        let name: String = path
            .file_name()
            .map(|name| return name.to_string_lossy().into_owned())
            .unwrap_or_default();
        assert!(
            !name.contains(STAGING_SUFFIX),
            "the copy staged for the exchange is taken away, and only the kept bytes stay: {}",
            path.display()
        );
    }
    let spent: bool = THE_NEXT_EXCHANGE_FINDS_ANOTHER_FILESYSTEM.with(|flag| return flag.get());
    assert!(!spent, "the planted refusal is spent on the one exchange");
    remove(root.as_path());
}

/// What:
///  A lock whose displaced bytes cannot be kept is left exactly as it was found,
///  and the person is told.
/// Why:
///   The checked-out bytes are in the branch,
/// and the bytes standing there are nowhere else,
///  so putting the branch's bytes back without having kept them would be the step that lost the only copy of the others.
#[test]
fn a_lock_whose_bytes_cannot_be_kept_is_left_as_it_was_found() {
    let root: PathBuf = fixture("cargo-lock-cannot-be-kept");
    let lock: PathBuf = root.join(LOCK_FILE);
    let git_dir: PathBuf = git_directory(root.as_path());
    std::fs::write(lock.as_path(), CHECKED_OUT).expect("the checked-out lock");
    let before: Option<Vec<u8>> = read_lock(root.as_path());
    std::fs::write(lock.as_path(), ANOTHER_COMMAND).expect("a newer lock");
    // A Git directory that is a file cannot hold a copy of anything.
    std::fs::write(git_dir.as_path(), b"not a directory\n")
        .expect("a Git directory that cannot be written in");
    let said: Option<String> =
        restore_with_the_controls_write(root.as_path(), before.as_deref(), Some(git_dir.as_path()));
    assert_eq!(
        std::fs::read(lock.as_path()).expect("the lock"),
        ANOTHER_COMMAND,
        "the bytes that could not be kept are still there"
    );
    let words: String = said.expect("the person is told what happened");
    assert!(
        words.contains(lock.display().to_string().as_str()),
        "{words}: the line names the file it left alone"
    );
    remove(root.as_path());
}

/// What:
///  A clean given no Git directory to keep anything in leaves the lock it displaced alone.
/// Why:
///   A repair that does not know the worktree's Git directory has nowhere to keep the bytes,
/// and a copy inside the worktree would make the new worktree dirty,
///  so the file is left as the clean left it and the line says so.
#[test]
fn a_lock_displaced_with_no_place_to_keep_it_is_left_as_it_was_found() {
    let root: PathBuf = fixture("cargo-lock-no-place-to-keep-it");
    let lock: PathBuf = root.join(LOCK_FILE);
    std::fs::write(lock.as_path(), CHECKED_OUT).expect("the checked-out lock");
    let before: Option<Vec<u8>> = read_lock(root.as_path());
    std::fs::write(lock.as_path(), ANOTHER_COMMAND).expect("a newer lock");
    let said: Option<String> =
        restore_with_the_controls_write(root.as_path(), before.as_deref(), None);
    assert_eq!(
        std::fs::read(lock.as_path()).expect("the lock"),
        ANOTHER_COMMAND,
        "the lock is left as the clean left it"
    );
    assert!(
        said.is_some(),
        "the person is told why the worktree shows a difference"
    );
    remove(root.as_path());
}

/// What:
///  The write the program hands the repair is what makes both copies:
///  the one the displaced bytes are kept in,
///  and the one the checked-out bytes are staged in.
/// Why:
///   The program decides how a private file is written
///  (`foundation/private_storage.rs`,
///  whose publisher keeps the owner's fallback for a disk with neither a rename that
///  refuses to replace nor hard links),
///  and the library names no file of the program,
///  so every copy the lock repair makes must go through the write the program handed in.
///  A copy made any other way would lose that fallback without saying so.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// restoreLock(root, before, gitDir, write);
/// expect(written).toEqual([theKeptCopy]);
/// writeFileSync(lock, another);
/// restoreLock(root, before, gitDir, write);
/// expect(written).toContain(theStagedCopy);
/// ```
#[test]
fn both_copies_are_written_by_the_write_the_repair_was_handed() {
    let root: PathBuf = fixture("cargo-lock-the-write-handed-in");
    let lock: PathBuf = root.join(LOCK_FILE);
    let git_dir: PathBuf = git_directory(root.as_path());
    std::fs::write(lock.as_path(), CHECKED_OUT).expect("the checked-out lock");
    let before: Option<Vec<u8>> = read_lock(root.as_path());
    // The clean's own write stands there, so the bytes it displaced are kept before the checked-out ones come back.
    std::fs::write(lock.as_path(), ANOTHER_COMMAND).expect("a newer lock");
    let _empty: Vec<PathBuf> = paths_written_here();
    let kept_said: Option<String> = restore_lock(
        root.as_path(),
        before.as_deref(),
        Some(git_dir.as_path()),
        write_exclusively_in_a_control,
    );
    let kept: Vec<PathBuf> = paths_written_here();
    assert!(
        kept_said.is_some(),
        "the person is told where the bytes are"
    );
    assert_eq!(
        kept.len(),
        1,
        "the copy of the displaced bytes is one write, and it is the write handed in: {kept:?}"
    );
    assert_eq!(
        kept[0]
            .file_name()
            .map(|name| return name.to_string_lossy().into_owned()),
        Some(String::from(LOCK_FILE)),
        "the copy of the displaced bytes is the write handed in"
    );
    // A command writes the lock again, so the checked-out bytes are staged before they are exchanged with it.
    std::fs::write(lock.as_path(), ANOTHER_COMMAND).expect("a newer lock again");
    let _empty: Vec<PathBuf> = paths_written_here();
    let _staged_said: Option<String> = restore_lock(
        root.as_path(),
        before.as_deref(),
        Some(git_dir.as_path()),
        write_exclusively_in_a_control,
    );
    let staged: Vec<PathBuf> = paths_written_here();
    let staged_names: Vec<String> = staged
        .iter()
        .map(|path| {
            return path
                .file_name()
                .map(|name| return name.to_string_lossy().into_owned())
                .unwrap_or_default();
        })
        .collect();
    assert!(
        staged_names
            .iter()
            .any(|name| return name.ends_with(STAGING_SUFFIX)),
        "the checked-out bytes are staged by the write handed in: {staged_names:?}"
    );
    remove(root.as_path());
}

/// What:
///  A write the repair was handed that refuses is a line naming the file it left alone,
///  and the bytes that stood in the lock are still there.
/// Why:
///  A disk with neither `renameat2` with `RENAME_NOREPLACE` nor hard links is the state the program's own publisher
///  falls back on a checked rename for,
///  and the repair is handed whichever write the program made,
///  so what the repair does when that write refuses is its own to answer:
///  the checked-out bytes are in the branch and the bytes standing there are nowhere else,
///  so a copy that could not be kept leaves the lock exactly as the clean left it,
///  and the line names it.
#[test]
fn a_lock_whose_publish_the_filesystem_refuses_is_left_as_it_was_found() {
    let root: PathBuf = fixture("cargo-lock-publish-refused");
    let lock: PathBuf = root.join(LOCK_FILE);
    let git_dir: PathBuf = git_directory(root.as_path());
    std::fs::write(lock.as_path(), CHECKED_OUT).expect("the checked-out lock");
    let before: Option<Vec<u8>> = read_lock(root.as_path());
    std::fs::write(lock.as_path(), ANOTHER_COMMAND).expect("a newer lock");
    let _empty: Vec<PathBuf> = paths_written_here();
    let said: Option<String> = restore_lock(
        root.as_path(),
        before.as_deref(),
        Some(git_dir.as_path()),
        refuse_the_write,
    );
    assert!(
        paths_written_here().is_empty(),
        "the refusing write is the one asked, and it writes nothing"
    );
    assert_eq!(
        std::fs::read(lock.as_path()).expect("the lock"),
        ANOTHER_COMMAND,
        "the bytes that could not be kept are still there"
    );
    let words: String = said.expect("the person is told what happened");
    assert!(
        words.contains(lock.display().to_string().as_str()),
        "{words}: the line names the file it left alone"
    );
    assert!(
        names_beside_the_lock(git_dir.as_path(), lock.as_path()).is_empty(),
        "a refused write leaves no copy beside the lock"
    );
    remove(root.as_path());
}

/// What:
///  A second displacement of one lock keeps a copy of its own,
///  and the first copy stays as it was.
/// Why:
///   The first copy is the oldest statement of what a clean found,
/// so replacing it would lose the bytes of an earlier repair,
///  and a person looking at a worktree that was repaired twice must find both.
#[test]
fn a_second_displacement_of_one_lock_keeps_its_own_copy() {
    let root: PathBuf = fixture("cargo-lock-displaced-twice");
    let lock: PathBuf = root.join(LOCK_FILE);
    let git_dir: PathBuf = git_directory(root.as_path());
    std::fs::write(lock.as_path(), CHECKED_OUT).expect("the checked-out lock");
    let before: Option<Vec<u8>> = read_lock(root.as_path());
    std::fs::write(lock.as_path(), ANOTHER_COMMAND).expect("a newer lock");
    let _first: Option<String> =
        restore_with_the_controls_write(root.as_path(), before.as_deref(), Some(git_dir.as_path()));
    // A later clean of the same workspace finds the checked-out lock and a command's newer write again.
    std::fs::write(lock.as_path(), b"# a third lock\n").expect("another newer lock");
    let _second: Option<String> =
        restore_with_the_controls_write(root.as_path(), before.as_deref(), Some(git_dir.as_path()));
    let directory: PathBuf = copies_directory(git_dir.as_path(), lock.as_path());
    let mut written: Vec<Vec<u8>> = std::fs::read_dir(directory.as_path())
        .expect("the copies directory")
        .flatten()
        .map(|entry| {
            return std::fs::read(entry.path()).expect("a kept copy");
        })
        .collect();
    written.sort();
    assert_eq!(
        written.len(),
        2,
        "one copy per displacement, and neither is replaced"
    );
    assert!(
        written.contains(&ANOTHER_COMMAND.to_vec()),
        "the first displacement's bytes are still there"
    );
    assert!(
        written.contains(&b"# a third lock\n".to_vec()),
        "the second displacement's bytes are there too"
    );
    remove(root.as_path());
}

/// What:
///  A lock a clean created where the checkout had none is kept and removed again.
/// Why:
///   The worktree must not hold a file the checkout does not,
/// and the bytes Cargo resolved are the only record of what that clean found.
#[test]
fn a_lock_the_clean_created_is_kept_and_removed_again() {
    let root: PathBuf = fixture("cargo-lock-created-by-the-clean");
    let lock: PathBuf = root.join(LOCK_FILE);
    let git_dir: PathBuf = git_directory(root.as_path());
    let before: Option<Vec<u8>> = read_lock(root.as_path());
    assert!(before.is_none(), "the checkout has no lock");
    std::fs::write(lock.as_path(), ANOTHER_COMMAND).expect("the lock the clean created");
    let said: Option<String> =
        restore_with_the_controls_write(root.as_path(), before.as_deref(), Some(git_dir.as_path()));
    assert!(
        !lock.exists(),
        "the worktree no longer holds a file the checkout does not"
    );
    let kept: PathBuf = the_kept_copy(git_dir.as_path(), lock.as_path());
    assert_eq!(
        std::fs::read(kept.as_path()).expect("the kept bytes"),
        ANOTHER_COMMAND,
        "what the clean resolved is kept"
    );
    assert!(said.is_some(), "the person is told what was kept");
    remove(root.as_path());
}

/// The bytes Cargo's own resolution wrote for the clean,
/// which is the lock the restore may replace.
const THE_CLEANS_OWN: &[u8] = b"# the resolution's lock\n";

/// The bytes a person writes while the checked-out lock is being put back.
const WRITTEN_AFTER_THE_READING: &[u8] = b"# the person's newest write\n";

/// What:
///  The copy under the displaced directory that holds `bytes`.
/// Why:
///   A displacement keeps what it found and a restore may stage what it puts back,
/// so a control names the copy by the bytes it holds rather than by the only entry in the directory.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// readdirSync(copiesDirectory(gitDir, lock)).map(join).find((copy) => readFileSync(copy).equals(bytes));
/// ```
fn the_copy_holding(
    git_dir: &Path,
    lock: &Path,
    bytes: &[u8],
) -> PathBuf {
    let directory: PathBuf = copies_directory(git_dir, lock);
    for entry in std::fs::read_dir(directory.as_path())
        .expect("the copies directory")
        .flatten()
    {
        if std::fs::read(entry.path()).expect("a kept copy") == bytes {
            return entry.path();
        }
    }
    panic!("no copy holds {}", String::from_utf8_lossy(bytes));
}

/// What:
///  A write that lands after the reading that judged the lock stays in the person's own file,
///  and the checked-out bytes are kept where the notice says.
/// Why:
///  The service's restore runs after the add returned,
///  when the person may be working in the worktree,
/// and the reading that decides whether the lock is the clean's own is a moment of its own.
/// A write between that reading and the step that puts the checked-out bytes back was in neither the preserved
/// copy nor the file afterwards:
///  the copy held the resolution's bytes and the file held the checkout's,
/// which is the repair discarding what a person wrote (never discard user data).
/// The control writes at the seam the restoring step follows,
///  which is exactly the window.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// betweenTheReadingAndTheRestore(() => writeFileSync(lock, persons)); restoreOnlyTheCleansOwn(...); expect(readFileSync(lock)).toEqual(persons);
/// ```
#[test]
fn a_lock_written_after_the_reading_stays_as_the_person_wrote_it() {
    let root: PathBuf = fixture("cargo-lock-written-during-the-restore");
    let lock: PathBuf = root.join(LOCK_FILE);
    let git_dir: PathBuf = git_directory(root.as_path());
    std::fs::write(lock.as_path(), CHECKED_OUT).expect("the checked-out lock");
    let before: Option<Vec<u8>> = read_lock(root.as_path());
    std::fs::write(lock.as_path(), THE_CLEANS_OWN).expect("the lock the clean's resolution wrote");
    let persons: PathBuf = lock.clone();
    BETWEEN_THE_READING_AND_THE_RESTORE.with(|hook| {
        *hook.borrow_mut() = Some(Box::new(move || {
            std::fs::write(persons.as_path(), WRITTEN_AFTER_THE_READING)
                .expect("the person's write");
        }));
    });
    let said: Option<String> = restore_only_the_cleans_own(
        root.as_path(),
        before.as_deref(),
        Some(git_dir.as_path()),
        THE_CLEANS_OWN,
        write_exclusively_in_a_control,
    );
    BETWEEN_THE_READING_AND_THE_RESTORE.with(|hook| {
        *hook.borrow_mut() = None;
    });
    let standing: Vec<u8> = std::fs::read(lock.as_path()).expect("the lock");
    assert_eq!(
        standing, WRITTEN_AFTER_THE_READING,
        "the person's write stays in their own lock"
    );
    let words: String = said.expect("the person is told where the checked-out lock is kept");
    let kept: PathBuf = the_copy_holding(git_dir.as_path(), lock.as_path(), CHECKED_OUT);
    assert!(
        words.contains(kept.display().to_string().as_str()),
        "{words}: the line names where the checked-out lock is kept"
    );
    remove(root.as_path());
}
