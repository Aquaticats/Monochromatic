//! Controls for reading `Cargo.lock` before a clean and putting it back afterwards,
//! and for the bytes a clean displaced:
//! a lock another command wrote must never be overwritten without a copy of it being kept,
//! and a lock no clean touched must not be written again.

use super::*;
#[cfg(test)]
use crate::repair::package_repair_cargo_lock_names::DISPLACED_DIRECTORY;
use crate::repair::package_repair_cargo_lock_names::LOCK_FILE;
#[cfg(test)]
use crate::repair::package_repair_cargo_lock_names::STAGING_SUFFIX;
#[cfg(test)]
use crate::repair::package_repair_cargo_lock_names::copies_directory;
#[cfg(test)]
use crate::repair::package_repair_cargo_lock_never_replacing::BETWEEN_THE_READING_AND_THE_RESTORE;
#[cfg(test)]
use crate::repair::package_repair_cargo_lock_never_replacing::THE_NEXT_EXCHANGE_FINDS_ANOTHER_FILESYSTEM;
use crate::testing::test_support::fixture;
use monochromatic_disposable_test_folders::folders_child_processes_and_sinks_a_test_throws_away::disposable_test_folders::{
    remove,
};
/// The extension trait that adds a mode to a path's permissions,
/// which the two controls below set.
#[cfg(test)]
use std::os::unix::fs::PermissionsExt;
/// `OsStrExt` gives a path's own bytes,
/// which the control's own encoder writes as the name of a lock's path.
/// Why:
///  The name must keep every byte the filesystem accepts,
///  and a path is not text,
///  so the control encodes the bytes rather than a display's lossy reading of them.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // No 1:1 equivalent: `string` there always holds text.
/// ```
#[cfg(test)]
use std::os::unix::ffi::OsStrExt as _;
use std::path::PathBuf;

/// The bytes the checkout left,
/// which the person reads as the lock.
const CHECKED_OUT: &[u8] = b"# the checked-out lock\n";

/// The bytes a command that is not the clean wrote while the clean ran.
const ANOTHER_COMMAND: &[u8] = b"# a lock another command wrote\n";

// What:
//  The paths this thread's control write was handed,
//  in the order it was handed them.
// Why:
//   A control proves that each copy the repair makes is made by the write it was handed,
//  and the record is per thread so controls running beside each other never read one another's.
//
// In TS you'd write (pseudocode):
// ```ts
// const written: string[] = []; // per thread
// ```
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
///  A path's own bytes as lowercase hexadecimal digits,
///  two digits per byte,
///  which is the name this control builds of a lock's path —
///  the value the release's caller builds with the program's own encoder,
///  whose answer is the same text.
///  `&Path` lends the path and `String` owns the answer,
///  whose sibling `&str` would be borrowed from a value this control would have to keep alive;
///  the name is text because only the encoded bytes spell a path that is not text.
/// Why:
///  The repair takes the encoded name of a lock from its caller,
///  so a control has to build one before it can read where the copies went.
///  It is a copy of the program's own spelling rather than a call to it,
///  because a library test file names no file of the program;
///  the executable's own control walks the copies under the Git directory and pins the real spelling end to end.
///  The repair's other library controls hand it in too,
///  so the same stand-in serves them from here.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const theControlsEncoder = (path: string) => Buffer.from(path).toString('hex');
/// ```
pub(crate) fn the_controls_encoder(path: &Path) -> String {
    let mut written: String = String::with_capacity(path.as_os_str().as_bytes().len() * 2);
    for byte in path.as_os_str().as_bytes() {
        written.push_str(format!("{byte:02x}").as_str());
    }
    return written;
}

/// What:
///  The directory one lock's copies stand in,
///  built from the Git directory and this control's encoding of the lock's path.
/// Why:
///  The release's caller builds this directory and hands it to the restore,
///  so a control that reads what the restore kept has to build the same one.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const copiesForLock = (gitDir, lock) => copiesDirectory(gitDir, theControlsEncoder(lock));
/// ```
fn copies_for_lock(
    git_dir: &Path,
    lock: &Path,
) -> PathBuf {
    return copies_directory(git_dir, the_controls_encoder(lock).as_str());
}

/// What:
///  The copies directory of the lock at `root`,
///  or nothing when the control names no Git directory to keep bytes under.
/// Why:
///  A restore that is told no directory leaves the lock it found alone,
///  so a control that proves that answer hands none.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const copiesUnder = (root, gitDir) => gitDir === undefined ? undefined : copiesForLock(gitDir, join(root, LOCK_FILE));
/// ```
fn copies_under(
    root: &Path,
    git_dir: Option<&Path>,
) -> Option<PathBuf> {
    return git_dir.map(|directory| {
        return copies_for_lock(directory, root.join(LOCK_FILE).as_path());
    });
}

/// What:
///  `restore_lock` with this control's own write handed in,
///  as the program hands its own in a release,
///  and with the copies directory built from the Git directory the control names.
/// Why:
///   Every control but the two about the write itself reads the restore's answer,
///  and one name for the writer keeps them read as the release's call.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const restoreWithTheControlsWrite = (root, before, gitDir) => restoreLock(root, before, copiesUnder(root, gitDir), writeExclusivelyInAControl);
/// ```
fn restore_with_the_controls_write(
    root: &Path,
    before: Option<&[u8]>,
    git_dir: Option<&Path>,
) -> Option<String> {
    let copies: Option<PathBuf> = copies_under(root, git_dir);
    return restore_lock(
        root,
        before,
        copies.as_deref(),
        write_exclusively_in_a_control,
    );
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
///   The directory is the one this control names by the lock's own path,
/// and one displacement puts one file in it,
///  so a control that reads the directory's only entry reads the copy the product made.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const copies = readdirSync(copiesForLock(gitDir, lock)); assert.equal(copies.length, 1); return join(directory, copies[0]);
/// ```
fn the_kept_copy(
    git_dir: &Path,
    lock: &Path,
) -> PathBuf {
    let directory: PathBuf = copies_for_lock(git_dir, lock);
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
/// const names = readdirSync(copiesForLock(gitDir, lock));
/// ```
fn names_beside_the_lock(
    git_dir: &Path,
    lock: &Path,
) -> Vec<PathBuf> {
    return names_in(copies_for_lock(git_dir, lock).as_path());
}

/// The names one directory holds,
/// or nothing when it holds none or stands nowhere.
/// Why:
///  A control reads the entries of a directory it named itself,
///  which is the one a caller of the restore hands in.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const namesIn = (directory) => existsSync(directory) ? readdirSync(directory).map((name) => join(directory, name)) : [];
/// ```
fn names_in(directory: &Path) -> Vec<PathBuf> {
    let Ok(entries) = std::fs::read_dir(directory) else {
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
///  (`foundation/private_storage.rs`, whose publisher keeps the owner's fallback for a disk with neither a rename that
///  refuses to replace nor hard links),
///  and the library names no file of the program,
///  so every copy the lock repair makes must go through the write the program handed in.
///  A copy made any other way would lose that fallback without saying so.
///  One restore makes both: the bytes that stood there are kept first, and the checked-out bytes are then staged
///  before they are exchanged with the lock.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// restoreLock(root, before, gitDir, write);
/// expect(written).toEqual(expect.arrayContaining([theKeptCopy, theStagedCopy]));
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
    let said: Option<String> = restore_lock(
        root.as_path(),
        before.as_deref(),
        Some(copies_for_lock(git_dir.as_path(), lock.as_path()).as_path()),
        write_exclusively_in_a_control,
    );
    let written: Vec<PathBuf> = paths_written_here();
    let names: Vec<String> = written
        .iter()
        .map(|path| {
            return path
                .file_name()
                .map(|name| return name.to_string_lossy().into_owned())
                .unwrap_or_default();
        })
        .collect();
    assert!(said.is_some(), "the person is told where the bytes are");
    assert!(
        names.iter().any(|name| return name == LOCK_FILE),
        "the copy of the displaced bytes is made by the write handed in: {names:?}"
    );
    assert!(
        names
            .iter()
            .any(|name| return name.ends_with(STAGING_SUFFIX)),
        "the checked-out bytes are staged by the same write: {names:?}"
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
        Some(copies_for_lock(git_dir.as_path(), lock.as_path()).as_path()),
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
    let directory: PathBuf = copies_for_lock(git_dir.as_path(), lock.as_path());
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
    let directory: PathBuf = copies_for_lock(git_dir, lock);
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
        Some(copies_for_lock(git_dir.as_path(), lock.as_path()).as_path()),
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

/// The mode the wrapper's policy gives every private folder it creates:
/// the account that made it may read,
/// write and search it,
/// and nobody else may do any of the three (`0700` written in octal).
/// Why:
///  A control reads the folder a copy makes against the policy itself,
///  which is a number of its own here rather than the constant the copy is written with,
///  so a mode that drifted on both sides at once is still a finding.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const THE_WRAPPERS_PRIVATE_FOLDER_MODE = 0o700;
/// ```
const THE_WRAPPERS_PRIVATE_FOLDER_MODE: u32 = 0o700;

/// The mode this control gives the Git directory before it asks for a copy:
/// the account may do all three,
/// the account's group may read and search it,
/// and everyone else may do nothing (the `0751` of a folder made for a service to read).
/// Why:
///  It is deliberately not the private mode,
///  so the control can tell a copy that leaves a folder it did not make alone from one that changes every folder on its way.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const THE_GIT_DIRECTORYS_OWN_MODE = 0o751;
/// ```
const THE_GIT_DIRECTORYS_OWN_MODE: u32 = 0o751;

/// The mask of the nine permission bits a mode is read through:
/// three for the account,
/// three for the account's group and three for everyone else (`0777` in octal).
/// Why:
///  The number the system keeps for a mode also says what kind of entry the path is,
///  so a control that compares modes has to cut it to these nine bits first.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const THE_NINE_PERMISSION_BITS = 0o777;
/// ```
const THE_NINE_PERMISSION_BITS: u32 = 0o777;

/// The mode of a folder that no read permission stands on:
/// the account may write into it and search it,
/// and may not read it (`0300` in octal).
/// Why:
///  A handle can be got on a folder only with read permission,
///  so this is the one state a host of a single filesystem can put the copy's flush step in at will,
///  and a file can still be written into such a folder.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const A_FOLDER_NO_READ_PERMISSION_STANDS_ON = 0o300;
/// ```
const A_FOLDER_NO_READ_PERMISSION_STANDS_ON: u32 = 0o300;

/// What:
///  The permission bits of the folder at `path`,
///  with the bits that say what kind of entry it is left out.
/// Why:
///  A folder's mode is what a control can read after the fact,
///  and the standard library hands it with the entry's kind in the same number.
///  `THE_NINE_PERMISSION_BITS` is the mask of the nine permission bits,
///  the three of the account and the three each of the group and everyone else.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const modeOf = (path: string) => statSync(path).mode & 0o777;
/// ```
fn mode_of(path: &Path) -> u32 {
    // What: `metadata` reads what is on the disk now; `permissions().mode()` is the number the system keeps, and
    //  `& THE_NINE_PERMISSION_BITS` cuts it to the nine permission bits.
    // Why: a control compares a mode, so the file-kind bits in the same number would make every comparison fail.
    // In TS: `return statSync(path).mode & 0o777;`
    return std::fs::metadata(path)
        .expect("the folder the copy made")
        .permissions()
        .mode()
        & THE_NINE_PERMISSION_BITS;
}

/// What:
///  A copy's folder is created with the wrapper's private mode,
///  at every level the copy creates,
/// and a folder the copy did not create keeps the mode its own maker gave it.
/// Why:
///  The bytes a clean displaced are a record of what that clean found,
///  so the folder they are kept in must be the account's own,
///  and the call that makes it hands the mode to the system's own creation rather than changing a mode afterwards.
///  The Git directory stands under the worktree and is made before any copy is,
///  so its mode is the one this control sets and reads back,
///  which is what proves the copy's call changed no mode it did not create.
#[test]
fn a_kept_copy_makes_its_folder_private_and_leaves_a_folder_it_did_not_make_alone() {
    let root: PathBuf = fixture("cargo-lock-the-copys-folder-mode");
    let lock: PathBuf = root.join(LOCK_FILE);
    let git_dir: PathBuf = git_directory(root.as_path());
    std::fs::create_dir(git_dir.as_path()).expect("the Git directory");
    // The Git directory is the control's own, so it carries a mode nothing but the control could have set.
    std::fs::set_permissions(
        git_dir.as_path(),
        std::fs::Permissions::from_mode(THE_GIT_DIRECTORYS_OWN_MODE),
    )
    .expect("a mode of the control's own on the Git directory");
    let parent_mode: u32 = mode_of(git_dir.as_path());
    let copies: PathBuf = copies_for_lock(git_dir.as_path(), lock.as_path());
    std::fs::write(lock.as_path(), CHECKED_OUT).expect("the checked-out lock");
    let kept: PathBuf = keep_the_bytes(
        copies.as_path(),
        ANOTHER_COMMAND,
        write_exclusively_in_a_control,
    )
    .expect("the bytes that stood there are kept");
    assert_eq!(
        mode_of(copies.as_path()),
        THE_WRAPPERS_PRIVATE_FOLDER_MODE,
        "the folder the copy's own bytes stand in is private to the account"
    );
    assert_eq!(
        mode_of(git_dir.join(DISPLACED_DIRECTORY).as_path()),
        THE_WRAPPERS_PRIVATE_FOLDER_MODE,
        "the repair's folder under the Git directory is private to the account too, and the copy made it as well"
    );
    assert_eq!(
        mode_of(git_dir.as_path()),
        parent_mode,
        "the Git directory stood there before the copy, and a folder the copy did not make keeps its own mode"
    );
    assert_eq!(
        std::fs::read(kept.as_path()).expect("the kept bytes"),
        ANOTHER_COMMAND,
        "the whole copy is there once the call answers"
    );
    remove(root.as_path());
}

/// What:
///  A copy whose folder cannot be flushed is refused,
///  and the bytes it wrote into it are there when the refusal is read.
/// Why:
///  Making the folder's entries durable is the step that runs after a copy's bytes are written and before the
///  caller is told the copy is there,
///  so a refusal of that step is answered with the folder's name and the file it wrote is already on the disk;
///  a copy that answered without that step would leave the bytes in a file whose name a power cut may lose.
///  A folder no read permission stands on cannot be opened for a handle,
///  which is the flush's own first step,
///  while a file can still be written into it;
///  that reaches the step under test on a host of one filesystem,
///  where no fault of the disk reaches it at will.
///  A copy whose bytes were written and whose folder flush failed keeps its file,
///  because the bytes are what no other place holds.
#[test]
fn a_copy_whose_folder_cannot_be_flushed_is_refused_after_its_bytes_are_written() {
    let root: PathBuf = fixture("cargo-lock-the-folder-flush-refused");
    let lock: PathBuf = root.join(LOCK_FILE);
    let git_dir: PathBuf = git_directory(root.as_path());
    let copies: PathBuf = copies_for_lock(git_dir.as_path(), lock.as_path());
    std::fs::create_dir_all(copies.as_path()).expect("the folder a copy of this lock goes in");
    // No read permission for the account is a folder that no handle can be got on, and one a file can still go into.
    std::fs::set_permissions(
        copies.as_path(),
        std::fs::Permissions::from_mode(A_FOLDER_NO_READ_PERMISSION_STANDS_ON),
    )
    .expect("a folder no read permission stands on");
    std::fs::write(lock.as_path(), CHECKED_OUT).expect("the checked-out lock");
    let said: Result<PathBuf, String> = keep_the_bytes(
        copies.as_path(),
        ANOTHER_COMMAND,
        write_exclusively_in_a_control,
    );
    let reason: String =
        said.expect_err("a folder that cannot be opened for its flush is a refusal");
    assert!(
        reason.contains(copies.display().to_string().as_str()),
        "the line names the folder that could not be made durable: {reason}"
    );
    assert!(
        reason.contains("could not be made durable"),
        "the line says which step refused: {reason}"
    );
    assert_eq!(
        std::fs::read(copies.join(LOCK_FILE)).expect("the copy written before the flush"),
        ANOTHER_COMMAND,
        "the bytes were written before the folder's flush was asked, so the copy that was refused is on the disk"
    );
    // The control puts the mode back so this folder can be read and the fixture removed.
    std::fs::set_permissions(
        copies.as_path(),
        std::fs::Permissions::from_mode(THE_WRAPPERS_PRIVATE_FOLDER_MODE),
    )
    .expect("the mode the control can remove the fixture through");
    remove(root.as_path());
}

/// What:
///  The lock repair's names file names the program's hexadecimal path helper nowhere:
///  not in a `use`,
///  not in a call,
///  and not in a line of its documentation.
/// Why:
///  The plan's rule takes what a library needs from the program as a value its caller hands it,
/// and the plan's own decision for this helper says the library takes the encoded name its caller builds
/// (`doc/planning/cli-git-source-layout-target-tree.md`,
///  "Round 5's rest:
///  five questions of the round that wrote its briefs,
///  decided,
///  and the rows measured"),
///  so a line naming it again would keep the library from standing alone.
/// The file is read rather than run because the claim is about where the name stands.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const naming = read('package_repair_cargo_lock_names.rs').split('\n').filter((line) => line.includes('path_bytes_in_records'));
/// expect(naming).toEqual([]);
/// ```
#[test]
fn no_library_file_names_the_hexadecimal_path_helper() {
    let source: &str = include_str!("package_repair_cargo_lock_names.rs");
    let mut naming: Vec<String> = Vec::new();
    for (index, line) in source.lines().enumerate() {
        if line.contains("path_bytes_in_records") {
            naming.push(format!("line {}: {line}", index + 1));
        }
    }
    assert!(
        naming.is_empty(),
        "the lock repair's names file names the program's hexadecimal path helper: {}",
        naming.join("; ")
    );
}

/// What:
///  A restore keeps the bytes of one lock,
///  and stages the checked-out ones,
///  in the directory its caller built,
///  and the line it answers names that copy.
/// Why:
///  The plan's rule is that a library takes what it needs from the program as a value its caller hands it,
///  and this repair builds no encoded name of a path itself,
///  so the directory one lock's copies stand in is the caller's to name.
///  A control that hands a directory the library would never choose proves the name travels in:
///  a run whose directory stood under `DISPLACED_DIRECTORY` named by the lock's path would put the copy somewhere else.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const chosen = join(root, 'the-copies-directory-this-control-built');
/// const said = restoreLock(root, before, chosen, writeExclusivelyInAControl);
/// expect(readFileSync(join(chosen, LOCK_FILE))).toEqual(ANOTHER_COMMAND);
/// expect(written.every((path) => path.startsWith(chosen))).toBe(true);
/// expect(said).toContain(join(chosen, LOCK_FILE));
/// expect(namesUnder(join(gitDir, DISPLACED_DIRECTORY))).toEqual([]);
/// ```
#[test]
fn the_copies_directory_is_the_one_its_caller_built() {
    let root: PathBuf = fixture("cargo-lock-the-copies-directory-its-caller-built");
    let lock: PathBuf = root.join(LOCK_FILE);
    let git_dir: PathBuf = git_directory(root.as_path());
    // A directory of this control's own, at a name the repair's own rule would never make.
    let chosen: PathBuf = root.join("the-copies-directory-this-control-built");
    std::fs::write(lock.as_path(), CHECKED_OUT).expect("the checked-out lock");
    let before: Option<Vec<u8>> = read_lock(root.as_path());
    std::fs::write(lock.as_path(), ANOTHER_COMMAND).expect("a newer lock");
    let _empty: Vec<PathBuf> = paths_written_here();
    let said: Option<String> = restore_lock(
        root.as_path(),
        before.as_deref(),
        Some(chosen.as_path()),
        write_exclusively_in_a_control,
    );
    let kept: PathBuf = chosen.join(LOCK_FILE);
    assert_eq!(
        std::fs::read(kept.as_path()).unwrap_or_default(),
        ANOTHER_COMMAND,
        "the bytes that stood in the lock are kept in the directory the caller built: {:?}",
        names_in(chosen.as_path())
    );
    let written: Vec<PathBuf> = paths_written_here();
    assert!(
        !written.is_empty()
            && written
                .iter()
                .all(|path| return path.starts_with(chosen.as_path())),
        "every copy this restore wrote stands in the directory the caller built: {written:?}"
    );
    let words: String = said.expect("the person is told where the bytes are kept");
    assert!(
        words.contains(kept.display().to_string().as_str()),
        "{words}: the line names the copy in the directory the caller built"
    );
    assert!(
        names_in(git_dir.join(DISPLACED_DIRECTORY).as_path()).is_empty(),
        "the repair made no directory of its own: {:?}",
        names_in(git_dir.join(DISPLACED_DIRECTORY).as_path())
    );
    remove(root.as_path());
}
