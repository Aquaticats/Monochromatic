//! Controls for added-path worktree completion on disposable worktrees.

use super::*;
/// The mode a correction carries, which decides whether its copy is recorded at all.
use crate::candidate_object::CandidateMode;
/// The child that runs a control's body in a process of its own, and the program that runs it.
use crate::child_test_process::{
    ChildTest,
    ProgramRunningTheTest,
    passed,
};
/// The reading that makes the completion records of a pass.
use crate::commit_worktree_records::selected_worktree_records;
/// The correction a fix hands its install.
use crate::direct_fix_install::InstallChange;
/// The object format a repository names its blobs under.
use crate::repo_read_layout::ObjectFormat;
/// The tracer a control counts syscalls with, and the rule that a run without one fails rather than passes.
use crate::strace_the_controls_run_under::{
    strace_available_or_acknowledged,
    strace_program,
};
use crate::test_support::{
    fixture,
    git,
    git_context,
    git_text,
    remove,
    repository,
};
/// The Git context the production runners take.
use crate::transaction_git::GitContext;
use crate::worktree_completion_file_inspection::{
    identity_of,
    open_nonblocking,
};
/// `Rc<T>` is a shared, read-only handle to bytes no step may change.
use std::rc::Rc;

/// A record for `path` moving from `original` to `intended` content.
fn record(
    repo: &Path,
    path: &str,
    original: &[u8],
    intended: &[u8],
    git_mode: &str,
) -> AddedPath {
    let original_oid: String = hash(repo, original);
    let intended_oid: String = hash(repo, intended);
    return AddedPath {
        path: path.as_bytes().to_vec(),
        git_mode: String::from(git_mode),
        original_oid,
        intended_oid,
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
    assert!(
        replace_worktree_file(file.as_path(), b"new", "100755", b"old", &identity)
            .expect("replace")
    );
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
    assert!(
        !replace_worktree_file(file.as_path(), b"new", "100755", b"old", &stale).expect("stale")
    );
    assert_eq!(std::fs::read(&file).expect("kept"), b"old");
    std::fs::write(&file, b"edited").expect("edited");
    assert!(
        !replace_worktree_file(file.as_path(), b"new", "100755", b"old", &identity)
            .expect("edited")
    );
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
            "100644",
            b"old",
            &identity
        )
        .is_err()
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
    let context: crate::transaction_git::GitContext = git_context();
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
    let result: InstallResult = install_added_worktree_files(
        &context,
        repo.as_path(),
        repo.as_path(),
        records.as_slice(),
        None,
    )
    .expect("install");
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
        install_added_worktree_files(&context, repo.as_path(), repo.as_path(), &[], None)
            .expect("nothing"),
        InstallResult::default()
    );
    // An object Git cannot supply fails the completion.
    let mut missing: AddedPath = records[0].clone();
    missing.intended_oid = String::from("0000000000000000000000000000000000000001");
    assert!(
        install_added_worktree_files(&context, repo.as_path(), repo.as_path(), &[missing], None)
            .is_err()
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
    ///   One path would not tell "one read per copy" from "one read for the whole install".
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// const PATHS = ['a.txt', 'b.txt', 'c.txt'];
    /// ```
    const PATHS: [&str; 3] = ["a.txt", "b.txt", "c.txt"];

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
    ///   That arm is the object-reader count, and a run that asks fails here.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// const REFUSED = 'CLI_GIT_WORKTREE_COMPLETION_READ_COUNT_REFUSED';
    /// ```
    const REFUSED: &str = "CLI_GIT_WORKTREE_COMPLETION_READ_COUNT_REFUSED";

    /// What:
    ///  The variable that names the repository whose install runs and whose opens are counted.
    /// Why:
    ///   That arm is the read count, and an install that reads a copy twice shows here.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// const COUNTED = 'CLI_GIT_WORKTREE_COMPLETION_READ_COUNT_COUNTED';
    /// ```
    const COUNTED: &str = "CLI_GIT_WORKTREE_COMPLETION_READ_COUNT_COUNTED";

    /// What:
    ///  The file the child writes what it reached into, for the parent to judge.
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
    ///   The two arms ask Git different things, so each count is read from a file of its own.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// const STARTS = 'git-starts.log';
    /// ```
    const STARTS: &str = "git-starts.log";

    /// What:
    ///  The file `strace` writes one line per traced system call into.
    /// Why:
    ///   The count of the opens of a copy is read from here, and from nothing of the code under test.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// const OPENS = 'opens.log';
    /// ```
    const OPENS: &str = "opens.log";

    /// What:
    ///  How many times one corrected copy is opened over the whole commit:
    ///  once when its record is made, and once when it is installed.
    /// Why:
    ///   A second open inside the install is the read this round removes,
    ///  and an open is where a whole read of the copy starts.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// const OPENS_PER_COPY = 2;
    /// ```
    const OPENS_PER_COPY: usize = 2;

    /// What:
    ///  The name this control has in the test binary, which its own child is started on.
    /// Why:
    ///   A child started on any other name runs nothing and passes.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// const CONTROL = 'worktree::worktree_completion::tests::a_commit_reads_each_corrected_copy_once::the_install_reads_each_corrected_copy_once_and_asks_no_object_reader';
    /// ```
    const CONTROL: &str = "worktree::worktree_completion::tests::a_commit_reads_each_corrected_copy_once::the_install_reads_each_corrected_copy_once_and_asks_no_object_reader";

    /// What:
    ///  The bytes the policy read for `path`, which its worktree copy still holds.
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
    ///  The bytes the policy made for `path`, which its private index entry holds.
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
    ///  One correction per path of the fixture, as a policy pass hands them to the commit.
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
    ///  A repository of this control's fixture, holding the three copies the policy read
    ///  and a private index that holds their corrected blobs.
    /// Why:
    ///   Both arms start from the same shape, and only their stand-in Git differs.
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
            real_git = crate::test_support::REAL_GIT,
        );
        crate::test_support::executable(shim.as_path(), script.as_bytes());
        // What: the context whose Git is the stand-in, with the in-process readers off.
        // Why:  an in-process reader would answer the listing without a start, and the count is of the starts.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const context = { realGit: shim, overlay: [...isolatedOverlay(), ...switchOff()], globalPrefix: [], commonDir: workspace };
        // ```
        let context: GitContext = GitContext {
            real_git: shim,
            overlay: crate::test_support::isolated_overlay()
                .into_iter()
                .chain(crate::repo_read_hook::switch_off())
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
            step_record: crate::current_step_record::CurrentStepRecord::nothing(),
        };
        // The pair is the context and the log the parent reads the starts from.
        return (context, log);
    }

    /// What:
    ///  One arm's worth of a pass:
    ///  the records of a repository's corrections, and their install.
    /// Why:
    ///  Both arms run the same steps, and only their stand-in Git differs.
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
                match install_added_worktree_files(
                    context,
                    repository_root,
                    repository_root,
                    records.as_slice(),
                    None,
                ) {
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
    ///  The body the child runs: both arms, in a process of its own.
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
    ///  and the whole commit asks Git once, for the settled entries.
    /// Why:
    ///   The pass holds both the original bytes and the corrected bytes,
    ///  so an install that reads them again from Git and opens each copy a third time pays for bytes it was handed.
    ///  Both counts are taken outside the code under test:
    ///  a stand-in Git that logs every start and refuses the object reader, and the tracer's lines for the opens.
    ///  The opens are counted on the arm whose install runs, because an arm that was refused never inspects a copy.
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
        let refused_starts: Vec<String> = crate::recording_git::recorded_starts(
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
///  copied from the `WorktreeFileState::Conflict` arm of
///  `src/native/worktree/worktree_completion.rs`.
/// Why:
///   The person reads this sentence, so a round that changes how the copy is read keeps it word for word.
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
///   The commit has already landed, so the person's own bytes are the only ones that may not be lost,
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
    let corrected: String = crate::a_blob_name_the_host_git_gives::blob_name_the_host_git_gives(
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
    let _before: Vec<String> = crate::diagnostic_log::take_lines_written();
    let result: InstallResult = install_added_worktree_files(
        &context,
        repo.as_path(),
        repo.as_path(),
        records.as_slice(),
        None,
    )
    .expect("install");
    // What: the lines this thread said during the install.
    // Why:  the person reads them on standard error, and this is the record a control can read.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const written = takeLinesWritten().join('\n');
    // ```
    let written: String = crate::diagnostic_log::take_lines_written().join("\n");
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
