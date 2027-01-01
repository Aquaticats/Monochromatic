//! What:
//!  Tests of the walk that finds what the leave-out sets aside,
//!  and a measurement of it on a clone somebody prepared,
//!  run by hand on a guest with a real ZFS pool.
//! Why:
//!  The tests count what the walk does;
//!  its time depends on the filesystem under it,
//!  so no host fixture can give that.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! test('each kept folder is listed once', ..);
//! if (process.env.CLI_GIT_LEAVE_OUT_CLONE) console.log(timeOf(() => pruneSnapshot(clone, source)));
//! ```

/// Import everything the file under test declares.
/// What:
///     `use super::*` brings in the names of the module this test file is attached to.
/// Why:
///     The measurement calls `prune_snapshot`,
///     which that module declares.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import * as underTest from './worktree_trash';
/// ```
use super::*;
/// Import the Git runner a test uses.
/// What:
///     `git_context` is the crate's own description of which Git a test runs.
/// Why:
///     Reading the configuration of the source needs a Git to ask.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { gitContext } from './gitFixtures';
/// ```
use crate::the_real_git_and_the_stand_ins_a_control_starts::git_fixtures_shared_by_the_controls::git_context;
/// Import the maker of a test's own folder.
/// What:
///     `fixture` makes a new folder for one test.
/// Why:
///     Each test builds its trees apart from every other.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { fixture } from './gitFixtures';
/// ```
use monochromatic_git_policy_test_fixtures::the_fixtures_a_git_policy_test_starts::git_fixtures_shared_by_the_controls::fixture;
/// Import the maker of a fixture repository.
/// What:
///     `repository` runs `git init` in a new folder.
/// Why:
///     The source checkout needs a real index.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { repository } from './fixtureRepositoryMakers';
/// ```
use monochromatic_git_policy_test_fixtures::the_fixtures_a_git_policy_test_starts::git_fixtures_shared_by_the_controls::fixture_repository_makers::repository;
/// Import the runner of one Git command in a fixture.
/// What:
///     `git` runs Git with no setting of the account.
/// Why:
///     The source needs one commit.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { git } from './fixtureGitCommands';
/// ```
use monochromatic_git_policy_test_fixtures::the_fixtures_a_git_policy_test_starts::git_fixtures_shared_by_the_controls::fixture_git_commands::with_no_account_setting::git;
/// Import the removal of a test's folder.
/// What:
///     `remove` deletes a fixture,
/// waiting while it still gains entries.
/// Why:
///     A passing test leaves nothing behind.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { remove } from './disposableTestFolders';
/// ```
use monochromatic_disposable_test_folders::folders_child_processes_and_sinks_a_test_throws_away::disposable_test_folders::remove;
/// Import the trait that builds permissions from a mode number.
/// What:
///     `PermissionsExt` adds `from_mode` on Unix.
/// Why:
///     One test makes a folder unlistable.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// chmodSync(path, 0o000); // built in
/// ```
use std::os::unix::fs::PermissionsExt as _;

/// What:
///     Writes out the `SnapshotSource` of a main checkout at `repo`,
///     with the real index and configuration,
///     and the given folders as its nested worktrees.
/// Why:
///     The prune reads which paths are tracked from the index.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const mainSource = (repo: string, nested: string[]) => ({ root: repo, gitDir, commonDir, clean, nested, config });
/// ```
fn main_source(
    repo: &Path,
    nested: Vec<PathBuf>,
) -> SnapshotSource {
    return SnapshotSource {
        root: repo.to_path_buf(),
        git_dir: repo.join(".git"),
        common_dir: repo.join(".git"),
        clean: crate::running_the_real_git_program::deciding_whether_one_worktree_is_clean_enough_to_copy_from::worktree_clean_state::CleanSource {
            head_commit: String::new(),
            head_tree: Vec::new(),
            tracked: 0,
            index_seconds: 0,
            hash_length: 20,
            attribute_blobs: Vec::new(),
            index_bytes: std::fs::read(repo.join(".git/index")).expect("the index"),
        },
        nested,
        config: crate::running_the_real_git_program::reading_every_git_setting_once_and_looking_them_up::config_snapshot::read_config_snapshot(
            &git_context(),
            repo,
        )
        .expect("configuration"),
        trash_ignored: true,
        left_out_candidates: None,
        dirty: None,
    };
}

/// What:
///  A clean checkout with many tracked folders and one ignored cache:
///  the leave-out walk reads the root and the ignored cache's parents alone,
///  never the folders that hold only tracked files.
/// Why:
///  Git names every untracked and ignored path,
///  so the walk begins at those paths;
///  reading all 64 tracked folders costs a directory read each on every add.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const { walked } = pruneSnapshot(repo, source);
/// expect(walked.foldersListed).toBeLessThanOrEqual(4);
/// ```
#[test]
fn the_walk_reads_only_folders_where_something_to_leave_out_can_lie() {
    let root: PathBuf = fixture("leave-out-walk-only-candidates");
    let repo: PathBuf = repository(root.as_path(), "repo");
    std::fs::write(repo.join(".git/info/exclude"), b".claude/\n.cache/\n")
        .expect("the ignore rules");
    const TRACKED_FOLDERS: usize = 64;
    for index in 0..TRACKED_FOLDERS {
        let folder: PathBuf = repo.join(format!("src/folder-{index}"));
        std::fs::create_dir_all(folder.as_path()).expect("a tracked folder");
        std::fs::write(folder.join("file.txt"), b"tracked\n").expect("a tracked file");
    }
    git(repo.as_path(), &["add", "--", "src"]);
    git(
        repo.as_path(),
        &["commit", "--quiet", "--message=kept", "--", "src"],
    );
    let ignored: PathBuf = repo.join("package/a/.cache");
    std::fs::create_dir_all(ignored.as_path()).expect("the ignored cache");
    std::fs::write(ignored.join("state"), b"cache\n").expect("the cache file");
    let source: SnapshotSource =
        crate::extra_working_folders_for_one_project::filling_one_worktree_from_the_whole_source_and_reading_the_worktrees_already_there::worktree_snapshot_source::source_or_dirty(
            &git_context(),
            &crate::extra_working_folders_for_one_project::making_a_worktree_quickly::worktree_ladder_test_support::main_identity(repo.as_path()),
        )
        .expect("a clean source");
    let pruned: Pruned = prune_snapshot(repo.as_path(), &source).expect("the leave-out");
    assert_eq!(
        pruned.count, 1,
        "the ignored cache is the one folder set aside"
    );
    assert!(!ignored.exists(), "the ignored cache is left out");
    assert!(
        pruned.walked.folders_listed <= 4,
        "the walk read {} folders instead of the root and the ignored cache's parents",
        pruned.walked.folders_listed
    );
    remove(root.as_path());
}

/// A source checkout with one tracked file,
/// below the given fixture.
fn tracked_source(root: &Path) -> PathBuf {
    // `repository` makes a new Git repository named `repo` below `root`.
    let repo: PathBuf = repository(root, "repo");
    std::fs::write(repo.join("kept.txt"), b"kept\n").expect("a tracked file");
    git(repo.as_path(), &["add", "--all"]);
    git(repo.as_path(), &["commit", "--quiet", "--message=kept"]);
    return repo;
}

/// The test of the leave-out's time:
/// it counts what the walk does,
/// so it holds on any machine.
/// Every folder a new worktree keeps is listed once,
/// a left-out folder and the Git data are not listed at all,
/// and another checkout is listed once and not entered.
#[test]
fn the_walk_lists_every_kept_folder_once_and_nothing_it_leaves_out() {
    let root: PathBuf = fixture("leave-out-walk-counts");
    let repo: PathBuf = tracked_source(root.as_path());
    let stage: PathBuf = root.join("stage");
    // Enough folders at one depth that several readers take turns.
    const WIDTH: usize = 40;
    for index in 0..WIDTH {
        std::fs::create_dir_all(stage.join(format!("wide/{index}/deep"))).expect("a kept folder");
    }
    std::fs::create_dir_all(stage.join(".git/holders/one")).expect("Git data");
    std::fs::create_dir_all(stage.join("node_modules/.cache/pkg")).expect("a cache");
    std::fs::create_dir_all(stage.join("other/.git")).expect("another checkout");
    std::fs::create_dir_all(stage.join("other/src/deep")).expect("its files");
    std::fs::write(stage.join("kept.txt"), b"kept\n").expect("the tracked file");
    let pruned: Pruned = prune_snapshot(stage.as_path(), &main_source(repo.as_path(), Vec::new()))
        .expect("the leave-out");
    // The root, `wide`, each of its folders and their `deep`, `node_modules`, and `other`.
    let kept: usize = 1 + 1 + WIDTH * 2 + 1 + 1;
    // The root holds `.git`, `wide`, `node_modules`, `other` and `kept.txt`;
    // `node_modules` holds `.cache`; `other` holds `.git` and `src`.
    // The trash folder is made after this walk, so `.claude` does not stand yet and nothing is missed:
    // the trash is not a kept folder and its path is skipped wherever it stands.
    let entries: usize = 5 + WIDTH + WIDTH + 1 + 2;
    // Each folder name in a kept folder is asked for its number once, the Git data and the trash never.
    let lookups: usize = 3 + WIDTH + WIDTH + 1;
    assert_eq!(
        pruned.walked,
        WalkWork {
            folders_listed: kept,
            entries_listed: entries,
            entry_lookups: lookups,
        }
    );
    assert_eq!(pruned.count, 2, "the cache and the other checkout");
    assert!(!stage.join("node_modules/.cache").exists());
    assert!(!stage.join("other").exists());
    assert!(stage.join("wide/0/deep").is_dir());
    remove(root.as_path());
}

/// A folder that cannot be listed fails the leave-out before anything the walk found is moved,
/// however early the walk met what it would move.
#[test]
fn a_folder_that_cannot_be_listed_stops_the_add_before_any_move() {
    let root: PathBuf = fixture("leave-out-walk-unreadable");
    let repo: PathBuf = tracked_source(root.as_path());
    let stage: PathBuf = root.join("stage");
    std::fs::create_dir_all(stage.join("node_modules/.cache")).expect("a cache");
    let locked: PathBuf = stage.join("a/b/locked");
    std::fs::create_dir_all(&locked).expect("a folder");
    std::fs::set_permissions(&locked, std::fs::Permissions::from_mode(0o000)).expect("locked");
    // An account that may list any folder (root) cannot make this failure.
    if std::fs::read_dir(&locked).is_err() {
        let refused: String =
            prune_snapshot(stage.as_path(), &main_source(repo.as_path(), Vec::new()))
                .expect_err("the listing fails");
        assert!(refused.contains("a/b/locked"), "{refused}");
        assert!(stage.join("node_modules/.cache").is_dir(), "nothing moved");
    }
    std::fs::set_permissions(&locked, std::fs::Permissions::from_mode(0o700)).expect("unlocked");
    remove(root.as_path());
}

/// Time one prune of the clone named in the environment.
/// What:
///     Reads the source checkout and the clone from two variables,
///     does nothing when they are unset,
///     and prints one line holding the milliseconds and the number of folders set aside.
/// Why:
///     Before and after are compared by running the two builds in turns on the same pool.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// test('measure the leave-out', () => { if (clone) console.log(pruneSnapshot(clone, source)); });
/// ```
#[test]
fn zfs_leave_out_measurement() {
    // What:     `std::env::var_os` reads one environment variable, answering `None` when it is unset.
    //           `let (Some(a), Some(b)) = (..) else { return }` takes both values out or leaves the function.
    // Why:      An ordinary test run sets neither, and then there is nothing to measure.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const [source, clone] = [env.CLI_GIT_LEAVE_OUT_SOURCE, env.CLI_GIT_LEAVE_OUT_CLONE]; if (!source || !clone) return;
    // ```
    let (Some(root_value), Some(clone_value)) = (
        std::env::var_os("CLI_GIT_LEAVE_OUT_SOURCE"),
        std::env::var_os("CLI_GIT_LEAVE_OUT_CLONE"),
    ) else {
        return;
    };
    // What:     `PathBuf::from` turns the variable's text into an owned filesystem path.
    // Why:      Every call below takes a path.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const repo = root; const stage = clone;
    // ```
    let repo: PathBuf = PathBuf::from(root_value);
    let stage: PathBuf = PathBuf::from(clone_value);
    // What:     the ordinary nested worktrees are the folders of `.claude/worktrees`.
    // Why:      The prune sets those aside one by one, as it does for the owner's checkout.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const nested = readdirSync(join(repo, '.claude/worktrees')).map(name => join(repo, '.claude/worktrees', name));
    // ```
    let mut nested: Vec<PathBuf> = Vec::new();
    for entry in std::fs::read_dir(repo.join(".claude/worktrees")).expect("the nested worktrees") {
        nested.push(entry.expect("one nested worktree").path());
    }
    let source: SnapshotSource = main_source(repo.as_path(), nested);
    // What:     `Instant::now()` is a monotonic clock reading and `elapsed` the time since.
    // Why:      The one number this measurement is for.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const began = performance.now(); const pruned = pruneSnapshot(stage, source);
    // ```
    let began: std::time::Instant = std::time::Instant::now();
    let pruned: Pruned = prune_snapshot(stage.as_path(), &source).expect("the prune");
    println!(
        "MEASUREMENT leave-out ms={} set_aside={}",
        began.elapsed().as_millis(),
        pruned.count
    );
}
