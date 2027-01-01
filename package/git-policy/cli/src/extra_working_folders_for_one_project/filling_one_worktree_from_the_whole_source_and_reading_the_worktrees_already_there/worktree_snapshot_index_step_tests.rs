//! What:
//!  Controls for the index step of the snapshot rung:
//! the index a source with changes installs in the new worktree keeps the stat fields its own index recorded,
//! so Git hashes a tracked file instead of trusting fields taken from the file itself.
//! Why:
//!  The restore of such a snapshot settles by content the files the stat data cannot vouch for.
//! Fields refreshed from the copy of a file an edit changed would vouch for the edited bytes,
//! and the reset
//!  after it would leave them where Git reports the file unchanged.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! installIndex({ source, stage, admin, ownIndex: seed, environment, proven: undefined });
//! expect(matchesStored(statOf(stage, 'a.txt'), installedEntry('a.txt'))).toBe(false);
//! ```

use super::*;
use crate::running_the_real_git_program::reading_every_git_setting_once_and_looking_them_up::config_snapshot::read_config_snapshot;
use crate::reading_what_git_saved_on_disk::reading_and_writing_the_index_file_of_git::subvolume_index_file_stat_fields::{
    fields_of,
    matches_stored,
};
use monochromatic_git_policy_test_fixtures::the_fixtures_a_git_policy_test_starts::git_fixtures_shared_by_the_controls::fixture;
use monochromatic_disposable_test_folders::folders_child_processes_and_sinks_a_test_throws_away::disposable_test_folders::remove;
use crate::extra_working_folders_for_one_project::reading_attribute_files_and_proving_removal_cleanliness::fixture_content_decision::content_environment;
use monochromatic_git_policy_test_fixtures::the_fixtures_a_git_policy_test_starts::git_fixtures_shared_by_the_controls::fixture_git_commands::with_no_account_setting::git;
use monochromatic_git_policy_test_fixtures::the_fixtures_a_git_policy_test_starts::git_fixtures_shared_by_the_controls::fixture_repository_makers::repository;
use crate::the_real_git_and_the_stand_ins_a_control_starts::git_fixtures_shared_by_the_controls::git_context;
use crate::running_the_real_git_program::deciding_whether_one_worktree_is_clean_enough_to_copy_from::worktree_clean_state::CleanSource;
use crate::extra_working_folders_for_one_project::making_a_worktree_quickly::worktree_ladder_test_support::hide_an_edit;
use std::os::unix::ffi::OsStrExt;
use std::os::unix::fs::MetadataExt;
use std::path::PathBuf;

/// The bytes the fixture commits and the same-length bytes an edit puts in their place.
const COMMITTED: &[u8] = b"first\n";
const EDITED: &[u8] = b"other\n";

/// What:
///  A main checkout whose one tracked file an edit Git cannot see replaced,
/// and the index that recorded it before
///  that edit.
/// Why:
///   This is the state a snapshot of a checkout with changes carries:
/// its own index,
/// one instant with the files it recorded,
/// and files an edit changed afterwards.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const repo = repository(root, 'source'); ...; const seed = readFileSync(join(repo, '.git/index'));
/// ```
fn source_with_a_hidden_edit(root: &std::path::Path) -> (PathBuf, Vec<u8>) {
    let repo: PathBuf = repository(root, "source");
    std::fs::write(repo.join("a.txt"), COMMITTED).expect("the tracked file");
    git(repo.as_path(), &["add", "--", "a.txt"]);
    git(repo.as_path(), &["commit", "--quiet", "--message=first"]);
    assert!(
        hide_an_edit(repo.as_path(), "a.txt", COMMITTED, EDITED),
        "the fixture hides its edit from Git's stat check"
    );
    let seed: Vec<u8> =
        std::fs::read(repo.join(".git/index")).expect("the index the snapshot carries");
    return (repo, seed);
}

/// The source the index step is told about:
/// what `HEAD` names and the hash length of the repository.
fn source_of(
    root: &std::path::Path,
    repo: &std::path::Path,
) -> SnapshotSource {
    let head: String = String::from_utf8_lossy(&git(repo, &["rev-parse", "HEAD"]).stdout)
        .trim()
        .to_string();
    let elsewhere: PathBuf = root.join("elsewhere");
    return SnapshotSource {
        root: elsewhere.clone(),
        git_dir: elsewhere.join(".git"),
        common_dir: elsewhere.join(".git"),
        clean: CleanSource {
            head_commit: head,
            head_tree: Vec::new(),
            tracked: 1,
            index_seconds: 0,
            hash_length: 20,
            attribute_blobs: Vec::new(),
            index_bytes: Vec::new(),
        },
        nested: Vec::new(),
        config: read_config_snapshot(&git_context(), repo).expect("configuration"),
        trash_ignored: false,
        left_out_candidates: None,
        dirty: None,
    };
}

/// What:
///  The installed index keeps every stat field the source's own index recorded,
/// so it never records the edited file's own fields and Git takes the edit for the entry's content.
/// Why:
///   The fields of a file an edit changed would vouch for bytes the entry does not name;
/// keeping the recorded fields is what makes the restore settle the file by content.
/// The difference between the recorded fields and the file's own is the nanosecond part of the modification time,
/// which the fixture states on both sides:
/// every other field is equal by what makes the edit hidden from Git's own check,
/// and a change time is this file system's to keep (it advances once per tick,
/// `doc/troubleshooting/openzfs-file-times-advance-in-one-millisecond-steps.md`).
///
/// In TS you'd write (pseudocode):
/// ```ts
/// expect(installedEntry('a.txt').stored).toEqual(sourceEntry('a.txt').stored);
/// expect(matchesStored(fieldsOf(statOf(stage, 'a.txt')), installedEntry('a.txt').stored)).toBe(false);
/// ```
#[test]
fn the_index_a_source_with_changes_installs_keeps_the_fields_that_prove_an_edit() {
    let root: PathBuf = fixture("index-step-unseen-edit");
    let (repo, seed) = source_with_a_hidden_edit(root.as_path());
    let source: SnapshotSource = source_of(root.as_path(), repo.as_path());
    let admin: PathBuf = root.join("admin");
    std::fs::create_dir(admin.as_path()).expect("administrative directory");
    let held: File = open_root(admin.as_path()).expect("the administrative directory opens");
    let state: CopyState = install_index(
        &source,
        repo.as_path(),
        &held,
        Some(seed.as_slice()),
        &content_environment(),
        &std::collections::HashSet::new(),
    )
    .expect("the index installs");
    assert_eq!(
        state,
        CopyState::Agrees,
        "a source with changes installs its own index as it is"
    );
    let installed: Vec<u8> = std::fs::read(admin.join("index")).expect("the installed index");
    let entries: Vec<StatEntry> = stored_stats(installed.as_slice(), source.clean.hash_length)
        .expect("the entries are plain");
    let entry: &StatEntry = entries
        .iter()
        .find(|found: &&StatEntry| {
            return found.path == b"a.txt";
        })
        .expect("the entry of the edited file");
    let file: std::fs::Metadata = std::fs::metadata(repo.join("a.txt")).expect("the file's stat");
    assert_eq!(std::fs::read(repo.join("a.txt")).expect("the edit"), EDITED);
    let carried: Vec<StatEntry> = stored_stats(seed.as_slice(), source.clean.hash_length)
        .expect("the source's entries are plain");
    let carried_entry: &StatEntry = carried
        .iter()
        .find(|found: &&StatEntry| {
            return found.path == b"a.txt";
        })
        .expect("the source's entry of the edited file");
    assert_eq!(
        entry.stored, carried_entry.stored,
        "the installed index keeps every stat field the source's own index recorded, so no field was taken from the file"
    );
    assert_eq!(
        (file.size(), file.mtime()),
        (
            EDITED.len() as u64,
            crate::extra_working_folders_for_one_project::making_a_worktree_quickly::worktree_ladder_test_support::HIDDEN_EDIT_SECONDS as i64
        ),
        "the edit keeps the length and the second of the modification time the index recorded"
    );
    assert_eq!(
        (file.mtime_nsec() as u32, entry.stored.mtime_nanos),
        (
            crate::extra_working_folders_for_one_project::making_a_worktree_quickly::worktree_ladder_test_support::HIDDEN_EDIT_EDITED_NANOS,
            crate::extra_working_folders_for_one_project::making_a_worktree_quickly::worktree_ladder_test_support::HIDDEN_EDIT_RECORDED_NANOS
        ),
        "the fixture states both sides of the difference the check below rests on"
    );
    assert!(
        !matches_stored(&fields_of(&file), &entry.stored),
        "the installed index records the edited file's own stat fields (modification time {}:{}, recorded {}:{}), so Git takes the edit for the entry's content",
        file.mtime(),
        file.mtime_nsec(),
        entry.stored.mtime_seconds,
        entry.stored.mtime_nanos
    );
    remove(root.as_path());
}

/// What:
///  The bytes the fixture commits,
/// and the bytes Git's checkout writes for them under `*.txt text eol=crlf`.
/// Why:
///   The two differ by the carriage return,
/// which is what makes the stat data of the source's file a lie about the checkout's file.
const LF_BYTES: &[u8] = b"line one\nline two\n";
const CRLF_BYTES: &[u8] = b"line one\r\nline two\r\n";

/// What:
///  A stage that is a copy of the source's tracked files,
/// with their times,
/// which is what the snapshot makes before the index step.
/// Why:
///   The walk proves the stage against the source's index by content where the stat data cannot vouch,
/// so the copy must hold the source's bytes and the source's times for that proof to hold.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const stage = copyOfTheSourceFiles(source.root);
/// ```
fn converting_source_and_stage(
    root: &std::path::Path,
    source: &SnapshotSource,
) -> PathBuf {
    let stage: PathBuf = root.join("stage");
    std::fs::create_dir(stage.as_path()).expect("the stage");
    let entries: Vec<StatEntry> = stored_stats(
        source.clean.index_bytes.as_slice(),
        source.clean.hash_length,
    )
    .expect("the entries");
    for entry in entries.iter() {
        let from: PathBuf = source
            .root
            .join(std::ffi::OsStr::from_bytes(entry.path.as_slice()));
        let to: PathBuf = stage.join(std::ffi::OsStr::from_bytes(entry.path.as_slice()));
        if let Some(parent) = to.parent() {
            std::fs::create_dir_all(parent).expect("the stage's folders");
        }
        std::fs::copy(from.as_path(), to.as_path()).expect("the copy");
        let modified = std::fs::metadata(from.as_path())
            .expect("the source's fields")
            .modified()
            .expect("a time");
        std::fs::File::options()
            .write(true)
            .open(to.as_path())
            .expect("the copy")
            .set_modified(modified)
            .expect("the source's time");
    }
    return stage;
}

/// What:
///  The index the snapshot rung installs records no stat data for a path the conversion fence leaves to Git,
///  and the stat data of a path it may carry,
///  so no status between the install and Git's own write can take the source's bytes for the entry's content.
/// Why:
///   A snapshot keeps the source's inode and times,
/// so the source's stat fields describe the copy exactly and would match it;
///  installed before the fence answered,
/// they record `notes.txt` clean while it holds the blob and Git's checkout writes the converted form,
///  which is the window this rung now closes (issue 6323,
/// and the rung 1 section of `doc/planning/cli-git-clone-rung-conversion-fence.md`).
/// The plant that makes `install_index` ignore the fence's paths is the last round's order;
/// it makes the first assertion fail and names the sizes.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// installIndex({ source, stage, admin, written: new Set(['notes.txt']) });
/// expect(stored('notes.txt').size).toBe(0);
/// expect(stored('plain.dat').size).not.toBe(0);
/// expect(sizeOnDisk(stage, 'notes.txt')).not.toBe(gitsSize('notes.txt'));
/// ```
#[test]
fn the_index_the_snapshot_installs_vouches_for_no_path_the_fence_leaves_to_git() {
    let root: PathBuf = fixture("index-step-written-path");
    let repo: PathBuf = repository(root.as_path(), "source");
    crate::extra_working_folders_for_one_project::making_a_worktree_quickly::worktree_ladder_test_support::tracked(
        repo.as_path(),
        ".gitattributes",
        b"*.txt text eol=crlf\n",
    );
    crate::extra_working_folders_for_one_project::making_a_worktree_quickly::worktree_ladder_test_support::tracked(repo.as_path(), "notes.txt", LF_BYTES);
    crate::extra_working_folders_for_one_project::making_a_worktree_quickly::worktree_ladder_test_support::tracked(repo.as_path(), "plain.dat", LF_BYTES);
    crate::extra_working_folders_for_one_project::making_a_worktree_quickly::worktree_ladder_test_support::commit_all(repo.as_path(), "fixture");
    let source: SnapshotSource = crate::extra_working_folders_for_one_project::filling_one_worktree_from_the_whole_source_and_reading_the_worktrees_already_there::worktree_snapshot_source::common_source(
        &git_context(),
        &crate::extra_working_folders_for_one_project::making_a_worktree_quickly::worktree_ladder_test_support::main_identity(repo.as_path()),
    )
    .expect("a source");
    let stage: PathBuf = converting_source_and_stage(root.as_path(), &source);
    let fence: crate::extra_working_folders_for_one_project::making_a_worktree_quickly::worktree_clone_conversion_fence::Fence =
        crate::extra_working_folders_for_one_project::making_a_worktree_quickly::worktree_clone_conversion_fence::fence_the_clone(&source, &git_context())
            .expect("a fence");
    assert_eq!(
        fence.git_writes,
        vec![b"notes.txt".to_vec()],
        "the carriage-return rule leaves one path to Git"
    );
    let written: std::collections::HashSet<Vec<u8>> = fence.git_writes.iter().cloned().collect();
    let admin: PathBuf = root.join("admin");
    std::fs::create_dir(admin.as_path()).expect("administrative directory");
    let held: File = open_root(admin.as_path()).expect("the administrative directory opens");
    let state: CopyState = install_index(
        &source,
        stage.as_path(),
        &held,
        None,
        &content_environment(),
        &written,
    )
    .expect("the index installs");
    assert_eq!(
        state,
        CopyState::Agrees,
        "the stage is the source's, so the walk proves it"
    );
    let installed: Vec<u8> = std::fs::read(admin.join("index")).expect("the installed index");
    let entries: Vec<StatEntry> = stored_stats(installed.as_slice(), source.clean.hash_length)
        .expect("the entries are plain");
    let stored_of = |path: &str| -> u32 {
        return entries
            .iter()
            .find(|found: &&StatEntry| {
                return found.path == path.as_bytes();
            })
            .expect("a tracked path")
            .stored
            .size;
    };
    let on_disk: u64 = std::fs::metadata(stage.join("notes.txt"))
        .expect("the copy")
        .len();
    assert_eq!(
        stored_of("notes.txt"),
        0,
        "the path the fence leaves to Git records {} bytes, so a status would skip it while the file holds {on_disk} and Git's checkout writes {} bytes",
        stored_of("notes.txt"),
        CRLF_BYTES.len()
    );
    assert_ne!(
        stored_of("plain.dat"),
        0,
        "the carried path keeps the stat data the walk proved"
    );
    assert_eq!(
        on_disk,
        LF_BYTES.len() as u64,
        "the bytes on disk at this moment are the source's, not Git's checkout's"
    );
    remove(root.as_path());
}
