//! What:
//!  Fixtures shared by the controls of the cheap-worktree ladder:
//! a main checkout that is a btrfs subvolume with two commits,
//! aged files and an ignored directory,
//! its identity,
//! and a plan for a destination beside it.
//! Why:
//!  Every rung starts from a clean subvolume source whose index is provably unchanged,
//! which needs files older than the index;
//! building it once keeps the controls about the rung and not about the fixture.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! const repo = await subvolumeRepository(root); const identity = mainIdentity(repo);
//! ```

use crate::linux_file_and_disk_calls::fast_copies_and_swaps_on_linux::btrfs_folder_copy_calls::subvolume_create_at;
use crate::reading_what_git_saved_on_disk::reading_and_writing_the_index_file_of_git::subvolume_index_bytes::walk_entries;
use crate::waits_logs_names_and_checksums_used_everywhere::sha_1_and_sha_256_of_bytes::sha_1_and_sha_256::{
    sha1,
    sha256,
};
use monochromatic_disposable_test_folders::folders_child_processes_and_sinks_a_test_throws_away::disposable_test_folders::age;
use monochromatic_git_policy_test_fixtures::the_fixtures_a_git_policy_test_starts::git_fixtures_shared_by_the_controls::fixture_git_commands::with_no_account_setting::{
    git,
    git_output,
};
use crate::running_the_real_git_program::the_repository_locations_and_worktree_command_plans_of_one_command::worktree_command_facts::AddPlan;
use crate::running_the_real_git_program::the_repository_locations_and_worktree_command_plans_of_one_command::worktree_identity::WorktreeIdentity;
use std::os::unix::fs::MetadataExt;
use std::path::{
    Path,
    PathBuf,
};
use std::time::{
    Duration,
    SystemTime,
    UNIX_EPOCH,
};

/// Write a tracked file with its parents and age it.
pub(crate) fn tracked(
    repo: &Path,
    relative: &str,
    content: &[u8],
) {
    let path: PathBuf = repo.join(relative);
    std::fs::create_dir_all(path.parent().expect("parent")).expect("directories");
    std::fs::write(path.as_path(), content).expect("tracked file");
    age(path.as_path());
}

/// What:
///  A tracked file of `bytes` zero bytes,
/// written sparse so a fixture can be above the clone rung's size limit without holding the bytes.
/// Why:
///   The size limit sums what the index records for each tracked file,
/// and a control that reaches a rung must be above it;
/// a sparse file costs the fixture nothing on disk and Git still records its length,
///  and the length is derived from the limit so no control carries a stale number
///  (`AGENTS.md`,
///  rule `MGN`).
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const file = createFile(repo + '/' + name); file.truncate(bytes);
/// ```
pub(crate) fn tracked_sparse(
    repo: &Path,
    name: &str,
    bytes: u64,
) {
    let path: PathBuf = repo.join(name);
    std::fs::create_dir_all(path.parent().expect("parent")).expect("directories");
    let file: std::fs::File = std::fs::File::create(path.as_path()).expect("the sparse file");
    file.set_len(bytes).expect("the sparse file's length");
}

/// What:
///  A sparse tracked anchor whose size lifts a clean fixture's mean tracked file above the clone rung's edge.
/// Why:
///   A clean source is cloned only when its tracked files average at least the rung's mean edge,
/// and a control's fixture holds a few dozen bytes a file,
/// so a fixture that must reach the clone rung sits above the edge on purpose
/// (`worktree_clone_rung_limits::the_safest_mean_tracked_file`),
/// the higher of the two measured edges.
/// The anchor is a tenth above the edge per path,
/// so a path a control adds later cannot pull the mean under it,
/// and it derives its size from the constant rather than carrying a stale number
/// (`AGENTS.md`,
///  rule `MGN`).
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const file = createFile(repo + '/' + name); file.truncate(Math.ceil(edge * 1.1) * (paths + 1));
/// ```
pub(crate) fn tracked_above_the_mean_edge(
    repo: &Path,
    name: &str,
    paths: u64,
) {
    let edge: u64 = crate::extra_working_folders_for_one_project::making_a_worktree_quickly::worktree_clone_rung_limits::the_safest_mean_tracked_file();
    let per_path: u64 = edge + edge / 10;
    tracked_sparse(repo, name, per_path.saturating_mul(paths + 1));
    // Aged, so the clean check proves the anchor instead of calling it racy and making the whole source one with changes.
    age(repo.join(name).as_path());
}

/// Commit everything and refresh the index so every entry is provably unchanged.
pub(crate) fn commit_all(
    repo: &Path,
    message: &str,
) {
    git(repo, &["add", "--all"]);
    git(
        repo,
        &["commit", "--quiet", format!("--message={message}").as_str()],
    );
    git(repo, &["update-index", "--refresh"]);
}

/// A main checkout that is a subvolume with two commits:
/// the first holds `old.txt`,
/// `shared.txt` and `src/deep/leaf.txt`,
///  the second changes `shared.txt`,
/// adds `new/added.txt` and deletes `old.txt`;
/// `ignored/pkg/index.js` is ignored state.
pub(crate) fn subvolume_repository(root: &Path) -> PathBuf {
    let repo: PathBuf = root.join("repo");
    subvolume_create_at(repo.as_path()).expect("repository subvolume");
    git(
        repo.as_path(),
        &["init", "--quiet", "--initial-branch=main"],
    );
    tracked(repo.as_path(), ".gitignore", b"ignored/\n");
    tracked(repo.as_path(), "old.txt", b"old\n");
    tracked(repo.as_path(), "shared.txt", b"first\n");
    tracked(repo.as_path(), "src/deep/leaf.txt", &vec![b'x'; 5_000]);
    commit_all(repo.as_path(), "first");
    std::fs::remove_file(repo.join("old.txt")).expect("delete");
    tracked(repo.as_path(), "shared.txt", b"second, longer\n");
    tracked(repo.as_path(), "new/added.txt", b"added\n");
    commit_all(repo.as_path(), "second");
    std::fs::create_dir_all(repo.join("ignored/pkg")).expect("ignored directory");
    std::fs::write(repo.join("ignored/pkg/index.js"), b"module.exports = 1;\n")
        .expect("ignored file");
    return std::fs::canonicalize(repo).expect("canonical");
}

/// The identity of the main worktree at `repo`.
pub(crate) fn main_identity(repo: &Path) -> WorktreeIdentity {
    return WorktreeIdentity::MainWorktree {
        common_dir: repo.join(".git"),
        git_dir: repo.join(".git"),
        worktree_root: repo.to_path_buf(),
    };
}

/// A plan for a destination,
/// with the insertion point after `worktree add`,
/// for the add Git reads as `git worktree add -b topic <destination>`:
/// a new branch,
/// so the commit-ish is resolved by `rev-parse` and no local branch is preferred.
pub(crate) fn plan_to(destination: PathBuf) -> AddPlan {
    return plan_to_at(destination, None);
}

/// `plan_to` with the commit-ish the person named,
/// so a control can add a worktree at a tree that differs from the source's `HEAD`.
/// The plan says `-b` too,
/// because that is the add the fixture's own Git run makes:
/// `git worktree add --no-checkout -b topic ../topic <commit-ish>`.
pub(crate) fn plan_to_at(
    destination: PathBuf,
    target: Option<&str>,
) -> AddPlan {
    return AddPlan {
        destination,
        insert_at: 2,
        quiet: false,
        target: target.map(|named| return std::ffi::OsString::from(named)),
        checks_out_a_branch: false,
    };
}

/// A plan for the add Git reads as `git worktree add <destination>`:
/// no commit-ish,
/// no `-b` and no `--detach`,
/// so Git checks out the branch the destination is named after when that branch exists,
/// and starts at `HEAD` when it does not.
pub(crate) fn plan_naming_no_commit(destination: PathBuf) -> AddPlan {
    return AddPlan {
        destination,
        insert_at: 2,
        quiet: false,
        target: None,
        checks_out_a_branch: true,
    };
}

/// A plan for the add Git reads as `git worktree add <destination> <commit-ish>`:
/// no `-b` and no `--detach`,
/// so a local branch the commit-ish names is the branch Git checks out.
pub(crate) fn plan_naming_a_commit(
    destination: PathBuf,
    commit_ish: &str,
) -> AddPlan {
    return AddPlan {
        destination,
        insert_at: 2,
        quiet: false,
        target: Some(std::ffi::OsString::from(commit_ish)),
        checks_out_a_branch: true,
    };
}

/// The modification time every fixture that hides an edit gives its file:
/// a whole second in the past,
/// so the entry is not racy against the index file.
pub(crate) const HIDDEN_EDIT_SECONDS: u64 = 1_577_934_245;

/// What:
///  The nanosecond part of that modification time the index records,
/// and the one the edit gives the file.
/// Why:
///   The difference between the recorded state and the edited one is the fixture's own,
/// stated instead of left to the clock:
/// this file system stamps a write from the kernel's coarse clock,
/// which advances in steps of about a millisecond,
/// so two writes of a control's own land on one stamp whenever they fall in one step
///  (`doc/troubleshooting/openzfs-file-times-advance-in-one-millisecond-steps.md`).
/// Git's stat check compares the second of the modification time and not its nanoseconds,
/// so an edit that keeps the second is still one
///  that check cannot see.
pub(crate) const HIDDEN_EDIT_RECORDED_NANOS: u32 = 250_000_000;
pub(crate) const HIDDEN_EDIT_EDITED_NANOS: u32 = 750_000_000;

/// What:
///  Give `path` the modification time `seconds` and `nanos`.
/// Why:
///   A fixture that hides an edit puts the file's times back after writing it,
/// so nothing about the file's length or modification time says it changed;
/// the nanosecond part is the one fact such a fixture states itself,
/// so a control can tell the recorded state from the edited one without the clock.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const seconds = 1_577_934_245; const when = new Date(seconds * 1000 + nanos / 1e6); utimesSync(path, when, when);
/// ```
fn set_modified(
    path: &Path,
    seconds: u64,
    nanos: u32,
) {
    let when: SystemTime =
        UNIX_EPOCH + Duration::from_secs(seconds) + Duration::from_nanos(u64::from(nanos));
    let times: std::fs::FileTimes = std::fs::FileTimes::new().set_modified(when);
    std::fs::File::open(path)
        .expect("the file whose times are put back")
        .set_times(times)
        .expect("the modification time");
}

/// What:
///  The whole second of the clock the kernel stamps a file's times with.
/// Why:
///   That clock moves in steps and runs behind the wall clock by up to a step and more:
/// 1 ms steps on the project's workstation,
///  and 4 ms steps with a lag of 6.8 ms on a rented machine on 2026-12-16.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// Math.floor(clockGettime(CLOCK_REALTIME_COARSE) / 1000);
/// ```
fn second_of_the_clock_that_stamps_files() -> u64 {
    let mut now: libc::timespec = libc::timespec {
        tv_sec: 0,
        tv_nsec: 0,
    };
    // SAFETY: `clock_gettime` writes one `timespec` into the pointer it is given, which is this stack value.
    let answered: libc::c_int =
        unsafe { libc::clock_gettime(libc::CLOCK_REALTIME_COARSE, &raw mut now) };
    assert_eq!(answered, 0, "the clock that stamps files answers");
    return u64::try_from(now.tv_sec).expect("a clock after 1970");
}

/// Wait until a file written now is stamped with a new whole second.
/// Why a control needs it:
///  a file as new as the index proves nothing about its bytes,
///  so a fixture whose Git run rewrote its files refreshes the index only after the second has passed.
/// The end of the wait is read from the clock that stamps files and not from the wall clock,
/// which begins the second earlier.
pub(crate) fn wait_for_a_new_second() {
    let now: Duration = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .expect("a clock after 1970");
    std::thread::sleep(
        Duration::from_secs(1) - Duration::from_nanos(u64::from(now.subsec_nanos())),
    );
    while second_of_the_clock_that_stamps_files() <= now.as_secs() {
        std::thread::sleep(Duration::from_millis(1));
    }
}

/// What:
///  Replace the tracked file `relative` with `edited`,
/// which is as long as `original`,
/// in a way Git's stat check cannot see,
/// and answer whether it cannot.
/// Why:
///   Git decides whether a tracked file changed by its length,
/// its modification time and the second of its change time.
/// A file written at the start of a whole second,
/// recorded in the index and then replaced with bytes
///  of the same length and the same second of modification time keeps all three,
/// so `git status`,
/// `git diff-files`,
///  `read-tree --reset -u` and `reset --hard` all take it for the entry's content.
/// The two states also differ in the nanosecond part of the modification time,
/// which the fixture states:
/// `HIDDEN_EDIT_RECORDED_NANOS` in the entry it records,
/// `HIDDEN_EDIT_EDITED_NANOS` in the file it leaves,
/// so a control that asserts the two states differ never waits for a clock to move.
/// The write and the index record are retried when the second rolled over between them.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function hideAnEdit(repo, relative, original, edited) { ...; return git(repo, ['diff-files', '--quiet']).status === 0 }
/// ```
pub(crate) fn hide_an_edit(
    repo: &Path,
    relative: &str,
    original: &[u8],
    edited: &[u8],
) -> bool {
    assert_eq!(
        original.len(),
        edited.len(),
        "an edit the stat check cannot see keeps the length of the file it replaces"
    );
    let path: PathBuf = repo.join(relative);
    for _attempt in 0..5 {
        std::fs::write(path.as_path(), original).expect("the file before the edit");
        wait_for_a_new_second();
        set_modified(
            path.as_path(),
            HIDDEN_EDIT_SECONDS,
            HIDDEN_EDIT_RECORDED_NANOS,
        );
        git(repo, &["add", "--", relative]);
        let recorded: std::fs::Metadata =
            std::fs::metadata(path.as_path()).expect("the file's stat when the index recorded it");
        std::fs::write(path.as_path(), edited).expect("the edit");
        set_modified(
            path.as_path(),
            HIDDEN_EDIT_SECONDS,
            HIDDEN_EDIT_EDITED_NANOS,
        );
        let hidden: bool = git_output(repo, &["diff-files", "--quiet"])
            .status
            .success();
        let same_second: bool = std::fs::metadata(path.as_path())
            .expect("the file's stat after the edit")
            .ctime()
            == recorded.ctime();
        if hidden && same_second {
            return true;
        }
    }
    return false;
}

/// How many paths the older-commit fixture adds under `old/`,
/// so both rungs' controls copy one shape of a target tree that lacks files the source holds.
pub(crate) const OLDER_TARGET_OLD_PATHS: usize = 40;

/// What:
///  Every path below `root`,
/// as `/`-joined names relative to it,
///  with the top-level names in `left_out` skipped,
/// sorted.
/// Why:
///   A control that requires a rung's worktree to equal Git's checkout compares every entry the worktree holds,
/// so a file a rung left over is named whether or not an index records it;
/// the stack keeps a deep tree off the call stack,
///  and one sorted list compares with another as one value.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// pathsBelow(root, new Set(['.git'])); // sorted relative names
/// ```
pub(crate) fn paths_below(
    root: &Path,
    left_out: &[&str],
) -> Vec<String> {
    // The directories still to read, each as the relative name of its own contents' parent.
    let mut pending: Vec<String> = vec![String::new()];
    let mut found: Vec<String> = Vec::new();
    while let Some(parent) = pending.pop() {
        let directory: PathBuf = if parent.is_empty() {
            root.to_path_buf()
        } else {
            root.join(parent.as_str())
        };
        let listing = match std::fs::read_dir(directory.as_path()) {
            Ok(read) => read,
            Err(_unreadable) => continue,
        };
        for entry in listing.flatten() {
            let name: String = entry.file_name().to_string_lossy().into_owned();
            let relative: String = if parent.is_empty() {
                name.clone()
            } else {
                format!("{parent}/{name}")
            };
            if parent.is_empty() && left_out.contains(&name.as_str()) {
                continue;
            }
            if entry
                .file_type()
                .map(|kind: std::fs::FileType| return kind.is_dir())
                .unwrap_or(false)
            {
                pending.push(relative.clone());
            }
            found.push(relative);
        }
    }
    found.sort();
    return found;
}

/// What:
///  The index `index` as a Git built without nanosecond support writes it:
/// every entry's change and modification nanoseconds zero,
/// and the checksum recomputed over the new bytes.
/// Why:
///   Zero is how such a Git records a time it cannot express,
/// and the comparison of recorded stat data reads zero
///  as "any value",
/// so a whole entry set loses the only field that could prove which bytes a file holds.
/// A control that needs that proof has to write this view of an index.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// asAGitWithoutNanosecondsWroteIt(readFileSync(index), 20); // the counts zero, the checksum over the new bytes
/// ```
pub(crate) fn as_a_git_without_nanoseconds_wrote_it(
    index: &[u8],
    hash_length: usize,
) -> Vec<u8> {
    let Some((entries, _end)) = walk_entries(index, hash_length) else {
        panic!("the fixture's index has a layout the walk knows")
    };
    let Some(checksum_at) = index.len().checked_sub(hash_length) else {
        panic!("the fixture's index is longer than its checksum")
    };
    let mut zeroed: Vec<u8> = index.to_vec();
    for entry in &entries {
        zeroed[entry.start + 4..entry.start + 8].fill(0);
        zeroed[entry.start + 12..entry.start + 16].fill(0);
    }
    if hash_length == 32 {
        let digest: [u8; 32] = sha256(&zeroed[..checksum_at]);
        zeroed[checksum_at..].copy_from_slice(&digest);
    } else {
        let digest: [u8; 20] = sha1(&zeroed[..checksum_at]);
        zeroed[checksum_at..].copy_from_slice(&digest);
    }
    return zeroed;
}
