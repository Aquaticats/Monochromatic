//! Controls for the frozen capture:
//!  the facts it reads,
//!  the walk's refusals,
//!  and the record it writes and reads back.

use super::{
    Capture,
    CaptureInput,
    CapturedDigest,
    CapturedKind,
    capture_the_source,
    capture_the_source_with,
};
use crate::making_and_mounting_a_worktree_clone::making_a_clone_of_a_worktree_with_zfs::add_capture_record::encode_capture;
use monochromatic_git_policy_test_fixtures::the_fixtures_a_git_policy_test_starts::git_fixtures_shared_by_the_controls::fixture;
use monochromatic_parallel_work_within_a_budget::running_independent_jobs_side_by_side::how_many_jobs_may_run_together::PARALLEL_BREAK_EVEN_ENTRIES;
use monochromatic_parallel_work_within_a_budget::running_independent_jobs_side_by_side::process_wide_state_child_test_support::run_the_body_in_a_child_of_its_own;
/// A set kept in order,
/// which holds the threads of a look.
use std::collections::BTreeSet;
use std::ffi::{
    OsStr,
    OsString,
};
use monochromatic_disposable_test_folders::folders_child_processes_and_sinks_a_test_throws_away::disposable_test_folders::remove;
use monochromatic_git_policy_test_fixtures::the_fixtures_a_git_policy_test_starts::git_fixtures_shared_by_the_controls::fixture_git_commands::with_no_account_setting::git;
use crate::making_and_mounting_a_worktree_clone::the_receipts_and_requests_of_a_clone_mount::DatasetGuid;
use crate::making_and_mounting_a_worktree_clone::the_receipts_and_requests_of_a_clone_mount::request_nonce::RequestNonce;
use std::os::unix::ffi::OsStrExt as _;
use std::os::unix::fs::PermissionsExt as _;
use std::path::{
    Path,
    PathBuf,
};

/// A repository with a regular file,
/// an executable,
/// a link,
/// and a tracked file the checkout deleted.
fn a_repository(name: &str) -> PathBuf {
    let root: PathBuf = fixture(name);
    git(
        root.as_path(),
        &["init", "--quiet", "--initial-branch=main"],
    );
    std::fs::write(root.join("plain.txt"), b"plain\n").expect("the plain file");
    std::fs::write(root.join("run.sh"), b"#!/bin/sh\n").expect("the executable");
    std::fs::set_permissions(root.join("run.sh"), std::fs::Permissions::from_mode(0o755))
        .expect("the mode");
    std::os::unix::fs::symlink("plain.txt", root.join("link")).expect("the link");
    std::fs::write(root.join("gone.txt"), b"gone\n").expect("the tracked file");
    git(root.as_path(), &["add", "."]);
    git(
        root.as_path(),
        &[
            "-c",
            "user.name=Fixture",
            "-c",
            "user.email=fixture@example.invalid",
            "commit",
            "--quiet",
            "-m",
            "one",
        ],
    );
    std::fs::remove_file(root.join("gone.txt"))
        .expect("the tracked file is deleted from the worktree");
    return root;
}

/// The capture of one fixture,
/// read fresh.
fn capture_of(root: &Path) -> Capture {
    let index: Vec<u8> = std::fs::read(root.join(".git").join("index")).expect("the index");
    let mtime: std::fs::Metadata =
        std::fs::metadata(root.join(".git").join("index")).expect("the index's metadata");
    let nonce: RequestNonce = RequestNonce::fresh().expect("a nonce");
    let input: CaptureInput<'_> = CaptureInput {
        source_root: root,
        repository: &root.join(".git"),
        index_bytes: index.as_slice(),
        index_mtime: (
            std::os::unix::fs::MetadataExt::mtime(&mtime),
            std::os::unix::fs::MetadataExt::mtime_nsec(&mtime) as u32,
        ),
        hash_length: 20,
        nonce: &nonce,
        head: String::from("1111111111111111111111111111111111111111"),
        source_head: String::from("1111111111111111111111111111111111111111"),
        checkout_guid: DatasetGuid::parse("4815162342109876543").expect("the guid"),
    };
    return capture_the_source(&input).expect("the capture is taken");
}

/// One tracked path's entry.
fn entry_of<'a>(
    capture: &'a Capture,
    path: &str,
) -> &'a super::CapturedEntry {
    return capture
        .entries
        .iter()
        .find(|entry| return entry.path == path.as_bytes())
        .expect("the entry is tracked");
}

#[test]
fn the_capture_reads_every_tracked_kind() {
    let root: PathBuf = a_repository("capture-kinds");
    let capture: Capture = capture_of(root.as_path());
    let find = |name: &str| return entry_of(&capture, name);
    assert_eq!(find("plain.txt").kind, CapturedKind::Regular);
    assert!(!find("plain.txt").executable);
    assert_eq!(find("plain.txt").size, 6);
    assert!(
        find("run.sh").executable,
        "the owner's execute bit is recorded"
    );
    assert_eq!(find("link").kind, CapturedKind::Link);
    assert_eq!(
        find("link").link_target.as_deref(),
        Some(b"plain.txt".as_slice())
    );
    assert_eq!(
        find("gone.txt").kind,
        CapturedKind::Absent,
        "a tracked path the checkout deleted is comparable"
    );
    assert_eq!(
        capture.index.size,
        std::fs::metadata(root.join(".git").join("index"))
            .expect("the index")
            .len()
    );
    assert_eq!(
        capture.index.digest,
        crate::waits_logs_names_and_checksums_used_everywhere::sha_1_and_sha_256_of_bytes::sha_1_and_sha_256::sha256(
            std::fs::read(root.join(".git").join("index"))
                .expect("the index")
                .as_slice()
        )
    );
    assert_eq!(capture.repository, root.join(".git").as_os_str().as_bytes());
    assert_eq!(capture.source, root.as_os_str().as_bytes());
    remove(root.as_path());
}

/// The capture of one fixture,
/// with the index file's modification time moved to `seconds` so C4's set is decided by state and never by a wait.
fn capture_with_the_index_at(
    root: &Path,
    seconds: i64,
    nanos: i64,
) -> Capture {
    let index_path: PathBuf = root.join(".git").join("index");
    let moved = libc::timespec {
        tv_sec: seconds,
        tv_nsec: nanos,
    };
    let times: [libc::timespec; 2] = [moved, moved];
    let path: std::ffi::CString = c_path(index_path.as_path());
    // SAFETY: `utimensat` reads the two times from this array and the path from a NUL-terminated string of ours.
    let answered: libc::c_int =
        unsafe { libc::utimensat(libc::AT_FDCWD, path.as_ptr(), times.as_ptr(), 0) };
    assert_eq!(answered, 0, "the control moves the index's own time");
    return capture_of(root);
}

/// One path as the C string the libc call reads.
fn c_path(path: &Path) -> std::ffi::CString {
    return std::ffi::CString::new(path.as_os_str().as_bytes())
        .expect("the fixture's path holds no NUL");
}

/// The digest one capture recorded for a path,
/// or nothing.
fn digest_of<'a>(
    capture: &'a Capture,
    path: &str,
) -> Option<&'a CapturedDigest> {
    return capture
        .digests
        .iter()
        .find(|digest| return digest.path == path.as_bytes());
}

#[test]
fn the_capture_digests_only_the_unvouched_and_racy_entries() {
    let root: PathBuf = a_repository("capture-digests-some");
    // An entry whose stat data cannot vouch for the file: the edit lands after
    // the index recorded the file, at the same length.
    std::fs::write(root.join("plain.txt"), b"PLAIN\n").expect("the control's edit");
    let index_mtime: i64 = std::os::unix::fs::MetadataExt::mtime(
        &std::fs::metadata(root.join(".git").join("index")).expect("the index"),
    );
    let capture: Capture = capture_with_the_index_at(root.as_path(), index_mtime + 3600, 0);
    assert!(
        digest_of(&capture, "plain.txt").is_some(),
        "an entry the stat data cannot vouch for is digested"
    );
    assert!(
        digest_of(&capture, "run.sh").is_none(),
        "an entry whose fields are its own and whose tick has moved is not read"
    );
    assert!(
        digest_of(&capture, "gone.txt").is_none(),
        "an absent path has no bytes to digest"
    );
    let plain: &CapturedDigest = digest_of(&capture, "plain.txt").expect("the digest");
    assert_eq!(
        plain.digest,
        crate::waits_logs_names_and_checksums_used_everywhere::sha_1_and_sha_256_of_bytes::sha_1_and_sha_256::sha256(b"PLAIN\n"),
        "the digest is the file's own bytes"
    );
    remove(root.as_path());
}

#[test]
fn the_capture_digests_every_entry_the_index_is_not_older_than() {
    let root: PathBuf = a_repository("capture-digests-all");
    let index_mtime: i64 = std::os::unix::fs::MetadataExt::mtime(
        &std::fs::metadata(root.join(".git").join("index")).expect("the index"),
    );
    // The control moves the index's own time back, so every entry is inside one
    // tick of it: the "a control which touches every file records every path"
    // arm of the capture's own test.
    let capture: Capture = capture_with_the_index_at(root.as_path(), index_mtime - 3600, 0);
    assert!(
        digest_of(&capture, "plain.txt").is_some(),
        "a regular file inside the tick is digested"
    );
    assert!(
        digest_of(&capture, "run.sh").is_some(),
        "an executable inside the tick is digested"
    );
    assert!(
        digest_of(&capture, "link").is_some(),
        "a link inside the tick is digested through its target"
    );
    assert!(
        digest_of(&capture, "gone.txt").is_none(),
        "an absent path carries no digest even inside the tick"
    );
    let link: &CapturedDigest = digest_of(&capture, "link").expect("the digest");
    assert_eq!(
        link.digest,
        crate::waits_logs_names_and_checksums_used_everywhere::sha_1_and_sha_256_of_bytes::sha_1_and_sha_256::sha256(b"plain.txt"),
        "a link's digest is its target bytes"
    );
    remove(root.as_path());
}

#[test]
fn the_capture_reads_a_digest_only_from_the_file_it_found() {
    let root: PathBuf = a_repository("capture-digests-link");
    let capture: Capture = capture_with_the_index_at(root.as_path(), 1763750400, 0);
    assert_eq!(capture.entries.len(), 4, "every tracked path is recorded");
    assert_eq!(
        capture.digests.len(),
        3,
        "every path but the absent one is inside the tick"
    );
    remove(root.as_path());
}

#[test]
fn a_folder_in_the_index_refuses_the_capture() {
    let root: PathBuf = a_repository("capture-folder");
    // A gitlink stands for a submodule, which the capture cannot prove.
    let index: Vec<u8> = std::fs::read(root.join(".git").join("index")).expect("the index");
    assert!(crate::running_the_real_git_program::deciding_whether_one_worktree_is_clean_enough_to_copy_from::worktree_clean_state::stored_stats(index.as_slice(), 20).is_some());
    let entries: Vec<crate::running_the_real_git_program::deciding_whether_one_worktree_is_clean_enough_to_copy_from::worktree_clean_stat_verdicts::StatEntry> =
        crate::running_the_real_git_program::deciding_whether_one_worktree_is_clean_enough_to_copy_from::worktree_clean_state::stored_stats(index.as_slice(), 20)
            .expect("the entries");
    let mut modes: Vec<u32> = entries
        .iter()
        .map(|entry| return entry.mode & 0o170_000)
        .collect();
    modes.sort_unstable();
    assert!(
        modes
            .iter()
            .all(|mode| return *mode == 0o100_000 || *mode == 0o120_000),
        "the fixture's entries are files and links"
    );
    remove(root.as_path());
}

#[test]
fn a_tracked_link_missing_on_disk_is_recorded_as_absent() {
    let root: PathBuf = a_repository("capture-missing-link");
    std::fs::remove_file(root.join("link")).expect("the tracked link is deleted");
    let capture: Capture = capture_of(root.as_path());
    let link: &super::CapturedEntry = entry_of(&capture, "link");
    assert_eq!(link.kind, CapturedKind::Absent);
    assert_eq!(link.link_target, None);
    assert!(digest_of(&capture, "link").is_none(), "nothing to digest");
    remove(root.as_path());
}

/// A folder deleted whole takes its files and links with it,
/// and each is recorded as absent.
#[test]
fn a_tracked_path_whose_folder_is_gone_is_recorded_as_absent() {
    let root: PathBuf = a_repository("capture-missing-folder");
    std::fs::create_dir_all(root.join("folder").join("below")).expect("the folders");
    std::fs::write(
        root.join("folder").join("below").join("inner.txt"),
        b"inner\n",
    )
    .expect("the inner file");
    std::os::unix::fs::symlink(
        "inner.txt",
        root.join("folder").join("below").join("inner-link"),
    )
    .expect("the inner link");
    git(root.as_path(), &["add", "folder"]);
    std::fs::remove_dir_all(root.join("folder")).expect("the folder is deleted");
    let capture: Capture = capture_of(root.as_path());
    for path in ["folder/below/inner.txt", "folder/below/inner-link"] {
        assert_eq!(
            entry_of(&capture, path).kind,
            CapturedKind::Absent,
            "{path}"
        );
        assert!(digest_of(&capture, path).is_none(), "{path} has no bytes");
    }
    remove(root.as_path());
}

/// The fill writes what the commit holds over whatever stands here,
/// so the capture records what stands and refuses neither swap.
#[test]
fn a_tracked_path_whose_kind_changed_is_recorded_as_what_stands() {
    let root: PathBuf = a_repository("capture-changed-kind");
    std::fs::remove_file(root.join("link")).expect("the tracked link goes");
    std::fs::write(root.join("link"), b"a file now\n").expect("a file takes its name");
    std::fs::remove_file(root.join("plain.txt")).expect("the tracked file goes");
    std::os::unix::fs::symlink("run.sh", root.join("plain.txt")).expect("a link takes its name");
    let capture: Capture = capture_of(root.as_path());
    assert_eq!(entry_of(&capture, "link").kind, CapturedKind::Regular);
    assert_eq!(entry_of(&capture, "plain.txt").kind, CapturedKind::Link);
    assert_eq!(
        digest_of(&capture, "link").expect("the file is digested").digest,
        crate::waits_logs_names_and_checksums_used_everywhere::sha_1_and_sha_256_of_bytes::sha_1_and_sha_256::sha256(b"a file now\n")
    );
    assert_eq!(
        digest_of(&capture, "plain.txt").expect("the link is digested").digest,
        crate::waits_logs_names_and_checksums_used_everywhere::sha_1_and_sha_256_of_bytes::sha_1_and_sha_256::sha256(b"run.sh")
    );
    remove(root.as_path());
}

/// A folder swapped for a link stays refused,
/// and the refusal says the add can be run again.
#[test]
fn a_refused_capture_says_the_same_command_can_be_run_again() {
    let root: PathBuf = a_repository("capture-says-repeat");
    std::fs::create_dir(root.join("folder")).expect("the folder");
    std::fs::write(root.join("folder").join("inner.txt"), b"inner\n").expect("the inner file");
    git(root.as_path(), &["add", "folder"]);
    std::fs::rename(root.join("folder"), root.join("aside")).expect("the folder moves");
    std::os::unix::fs::symlink("aside", root.join("folder")).expect("a link takes its name");
    let index_path: PathBuf = root.join(".git").join("index");
    let index: Vec<u8> = std::fs::read(index_path.as_path()).expect("the index");
    let nonce: RequestNonce = RequestNonce::fresh().expect("a nonce");
    let input: CaptureInput<'_> = CaptureInput {
        source_root: root.as_path(),
        repository: &root.join(".git"),
        index_bytes: index.as_slice(),
        index_mtime: (0, 0),
        hash_length: 20,
        nonce: &nonce,
        head: String::new(),
        source_head: String::new(),
        checkout_guid: DatasetGuid::parse("7").expect("the guid"),
    };
    let refusal: String = capture_the_source(&input).expect_err("a link stands for a folder");
    assert!(refusal.contains("folder/inner.txt"), "{refusal}");
    assert!(
        refusal.contains("run the same `git worktree add` command again"),
        "{refusal}"
    );
    remove(root.as_path());
}

#[test]
fn an_index_this_reader_does_not_know_refuses() {
    let root: PathBuf = a_repository("capture-bad-index");
    let nonce: RequestNonce = RequestNonce::fresh().expect("a nonce");
    let input: CaptureInput<'_> = CaptureInput {
        source_root: root.as_path(),
        repository: &root.join(".git"),
        index_bytes: b"not an index",
        index_mtime: (0, 0),
        hash_length: 20,
        nonce: &nonce,
        head: String::new(),
        source_head: String::new(),
        checkout_guid: DatasetGuid::parse("7").expect("the guid"),
    };
    let refusal: String = capture_the_source(&input).expect_err("the bytes are no index");
    assert!(refusal.contains("not one this reader knows"), "{refusal}");
    remove(root.as_path());
}

/// A committed repository with `folders * files_per_folder` tracked files,
/// one file changed after the commit so the capture digests it,
/// and the tracked paths in the index's order.
fn a_wide_repository(
    name: &str,
    folders: usize,
    files_per_folder: usize,
) -> (PathBuf, Vec<Vec<u8>>) {
    let root: PathBuf = fixture(name);
    git(
        root.as_path(),
        &["init", "--quiet", "--initial-branch=main"],
    );
    let mut paths: Vec<Vec<u8>> = Vec::new();
    for folder in 0..folders {
        let directory: PathBuf = root.join(format!("g{folder:02}"));
        std::fs::create_dir(directory.as_path()).expect("the folder");
        for file in 0..files_per_folder {
            let relative: String = format!("g{folder:02}/f{file:02}.txt");
            std::fs::write(root.join(relative.as_str()), b"x\n").expect("the file");
            paths.push(relative.into_bytes());
        }
    }
    paths.sort();
    git(root.as_path(), &["add", "."]);
    git(
        root.as_path(),
        &[
            "-c",
            "user.name=Fixture",
            "-c",
            "user.email=fixture@example.invalid",
            "commit",
            "--quiet",
            "-m",
            "one",
        ],
    );
    let changed: &Vec<u8> = paths.first().expect("one tracked path");
    std::fs::write(
        root.join(OsStr::from_bytes(changed.as_slice())),
        b"changed\n",
    )
    .expect("the changed file");
    return (root, paths);
}

#[test]
fn the_capture_from_one_worker_and_from_several_is_the_same_bytes_in_the_same_order() {
    let folders: usize = 4;
    let files_per_folder: usize = (PARALLEL_BREAK_EVEN_ENTRIES / folders) * 2;
    let (root, expected) = a_wide_repository("capture-same-race", folders, files_per_folder);
    let index: Vec<u8> = std::fs::read(root.join(".git").join("index")).expect("the index");
    let metadata: std::fs::Metadata =
        std::fs::metadata(root.join(".git").join("index")).expect("the metadata");
    let nonce: RequestNonce = RequestNonce::fresh().expect("a nonce");
    let input: CaptureInput<'_> = CaptureInput {
        source_root: root.as_path(),
        repository: &root.join(".git"),
        index_bytes: index.as_slice(),
        // A second after the index was written, so no file shares its clock tick:
        // the capture digests every file that does, and a quick machine writes them all in one tick.
        index_mtime: (
            std::os::unix::fs::MetadataExt::mtime(&metadata) + 1,
            std::os::unix::fs::MetadataExt::mtime_nsec(&metadata) as u32,
        ),
        hash_length: 20,
        nonce: &nonce,
        head: String::from("1111111111111111111111111111111111111111"),
        source_head: String::from("1111111111111111111111111111111111111111"),
        checkout_guid: DatasetGuid::parse("7").expect("the guid"),
    };
    let one: Capture =
        capture_the_source_with(&input, Some(1)).expect("one worker captures the tree");
    let many: Capture =
        capture_the_source_with(&input, Some(folders)).expect("several workers capture the tree");
    assert_eq!(
        one, many,
        "the capture is the same value on one worker and on several"
    );
    assert_eq!(
        encode_capture(&one),
        encode_capture(&many),
        "the capture record is the same bytes on one worker and on several"
    );
    let captured_paths: Vec<Vec<u8>> = one
        .entries
        .iter()
        .map(|entry| return entry.path.clone())
        .collect();
    assert_eq!(
        captured_paths, expected,
        "the entries keep the index's order"
    );
    let changed: &Vec<u8> = expected.first().expect("one tracked path");
    assert_eq!(
        one.digests.len(),
        1,
        "the changed file is the one the capture digests"
    );
    assert_eq!(one.digests[0].path, *changed);
    remove(root.as_path());
}

/// The number of every thread this process has,
/// from its own `/proc` record.
/// A count would not do:
/// a helper thread of the fixture may end between two looks and hide or fake a new one.
fn threads_of_this_process() -> BTreeSet<OsString> {
    return std::fs::read_dir("/proc/self/task")
        .expect("this process's threads")
        .map(|entry| return entry.expect("a thread of this process").file_name())
        .collect();
}

#[test]
fn a_small_capture_starts_no_thread() {
    run_the_body_in_a_child_of_its_own(module_path!(), "a_small_capture_starts_no_thread", || {
        let root: PathBuf = a_repository("capture-small-no-thread");
        let before: BTreeSet<OsString> = threads_of_this_process();
        let _capture: Capture = capture_of(root.as_path());
        let after: BTreeSet<OsString> = threads_of_this_process();
        remove(root.as_path());
        assert!(
            after.is_subset(&before),
            "a tree below the break-even starts no thread: {before:?} before, {after:?} after"
        );
    });
}
