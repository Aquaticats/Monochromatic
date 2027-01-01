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
/// Import the stage questions the ZFS way asks before its leave-out.
/// What:
///     One status and one untracked listing of the clone.
/// Why:
///     The leave-out walk starts at the folders those answers name.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { stageQuestions } from './worktreeDirtyRestoreStageGitQuestions';
/// ```
use crate::extra_working_folders_for_one_project::making_a_worktree_quickly::worktree_dirty_restore_stage_git_questions::stage_questions;
/// Import the clone's folder derivation for that answer.
/// What:
///     It turns the questions into the folders the walk may read.
/// Why:
///     The test gives the walk the same folders the program gives it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { candidateFoldersOf } from './addFillLeaveOuts';
/// ```
use crate::the_background_commit_helper::running_the_steps_of_one_zfs_add_one_after_another::add_fill_leave_outs::candidate_folders_of;
/// Import the target the stage questions read in.
/// What:
///     `Target` names the administrative directory,
/// index and commit of one worktree.
/// Why:
///     `stage_questions` needs all three to ask Git.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import type { Target } from './worktreeLadderTarget';
/// ```
use crate::extra_working_folders_for_one_project::filling_one_worktree_from_the_whole_source_and_reading_the_worktrees_already_there::worktree_ladder_target::Target;
/// Import the chromapm leave-out question.
/// What:
///     It asks a stand-in chromapm which package folder to leave out.
/// Why:
///     The table holds one chromapm leave-out folder.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { packageLeaveOuts } from './worktreeCopyChromapmQuestion';
/// ```
use crate::extra_working_folders_for_one_project::copying_ignored_files_into_a_stage::worktree_copy_chromapm_question::package_leave_outs;
/// Import the answer type chromapm leaves out with.
/// What:
///     `PackageLeaveOuts` is the set of package and build state paths.
/// Why:
///     The prune takes this answer.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import type { PackageLeaveOuts } from './worktreeCopyLeavesOut';
/// ```
use crate::extra_working_folders_for_one_project::copying_ignored_files_into_a_stage::worktree_copy_leaves_out::PackageLeaveOuts;
/// Import the maker of an executable stand-in.
/// What:
///     `executable` writes a script with execute permission.
/// Why:
///     The chromapm stand-in is a shell script.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { executable } from './fixtureExecutable';
/// ```
use monochromatic_disposable_test_folders::folders_child_processes_and_sinks_a_test_throws_away::fixture_executable::executable;
/// Import the trash folder name and its entry names.
/// What:
///     `TRASH_PARENT` is where a leave-out keeps its trash;
///     `entry_name` names the folder of the i-th moved directory.
/// Why:
///     The test reads each moved folder's marker out of the trash.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { TRASH_PARENT, entryName } from './worktreeTrashManifest';
/// ```
use crate::linux_file_and_disk_calls::the_names_a_trash_shares_and_the_manifest_it_records::worktree_trash_manifest::entry_name;
use crate::linux_file_and_disk_calls::the_names_a_trash_shares_and_the_manifest_it_records::the_names_and_the_manifest_of_the_trash::TRASH_PARENT;
/// Import the stage container prefix.
/// What:
///     `STAGE_PREFIX` begins every private stage container's name.
/// Why:
///     The table's stage container must carry a real container name.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { STAGE_PREFIX } from './worktreeCopyStagePrefix';
/// ```
use crate::waits_logs_names_and_checksums_used_everywhere::the_failure_and_the_item_names_of_ignored_file_copies::worktree_copy_stage_prefix::STAGE_PREFIX;
/// Import shared ownership for the package leave-out answer.
/// What:
///     `Arc` shares one value across threads and owners.
/// Why:
///     The prune takes the answer in an `Arc`.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in: shared object references.
/// ```
use std::sync::Arc;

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
/// const { walked } = pruneSnapshotBesideDestinationWithCandidates(repo, source, repo, undefined, candidates);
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
    let head: String = String::from_utf8_lossy(
        git(repo.as_path(), &["rev-parse", "HEAD"])
            .stdout
            .as_slice(),
    )
    .trim()
    .to_string();
    let target: Target = Target {
        admin: repo.join(".git"),
        index: Some(repo.join(".git/index")),
        pointer: Vec::new(),
        commit: head,
        differs: false,
        line: String::new(),
    };
    let questions =
        stage_questions(&git_context(), &target, repo.as_path()).expect("the clone's questions");
    let candidates: Vec<Vec<u8>> = candidate_folders_of(&questions, repo.as_path());
    let source: SnapshotSource = main_source(repo.as_path(), Vec::new());
    let pruned: Pruned = prune_snapshot_beside_destination_with_candidates(
        repo.as_path(),
        &source,
        repo.as_path(),
        None,
        Some(candidates.as_slice()),
    )
    .expect("the leave-out");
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

/// What:
///  One checkout holding one folder of each kind the leave-out knows.
/// Why:
///  The table compares the moves the walk makes with the folders Git named
///  against the moves the full walk makes.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const { repo, packageLeaveOuts } = leaveOutTableRepo(root, 'full');
/// ```
fn leave_out_table_repo(
    root: &Path,
    name: &str,
) -> (PathBuf, PathBuf, Arc<PackageLeaveOuts>) {
    let repo: PathBuf = repository(root, name);
    std::fs::write(
        repo.join(".git/info/exclude"),
        b".claude/\n.cache/\npackage-state/\n",
    )
    .expect("the ignore rules");
    std::fs::create_dir_all(repo.join("src/kept")).expect("the tracked folder");
    std::fs::write(repo.join("src/kept/tracked.txt"), b"tracked\n").expect("a tracked file");
    std::fs::write(repo.join("kept.txt"), b"kept\n").expect("another tracked file");
    git(repo.as_path(), &["add", "--", "kept.txt", "src"]);
    git(
        repo.as_path(),
        &[
            "commit",
            "--quiet",
            "--message=kept",
            "--",
            "kept.txt",
            "src",
        ],
    );
    let stage: PathBuf = root.join(format!("{name}-stage"));
    std::fs::create_dir_all(stage.join("src/kept")).expect("the stage folder");
    std::fs::write(stage.join("kept.txt"), b"kept\n").expect("the stage tracked file");
    std::fs::write(stage.join("src/kept/tracked.txt"), b"tracked\n")
        .expect("the stage tracked folder file");
    let other: PathBuf = stage.join("other");
    std::fs::create_dir_all(other.as_path()).expect("the other checkout");
    std::fs::write(other.join(".git"), b"gitdir: elsewhere\n").expect("its marker");
    std::fs::write(other.join("marker"), b"another checkout\n").expect("its marker file");
    let cache: PathBuf = stage.join("package/a/.cache");
    std::fs::create_dir_all(cache.as_path()).expect("the nested cache");
    std::fs::write(cache.join("marker"), b"nested cache\n").expect("its marker file");
    let run_records: PathBuf = stage.join("test-results");
    std::fs::create_dir_all(run_records.as_path()).expect("the run records");
    std::fs::write(run_records.join("marker"), b"run records\n").expect("its marker file");
    let package_state: PathBuf = stage.join("package-state/store");
    std::fs::create_dir_all(package_state.as_path()).expect("the chromapm leave-out");
    std::fs::write(package_state.join("marker"), b"chromapm leave-out\n").expect("its marker file");
    let container: PathBuf = stage
        .join(".claude/worktrees")
        .join(format!("{STAGE_PREFIX}table"));
    std::fs::create_dir_all(container.as_path()).expect("the stage container");
    std::fs::write(container.join("marker"), b"stage container\n").expect("its marker file");
    std::fs::create_dir_all(stage.join("empty")).expect("the empty folder");
    let bin: PathBuf = root.join(format!("{name}-bin"));
    std::fs::create_dir_all(bin.as_path()).expect("the stand-in folder");
    executable(
        bin.join("chromapm").as_path(),
        b"#!/bin/sh\nexec cat \"$(dirname \"$0\")/answer\"\n",
    );
    std::fs::write(bin.join("answer"), b"package-state/store\0").expect("the answer");
    let tracked_paths: Vec<Vec<u8>> = vec![b"kept.txt".to_vec(), b"src/kept/tracked.txt".to_vec()];
    let start: Result<PathBuf, String> = Ok(root.to_path_buf());
    let (answer, notice): (PackageLeaveOuts, Option<String>) = package_leave_outs(
        repo.as_path(),
        tracked_paths.as_slice(),
        Some(bin.as_os_str()),
        &start,
    );
    assert_eq!(notice, None, "the chromapm stand-in answers");
    return (repo, stage, Arc::new(answer));
}

/// What:
///  The marker text of each moved folder,
///  in the trash's entry order.
/// Why:
///  The marker names the kind of folder the trash entry holds,
///  and the trash entry order is the move order.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const kinds = manifest.entries.map((_, i) => readFileSync(join(trash, entryName(i), 'marker'), 'utf8').trim());
/// ```
fn moved_marker_kinds(
    repo: &Path,
    pruned: &Pruned,
) -> Vec<String> {
    let manifest: &TrashManifest = pruned.trash.as_ref().expect("a trash is made");
    let trash: PathBuf = repo.join(TRASH_PARENT).join(manifest.name.as_str());
    let mut kinds: Vec<String> = Vec::new();
    for index in 0..manifest.entries.len() {
        let marker: PathBuf = trash.join(entry_name(index)).join("marker");
        kinds.push(
            std::fs::read_to_string(marker.as_path())
                .expect("the moved marker file")
                .trim()
                .to_string(),
        );
    }
    return kinds;
}

/// What:
///  One folder of each kind is moved the same way and in the same order
///  when the walk gets the folders Git named as when it walks the whole tree.
/// Why:
///  The ZFS way gives the walk the clone's questions;
///  it must leave out exactly what the full walk leaves out.
///  An empty folder is not named by the status answer and today's walk moves nothing from it;
///  it stays in both arms.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// expect(movedMarkerKinds(repoWithCandidates)).toEqual(movedMarkerKinds(repoWithFullWalk));
/// expect(existsSync(join(repoWithCandidates, 'empty'))).toBe(true);
/// ```
#[test]
fn the_leave_out_moves_the_same_folders_in_the_same_order_from_git_folders_and_the_full_walk() {
    let root: PathBuf = fixture("leave-out-table");
    let (full_repo, full_stage, full_leave_outs): (PathBuf, PathBuf, Arc<PackageLeaveOuts>) =
        leave_out_table_repo(root.as_path(), "full");
    let full_source: SnapshotSource = main_source(full_repo.as_path(), Vec::new());
    let full_pruned: Pruned = prune_snapshot_beside_destination_with(
        full_stage.as_path(),
        &full_source,
        full_stage.as_path(),
        Some(full_leave_outs),
    )
    .expect("the full walk's leave-out");
    let (candidate_repo, candidate_stage, candidate_leave_outs): (
        PathBuf,
        PathBuf,
        Arc<PackageLeaveOuts>,
    ) = leave_out_table_repo(root.as_path(), "candidates");
    let candidate_source: SnapshotSource = main_source(candidate_repo.as_path(), Vec::new());
    let head: String = String::from_utf8_lossy(
        git(candidate_repo.as_path(), &["rev-parse", "HEAD"])
            .stdout
            .as_slice(),
    )
    .trim()
    .to_string();
    let target: Target = Target {
        admin: candidate_repo.join(".git"),
        index: Some(candidate_repo.join(".git/index")),
        pointer: Vec::new(),
        commit: head,
        differs: false,
        line: String::new(),
    };
    let questions = stage_questions(&git_context(), &target, candidate_stage.as_path())
        .expect("the clone's questions");
    let candidates: Vec<Vec<u8>> = candidate_folders_of(&questions, candidate_stage.as_path());
    let candidate_pruned: Pruned = prune_snapshot_beside_destination_with_candidates(
        candidate_stage.as_path(),
        &candidate_source,
        candidate_stage.as_path(),
        Some(candidate_leave_outs),
        Some(candidates.as_slice()),
    )
    .expect("the named folders' leave-out");
    let full_kinds: Vec<String> = moved_marker_kinds(full_stage.as_path(), &full_pruned);
    let candidate_kinds: Vec<String> =
        moved_marker_kinds(candidate_stage.as_path(), &candidate_pruned);
    assert_eq!(
        candidate_kinds, full_kinds,
        "both walks move the same folders in the same order"
    );
    assert_eq!(
        candidate_kinds,
        vec![
            String::from("stage container"),
            String::from("another checkout"),
            String::from("chromapm leave-out"),
            String::from("nested cache"),
            String::from("run records"),
        ],
        "every kind is moved in path order"
    );
    assert_eq!(candidate_pruned.count, full_pruned.count);
    for stage in [full_stage.as_path(), candidate_stage.as_path()] {
        assert!(!stage.join("other").exists(), "the other checkout is gone");
        assert!(
            !stage.join("package/a/.cache").exists(),
            "the nested cache is gone"
        );
        assert!(
            !stage.join("test-results").exists(),
            "the run records are gone"
        );
        assert!(
            !stage.join("package-state/store").exists(),
            "the chromapm leave-out is gone"
        );
        assert!(
            !stage
                .join(".claude/worktrees")
                .join(format!("{STAGE_PREFIX}table"))
                .exists(),
            "the stage container is gone"
        );
        assert!(stage.join("empty").is_dir(), "the empty folder stays");
        assert!(
            stage.join("src/kept/tracked.txt").is_file(),
            "the tracked folder beside it stays"
        );
    }
    assert!(
        candidate_pruned.walked.folders_listed < full_pruned.walked.folders_listed,
        "the named folders read fewer folders than the full walk: {} vs {}",
        candidate_pruned.walked.folders_listed,
        full_pruned.walked.folders_listed
    );
    remove(root.as_path());
}
