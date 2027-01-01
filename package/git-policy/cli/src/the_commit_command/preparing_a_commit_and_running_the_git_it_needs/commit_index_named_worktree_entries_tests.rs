//! Controls for the named worktree files a commit writes into its private index in process.
//! Why:
//!  The entry this writes decides three things a person would meet:
//!  which paths it takes at all,
//!  the mode the commit records for them,
//!  and the stat data that keeps the private index describing the worktree so nothing hashes the file again.
//!  A path it takes that Git decides differently loses Git's refusal of an ignored path,
//!  a link's mode or an executable file's bit,
//!  and a made-up entry it takes for an absent file loses the deletion Git stages.
//!  The decisions are pure enough to hold one at a time,
//! and the whole shape is held by the two binary controls
//!  `binary_budget_tests.rs` and `binary_commit_shape_tree_tests.rs`.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! expect(entryFor(held, 'a.txt', object, stat)).toBeUndefined(); // a marked entry, a link, a missing path
//! expect(plainFileAt(link)).toBeUndefined(); expect(plainFileAt(file).bytes).toEqual(bytes);
//! ```

use super::*;
use crate::the_commit_command::preparing_a_commit_and_running_the_git_it_needs::commit_index_named_worktree_entries_plain_files::{
    PLAIN_FILE_MODE,
    entry_for,
    plain_file_at,
};
use crate::reading_what_git_saved_on_disk::reading_and_writing_the_index_file_of_git::the_whole_index_in_memory::FullIndex;
use crate::reading_what_git_saved_on_disk::reading_and_writing_the_index_file_of_git::stat_fields_of_an_entry::StatData;
use monochromatic_git_policy_test_fixtures::the_fixtures_a_git_policy_test_starts::git_fixtures_shared_by_the_controls::fixture;
use monochromatic_disposable_test_folders::folders_child_processes_and_sinks_a_test_throws_away::disposable_test_folders::{
    remove,
};
use std::path::PathBuf;

/// The length of one object name in a SHA-1 repository.
const SHA1_NAME_LENGTH: usize = 20;

/// The path every control here is about.
const THE_PATH: &[u8] = b"a.txt";

/// The object name a control gives the entry it writes,
/// made up:
/// nothing here is a claim about a file on this machine.
const THE_OBJECT: [u8; SHA1_NAME_LENGTH] = [0x33; SHA1_NAME_LENGTH];

/// The stat data one held entry records,
/// all of it made up and every field distinct,
/// so a field copied from the wrong place shows.
fn made_up_stat(size: u32) -> StatData {
    return StatData {
        ctime_sec: 1_700_000_000,
        ctime_nsec: 1,
        mtime_sec: 1_700_000_000,
        mtime_nsec: 2,
        dev: 6,
        ino: 7,
        uid: 1000,
        gid: 1000,
        size,
    };
}

/// One held entry at `path` with `mode`,
/// `flags` and `extended` as the control names them.
fn held_entry(
    path: &[u8],
    mode: u32,
    flags: u16,
    extended: u16,
) -> FullEntry {
    return FullEntry {
        stat: made_up_stat(4),
        mode,
        id: vec![0x11; SHA1_NAME_LENGTH],
        flags,
        extended,
        path: path.to_vec(),
        monitor_valid: false,
    };
}

/// A plain,
/// non-executable file holding `bytes`,
/// written into `root`.
fn a_plain_file(
    root: &Path,
    name: &str,
    bytes: &[u8],
) -> PathBuf {
    let file: PathBuf = root.join(name);
    std::fs::write(&file, bytes).expect("the plain file");
    return file;
}

/// An entry the index holds at the plain-file mode is written with the bytes' object name and the file's own stat
/// data,
/// and its mode and marks stay the index's own.
#[test]
fn an_held_plain_entry_takes_the_object_and_the_stat_data() {
    let held: Vec<FullEntry> = vec![held_entry(THE_PATH, PLAIN_FILE_MODE, 0, 0)];
    let stat: StatData = made_up_stat(19);
    let written: FullEntry = entry_for(held.as_slice(), THE_PATH, &THE_OBJECT, stat)
        .expect("an entry at the plain-file mode is written");
    assert_eq!(
        written.mode, PLAIN_FILE_MODE,
        "the mode is the entry's own, so a repository whose core.fileMode is off keeps it"
    );
    assert_eq!(
        written.id,
        THE_OBJECT.to_vec(),
        "the object name is the one the worktree bytes hash to"
    );
    assert_eq!(
        written.stat, stat,
        "the stat data is the file's own, so the refresh finds the entry current and hashes nothing"
    );
    assert_eq!(
        (written.flags, written.extended),
        (0, 0),
        "an entry this writes carries no mark of its own"
    );
    assert_eq!(written.path, THE_PATH.to_vec(), "the path is unchanged");
}

/// No entry is written for a path the index does not hold,
/// for a mode that is not the plain-file one,
/// for an entry carrying a mark,
/// and for one at a merge stage.
#[test]
fn the_paths_this_leaves_to_git_are_written_by_nobody() {
    let absent: Vec<FullEntry> = vec![held_entry(b"other.txt", PLAIN_FILE_MODE, 0, 0)];
    assert!(
        entry_for(absent.as_slice(), THE_PATH, &THE_OBJECT, made_up_stat(4)).is_none(),
        "a path no entry holds may be one an ignore rule covers, and Git's refusal of it must stand"
    );
    for mode in [0o100_755, 0o120_000, 0o160_000] {
        let held: Vec<FullEntry> = vec![held_entry(THE_PATH, mode, 0, 0)];
        assert!(
            entry_for(held.as_slice(), THE_PATH, &THE_OBJECT, made_up_stat(4)).is_none(),
            "an executable file, a link and a submodule are modes Git decides: {mode:o}"
        );
    }
    // What: the flags an entry keeps, which are the assume-valid bit and the merge stage.
    // Why:  an entry Git is told to assume unchanged is one `git add` skips, and a stage other than zero is a conflict
    //  Git's own staging resolves.
    for (flags, extended, stage) in [(0x8000, 0, 0), (0, 0x4000, 0), (0x1000, 0, 1)] {
        let held: Vec<FullEntry> = vec![held_entry(THE_PATH, PLAIN_FILE_MODE, flags, extended)];
        assert!(
            entry_for(held.as_slice(), THE_PATH, &THE_OBJECT, made_up_stat(4)).is_none(),
            "an entry carrying a mark or a merge stage is one a commit takes another way: {flags:#x} {extended:#x} {stage}"
        );
    }
}

/// A plain file's bytes and stat data are read,
/// and a link,
/// a directory,
/// an executable file and an absent path are each left to `git add`.
#[test]
fn a_plain_file_is_read_and_every_other_kind_is_left_to_git() {
    let root: PathBuf = fixture("named-worktree-entries-kinds");
    let plain: PathBuf = a_plain_file(root.as_path(), "plain.txt", b"one\n");
    let (bytes, stat): (Vec<u8>, StatData) =
        plain_file_at(plain.as_path()).expect("a plain file is read");
    assert_eq!(bytes, b"one\n".to_vec(), "the bytes are the worktree's");
    let found: std::fs::Metadata = std::fs::symlink_metadata(&plain).expect("the plain file");
    assert_eq!(
        stat.size,
        found.len() as u32,
        "the stat data is the file's own, which is what the index records"
    );
    std::os::unix::fs::symlink(plain.as_path(), root.join("a-link")).expect("the link");
    assert!(
        plain_file_at(root.join("a-link").as_path()).is_none(),
        "a link is a mode Git decides"
    );
    assert!(
        plain_file_at(root.as_path()).is_none(),
        "a directory is no file the index holds"
    );
    assert!(
        plain_file_at(root.join("absent.txt").as_path()).is_none(),
        "an absent path is staged as its deletion by Git"
    );
    let executable: PathBuf = a_plain_file(root.as_path(), "tool.sh", b"#!/bin/sh\n");
    let mut permissions: std::fs::Permissions = std::fs::metadata(&executable)
        .expect("the executable file")
        .permissions();
    std::os::unix::fs::PermissionsExt::set_mode(&mut permissions, 0o755);
    std::fs::set_permissions(&executable, permissions).expect("the executable bit");
    assert!(
        plain_file_at(executable.as_path()).is_none(),
        "an executable file is a mode Git decides"
    );
    remove(&root);
}

/// The elements this route took are not asked of `git add`,
/// and every other element is.
#[test]
fn the_elements_this_took_are_not_asked_of_git_again() {
    let staged: StagedNamedFiles = StagedNamedFiles {
        taken: vec![0, 2],
        spelled: vec![b"a.txt".to_vec(), b"b.txt".to_vec(), b"c.txt".to_vec()],
        renormalize: Vec::new(),
        attribute_rules_changed: false,
        bytes: Vec::new(),
        pack: None,
    };
    assert!(
        staged.is_taken(),
        "a route that wrote two entries was taken"
    );
    assert_eq!(
        staged.untaken(),
        vec![1],
        "the element it left is the one Git stages"
    );
    assert!(
        !StagedNamedFiles::none().is_taken(),
        "a route that wrote nothing leaves the whole selection to Git"
    );
    assert_eq!(
        StagedNamedFiles::none().untaken(),
        Vec::<usize>::new(),
        "nothing taken answers no element, so the caller stages the selection as it did before"
    );
}

/// The whole index a stage-in-process would be written into is the one `write_full_index` writes,
/// so the trailer of a file this route publishes is its own checksum.
#[test]
fn an_index_this_writes_ends_with_the_checksum_of_its_own_bytes() {
    let index: FullIndex = FullIndex {
        version: 2,
        entries: vec![held_entry(THE_PATH, PLAIN_FILE_MODE, 0, 0)],
        cache_tree: None,
        resolve_undo: None,
        untracked: None,
        fsmonitor: None,
    };
    let hash: fn(&[u8]) -> Vec<u8> = checksum_of(ObjectFormat::Sha1);
    let written: Vec<u8> = write_full_index(&index, &hash, Trailer::Hashed).expect("an index file");
    let (body, trailer): (&[u8], &[u8]) = written.split_at(written.len() - SHA1_NAME_LENGTH);
    assert_eq!(
        trailer,
        hash(body).as_slice(),
        "the trailer is the checksum of the bytes before it"
    );
}
