//! Controls for the fill's conversion write:
//! a path a `.gitattributes` rule reaches holds Git's own checkout bytes,
//! which is not what the snapshot carried,
//! and a path no rule reaches is not rewritten at all.
//! Why:
//!  Git calls the snapshot's file clean,
//!  because the index's stat data still matches it,
//!  so only the bytes tell the two answers apart:
//!  the control asserts the unconverted bytes before the write,
//!  and the converted bytes after it.
//!  The stage a control restores is the fixture tree itself and not a copy,
//!  for the reason the frozen proof's control states:
//!  a copy cannot carry the source's change time,
//!  so it answers for the wrong reason,
//!  which T1 of the design's own controls records:
//!  `doc/planning/cli-git-zfs-dirty-main-restore-on-rung-1-design.md`.
//!  A Git run is needed and no ZFS is,
//!  so this control needs a repository on any filesystem.

use super::*;
use monochromatic_git_policy_test_fixtures::the_fixtures_a_git_policy_test_starts::git_fixtures_shared_by_the_controls::REAL_GIT;
use monochromatic_git_policy_test_fixtures::the_fixtures_a_git_policy_test_starts::git_fixtures_shared_by_the_controls::fixture;
use monochromatic_git_policy_test_fixtures::the_fixtures_a_git_policy_test_starts::git_fixtures_shared_by_the_controls::fixture_git_commands::query_bounds::FIXTURE_GIT_BOUND;
use crate::the_real_git_and_the_stand_ins_a_control_starts::git_fixtures_shared_by_the_controls::git_context;
use monochromatic_git_policy_test_fixtures::the_fixtures_a_git_policy_test_starts::git_fixtures_shared_by_the_controls::git_text;
use monochromatic_git_policy_test_fixtures::the_fixtures_a_git_policy_test_starts::git_fixtures_shared_by_the_controls::fixture_repository_makers::repository;
use crate::extra_working_folders_for_one_project::filling_one_worktree_from_the_whole_source_and_reading_the_worktrees_already_there::worktree_snapshot_source::common_source;
use crate::extra_working_folders_for_one_project::making_a_worktree_quickly::worktree_clone_conversion_fence::Fence;
use crate::extra_working_folders_for_one_project::making_a_worktree_quickly::worktree_clone_conversion_fence::fence_the_clone;
use crate::extra_working_folders_for_one_project::making_a_worktree_quickly::worktree_ladder_test_support::{
    commit_all,
    main_identity,
    tracked,
};
use crate::running_the_real_git_program::deciding_whether_one_worktree_is_clean_enough_to_copy_from::worktree_clean_state::stored_stats;
use monochromatic_disposable_test_folders::folders_child_processes_and_sinks_a_test_throws_away::disposable_test_folders::remove;
use monochromatic_starting_and_watching_programs::starting_programs_catching_signals_and_keeping_their_output::captured_child_run_to_its_end::output_of_within_bound;
use std::os::unix::fs::MetadataExt;
use std::path::{
    Path,
    PathBuf,
};

/// The path the carriage-return rule converts,
/// the same rule's other path whose name holds a space and a quote,
/// and a path no rule reaches.
/// Why:
///  The converted path is the write's subject,
///  the awkward name proves the paths travel NUL-terminated,
///  rather than one per line,
///  as `AGENTS.md`'s rules `SYB` and `STB` require,
///  and the plain path is the control that the write is targeted,
///  rather than wholesale.
const CONVERTED: &str = "notes.txt";
const AWKWARD: &str = "sp ace \"quoted\" name.txt";
const UNCONVERTED: &str = "plain.dat";

/// The bytes the fixture's files hold after `git add` and no checkout.
const CONVERTED_BLOB: &[u8] = b"line one\nline two\n";
const AWKWARD_BLOB: &[u8] = b"one\ntwo\n";
const UNCONVERTED_BLOB: &[u8] = b"line one\n";

/// `CONVERTED_BLOB` as the carriage-return rule writes it out.
const CONVERTED_CHECKOUT: &[u8] = b"line one\r\nline two\r\n";
/// `AWKWARD_BLOB` as the carriage-return rule writes it out.
const AWKWARD_CHECKOUT: &[u8] = b"one\r\ntwo\r\n";

/// What:
///  Real Git's status of the work tree read against the private index,
///  which is the file the fill publishes under the worktree's own name.
/// Why:
///  The worktree holds no index while the fill writes,
///  so the first status that matters compares against this file's records.
///  The wait is the crate's bounded one,
///  so a Git that never answers fails this control.
fn status_with_the_private_index(
    repo: &Path,
    admin: &Path,
) -> String {
    let mut command: std::process::Command = std::process::Command::new(REAL_GIT);
    command
        .arg("--git-dir")
        .arg(admin)
        .arg("--work-tree")
        .arg(repo)
        .args(["status", "--porcelain"])
        .env("GIT_INDEX_FILE", admin.join(PENDING_INDEX_NAME))
        .env("PATH", "/usr/bin:/bin")
        .env("GIT_CONFIG_NOSYSTEM", "1")
        .env("GIT_CONFIG_GLOBAL", monochromatic_git_policy_test_fixtures::the_fixtures_a_git_policy_test_starts::git_fixtures_shared_by_the_controls::FIXTURE_GLOBAL_CONFIG);
    let output: std::process::Output =
        output_of_within_bound(&mut command, FIXTURE_GIT_BOUND).expect("real Git starts");
    assert!(
        output.status.success(),
        "git status failed: {}",
        String::from_utf8_lossy(output.stderr.as_slice())
    );
    return String::from_utf8_lossy(output.stdout.as_slice())
        .trim()
        .to_string();
}

/// The size one path's entry records in the index at `index`.
fn recorded_size(
    index: &[u8],
    path: &str,
    hash_length: usize,
) -> u32 {
    let entries = stored_stats(index, hash_length).expect("the index's entries");
    let Some(entry) = entries
        .iter()
        .find(|entry| return entry.path == path.as_bytes())
    else {
        panic!("{path} is not in the index");
    };
    return entry.stored.size;
}

/// What:
///  A repository whose attributes file converts two paths,
///  holding the bytes `git add` left in the work tree,
///  which is what a snapshot of it carries.
/// Why:
///  `git add` never rewrites a working file,
///  so the work tree holds each blob and the index records it,
///  which is the state the fence exists for.
fn converting_source(root: &Path) -> PathBuf {
    let repo: PathBuf = repository(root, "source");
    tracked(repo.as_path(), ".gitattributes", b"*.txt text eol=crlf\n");
    tracked(repo.as_path(), CONVERTED, CONVERTED_BLOB);
    tracked(repo.as_path(), AWKWARD, AWKWARD_BLOB);
    tracked(repo.as_path(), UNCONVERTED, UNCONVERTED_BLOB);
    commit_all(repo.as_path(), "fixture");
    return repo;
}

/// The paths the carriage-return rule reaches hold Git's own checkout bytes,
/// after the fill's conversion write,
/// and the path no rule reaches is left alone.
#[test]
fn a_converted_path_holds_gits_bytes_after_the_conversion_write() {
    let root: PathBuf = fixture("fill-conversion-write");
    let repo: PathBuf = converting_source(root.as_path());
    let source = common_source(&git_context(), &main_identity(repo.as_path())).expect("a source");
    let fence: Fence = fence_the_clone(&source, &git_context()).expect("a fence");
    assert_eq!(
        fence.git_writes,
        vec![CONVERTED.as_bytes().to_vec(), AWKWARD.as_bytes().to_vec()],
        "the carriage-return rule leaves these two paths to Git, in index order"
    );
    // Before the write: the snapshot's bytes, which Git itself calls clean because the entry's stat data still matches
    // the file. This is the state the write exists for, and it is the arm a stat check cannot tell apart.
    assert_eq!(
        std::fs::read(repo.join(CONVERTED)).expect("the snapshot's bytes"),
        CONVERTED_BLOB
    );
    assert_eq!(
        std::fs::read(repo.join(AWKWARD)).expect("the snapshot's bytes"),
        AWKWARD_BLOB
    );
    assert_eq!(
        git_text(repo.as_path(), &["status", "--porcelain"]).as_str(),
        "",
        "Git calls a file holding the blob clean, so no status can say the write is owed"
    );
    let unconverted_before: u64 = std::fs::metadata(repo.join(UNCONVERTED))
        .expect("the plain path")
        .ino();
    // The old file stays open until the end: a file system gives the number of a file that is gone to the next one,
    //  and then a file written anew could not be told from the old one.
    let old_file: std::fs::File =
        std::fs::File::open(repo.join(CONVERTED)).expect("the converted path");
    let converted_before: u64 = old_file.metadata().expect("the converted path").ino();
    // The private index waits inside the destination's own Git directory, which is the file Git is pointed at while the
    // worktree holds none of that name.
    let admin: PathBuf = repo.join(".git");
    std::fs::write(
        admin.join(PENDING_INDEX_NAME),
        source.clean.index_bytes.as_slice(),
    )
    .expect("the private index");
    let read_fence: Fence = read_the_conversion_fence(&source, &git_context()).expect("the fence");
    let expected_writes: usize = read_fence.git_writes.len();
    let written: usize = write_the_conversion_paths(
        &source,
        &git_context(),
        (admin.as_path(), repo.as_path()),
        (source.clean.hash_length, NOTHING_IS_PROVEN_UNREAD),
        read_fence,
    )
    .expect("Git writes what the rule makes of each fenced path");
    // The private index holds Git's own record of what it wrote: `-u` recorded the converted file's length.
    let private: Vec<u8> =
        std::fs::read(admin.join(PENDING_INDEX_NAME)).expect("the private index");
    assert_eq!(
        written, expected_writes,
        "every path the fence left to Git is written"
    );
    assert_eq!(
        recorded_size(private.as_slice(), CONVERTED, source.clean.hash_length) as usize,
        CONVERTED_CHECKOUT.len(),
        "the entry records the bytes Git wrote, not the snapshot's"
    );
    // After the write: Git's own checkout bytes, and still clean, which is what the write made true.
    let converted_after: u64 = std::fs::metadata(repo.join(CONVERTED))
        .expect("the converted path")
        .ino();
    assert_ne!(
        converted_after, converted_before,
        "Git wrote the file: a checkout passes over a file its entry still matches"
    );
    drop(old_file);
    assert_eq!(
        std::fs::read(repo.join(CONVERTED)).expect("Git's bytes"),
        CONVERTED_CHECKOUT
    );
    assert_eq!(
        std::fs::read(repo.join(AWKWARD)).expect("Git's bytes"),
        AWKWARD_CHECKOUT
    );
    assert_eq!(
        status_with_the_private_index(repo.as_path(), admin.as_path()).as_str(),
        "",
        "the written work tree is the one Git's own checkout leaves, so the private index reports nothing"
    );
    assert_eq!(
        std::fs::metadata(repo.join(UNCONVERTED))
            .expect("the plain path")
            .ino(),
        unconverted_before,
        "a path no rule reaches is not rewritten, so its inode is the one it had"
    );
    assert_eq!(
        std::fs::read(repo.join(UNCONVERTED)).expect("the plain bytes"),
        UNCONVERTED_BLOB
    );
    assert_eq!(
        recorded_size(private.as_slice(), UNCONVERTED, source.clean.hash_length) as usize,
        UNCONVERTED_BLOB.len(),
        "the carried path keeps the record it had"
    );
    remove(root.as_path());
}

/// An index time before every file,
/// so no large file is taken on its stat data alone.
const NOTHING_IS_PROVEN_UNREAD: (i64, u32) = (0, 0);

/// A source whose paths need no conversion runs no write at all.
#[test]
fn a_source_no_conversion_rule_reaches_writes_nothing() {
    let root: PathBuf = fixture("fill-conversion-write-none");
    let repo: PathBuf = repository(root.as_path(), "source");
    tracked(repo.as_path(), UNCONVERTED, UNCONVERTED_BLOB);
    commit_all(repo.as_path(), "fixture");
    let source = common_source(&git_context(), &main_identity(repo.as_path())).expect("a source");
    // The private index waits inside the destination's own Git directory, which is the file Git is pointed at while the
    // worktree holds none of that name.
    let admin: PathBuf = repo.join(".git");
    std::fs::write(
        admin.join(PENDING_INDEX_NAME),
        source.clean.index_bytes.as_slice(),
    )
    .expect("the private index");
    let fence: Fence = read_the_conversion_fence(&source, &git_context()).expect("the fence");
    let written: usize = write_the_conversion_paths(
        &source,
        &git_context(),
        (admin.as_path(), repo.as_path()),
        (source.clean.hash_length, NOTHING_IS_PROVEN_UNREAD),
        fence,
    )
    .expect("nothing to write is no refusal");
    assert_eq!(written, 0, "the fence leaves no path to Git");
    let private: Vec<u8> =
        std::fs::read(admin.join(PENDING_INDEX_NAME)).expect("the private index");
    assert_eq!(
        private, source.clean.index_bytes,
        "no Git run touched the private index"
    );
    remove(root.as_path());
}
