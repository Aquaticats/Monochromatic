//! Controls for added-path worktree completion on disposable worktrees.

use super::*;
use crate::extra_working_folders_for_one_project::making_a_worktree_quickly::worktree_completion_file_inspection::InstallResult;
use crate::waits_logs_names_and_checksums_used_everywhere::the_identity_of_a_file_on_disk::file_identity::WorktreeFileIdentity;
use crate::extra_working_folders_for_one_project::making_a_worktree_quickly::worktree_completion_file_inspection::WorktreeFileState;
use crate::extra_working_folders_for_one_project::making_a_worktree_quickly::worktree_completion_file_inspection::inspect_worktree_file;
/// The inspection that accepts both the original and the proven winning commit's bytes.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { inspectWorktreeFileAgainstInputs } from './worktree_completion_file_inspection';
/// ```
use crate::extra_working_folders_for_one_project::making_a_worktree_quickly::worktree_completion_file_inspection::inspect_worktree_file_against_inputs;
use crate::extra_working_folders_for_one_project::making_a_worktree_quickly::worktree_completion_file_inspection::is_conflict_error;
/// The mode a correction carries,
///  which decides whether its copy is recorded at all.
use crate::reading_what_a_commit_would_save::reading_the_bytes_a_commit_would_save::object_names_and_modes::CandidateMode;
/// The reading that makes the completion records of a pass.
use crate::the_commit_command::preparing_a_commit_and_running_the_git_it_needs::commit_worktree_records::selected_worktree_records;
/// The correction a fix hands its install.
use crate::reading_what_a_commit_would_save::the_records_a_correction_install_hands_between_its_steps::direct_fix_install_records::InstallChange;
/// The object format a repository names its blobs under.
use crate::reading_what_git_saved_on_disk::finding_the_git_folders::repo_read_object_format::ObjectFormat;
/// The child that runs a control's body in a process of its own,
///  and the program that runs it.
use monochromatic_disposable_test_folders::folders_child_processes_and_sinks_a_test_throws_away::child_test_process::{
    ChildTest,
    ProgramRunningTheTest,
    passed,
};
/// The tracer a control counts syscalls with,
///  and the rule that a run without one fails rather than passes.
use monochromatic_git_policy_test_fixtures::the_fixtures_a_git_policy_test_starts::the_statements_of_the_run::{
    strace_available_or_acknowledged,
    strace_program,
};
use monochromatic_disposable_test_folders::folders_child_processes_and_sinks_a_test_throws_away::disposable_test_folders::remove;
use monochromatic_git_policy_test_fixtures::the_fixtures_a_git_policy_test_starts::git_fixtures_shared_by_the_controls::fixture_git_commands::with_no_account_setting::git;
use monochromatic_git_policy_test_fixtures::the_fixtures_a_git_policy_test_starts::git_fixtures_shared_by_the_controls::{
    fixture,
    git_text,
};
use monochromatic_git_policy_test_fixtures::the_fixtures_a_git_policy_test_starts::git_fixtures_shared_by_the_controls::{
    git_context,
};
use monochromatic_git_policy_test_fixtures::the_fixtures_a_git_policy_test_starts::git_fixtures_shared_by_the_controls::fixture_repository_makers::repository;
/// The Git context the production runners take.
use crate::waits_logs_names_and_checksums_used_everywhere::the_hooks_off_arguments_and_the_request_and_reply_of_one_git_run::transaction_git_request_and_reply_types::GitContext;
/// The identity an unchanged worktree copy keeps on disk.
use crate::waits_logs_names_and_checksums_used_everywhere::the_identity_of_a_file_on_disk::file_identity::identity_of;
use crate::extra_working_folders_for_one_project::making_a_worktree_quickly::worktree_completion_file_inspection::open_nonblocking;
/// `Rc<T>` is a shared,
///  read-only handle to bytes no step may change.
use std::rc::Rc;

/// A record for `path` moving from `original` to `intended` content.
fn record(
    repo: &Path,
    path: &str,
    original: &[u8],
    intended: &[u8],
    git_mode: &str,
) -> AddedPath {
    // The name of the blob the worktree copy holds, which the record keeps beside its bytes.
    let original_oid: String = hash(repo, original);
    return AddedPath {
        path: path.as_bytes().to_vec(),
        git_mode: String::from(git_mode),
        original_oid,
        original: Rc::from(original),
        intended: Rc::from(intended),
    };
}

/// Write a blob and return its ID.
fn hash(
    repo: &Path,
    bytes: &[u8],
) -> String {
    let file: PathBuf = repo.join(".git").join("blob-input");
    std::fs::write(&file, bytes).expect("blob input");
    let oid: String = git_text(repo, &["hash-object", "-w", file.to_str().expect("UTF-8")]);
    std::fs::remove_file(&file).expect("remove blob input");
    return oid;
}

/// Set Unix permission bits.
#[cfg(unix)]
fn chmod(
    path: &Path,
    mode: u32,
) {
    use std::os::unix::fs::PermissionsExt;
    std::fs::set_permissions(path, std::fs::Permissions::from_mode(mode)).expect("chmod");
}

/// Conflict errors are the incumbent's four codes.
#[cfg(unix)]
#[test]
fn conflict_errors_are_the_incumbent_codes() {
    assert!(is_conflict_error(&std::io::Error::from(
        std::io::ErrorKind::NotFound
    )));
    assert!(is_conflict_error(&std::io::Error::from_raw_os_error(
        libc::ENOTDIR
    )));
    assert!(is_conflict_error(&std::io::Error::from_raw_os_error(
        libc::ELOOP
    )));
    assert!(is_conflict_error(&std::io::Error::from_raw_os_error(
        libc::EACCES
    )));
    assert!(!is_conflict_error(&std::io::Error::from_raw_os_error(
        libc::EIO
    )));
}

/// Inspection tells original,
///  intended and every conflict apart.
#[cfg(unix)]
#[test]
fn inspection_classifies_worktree_copies() {
    let root: PathBuf = fixture("worktree-completion-inspect");
    let canonical: PathBuf = std::fs::canonicalize(&root).expect("canonical");
    let file: PathBuf = canonical.join("a.txt");
    std::fs::write(&file, b"old").expect("file");
    chmod(file.as_path(), 0o640);
    let state: WorktreeFileState =
        inspect_worktree_file(file.as_path(), "100644", b"old", b"new").expect("inspect");
    let WorktreeFileState::Original(identity) = state else {
        panic!("expected the original, found {state:?}");
    };
    assert_eq!(identity.mode, 0o640);
    assert_eq!(identity.size, 3);
    assert_eq!(
        inspect_worktree_file(file.as_path(), "100644", b"x", b"old").expect("inspect"),
        WorktreeFileState::Intended
    );
    assert_eq!(
        inspect_worktree_file(file.as_path(), "100644", b"x", b"y").expect("inspect"),
        WorktreeFileState::Conflict
    );
    // The executable bit must match the recorded mode.
    assert_eq!(
        inspect_worktree_file(file.as_path(), "100755", b"old", b"new").expect("inspect"),
        WorktreeFileState::Conflict
    );
    chmod(file.as_path(), 0o750);
    assert!(matches!(
        inspect_worktree_file(file.as_path(), "100755", b"old", b"new").expect("inspect"),
        WorktreeFileState::Original(_)
    ));
    // Missing, linked, hard-linked, directory and non-canonical parents are conflicts.
    assert_eq!(
        inspect_worktree_file(
            canonical.join("missing").as_path(),
            "100644",
            b"old",
            b"new"
        )
        .expect("missing"),
        WorktreeFileState::Conflict
    );
    let link: PathBuf = canonical.join("link");
    std::os::unix::fs::symlink(&file, &link).expect("symlink");
    assert_eq!(
        inspect_worktree_file(link.as_path(), "100755", b"old", b"new").expect("link"),
        WorktreeFileState::Conflict
    );
    let hard: PathBuf = canonical.join("hard");
    std::fs::hard_link(&file, &hard).expect("hard link");
    assert_eq!(
        inspect_worktree_file(file.as_path(), "100755", b"old", b"new").expect("shared"),
        WorktreeFileState::Conflict
    );
    std::fs::remove_file(&hard).expect("remove hard link");
    std::fs::create_dir(canonical.join("dir")).expect("directory");
    assert_eq!(
        inspect_worktree_file(canonical.join("dir").as_path(), "100644", b"old", b"new")
            .expect("directory"),
        WorktreeFileState::Conflict
    );
    let alias: PathBuf = canonical.join("alias");
    std::os::unix::fs::symlink(&canonical, &alias).expect("directory link");
    assert_eq!(
        inspect_worktree_file(alias.join("a.txt").as_path(), "100755", b"old", b"new")
            .expect("alias"),
        WorktreeFileState::Conflict
    );
    assert_eq!(
        inspect_worktree_file(file.join("under").as_path(), "100644", b"old", b"new")
            .expect("under a file"),
        WorktreeFileState::Conflict
    );
    assert_eq!(
        inspect_worktree_file(Path::new("/"), "100644", b"old", b"new").expect("root"),
        WorktreeFileState::Conflict
    );
    remove(root.as_path());
}

/// Replacement installs only over the exact original and keeps its mode.
#[cfg(unix)]
#[test]
fn replacement_needs_the_exact_original() {
    use std::os::unix::fs::PermissionsExt;
    let root: PathBuf = fixture("worktree-completion-replace");
    let canonical: PathBuf = std::fs::canonicalize(&root).expect("canonical");
    let file: PathBuf = canonical.join("a.txt");
    std::fs::write(&file, b"old").expect("file");
    chmod(file.as_path(), 0o751);
    let WorktreeFileState::Original(identity) =
        inspect_worktree_file(file.as_path(), "100755", b"old", b"new").expect("inspect")
    else {
        panic!("expected the original");
    };
    assert!(replace_worktree_file(file.as_path(), b"new", &identity).expect("replace"));
    assert_eq!(std::fs::read(&file).expect("replaced"), b"new");
    assert_eq!(
        std::fs::metadata(&file)
            .expect("metadata")
            .permissions()
            .mode()
            & 0o777,
        0o751
    );
    // A copy that changed since the identity was taken is kept.
    let stale: WorktreeFileIdentity = WorktreeFileIdentity {
        size: 99,
        ..identity
    };
    std::fs::write(&file, b"old").expect("old again");
    chmod(file.as_path(), 0o751);
    assert!(!replace_worktree_file(file.as_path(), b"new", &stale).expect("stale"));
    assert_eq!(std::fs::read(&file).expect("kept"), b"old");
    std::fs::write(&file, b"edited").expect("edited");
    assert!(!replace_worktree_file(file.as_path(), b"new", &identity).expect("edited"));
    assert_eq!(std::fs::read(&file).expect("kept"), b"edited");
    // No prepared file is left behind.
    for entry in std::fs::read_dir(&canonical).expect("list") {
        let name: String = entry
            .expect("entry")
            .file_name()
            .to_string_lossy()
            .into_owned();
        assert!(!name.starts_with(".cli-git-added-"), "{name}");
    }
    // A directory that cannot hold the prepared file is a failure.
    assert!(
        replace_worktree_file(
            canonical.join("missing").join("a").as_path(),
            b"new",
            &identity
        )
        .is_err()
    );
    remove(root.as_path());
}

/// The inspection accepts both the original and the winning input under the record's mode,
///  and classifies an edit,
///  a deletion and a mode change as conflicts.
#[cfg(unix)]
#[test]
fn inspection_accepts_the_original_and_winning_inputs_by_mode() {
    let root: PathBuf = fixture("worktree-completion-accepted-inputs");
    let canonical: PathBuf = std::fs::canonicalize(&root).expect("canonical");
    let file: PathBuf = canonical.join("a.txt");
    std::fs::write(&file, b"original").expect("original input");
    let original_state: WorktreeFileState = inspect_worktree_file_against_inputs(
        file.as_path(),
        "100644",
        &[b"original", b"winning"],
        b"new",
    )
    .expect("original");
    assert!(matches!(original_state, WorktreeFileState::Original(_)));
    std::fs::write(&file, b"winning").expect("winning input");
    let winning_state: WorktreeFileState = inspect_worktree_file_against_inputs(
        file.as_path(),
        "100644",
        &[b"original", b"winning"],
        b"new",
    )
    .expect("winning");
    assert!(matches!(winning_state, WorktreeFileState::Original(_)));
    std::fs::write(&file, b"edited").expect("edit");
    assert_eq!(
        inspect_worktree_file_against_inputs(
            file.as_path(),
            "100644",
            &[b"original", b"winning"],
            b"new"
        )
        .expect("edit"),
        WorktreeFileState::Conflict
    );
    std::fs::remove_file(file.as_path()).expect("deletion");
    assert_eq!(
        inspect_worktree_file_against_inputs(
            file.as_path(),
            "100644",
            &[b"original", b"winning"],
            b"new"
        )
        .expect("deleted"),
        WorktreeFileState::Conflict
    );
    std::fs::write(&file, b"original").expect("original with another mode");
    chmod(file.as_path(), 0o755);
    assert_eq!(
        inspect_worktree_file_against_inputs(
            file.as_path(),
            "100644",
            &[b"original", b"winning"],
            b"new"
        )
        .expect("wrong mode"),
        WorktreeFileState::Conflict
    );
    remove(root.as_path());
}

/// Completion after a commit accepts the winning commit's exact tree bytes and the original input,
///  and keeps a later edit,
///  a deletion,
///  a mode change and a value only an earlier attempt computed.
#[cfg(unix)]
#[test]
fn completion_after_a_commit_accepts_only_the_original_and_the_winning_commits_exact_inputs() {
    let root: PathBuf = fixture("worktree-completion-winning-inputs");
    let repo: PathBuf = repository(root.as_path(), "repo");
    let names: [&str; 6] = [
        "winning.txt",
        "original.txt",
        "edited.txt",
        "gone.txt",
        "prior.txt",
        "wrong-mode.txt",
    ];
    for name in names {
        std::fs::write(repo.join(name), b"base").expect("base copy");
    }
    git(repo.as_path(), &["add", "--", "."]);
    git(repo.as_path(), &["commit", "--quiet", "--message=base"]);
    for name in names {
        std::fs::write(repo.join(name), b"winner").expect("winning copy");
    }
    git(repo.as_path(), &["add", "--", "."]);
    git(repo.as_path(), &["commit", "--quiet", "--message=winner"]);
    let winning_commit: String = git_text(repo.as_path(), &["rev-parse", "HEAD"])
        .trim()
        .to_owned();
    std::fs::write(repo.join("original.txt"), b"base").expect("the original input again");
    std::fs::write(repo.join("edited.txt"), b"edited").expect("a later edit");
    std::fs::remove_file(repo.join("gone.txt")).expect("a later deletion");
    std::fs::write(repo.join("prior.txt"), b"prior\n").expect("an earlier attempt's value");
    chmod(repo.join("wrong-mode.txt").as_path(), 0o755);
    let records: Vec<AddedPath> = vec![
        record(repo.as_path(), "winning.txt", b"base", b"after\n", "100644"),
        record(
            repo.as_path(),
            "original.txt",
            b"base",
            b"after\n",
            "100644",
        ),
        record(repo.as_path(), "edited.txt", b"base", b"after\n", "100644"),
        record(repo.as_path(), "gone.txt", b"base", b"after\n", "100644"),
        record(repo.as_path(), "prior.txt", b"base", b"after\n", "100644"),
        record(
            repo.as_path(),
            "wrong-mode.txt",
            b"base",
            b"after\n",
            "100644",
        ),
    ];
    let result: InstallResult = install_added_worktree_files_after_a_commit(
        &git_context(),
        repo.as_path(),
        repo.as_path(),
        records.as_slice(),
        winning_commit.as_str(),
    )
    .expect("install");
    assert_eq!(
        result.rewritten,
        vec![b"winning.txt".to_vec(), b"original.txt".to_vec()]
    );
    assert_eq!(
        result.conflicted,
        vec![
            b"edited.txt".to_vec(),
            b"gone.txt".to_vec(),
            b"prior.txt".to_vec(),
            b"wrong-mode.txt".to_vec()
        ]
    );
    assert_eq!(
        std::fs::read(repo.join("winning.txt")).expect("rewritten winning"),
        b"after\n"
    );
    assert_eq!(
        std::fs::read(repo.join("original.txt")).expect("rewritten original"),
        b"after\n"
    );
    assert_eq!(
        std::fs::read(repo.join("edited.txt")).expect("kept edit"),
        b"edited"
    );
    assert!(!repo.join("gone.txt").exists(), "the deletion is kept");
    assert_eq!(
        std::fs::read(repo.join("prior.txt")).expect("kept prior value"),
        b"prior\n"
    );
    assert_eq!(
        std::fs::read(repo.join("wrong-mode.txt")).expect("kept wrong mode"),
        b"winner"
    );
    remove(root.as_path());
}

/// Completion rewrites originals,
///  keeps edits and skips completed copies.
#[cfg(unix)]
#[test]
fn completion_rewrites_only_originals() {
    let root: PathBuf = fixture("worktree-completion-install");
    let repo: PathBuf = repository(root.as_path(), "repo");
    std::fs::write(repo.join("fix.txt"), b"no newline").expect("original copy");
    std::fs::write(repo.join("done.txt"), b"done\n").expect("completed copy");
    std::fs::write(repo.join("edited.txt"), b"user edit").expect("edited copy");
    let records: Vec<AddedPath> = vec![
        record(
            repo.as_path(),
            "fix.txt",
            b"no newline",
            b"no newline\n",
            "100644",
        ),
        record(repo.as_path(), "done.txt", b"done", b"done\n", "100644"),
        record(
            repo.as_path(),
            "edited.txt",
            b"before",
            b"after\n",
            "100644",
        ),
        record(repo.as_path(), "gone.txt", b"before", b"after\n", "100644"),
    ];
    let result: InstallResult =
        install_added_worktree_files(repo.as_path(), records.as_slice()).expect("install");
    assert_eq!(result.rewritten, vec![b"fix.txt".to_vec()]);
    assert_eq!(
        result.conflicted,
        vec![b"edited.txt".to_vec(), b"gone.txt".to_vec()]
    );
    assert_eq!(
        std::fs::read(repo.join("fix.txt")).expect("fixed"),
        b"no newline\n"
    );
    assert_eq!(
        std::fs::read(repo.join("edited.txt")).expect("kept"),
        b"user edit"
    );
    assert_eq!(
        install_added_worktree_files(repo.as_path(), &[]).expect("nothing"),
        InstallResult::default()
    );
    remove(root.as_path());
}

/// The identity of a file reads its times as whole nanoseconds since the epoch.
#[cfg(unix)]
#[test]
fn identity_reads_times_as_nanoseconds_since_the_epoch() {
    use std::os::unix::fs::MetadataExt;
    use std::time::{
        Duration,
        UNIX_EPOCH,
    };
    let root: PathBuf = fixture("worktree-completion-identity");
    let file: PathBuf = root.join("timed.txt");
    std::fs::write(&file, b"timed").expect("file");
    let handle: std::fs::File = std::fs::OpenOptions::new()
        .write(true)
        .open(&file)
        .expect("open");
    handle
        .set_modified(UNIX_EPOCH + Duration::new(1_700_000_000, 123_456_789))
        .expect("modified");
    drop(handle);
    let metadata: std::fs::Metadata = std::fs::metadata(&file).expect("metadata");
    let identity: WorktreeFileIdentity = identity_of(&metadata);
    assert_eq!(identity.modified, 1_700_000_000_123_456_789);
    let changed: i128 =
        i128::from(metadata.ctime()) * 1_000_000_000 + i128::from(metadata.ctime_nsec());
    assert_eq!(identity.changed, changed);
    assert_eq!(identity.size, 5);
    remove(root.as_path());
}

/// Binds a socket named `name` inside `directory` through a short path.
///  A socket path is limited to about a hundred bytes and a fixture under the build directory is longer than that,
///  so on Linux the bind goes through the open directory's descriptor.
#[cfg(target_os = "linux")]
fn bind_socket_in(
    directory: &Path,
    name: &str,
) -> std::os::unix::net::UnixListener {
    use std::os::fd::AsRawFd;
    let handle: std::fs::File = std::fs::File::open(directory).expect("directory handle");
    let short: PathBuf = PathBuf::from(format!("/proc/self/fd/{}/{name}", handle.as_raw_fd()));
    return std::os::unix::net::UnixListener::bind(short).expect("socket");
}

/// Binds a socket named `name` inside `directory` by its plain path.
#[cfg(all(unix, not(target_os = "linux")))]
fn bind_socket_in(
    directory: &Path,
    name: &str,
) -> std::os::unix::net::UnixListener {
    return std::os::unix::net::UnixListener::bind(directory.join(name)).expect("socket");
}

/// A socket where a file is expected is a conflict,
/// not a failure,
/// and a symbolic link cannot be opened.
#[cfg(unix)]
#[test]
fn a_socket_is_a_conflict_and_a_symbolic_link_is_not_opened() {
    let root: PathBuf = fixture("worktree-completion-socket");
    let socket: PathBuf = root.join("listening");
    let _listener = bind_socket_in(root.as_path(), "listening");
    assert_eq!(
        inspect_worktree_file(socket.as_path(), "100644", b"a", b"b").expect("inspect"),
        WorktreeFileState::Conflict
    );
    let target: PathBuf = root.join("target.txt");
    std::fs::write(&target, b"target").expect("target");
    let link: PathBuf = root.join("link.txt");
    std::os::unix::fs::symlink(&target, &link).expect("link");
    assert!(open_nonblocking(link.as_path()).is_err());
    assert!(open_nonblocking(target.as_path()).is_ok());
    remove(root.as_path());
}

/// An error that is not one of the conflict codes fails the inspection instead of reading as a conflict.
#[cfg(unix)]
#[test]
fn an_error_that_is_not_a_conflict_fails_the_inspection() {
    let root: PathBuf = fixture("worktree-completion-long-name");
    let long: PathBuf = root.join("x".repeat(300));
    let error =
        inspect_worktree_file(long.as_path(), "100644", b"a", b"b").expect_err("name too long");
    assert!(!is_conflict_error(&error), "{error:?}");
    remove(root.as_path());
}

//region The count of reads one commit's correction makes of one worktree copy

/// What:
///  The count of the opens one pass's record and its install make of each corrected copy,
///  taken on the one arm where the install runs,
///  and the stand-in Git that refuses the object reader on the other.
/// Why:
///  Both counts are taken outside the code under test,
///  so the control cannot be made to pass by a change to that code's own counters.
///  The arm whose install is refused never reaches its inspections,
///  so the opens are counted where the install runs and the refusal is judged where it happens.
///  The tracer and the stand-in are Linux programs here (`strace`'s `-P`),
///  so the whole region is gated on that target and every item of it is used by the one control.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// if (process.platform !== 'linux') return; // no strace -P elsewhere
/// ```
#[cfg(target_os = "linux")]
mod a_commit_reads_each_corrected_copy_once {
    use super::*;

    /// What:
    ///  The three corrected paths this control's fixture holds.
    /// Why:
    ///   One path would not tell "one read per copy" from "one read for the whole install",
    ///  and a slice means no entry added or removed edits a count beside it.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// const PATHS = ['a.txt', 'b.txt', 'c.txt'];
    /// ```
    const PATHS: &[&str] = &["a.txt", "b.txt", "c.txt"];

    /// What:
    ///  The variable that tells the child of this control the folder its two repositories and its logs sit in.
    /// Why:
    ///   The fixtures belong to the parent's test thread,
    ///  so the child is handed them rather than making its own,
    ///  and only the record and the install then run inside the traced process.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// const WORKSPACE = 'CLI_GIT_WORKTREE_COMPLETION_READ_COUNT_WORKSPACE';
    /// ```
    const WORKSPACE: &str = "CLI_GIT_WORKTREE_COMPLETION_READ_COUNT_WORKSPACE";

    /// What:
    ///  The variable that names the repository whose install must be refused by the stand-in Git.
    /// Why:
    ///   That arm is the object-reader count,
    ///  and a run that asks fails here.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// const REFUSED = 'CLI_GIT_WORKTREE_COMPLETION_READ_COUNT_REFUSED';
    /// ```
    const REFUSED: &str = "CLI_GIT_WORKTREE_COMPLETION_READ_COUNT_REFUSED";

    /// What:
    ///  The variable that names the repository whose install runs and whose opens are counted.
    /// Why:
    ///   That arm is the read count,
    ///  and an install that reads a copy twice shows here.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// const COUNTED = 'CLI_GIT_WORKTREE_COMPLETION_READ_COUNT_COUNTED';
    /// ```
    const COUNTED: &str = "CLI_GIT_WORKTREE_COMPLETION_READ_COUNT_COUNTED";

    /// What:
    ///  The file the child writes what it reached into,
    ///  for the parent to judge.
    /// Why:
    ///   A child's assertions are not its parent's,
    ///  so the child reports and the parent asserts.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// const OUTCOME = 'read-count-outcome.txt';
    /// ```
    const OUTCOME: &str = "read-count-outcome.txt";

    /// What:
    ///  The end of the name of each arm's log of the Git starts it made.
    /// Why:
    ///   The two arms ask Git different things,
    ///  so each count is read from a file of its own.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// const STARTS = 'git-starts.log';
    /// ```
    const STARTS: &str = "git-starts.log";

    /// What:
    ///  The file `strace` writes one line per traced system call into.
    /// Why:
    ///   The count of the opens of a copy is read from here,
    ///  and from nothing of the code under test.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// const OPENS = 'opens.log';
    /// ```
    const OPENS: &str = "opens.log";

    /// What:
    ///  How many times one corrected copy is opened over the whole commit:
    ///  once when its record is made,
    ///  and once when it is installed.
    /// Why:
    ///   The record checks the copy before the commit lands,
    ///  and the installer checks it again before replacing it.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// const OPENS_PER_COPY = 2;
    /// ```
    const OPENS_PER_COPY: usize = 2;

    /// What:
    ///  The name this control has in the test binary,
    ///  which its own child is started on.
    /// Why:
    ///   A child started on any other name runs nothing and passes.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// const CONTROL = 'extra_working_folders_for_one_project::making_a_worktree_quickly::worktree_completion::tests::a_commit_reads_each_corrected_copy_once::the_install_reads_each_corrected_copy_once_and_asks_no_object_reader';
    /// ```
    const CONTROL: &str = "extra_working_folders_for_one_project::making_a_worktree_quickly::worktree_completion::tests::a_commit_reads_each_corrected_copy_once::the_install_reads_each_corrected_copy_once_and_asks_no_object_reader";

    /// What:
    ///  The bytes the policy read for `path`,
    ///  which its worktree copy still holds.
    /// Why:
    ///   The record is made only while the copy is these bytes.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// const original = (path: string) => bytes(`${path} without its final newline`);
    /// ```
    fn original(path: &str) -> Vec<u8> {
        return format!("{path} without its final newline").into_bytes();
    }

    /// What:
    ///  The bytes the policy made for `path`,
    ///  which its private index entry holds.
    /// Why:
    ///   The correction is the final newline the policy's own pass adds.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// const corrected = (path: string) => bytes(`${path} without its final newline\n`);
    /// ```
    fn corrected(path: &str) -> Vec<u8> {
        return format!("{path} without its final newline\n").into_bytes();
    }

    /// What:
    ///  One correction per path of the fixture,
    ///  as a policy pass hands them to the commit.
    /// Why:
    ///   The record and the install are both read from this list,
    ///  which is what the pass already holds in process.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// const changes = PATHS.map((path) => ({ path, mode: 'regular', original: original(path), replacement: corrected(path) }));
    /// ```
    fn changes() -> Vec<InstallChange> {
        // `mut` allows filling the list in path order.
        let mut changes: Vec<InstallChange> = Vec::new();
        for path in PATHS {
            changes.push(InstallChange {
                path: path.as_bytes().to_vec(),
                mode: CandidateMode::Regular,
                original: Rc::from(original(path).as_slice()),
                replacement: Rc::from(corrected(path).as_slice()),
            });
        }
        // The tail expression hands the list to the caller.
        return changes;
    }

    /// What:
    ///  A repository of this control's fixture,
    ///  holding the three copies the policy read
    ///  and a private index that holds their corrected blobs.
    /// Why:
    ///   Both arms start from the same shape,
    ///  and only their stand-in Git differs.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// function prepared(workspace: string, name: string): string { /* three copies, git add, three cacheinfo entries */ }
    /// ```
    fn prepared(
        workspace: &Path,
        name: &str,
    ) -> PathBuf {
        let root: PathBuf = workspace.join(name);
        std::fs::create_dir_all(root.as_path()).expect("the arm's own folder");
        let repository_root: PathBuf = repository(root.as_path(), "repo");
        for path in PATHS {
            std::fs::write(repository_root.join(path), original(path))
                .expect("the copy the policy read");
        }
        // What: the blob of the bytes the worktree holds, stored by staging them.
        // Why:  an install that reads both blobs finds the original only if something wrote it into the store.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // git(['add', '--', 'a.txt', 'b.txt', 'c.txt']);
        // ```
        git(
            repository_root.as_path(),
            &["add", "--", "a.txt", "b.txt", "c.txt"],
        );
        for path in PATHS {
            std::fs::write(repository_root.join(path), corrected(path))
                .expect("the bytes the policy made");
        }
        // What: the private index, which a policy pass leaves holding each correction's blob.
        // Why:  staging the corrected bytes stores them too, which is what the pass's own two writes do.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // git(['add', '--', 'a.txt', 'b.txt', 'c.txt']);
        // ```
        git(
            repository_root.as_path(),
            &["add", "--", "a.txt", "b.txt", "c.txt"],
        );
        for path in PATHS {
            std::fs::write(repository_root.join(path), original(path))
                .expect("the copy the policy read, back in the worktree");
        }
        return repository_root;
    }

    /// What:
    ///  A Git stand-in for one arm:
    ///  it logs every start,
    ///  and either refuses the object reader or runs the real Git.
    /// Why:
    ///   The refusal is the arm where a run that asks the object store fails,
    ///  and the passing arm is the one whose opens are counted,
    ///  because an install that was refused never reaches its inspections.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// const shim = script(`printf '%s\n' "$*" >> '${log}'; ${refusal} exec ${REAL_GIT} "$@"`);
    /// ```
    fn stand_in(
        workspace: &Path,
        name: &str,
        refuse_the_object_reader: bool,
    ) -> (GitContext, PathBuf) {
        let log: PathBuf = workspace.join(format!("{name}-{STARTS}"));
        let shim: PathBuf = workspace.join(format!("git-that-{name}"));
        // What: the words one arm's stand-in says before it runs the real Git: a refusal, or nothing.
        // Why:  the arm that is counted must let the install run, and the arm that is refused must stop it.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const refusal = refuse ? `case " $* " in *" cat-file "*) printf '...' >&2; exit 3 ;; esac\n` : '';
        // ```
        let refusal: String = if refuse_the_object_reader {
            String::from(
                "case \" $* \" in\n  *\" cat-file \"*)\n    printf 'the object reader was asked: %s\\n' \"$*\" >&2\n    exit 3\n    ;;\nesac\n",
            )
        } else {
            String::new()
        };
        // What: the stand-in's text: one line per start, the arm's refusal, and the real Git otherwise.
        // Why:  the log is the count of the starts, and the refusal is what a run that asks gets instead of an object.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // `#!/bin/sh\nprintf '%s\n' "$*" >> '${log}'\n${refusal}exec ${REAL_GIT} "$@"\n`
        // ```
        let script: String = format!(
            "#!/bin/sh\nprintf '%s\\n' \"$*\" >> '{log}'\n{refusal}exec {real_git} \"$@\"\n",
            log = log.display(),
            refusal = refusal,
            real_git = monochromatic_git_policy_test_fixtures::the_fixtures_a_git_policy_test_starts::git_fixtures_shared_by_the_controls::REAL_GIT,
        );
        monochromatic_disposable_test_folders::folders_child_processes_and_sinks_a_test_throws_away::fixture_executable::executable(
            shim.as_path(),
            script.as_bytes(),
        );
        // What: the context whose Git is the stand-in, with the in-process readers off.
        // Why:  an in-process reader would answer the listing without a start, and the count is of the starts.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const context = { realGit: shim, overlay: [...isolatedOverlay(), ...switchOff()], globalPrefix: [], commonDir: workspace };
        // ```
        let context: GitContext = GitContext {
            real_git: shim,
            overlay: monochromatic_git_policy_test_fixtures::the_fixtures_a_git_policy_test_starts::fixture_environment_naming_a_cache_place::isolated_overlay()
                .into_iter()
                .chain(crate::reading_what_git_saved_on_disk::finding_the_git_folders::the_switch_that_turns_the_answers_off::switch_off())
                .collect(),
            global_prefix: Vec::new(),
            // What: the folder beside the repository where a Git command's own input file is made.
            // Why:  an object read hands its names in through that file, so that start reaches the stand-in
            //       rather than failing on a missing scratch place, and is refused there.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // commonDir: workspace
            // ```
            common_dir: Some(workspace.to_path_buf()),
            step_record: crate::waits_logs_names_and_checksums_used_everywhere::recording_the_write_the_program_is_stuck_in::current_step_record::CurrentStepRecord::nothing(),
        };
        // The pair is the context and the log the parent reads the starts from.
        return (context, log);
    }

    /// What:
    ///  One arm's worth of a pass:
    ///  the records of a repository's corrections,
    ///  and their install.
    /// Why:
    ///  Both arms run the same steps,
    ///  and only their stand-in Git differs.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// function oneArm(arm: string, repository: string, context: GitContext): string
    /// ```
    fn one_arm(
        arm: &str,
        repository_root: &Path,
        context: &GitContext,
    ) -> String {
        // What: the sentences the parent judges, one per line, each naming the arm it belongs to.
        // Why:  the child asserts nothing, so a red run still shows every fact the parent judges.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // let said = `${arm}: records `;
        // ```
        let mut said: String = format!("{arm}: records ");
        // The index the pass settled, which this fixture's own `.git/index` is.
        let index: PathBuf = repository_root.join(".git").join("index");
        match selected_worktree_records(
            context,
            repository_root,
            repository_root,
            index.as_path(),
            ObjectFormat::Sha1,
            changes().as_slice(),
        ) {
            Ok(records) => {
                said.push_str(format!("{}\n", records.len()).as_str());
                match install_added_worktree_files(repository_root, records.as_slice()) {
                    Ok(result) => {
                        said.push_str(format!("{arm}: install ok\n").as_str());
                        for path in &result.rewritten {
                            said.push_str(
                                format!("{arm}: rewritten {}\n", String::from_utf8_lossy(path))
                                    .as_str(),
                            );
                        }
                        for path in &result.conflicted {
                            said.push_str(
                                format!("{arm}: conflicted {}\n", String::from_utf8_lossy(path))
                                    .as_str(),
                            );
                        }
                    }
                    Err(error) => {
                        said.push_str(format!("{arm}: install failed: {}\n", error.0).as_str())
                    }
                }
            }
            Err(error) => said.push_str(format!("{arm}: records failed: {}\n", error.0).as_str()),
        }
        return said;
    }

    /// What:
    ///  The body the child runs:
    ///  both arms,
    ///  in a process of its own.
    /// Why:
    ///   Only a process the tracer starts can have its system calls counted,
    ///  and the outcomes are written where the parent reads them.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// function child(workspace: string, refused: string, counted: string) { writeFileSync(join(workspace, OUTCOME), oneArm(...) + oneArm(...)); }
    /// ```
    fn child(
        workspace: &Path,
        refused: &Path,
        counted: &Path,
    ) {
        let mut said: String = String::new();
        let (refusing, _refusing_log): (GitContext, PathBuf) = stand_in(workspace, "refused", true);
        said.push_str(one_arm("refused", refused, &refusing).as_str());
        let (asking, _asking_log): (GitContext, PathBuf) = stand_in(workspace, "counted", false);
        said.push_str(one_arm("counted", counted, &asking).as_str());
        std::fs::write(workspace.join(OUTCOME), said.as_bytes())
            .expect("the outcome this child's body reached");
    }

    /// What:
    ///  A pass's corrected copies are each opened once by the record and once by the install,
    ///  and the whole commit asks Git once,
    ///  for the settled entries.
    /// Why:
    ///   The pass holds both the original bytes and the corrected bytes,
    ///  so an install that reads them again from Git and opens each copy a third time pays for bytes it was handed.
    ///  Both counts are taken outside the code under test:
    ///  a stand-in Git that logs every start and refuses the object reader,
    ///  and the tracer's lines for the opens.
    ///  The opens are counted on the arm whose install runs,
    ///  because an arm that was refused never inspects a copy.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// // prepare two arms; run the child under `strace -P` for every copy; expect 2 opens a copy and one ls-files start
    /// ```
    #[test]
    fn the_install_reads_each_corrected_copy_once_and_asks_no_object_reader() {
        // The child's own arm: it works in the folder its parent made and starts nothing.
        if let Some(workspace) = std::env::var_os(WORKSPACE) {
            let refused: std::ffi::OsString =
                std::env::var_os(REFUSED).expect("the refused arm's path");
            let counted: std::ffi::OsString =
                std::env::var_os(COUNTED).expect("the counted arm's path");
            child(
                Path::new(workspace.as_os_str()),
                Path::new(refused.as_os_str()),
                Path::new(counted.as_os_str()),
            );
            return;
        }
        let workspace: PathBuf = fixture("worktree-completion-read-once");
        let refused_repository: PathBuf = prepared(workspace.as_path(), "refused");
        let counted_repository: PathBuf = prepared(workspace.as_path(), "counted");
        // The repositories' own absolute paths, which are the names their copies are opened under.
        let refused: PathBuf = std::fs::canonicalize(&refused_repository).expect("the refused arm");
        let counted: PathBuf = std::fs::canonicalize(&counted_repository).expect("the counted arm");
        if !strace_available_or_acknowledged(CONTROL) {
            remove(workspace.as_path());
            return;
        }
        let tracer: PathBuf = strace_program().expect("the tracer the rule above found");
        let tracer_text: &str = tracer.to_str().expect("a tracer path that is text");
        let opens: PathBuf = workspace.join(OPENS);
        // What: the tracer's own words: follow the children, count the opens, name one copy per `-P`, write to a file.
        // Why:  `-P` keeps the log to the calls that name a copy, so the count is of the copies and of nothing else.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const words = ['-f', '-e', 'trace=openat,open', '-o', opens, ...[refused, counted].flatMap((repo) => PATHS.flatMap((p) => ['-P', join(repo, p)]))];
        // ```
        let mut words: Vec<String> = vec![
            String::from("-f"),
            String::from("-e"),
            String::from("trace=openat,open"),
            String::from("-o"),
            opens.display().to_string(),
        ];
        for repository_root in [refused.as_path(), counted.as_path()] {
            for path in PATHS {
                words.push(String::from("-P"));
                words.push(repository_root.join(path).display().to_string());
            }
        }
        let borrowed: Vec<&str> = words.iter().map(String::as_str).collect();
        let _ran: std::process::Output = passed(ChildTest {
            exact_test: CONTROL,
            environment: &[
                (WORKSPACE, workspace.as_os_str()),
                (REFUSED, refused.as_os_str()),
                (COUNTED, counted.as_os_str()),
            ],
            running_program: Some(ProgramRunningTheTest {
                program: tracer_text,
                arguments_before_the_test_binary: borrowed.as_slice(),
            }),
            ..Default::default()
        });
        // What: the child's own sentences about what each arm reached.
        // Why:  the parent judges the record, the install and its two lists from them.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const said = readFileSync(join(workspace, OUTCOME), 'utf8');
        // ```
        let said: String =
            std::fs::read_to_string(workspace.join(OUTCOME)).expect("the outcome the child wrote");
        let refused_starts: Vec<String> =
            crate::the_real_git_and_the_stand_ins_a_control_starts::recording_git::recorded_starts(
                workspace.join(format!("refused-{STARTS}")).as_path(),
            );
        // What: the tracer's lines for the calls that name a copy.
        // Why:  each line is one open of one copy, which is where its whole read starts.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const traced = readFileSync(opens, 'utf8');
        // ```
        let traced: String =
            std::fs::read_to_string(opens.as_path()).expect("the tracer's own log of the opens");
        // What: every fact this control judges, gathered before it asserts, so one red run names all of them.
        // Why:  the object read and the third open are two costs of one shape, and a run that stopped at the
        //       first would hide the second.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const wrong: string[] = [];
        // ```
        let mut wrong: Vec<String> = Vec::new();
        for arm in ["refused", "counted"] {
            if !said.contains(&format!("{arm}: records {}\n", PATHS.len())) {
                wrong.push(format!("the {arm} arm did not record every copy: {said}"));
            }
            if !said.contains(&format!("{arm}: install ok\n")) {
                wrong.push(format!("the {arm} arm's install did not run: {said}"));
            }
            for path in PATHS {
                if !said.contains(&format!("{arm}: rewritten {path}\n")) {
                    wrong.push(format!("the {arm} arm did not rewrite {path}: {said}"));
                }
            }
            if said.contains(&format!("{arm}: conflicted ")) {
                wrong.push(format!(
                    "the {arm} arm reported a copy as one that changed: {said}"
                ));
            }
        }
        let listing: usize = refused_starts
            .iter()
            .filter(|start| return start.starts_with("ls-files --stage"))
            .count();
        if refused_starts.len() != 1 || listing != 1 {
            wrong.push(format!(
                "the whole commit must ask Git once, for the settled entries, and it asked: {refused_starts:?}"
            ));
        }
        for path in PATHS {
            let name: String = counted.join(path).display().to_string();
            let opened: usize = traced
                .lines()
                .filter(|line| {
                    return (line.contains("openat(") || line.contains("open("))
                        && line.contains(name.as_str());
                })
                .count();
            if opened != OPENS_PER_COPY {
                wrong.push(format!(
                    "{path} must be opened once by the record and once by the install, and it was opened {opened} times"
                ));
            }
        }
        assert!(
            wrong.is_empty(),
            "one commit's correction of {} copies:\n{}\nits Git starts: {refused_starts:?}\nthe tracer's log:\n{traced}",
            PATHS.len(),
            wrong.join("\n")
        );
        remove(workspace.as_path());
    }
}

//endregion

//region The guard that keeps a copy somebody changed

/// What:
///  The words the install says for a copy that changed while the commit completed,
///  copied from the `WorktreeFileState::Conflict` arm of `src/extra_working_folders_for_one_project/making_a_worktree_quickly/worktree_completion.rs`.
/// Why:
///   The person reads this sentence,
///  so a round that changes how the copy is read keeps it word for word.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const CHANGED_WHILE_COMPLETING = 'changed or disappeared while monochromatic-git-policy-cli completed the commit; the committed bytes remain in HEAD and your worktree state was kept.';
/// ```
const CHANGED_WHILE_COMPLETING: &str = "changed or disappeared while monochromatic-git-policy-cli completed the commit; the committed bytes remain in HEAD and your worktree state was kept.";

/// What:
///  A copy edited between its record and its install is kept and reported as a conflict,
///  in the words the wrapper says for it.
/// Why:
///   The commit has already landed,
///  so the person's own bytes are the only ones that may not be lost,
///  and a reader of the command must be told where they are.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // record; edit the copy; install; expect conflicted === ['kept.txt'] and the words on the diagnostic record
/// ```
#[test]
fn the_guard_keeps_a_copy_edited_between_the_record_and_the_install() {
    let root: PathBuf = fixture("worktree-completion-guard");
    let repo: PathBuf = repository(root.as_path(), "repo");
    std::fs::write(repo.join("kept.txt"), b"the bytes the policy read").expect("the copy");
    git(repo.as_path(), &["add", "--", "kept.txt"]);
    let corrected: String =
        crate::the_real_git_and_the_stand_ins_a_control_starts::a_blob_name_the_host_git_gives::blob_name_the_host_git_gives(
            repo.as_path(),
            root.join("corrected-kept.txt").as_path(),
            b"the bytes the policy read\n",
        );
    git(
        repo.as_path(),
        &[
            "update-index",
            "--cacheinfo",
            "100644",
            corrected.as_str(),
            "kept.txt",
        ],
    );
    let context: GitContext = git_context();
    let records: Vec<AddedPath> = selected_worktree_records(
        &context,
        repo.as_path(),
        repo.as_path(),
        repo.join(".git").join("index").as_path(),
        ObjectFormat::Sha1,
        &[InstallChange {
            path: b"kept.txt".to_vec(),
            mode: CandidateMode::Regular,
            original: Rc::from(b"the bytes the policy read".as_slice()),
            replacement: Rc::from(b"the bytes the policy read\n".as_slice()),
        }],
    )
    .expect("records");
    assert_eq!(
        records.len(),
        1,
        "the copy still holds the bytes the correction replaced: {records:?}"
    );
    // What: the edit the person makes while the commit completes.
    // Why:  it is neither the original nor the correction, so nothing may replace it.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // writeFileSync(join(repo, 'kept.txt'), 'an edit made while the commit completed');
    // ```
    let edit: &[u8] = b"an edit made while the commit completed";
    std::fs::write(repo.join("kept.txt"), edit).expect("the edit");
    let _before: Vec<String> = crate::waits_logs_names_and_checksums_used_everywhere::lines_printed_for_the_person::the_words_of_a_diagnostic_line_and_the_lines_this_thread_wrote::take_lines_written();
    let result: InstallResult =
        install_added_worktree_files(repo.as_path(), records.as_slice()).expect("install");
    // What: the lines this thread said during the install.
    // Why:  the person reads them on standard error, and this is the record a control can read.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const written = takeLinesWritten().join('\n');
    // ```
    let written: String = crate::waits_logs_names_and_checksums_used_everywhere::lines_printed_for_the_person::the_words_of_a_diagnostic_line_and_the_lines_this_thread_wrote::take_lines_written().join("\n");
    assert_eq!(
        result.rewritten,
        Vec::<Vec<u8>>::new(),
        "no copy is rewritten: {written}"
    );
    assert_eq!(
        result.conflicted,
        vec![b"kept.txt".to_vec()],
        "the edited copy is reported as one that changed: {written}"
    );
    assert_eq!(
        std::fs::read(repo.join("kept.txt")).expect("kept"),
        edit,
        "the person's bytes are kept"
    );
    assert!(
        written.contains(CHANGED_WHILE_COMPLETING),
        "the wrapper says what it did with the copy: {written}"
    );
    assert!(
        written.contains("kept.txt"),
        "the words name the copy: {written}"
    );
    remove(root.as_path());
}

//endregion

//region Every state a corrected copy can be in, judged and reported

/// What:
///  A commit name the fixture's gitlink entry holds.
///  Nothing reads it:
///  only the entry's mode decides what the record makes of the path.
/// Why:
///  `update-index --cacheinfo` wants a name of the right width,
///  and a gitlink's own name is a commit's.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const A_GITLINK_COMMIT = '1111111111111111111111111111111111111111';
/// ```
const A_GITLINK_COMMIT: &str = "1111111111111111111111111111111111111111";

/// What:
///  A named pipe at `path`,
///  which the kernel makes with `mkfifo(2)`.
/// Why:
///   A copy that was a FIFO is one of the states a worktree copy can be in,
///  and the install must judge it as a conflict without blocking on it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// mkfifo(path, 0o600);
/// ```
fn make_a_named_pipe(path: &Path) {
    use std::os::unix::ffi::OsStrExt as _;
    // The path as the NUL-terminated bytes `mkfifo` reads.
    let name: std::ffi::CString =
        std::ffi::CString::new(path.as_os_str().as_bytes()).expect("no NUL in a fixture path");
    // SAFETY: `name` is NUL-terminated and outlives the call.
    let made: libc::c_int = unsafe { libc::mkfifo(name.as_ptr(), 0o600) };
    assert_eq!(made, 0, "a named pipe at {}", path.display());
}

/// What:
///  Every state a corrected copy can be in is judged as it was,
///  and the paths that are rewritten and the paths that conflict are the ones the person is told about.
/// Why:
///   The record and the install are the two places a state is judged,
///  so a change to how the install reads the copy must leave both answers as they were:
///  a symbolic link,
///  a gitlink,
///  a path with no settled entry,
///  a missing copy,
///  a hard-linked copy and a named pipe are each left alone and never rewritten.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // prepare nine paths in nine states; records === ['plain.txt', 'later.txt']; install reports one rewritten and one conflict
/// ```
#[test]
fn each_state_a_corrected_copy_can_be_in_is_judged_and_reported() {
    let root: PathBuf = fixture("worktree-completion-states");
    let repo: PathBuf = repository(root.as_path(), "repo");
    // What: the two copies that are records, each holding the bytes the correction replaced.
    // Why:  one of them is edited after its record, so both lists the install answers are exercised.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // writeFileSync(join(repo, 'plain.txt'), 'plain'); writeFileSync(join(repo, 'later.txt'), 'later');
    // ```
    let recorded: [(&str, &[u8]); 2] = [("plain.txt", b"plain"), ("later.txt", b"later")];
    for (name, bytes) in recorded {
        std::fs::write(repo.join(name), bytes).expect("a copy of a corrected path");
    }
    // A copy that already holds the corrected bytes is left alone, without a record.
    std::fs::write(repo.join("done.txt"), b"done\n").expect("a completed copy");
    // A copy an edit changed, a copy a link replaced, a copy shared with another name, and a pipe where a file was.
    std::fs::write(repo.join("edited.txt"), b"an edit").expect("an edited copy");
    std::fs::write(repo.join("linked-target.txt"), b"linked").expect("an edited copy");
    std::os::unix::fs::symlink(repo.join("linked-target.txt"), repo.join("linked.txt"))
        .expect("a symbolic link where a copy was");
    std::fs::write(repo.join("hard.txt"), b"hard").expect("a shared copy");
    std::fs::hard_link(repo.join("hard.txt"), repo.join("hard-other.txt")).expect("a second name");
    make_a_named_pipe(repo.join("pipe.txt").as_path());
    // What: the corrected blob of every path the private index points at.
    // Why:  the record is made from the settled entry, so every path has one except the unmerged one and the gitlink.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const correctedOf = (name) => hashObjectWriteSync(`${name} corrected\n`);
    // ```
    let corrected_of = |name: &str| -> String {
        return crate::the_real_git_and_the_stand_ins_a_control_starts::a_blob_name_the_host_git_gives::blob_name_the_host_git_gives(
            repo.as_path(),
            root.join(format!("corrected-{name}")).as_path(),
            format!("{name} corrected\n").as_bytes(),
        );
    };
    // What: the changed paths whose index entries hold a corrected blob.
    // Why:  `plain.txt` and `later.txt` are the two whose copies still hold the bytes a correction replaced.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const correctionOf = (name, before) => ({ path: name, mode: 'regular', original: before, replacement: `${name} corrected\n` });
    // ```
    let mut changes: Vec<InstallChange> = Vec::new();
    for (name, bytes) in recorded {
        changes.push(InstallChange {
            path: name.as_bytes().to_vec(),
            mode: CandidateMode::Regular,
            original: Rc::from(bytes),
            replacement: Rc::from(format!("{name} corrected\n").into_bytes()),
        });
    }
    for name in [
        "done.txt",
        "edited.txt",
        "linked.txt",
        "hard.txt",
        "pipe.txt",
        "missing.txt",
    ] {
        changes.push(InstallChange {
            path: name.as_bytes().to_vec(),
            mode: CandidateMode::Regular,
            original: Rc::from(format!("{name} before").into_bytes()),
            replacement: Rc::from(format!("{name} corrected\n").into_bytes()),
        });
    }
    // The gitlink's correction: a submodule takes no corrected worktree copy at all.
    changes.push(InstallChange {
        path: b"sub".to_vec(),
        mode: CandidateMode::Gitlink,
        original: Rc::from(b"a gitlink".as_slice()),
        replacement: Rc::from(b"a gitlink\n".as_slice()),
    });
    // A path the index has no settled entry for at all.
    changes.push(InstallChange {
        path: b"unsettled.txt".to_vec(),
        mode: CandidateMode::Regular,
        original: Rc::from(b"unsettled".as_slice()),
        replacement: Rc::from(b"unsettled\n".as_slice()),
    });
    for (name, bytes) in recorded {
        // What: the blob of the bytes the copy holds, written into the object store.
        // Why:  a record names both blobs, and the store holds only what this control writes.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // hashObjectWriteSync(bytes);
        // ```
        let _original: String =
            crate::the_real_git_and_the_stand_ins_a_control_starts::a_blob_name_the_host_git_gives::blob_name_the_host_git_gives(
                repo.as_path(),
                root.join(format!("original-{name}")).as_path(),
                bytes,
            );
        git(
            repo.as_path(),
            &[
                "update-index",
                "--add",
                "--cacheinfo",
                "100644",
                corrected_of(name).as_str(),
                name,
            ],
        );
    }
    // `done.txt` also holds a corrected entry, and so do the states whose copies are not files at all.
    for name in [
        "done.txt",
        "edited.txt",
        "linked.txt",
        "hard.txt",
        "pipe.txt",
        "missing.txt",
    ] {
        git(
            repo.as_path(),
            &[
                "update-index",
                "--add",
                "--cacheinfo",
                "100644",
                corrected_of(name).as_str(),
                name,
            ],
        );
    }
    git(
        repo.as_path(),
        &[
            "update-index",
            "--add",
            "--cacheinfo",
            "160000",
            A_GITLINK_COMMIT,
            "sub",
        ],
    );
    let context: GitContext = git_context();
    let records: Vec<AddedPath> = selected_worktree_records(
        &context,
        repo.as_path(),
        repo.as_path(),
        repo.join(".git").join("index").as_path(),
        ObjectFormat::Sha1,
        changes.as_slice(),
    )
    .expect("records");
    // What: the paths the pass recorded, which are the two whose copies still held the bytes it replaced.
    // Why:  a record is what makes the install touch a copy, so this list is the first of the two judgements.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // expect(records.map((record) => record.path)).toEqual(['plain.txt', 'later.txt']);
    // ```
    let mut recorded_paths: Vec<Vec<u8>> = Vec::new();
    for record in &records {
        recorded_paths.push(record.path.clone());
    }
    assert_eq!(
        recorded_paths,
        vec![b"plain.txt".to_vec(), b"later.txt".to_vec()],
        "only the copies that still hold the bytes their correction replaced are recorded"
    );
    // The edit that lands between the record and the install, which makes the second judgement a conflict.
    std::fs::write(repo.join("later.txt"), b"an edit after the record").expect("the later edit");
    let installed: InstallResult =
        install_added_worktree_files(repo.as_path(), records.as_slice()).expect("install");
    assert_eq!(
        installed.rewritten,
        vec![b"plain.txt".to_vec()],
        "the one copy that still holds the bytes it replaced is rewritten"
    );
    assert_eq!(
        installed.conflicted,
        vec![b"later.txt".to_vec()],
        "the copy edited after its record is reported as one that changed"
    );
    // What: every state's own answer, after the install has run over all of them.
    // Why:  a copy the pass did not record must be left exactly as it was.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // expect(readFileSync(join(repo, 'done.txt'))).toEqual('done\n'); expect(isFifo(pipe)).toBe(true);
    // ```
    assert_eq!(
        std::fs::read(repo.join("plain.txt")).expect("rewritten"),
        b"plain.txt corrected\n",
        "the recorded copy holds the corrected bytes"
    );
    assert_eq!(
        std::fs::read(repo.join("done.txt")).expect("left alone"),
        b"done\n",
        "a copy that already held the corrected bytes is left alone"
    );
    assert_eq!(
        std::fs::read(repo.join("edited.txt")).expect("left alone"),
        b"an edit",
        "a copy somebody edited is kept"
    );
    assert_eq!(
        std::fs::read(repo.join("later.txt")).expect("left alone"),
        b"an edit after the record",
        "the copy edited after its record is kept"
    );
    assert!(
        std::fs::symlink_metadata(repo.join("linked.txt"))
            .expect("the link")
            .file_type()
            .is_symlink(),
        "a symbolic link where a copy was is left as a link"
    );
    {
        use std::os::unix::fs::FileTypeExt as _;
        assert!(
            std::fs::symlink_metadata(repo.join("pipe.txt"))
                .expect("the pipe")
                .file_type()
                .is_fifo(),
            "a named pipe is left as a pipe"
        );
    }
    {
        use std::os::unix::fs::MetadataExt as _;
        assert_eq!(
            std::fs::symlink_metadata(repo.join("hard.txt"))
                .expect("the shared copy")
                .nlink(),
            2,
            "a hard-linked copy keeps both of its names"
        );
    }
    assert!(
        !repo.join("missing.txt").exists(),
        "a corrected path with no copy gets none"
    );
    assert!(
        !repo.join("unsettled.txt").exists(),
        "a path the index has no settled entry for gets no copy"
    );
    remove(root.as_path());
}

//endregion

//region The installed bytes, and the tree, the index and the copy that must agree

/// What:
///  The bytes `a.txt` holds before its correction,
///  whose second line and whose end the correction changes.
/// Why:
///   A correction that only appended a newline would pass a reader that copied the file's head,
///  so this copy's middle differs too.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const A_BEFORE = bytes('alpha\nBETA\ngamma');
/// ```
const A_BEFORE: &[u8] = b"alpha\nBETA\ngamma";

/// What:
///  The bytes `a.txt` holds after its correction:
///  a lowercase second line and one final newline.
/// Why:
///  The installed copy must be exactly these,
///  at the middle and at the end.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const A_AFTER = bytes('alpha\nbeta\ngamma\n');
/// ```
const A_AFTER: &[u8] = b"alpha\nbeta\ngamma\n";

/// What:
///  The bytes `b.txt` holds before its correction,
///  whose end is already canonical.
/// Why:
///   This copy proves that a correction changing only the middle of a file reaches the worktree,
///  which a reader that rewrote only the last line would miss.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const B_BEFORE = bytes('x\ny\nz\n');
/// ```
const B_BEFORE: &[u8] = b"x\ny\nz\n";

/// What:
///  The bytes `b.txt` holds after its correction:
///  the same end,
///  and another middle.
/// Why:
///  The installed copy must be exactly these,
///  and the tree,
///  the index and the copy must agree on them.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const B_AFTER = bytes('x\nY\nz\n');
/// ```
const B_AFTER: &[u8] = b"x\nY\nz\n";

/// What:
///  The installed bytes are the correction's,
///  and the landed tree,
///  the real index and the worktree copy agree on them.
/// Why:
///   The bytes now travel from the pass that made them,
///  so a control must show that what the worktree receives is what the commit landed,
///  over corrections that change the middle of a file as well as its end.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // record; land the private index's tree; read the real index from the commit; install; expect write-tree === HEAD^{tree} === no diff
/// ```
#[test]
fn the_installed_bytes_are_the_corrected_ones_and_the_tree_the_index_and_the_copy_agree() {
    // What: the two corrections whose middles differ from the bytes they replace.
    // Why:  one changes its end too, and the other keeps its end, so neither half is untested.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const corrections = [['a.txt', A_BEFORE, A_AFTER], ['b.txt', B_BEFORE, B_AFTER]];
    // ```
    let corrections: [(&str, &[u8], &[u8]); 2] =
        [("a.txt", A_BEFORE, A_AFTER), ("b.txt", B_BEFORE, B_AFTER)];
    assert_ne!(
        &A_BEFORE[6..10],
        &A_AFTER[6..10],
        "the correction of a.txt changes a byte in the middle of the file"
    );
    assert_ne!(
        &B_BEFORE[2..3],
        &B_AFTER[2..3],
        "the correction of b.txt changes a byte in the middle of the file"
    );
    assert_eq!(
        B_BEFORE[B_BEFORE.len() - 1],
        b'\n',
        "b.txt already ends as the policy wants it, so only its middle is corrected"
    );
    let root: PathBuf = fixture("worktree-completion-bytes");
    let repo: PathBuf = repository(root.as_path(), "repo");
    for (name, before, _after) in corrections {
        std::fs::write(repo.join(name), before).expect("the bytes the policy read");
    }
    git(repo.as_path(), &["add", "--", "a.txt", "b.txt"]);
    git(
        repo.as_path(),
        &["commit", "--quiet", "--message=the bytes before"],
    );
    // The base the commit of the corrected tree is made against.
    let base: String = git_text(repo.as_path(), &["rev-parse", "HEAD"]);
    for (name, _before, after) in corrections {
        std::fs::write(repo.join(name), after).expect("the bytes the policy made");
    }
    // What: the private index, which a policy pass leaves holding each correction's blob.
    // Why:  the record and the landed tree are both read from it, and staging the corrected bytes
    //       stores them, which is what the pass's own two writes do.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // git(['add', '--', 'a.txt', 'b.txt']);
    // ```
    git(repo.as_path(), &["add", "--", "a.txt", "b.txt"]);
    for (name, before, _after) in corrections {
        std::fs::write(repo.join(name), before)
            .expect("the copy the policy read, back in the worktree");
    }
    let context: GitContext = git_context();
    // What: the corrections as the pass hands them over, which is where the install's bytes come from now.
    // Why:  the record is made from this list, and a fallback read would show as a missing correction here.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const changes = corrections.map(([name, before, after]) => ({ path: name, mode: 'regular', original: before, replacement: after }));
    // ```
    let mut changes: Vec<InstallChange> = Vec::new();
    for (name, before, after) in corrections {
        changes.push(InstallChange {
            path: name.as_bytes().to_vec(),
            mode: CandidateMode::Regular,
            original: Rc::from(before),
            replacement: Rc::from(after),
        });
    }
    let records: Vec<AddedPath> = selected_worktree_records(
        &context,
        repo.as_path(),
        repo.as_path(),
        repo.join(".git").join("index").as_path(),
        ObjectFormat::Sha1,
        changes.as_slice(),
    )
    .expect("records");
    assert_eq!(
        records.len(),
        corrections.len(),
        "every correction whose copy still holds its bytes is recorded: {records:?}"
    );
    // What: the landing, as real Git makes it: the private index's tree, a commit of it, and the real index from it.
    // Why:  the three names the control compares are the commit's tree, the index's tree and the worktree's bytes.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const landed = git(['write-tree']); git(['commit-tree', landed, '-p', base, '-m', 'corrected']); git(['update-ref', 'HEAD', commit]); git(['read-tree', commit]);
    // ```
    let landed: String = git_text(repo.as_path(), &["write-tree"]);
    // What: the commit Git makes of the private index's tree,
    // which takes its parent and its message with the only two words it has for them.
    // Why:  `commit-tree` refuses the long forms of both, so these stay the words Git documents.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // git(['commit-tree', landed, '-p', base, '-m', 'the corrected bytes']);
    // ```
    let commit: String = git_text(
        repo.as_path(),
        &[
            "commit-tree",
            landed.as_str(),
            "-p",
            base.as_str(),
            "-m",
            "the corrected bytes",
        ],
    );
    git(repo.as_path(), &["update-ref", "HEAD", commit.as_str()]);
    git(repo.as_path(), &["read-tree", commit.as_str()]);
    let installed: InstallResult =
        install_added_worktree_files(repo.as_path(), records.as_slice()).expect("install");
    let mut rewritten: Vec<Vec<u8>> = Vec::new();
    for (name, _before, _after) in corrections {
        rewritten.push(name.as_bytes().to_vec());
    }
    assert_eq!(
        installed.rewritten, rewritten,
        "every corrected copy is rewritten"
    );
    assert!(
        installed.conflicted.is_empty(),
        "no copy conflicts: {:?}",
        installed.conflicted
    );
    for (name, _before, after) in corrections {
        assert_eq!(
            std::fs::read(repo.join(name)).expect("the installed copy"),
            after,
            "{name} holds exactly the bytes the correction made"
        );
    }
    let index_tree: String = git_text(repo.as_path(), &["write-tree"]);
    let head_tree: String = git_text(repo.as_path(), &["rev-parse", "HEAD^{tree}"]);
    assert_eq!(
        index_tree, landed,
        "the real index the landing wrote holds the landed tree"
    );
    assert_eq!(
        head_tree, landed,
        "the commit that landed is the tree the private index held"
    );
    assert_eq!(
        git_text(
            repo.as_path(),
            &["status", "--porcelain", "--untracked-files=no"]
        ),
        "",
        "the worktree copy, the index and HEAD agree on every byte"
    );
    remove(root.as_path());
}

//endregion

//region What a replacement keeps and what an editor saves at the seam

/// What:
///  Give `path` the extended attribute `name` with `value`;
///  false when the filesystem refuses it.
/// Why:
///  A control that plants an attribute must know whether the filesystem can hold one,
///  so a refusal is reported as a control that did not run rather than as a defect.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // const planted = (path, name, value) => { try { setxattrSync(path, name, value); return true } catch { return false } };
/// ```
#[cfg(unix)]
fn set_attribute(
    path: &Path,
    name: &[u8],
    value: &[u8],
) -> bool {
    use std::ffi::CString;
    use std::os::unix::ffi::OsStrExt;
    let (Ok(name_text), Ok(path_text)) = (
        CString::new(name),
        CString::new(path.as_os_str().as_bytes()),
    ) else {
        return false;
    };
    // SAFETY: both strings are NUL-terminated and outlive the call; `value` holds `value.len()` initialised bytes.
    let result: libc::c_int = unsafe {
        libc::lsetxattr(
            path_text.as_ptr(),
            name_text.as_ptr(),
            value.as_ptr().cast(),
            value.len(),
            0,
        )
    };
    return result == 0;
}

/// What:
///  The value of the extended attribute `name` of `path`,
///  or nothing when it has none.
/// Why:
///  The control reads the person's data back from the same name and by the same rule the replacement uses.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // const attribute = (path, name) => { try { return getxattrSync(path, name) } catch { return undefined } };
/// ```
#[cfg(unix)]
fn attribute(
    path: &Path,
    name: &[u8],
) -> Option<Vec<u8>> {
    use std::ffi::CString;
    use std::os::unix::ffi::OsStrExt;
    let (Ok(name_text), Ok(path_text)) = (
        CString::new(name),
        CString::new(path.as_os_str().as_bytes()),
    ) else {
        return None;
    };
    // SAFETY: a null buffer with size 0 asks the system for the length of the value.
    let size: isize = unsafe {
        libc::lgetxattr(
            path_text.as_ptr(),
            name_text.as_ptr(),
            std::ptr::null_mut(),
            0,
        )
    };
    if size < 0 {
        return None;
    }
    let mut value: Vec<u8> = vec![0; usize::try_from(size).ok()?];
    // SAFETY: `value` holds `size` writable bytes.
    let read: isize = unsafe {
        libc::lgetxattr(
            path_text.as_ptr(),
            name_text.as_ptr(),
            value.as_mut_ptr().cast(),
            value.len(),
        )
    };
    if read < 0 {
        return None;
    }
    value.truncate(usize::try_from(read).ok()?);
    return Some(value);
}

/// What:
///  An access-control list granting a named account read access,
///  as the bytes the kernel stores under `system.posix_acl_access`.
/// Why:
///  A control that plants an access-control list must build exactly what the kernel checks,
///  so the replacement is shown to carry a list and not only a user attribute.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // const blob = pack('<I', 2) + [[1, 6, -1], [2, 4, 4321], [4, 4, -1], [0x10, 4, -1], [0x20, 0, -1]].map(([tag, perm, id]) => pack('<HHI', tag, perm, id)).join('');
/// ```
#[cfg(unix)]
fn access_list() -> Vec<u8> {
    let mut blob: Vec<u8> = u32::to_le_bytes(2).to_vec();
    let entries: [(u16, u16, u32); 5] = [
        (0x01, 0o6, u32::MAX),
        (0x02, 0o4, 4321),
        (0x04, 0o4, u32::MAX),
        (0x10, 0o4, u32::MAX),
        (0x20, 0o0, u32::MAX),
    ];
    for (tag, permission, identifier) in entries {
        blob.extend_from_slice(u16::to_le_bytes(tag).as_slice());
        blob.extend_from_slice(u16::to_le_bytes(permission).as_slice());
        blob.extend_from_slice(u32::to_le_bytes(identifier).as_slice());
    }
    return blob;
}

/// What:
///  Change `path`'s group to `gid` without changing its owner.
/// Why:
///  The replacement's group is tested against a group the account belongs to and not its effective group.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// chown(path, -1, gid);
/// ```
#[cfg(unix)]
fn change_group(
    path: &Path,
    gid: u32,
) -> bool {
    use std::ffi::CString;
    use std::os::unix::ffi::OsStrExt;
    let path_text: CString = CString::new(path.as_os_str().as_bytes()).expect("path without a NUL");
    // SAFETY: the path is NUL-terminated and outlives the call.
    let changed: libc::c_int =
        unsafe { libc::chown(path_text.as_ptr(), u32::MAX, gid as libc::gid_t) };
    return changed == 0;
}

/// What:
///  A replacement keeps the file's extended attribute,
///  access-control list,
///  group and every permission bit including the set-user-id,
///  set-group-id and sticky bits.
/// Why:
///  A file's attributes,
///  group and special bits are data no commit holds,
///  and a replacement that dropped them would change who may read or run the file.
///  The file is given a second group only where this account belongs to one a file can hold;
///  without one the group it already has and every permission bit are still planted and checked.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // plant xattr, ACL and 0o7755; give it a second group when the account has one; record; install; expect all of them on the rewritten copy
/// ```
#[cfg(unix)]
#[test]
fn replacement_keeps_attributes_access_lists_group_and_special_mode_bits() {
    use std::os::unix::fs::{
        MetadataExt,
        PermissionsExt,
    };
    let root: PathBuf = fixture("worktree-completion-kept-metadata");
    let repo: PathBuf = repository(root.as_path(), "repo");
    let attribute_path: PathBuf = repo.join("attribute.txt");
    let access_path: PathBuf = repo.join("access.txt");
    let group_path: PathBuf = repo.join("group.txt");
    for path in [
        attribute_path.as_path(),
        access_path.as_path(),
        group_path.as_path(),
    ] {
        std::fs::write(path, b"old").expect("original copy");
    }
    let draft: &[u8] = b"user.draft";
    let draft_value: &[u8] = b"only-copy-of-draft";
    let attribute_planted: bool = set_attribute(attribute_path.as_path(), draft, draft_value);
    if !attribute_planted {
        eprintln!(
            "XATTR CONTROL NOT RUN: this filesystem refuses user extended attributes ({})",
            std::io::Error::last_os_error()
        );
    }
    let list: Vec<u8> = access_list();
    let access_planted: bool = set_attribute(
        access_path.as_path(),
        b"system.posix_acl_access",
        list.as_slice(),
    );
    if !access_planted {
        eprintln!(
            "ACL CONTROL NOT RUN: this filesystem refuses an access-control list ({})",
            std::io::Error::last_os_error()
        );
    }
    let mut groups: [libc::gid_t; 32] = [0; 32];
    // SAFETY: `getgroups` writes at most 32 ids into the array the caller owns.
    let counted: libc::c_int = unsafe { libc::getgroups(32, groups.as_mut_ptr()) };
    assert!(counted >= 0, "the group list cannot be read");
    let effective_group: u32 = unsafe { libc::getegid() };
    // What: The group the fixture file must start in, whether this account can give it a second one or not.
    // Why:  The replacement is checked against the group the file really held, so a control without a second group still checks its own.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // let planted_gid: number = effective_group;
    // ```
    let mut planted_gid: u32 = effective_group;
    let mut other_group: Option<u32> = None;
    for candidate in groups[..usize::try_from(counted).expect("a count")]
        .iter()
        .copied()
    {
        if candidate == effective_group {
            continue;
        }
        if change_group(group_path.as_path(), candidate) {
            other_group = Some(candidate);
            planted_gid = candidate;
            break;
        }
    }
    let group_planted: bool = match other_group {
        Some(_gid) => true,
        None => {
            eprintln!(
                "GROUP CONTROL NOT RUN: this process belongs to no other group a file of its own can have"
            );
            false
        }
    };
    // What: Give the fixture file its executable and special permission bits, including set-user-id, set-group-id and sticky.
    // Why:  The file's record names Git mode 100755, and the inspection keeps a copy whose owner-execute bit disagrees with that mode, so the bits are planted even where the group control did not run.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // chmod(group_path, 0o7755);
    // ```
    std::fs::set_permissions(
        group_path.as_path(),
        std::fs::Permissions::from_mode(0o7755),
    )
    .expect("special bits");
    let owner_before: u32 = std::fs::metadata(group_path.as_path())
        .expect("group metadata")
        .uid();
    let planted: std::fs::Metadata =
        std::fs::metadata(group_path.as_path()).expect("group metadata");
    assert_eq!(
        planted.gid(),
        planted_gid,
        "the fixture file starts in the group it was planted with"
    );
    if group_planted {
        assert_eq!(
            planted.gid(),
            other_group.expect("the chosen group"),
            "the fixture file starts in the other group"
        );
    }
    assert_eq!(
        planted.permissions().mode() & 0o7777,
        0o7755,
        "the fixture file starts with every permission bit"
    );
    let records: Vec<AddedPath> = vec![
        record(repo.as_path(), "attribute.txt", b"old", b"new\n", "100644"),
        record(repo.as_path(), "access.txt", b"old", b"new\n", "100644"),
        record(repo.as_path(), "group.txt", b"old", b"new\n", "100755"),
    ];
    let installed: InstallResult =
        install_added_worktree_files(repo.as_path(), records.as_slice()).expect("install");
    assert_eq!(
        installed.rewritten.len(),
        records.len(),
        "every copy is rewritten: {installed:?}"
    );
    assert!(
        installed.conflicted.is_empty(),
        "no copy conflicts: {installed:?}"
    );
    for path in [
        attribute_path.as_path(),
        access_path.as_path(),
        group_path.as_path(),
    ] {
        assert_eq!(
            std::fs::read(path).expect("rewritten copy"),
            b"new\n",
            "{} holds the corrected bytes",
            path.display()
        );
    }
    if attribute_planted {
        assert_eq!(
            attribute(attribute_path.as_path(), draft),
            Some(draft_value.to_vec()),
            "the extended attribute survived"
        );
    }
    if access_planted {
        assert_eq!(
            attribute(access_path.as_path(), b"system.posix_acl_access"),
            Some(list),
            "the access-control list survived"
        );
    }
    let metadata: std::fs::Metadata =
        std::fs::metadata(group_path.as_path()).expect("group metadata");
    assert_eq!(
        metadata.gid(),
        planted_gid,
        "the replacement kept the file's group"
    );
    assert_eq!(
        metadata.uid(),
        owner_before,
        "the replacement kept the file's owner"
    );
    assert_eq!(
        metadata.permissions().mode() & 0o7777,
        0o7755,
        "the replacement kept every permission bit"
    );
    remove(root.as_path());
}

/// What:
///  An edit saved between the last look and the exchange,
///  in place or by renaming a new file over the path,
///  is still there after the install reports the copy kept.
/// Why:
///  The commit has already landed,
///  so no edit may be lost in the seam between the check and the replacement.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // BETWEEN_LAST_LOOK_AND_EXCHANGE = (path) => { writeFileSync(path, edit) }; install(...); expect(readFileSync(path)).toBe(edit)
/// ```
#[cfg(unix)]
#[test]
fn an_edit_saved_at_the_seam_between_the_last_look_and_the_exchange_survives() {
    let root: PathBuf = fixture("worktree-completion-seam");
    let repo: PathBuf = repository(root.as_path(), "repo");
    std::fs::write(repo.join("in-place.txt"), b"old").expect("original in-place copy");
    std::fs::write(repo.join("renamed.txt"), b"old").expect("original renamed copy");
    let records: Vec<AddedPath> = vec![
        record(repo.as_path(), "in-place.txt", b"old", b"new\n", "100644"),
        record(repo.as_path(), "renamed.txt", b"old", b"new\n", "100644"),
    ];
    let _before: Vec<String> = crate::waits_logs_names_and_checksums_used_everywhere::lines_printed_for_the_person::the_words_of_a_diagnostic_line_and_the_lines_this_thread_wrote::take_lines_written();
    super::super::worktree_completion_replacement_state::BETWEEN_LAST_LOOK_AND_EXCHANGE.with(
        |hook| {
            *hook.borrow_mut() = Some(Box::new(move |destination: &Path| {
                if destination.ends_with("in-place.txt") {
                    std::fs::write(destination, b"an edit at the seam").expect("edit in place");
                } else if destination.ends_with("renamed.txt") {
                    let beside: PathBuf = destination.with_file_name("rename-editor.tmp");
                    std::fs::write(&beside, b"an edit by rename at the seam").expect("editor temp");
                    std::fs::rename(&beside, destination).expect("editor rename");
                }
            }));
        },
    );
    let installed: InstallResult =
        install_added_worktree_files(repo.as_path(), records.as_slice()).expect("install");
    super::super::worktree_completion_replacement_state::BETWEEN_LAST_LOOK_AND_EXCHANGE
        .with(|hook| *hook.borrow_mut() = None);
    let written: String = crate::waits_logs_names_and_checksums_used_everywhere::lines_printed_for_the_person::the_words_of_a_diagnostic_line_and_the_lines_this_thread_wrote::take_lines_written().join("\n");
    assert_eq!(
        installed.rewritten,
        Vec::<Vec<u8>>::new(),
        "the edited copies are not rewritten: {written}"
    );
    assert_eq!(
        installed.conflicted,
        vec![b"in-place.txt".to_vec(), b"renamed.txt".to_vec()],
        "both seam edits are reported as kept: {written}"
    );
    assert_eq!(
        std::fs::read(repo.join("in-place.txt")).expect("in-place copy"),
        b"an edit at the seam",
        "the edit written in place at the seam survived: {written}"
    );
    assert_eq!(
        std::fs::read(repo.join("renamed.txt")).expect("renamed copy"),
        b"an edit by rename at the seam",
        "the edit renamed over the path at the seam survived: {written}"
    );
    for entry in std::fs::read_dir(repo.as_path()).expect("list") {
        let name: String = entry
            .expect("entry")
            .file_name()
            .to_string_lossy()
            .into_owned();
        assert!(!name.starts_with(".cli-git-added-"), "{name}");
    }
    remove(root.as_path());
}

/// What:
///  A filesystem without the exchange keeps the person's copy untouched
///  and the install reports it as kept instead of refusing the commit.
/// Why:
///  An install that cannot keep its replacement exactly keeps the copy as the person left it,
///  and the commit has already landed.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // refuseExchange = true; install(...); expect(file).toBe('old'); expect(result.conflicted).toEqual(['kept.txt']); expect(warn).toContain('edit was kept')
/// ```
#[cfg(unix)]
#[test]
fn a_filesystem_without_exchange_keeps_the_copy_and_says_it_was_kept() {
    let root: PathBuf = fixture("worktree-completion-no-exchange");
    let repo: PathBuf = repository(root.as_path(), "repo");
    std::fs::write(repo.join("kept.txt"), b"old").expect("original copy");
    let records: Vec<AddedPath> = vec![record(
        repo.as_path(),
        "kept.txt",
        b"old",
        b"new\n",
        "100644",
    )];
    let _before: Vec<String> = crate::waits_logs_names_and_checksums_used_everywhere::lines_printed_for_the_person::the_words_of_a_diagnostic_line_and_the_lines_this_thread_wrote::take_lines_written();
    super::super::worktree_completion_replacement_state::THE_FILESYSTEM_REFUSES_EXCHANGE
        .with(|flag| flag.set(true));
    let installed: InstallResult =
        install_added_worktree_files(repo.as_path(), records.as_slice()).expect("not refused");
    super::super::worktree_completion_replacement_state::THE_FILESYSTEM_REFUSES_EXCHANGE
        .with(|flag| flag.set(false));
    let written: String = crate::waits_logs_names_and_checksums_used_everywhere::lines_printed_for_the_person::the_words_of_a_diagnostic_line_and_the_lines_this_thread_wrote::take_lines_written().join("\n");
    assert_eq!(
        installed.rewritten,
        Vec::<Vec<u8>>::new(),
        "nothing was replaced: {written}"
    );
    assert_eq!(
        installed.conflicted,
        vec![b"kept.txt".to_vec()],
        "the copy is reported as kept: {written}"
    );
    assert_eq!(
        std::fs::read(repo.join("kept.txt")).expect("kept copy"),
        b"old",
        "the copy stays as the person left it"
    );
    assert!(
        written.contains("your edit was kept"),
        "the wrapper says the copy was kept: {written}"
    );
    assert!(
        written.contains("kept.txt"),
        "the words name the copy: {written}"
    );
    for entry in std::fs::read_dir(repo.as_path()).expect("list") {
        let name: String = entry
            .expect("entry")
            .file_name()
            .to_string_lossy()
            .into_owned();
        assert!(!name.starts_with(".cli-git-added-"), "{name}");
    }
    remove(root.as_path());
}

/// What:
///  An attribute this account may not set keeps the person's copy untouched
///  and the install reports it as kept instead of refusing the commit.
/// Why:
///  Dropping the attribute would delete data no commit holds,
///  so the replacement is never installed and the copy stays as the person left it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // cannotSetAttribute = true; install(...); expect(file).toBe('old'); expect(result.conflicted).toEqual(['kept.txt']); expect(warn).toContain('edit was kept')
/// ```
#[cfg(unix)]
#[test]
fn an_attribute_this_account_may_not_set_keeps_the_copy_and_says_it_was_kept() {
    let root: PathBuf = fixture("worktree-completion-no-attribute");
    let repo: PathBuf = repository(root.as_path(), "repo");
    std::fs::write(repo.join("kept.txt"), b"old").expect("original copy");
    let records: Vec<AddedPath> = vec![record(
        repo.as_path(),
        "kept.txt",
        b"old",
        b"new\n",
        "100644",
    )];
    let _before: Vec<String> = crate::waits_logs_names_and_checksums_used_everywhere::lines_printed_for_the_person::the_words_of_a_diagnostic_line_and_the_lines_this_thread_wrote::take_lines_written();
    super::super::worktree_completion_replacement_state::THE_ACCOUNT_CANNOT_SET_AN_ATTRIBUTE
        .with(|flag| flag.set(true));
    let installed: InstallResult =
        install_added_worktree_files(repo.as_path(), records.as_slice()).expect("not refused");
    super::super::worktree_completion_replacement_state::THE_ACCOUNT_CANNOT_SET_AN_ATTRIBUTE
        .with(|flag| flag.set(false));
    let written: String = crate::waits_logs_names_and_checksums_used_everywhere::lines_printed_for_the_person::the_words_of_a_diagnostic_line_and_the_lines_this_thread_wrote::take_lines_written().join("\n");
    assert_eq!(
        installed.rewritten,
        Vec::<Vec<u8>>::new(),
        "nothing was replaced: {written}"
    );
    assert_eq!(
        installed.conflicted,
        vec![b"kept.txt".to_vec()],
        "the copy is reported as kept: {written}"
    );
    assert_eq!(
        std::fs::read(repo.join("kept.txt")).expect("kept copy"),
        b"old",
        "the copy stays as the person left it"
    );
    assert!(
        written.contains("your edit was kept"),
        "the wrapper says the copy was kept: {written}"
    );
    assert!(
        written.contains("kept.txt"),
        "the words name the copy: {written}"
    );
    for entry in std::fs::read_dir(repo.as_path()).expect("list") {
        let name: String = entry
            .expect("entry")
            .file_name()
            .to_string_lossy()
            .into_owned();
        assert!(!name.starts_with(".cli-git-added-"), "{name}");
    }
    remove(root.as_path());
}

//endregion
