//! Controls for the fence's size read beside the source check:
//! the guard that leaves a read of another commit unused,
//! the deadline and the dead task that refuse the rung in a failed read's own sentence,
//! the partial clone the read may not fetch from,
//! and the cost an add states for a read it never used.

use super::*;
/// The wait for a child the control started and ends itself,
/// under a ceiling of its own.
use monochromatic_starting_and_watching_programs::holding_a_child_waiting_for_it_and_reading_an_open_file_through_it::child_waited_for_within_a_ceiling::wait_within;
use monochromatic_disposable_test_folders::folders_child_processes_and_sinks_a_test_throws_away::disposable_test_folders::remove;
use monochromatic_parallel_work_within_a_budget::running_independent_jobs_side_by_side::process_wide_state_child_test_support::run_the_body_in_a_child_of_its_own;
use monochromatic_git_policy_test_fixtures::the_fixtures_a_git_policy_test_starts::git_fixtures_shared_by_the_controls::fixture_git_commands::query_bounds::FIXTURE_GIT_BOUND;
use monochromatic_git_policy_test_fixtures::the_fixtures_a_git_policy_test_starts::git_fixtures_shared_by_the_controls::fixture_git_commands::with_no_account_setting::{
    git,
    git_output,
};
use monochromatic_git_policy_test_fixtures::the_fixtures_a_git_policy_test_starts::git_fixtures_shared_by_the_controls::fixture_repository_makers::repository;
use crate::the_real_git_and_the_stand_ins_a_control_starts::git_fixtures_shared_by_the_controls::git_context;
use crate::waits_logs_names_and_checksums_used_everywhere::recording_where_worktree_add_spent_its_time::where_worktree_add_spent_its_time::{
    ADD_TIMING_FILE,
    finish as finish_timing,
};
use crate::waits_logs_names_and_checksums_used_everywhere::recording_where_worktree_add_spent_its_time::add_timing_steps::begin as begin_timing;
use crate::extra_working_folders_for_one_project::making_a_worktree_quickly::worktree_clone_conversion_fence::fence_the_clone;
use crate::extra_working_folders_for_one_project::making_a_worktree_quickly::worktree_clone_conversion_size_read_answer::SizeReadBesideTheCheck;
#[cfg(test)]
use crate::extra_working_folders_for_one_project::making_a_worktree_quickly::worktree_clone_conversion_size_read_answer::deadline::a_control_shortens_the_deadline_to;
#[cfg(test)]
use crate::extra_working_folders_for_one_project::making_a_worktree_quickly::worktree_clone_conversion_size_read_answer::free::answered_maps_freed_for_a_control;
#[cfg(test)]
use crate::extra_working_folders_for_one_project::making_a_worktree_quickly::worktree_clone_conversion_size_read_answer::free::the_answer_was_sent_for_a_control;
#[cfg(test)]
use crate::extra_working_folders_for_one_project::making_a_worktree_quickly::worktree_clone_conversion_size_read_seams::a_control_holds_the_read;
#[cfg(test)]
use crate::extra_working_folders_for_one_project::making_a_worktree_quickly::worktree_clone_conversion_size_read_seams::a_control_holds_the_sizes_after_the_wait;
#[cfg(test)]
use crate::extra_working_folders_for_one_project::making_a_worktree_quickly::worktree_clone_conversion_size_read_seams::a_control_makes_the_read_die;
#[cfg(test)]
use crate::extra_working_folders_for_one_project::making_a_worktree_quickly::worktree_clone_conversion_size_read_seams::the_sizes_hold_was_reached;
use crate::extra_working_folders_for_one_project::making_a_worktree_quickly::worktree_clone_conversion_size_read_start::start_beside_the_check;
use crate::extra_working_folders_for_one_project::making_a_worktree_quickly::worktree_ladder_run::Ladder;
use crate::extra_working_folders_for_one_project::making_a_worktree_quickly::worktree_ladder_run_rung_and_refusal::Rung;
use crate::extra_working_folders_for_one_project::making_a_worktree_quickly::worktree_ladder_test_support::{
    commit_all,
    main_identity,
    tracked,
};
use crate::extra_working_folders_for_one_project::filling_one_worktree_from_the_whole_source_and_reading_the_worktrees_already_there::worktree_snapshot_source::source_refusal;
use crate::running_the_real_git_program::what_one_ignored_file_copy_is_handed_and_answers::worktree_copy::{
    GitStatus,
    GitStep,
};
use std::path::{
    Path,
    PathBuf,
};

/// The fixture root of one control,
/// under the package's own test directory.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const root = mkdtemp(join(fixtureRoot(), 'size-read-settled'));
/// ```
fn fixture(name: &str) -> PathBuf {
    let root: PathBuf =
        monochromatic_git_policy_test_fixtures::the_fixtures_a_git_policy_test_starts::git_fixtures_shared_by_the_controls::fixture_root().join(format!("size-read-{name}"));
    let _gone = std::fs::remove_dir_all(root.as_path());
    std::fs::create_dir_all(root.as_path()).expect("the fixture root");
    return root;
}

/// What:
///  A clean source with two tracked files and one commit,
///  older than its index.
/// Why:
///   The source check must accept it,
/// and every path of it needs a blob size,
///  so the fence's decision reaches the read.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const repo = repository(root, name); tracked(repo, 'one.txt', 'one\n'); commitAll(repo, 'a tree');
/// ```
fn a_clean_source(
    root: &Path,
    name: &str,
) -> PathBuf {
    let repo: PathBuf = repository(root, name);
    tracked(repo.as_path(), "one.txt", b"one\n");
    tracked(repo.as_path(), "dir/two.txt", b"two, two\n");
    commit_all(repo.as_path(), "a tree");
    return std::fs::canonicalize(repo).expect("canonical");
}

/// A runner that must not be called:
/// the add this control settles never reaches Git.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const noRunner = () => { throw new Error('no Git run is expected'); };
/// ```
fn no_runner() -> impl FnMut(
    &GitStep<'_>,
) -> Result<
    GitStatus,
    crate::waits_logs_names_and_checksums_used_everywhere::the_failure_and_the_item_names_of_ignored_file_copies::worktree_copy_error::WorktreeCopyError,
>{
    return |_step: &GitStep<'_>| {
        panic!("this add never runs Git here");
    };
}

/// The record the last add appended,
/// as the one line of JSON it is.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const record = readFileSync(join(common, ADD_TIMING_FILE), 'utf8');
/// ```
fn the_record(repo: &Path) -> String {
    return std::fs::read_to_string(repo.join(".git").join(ADD_TIMING_FILE))
        .expect("the add's record");
}

/// What:
///  Whether the record names `name` as a step or as a work entry.
/// Why:
///   The quiet window of every Git run is noted under the run's own name as a plain number,
/// so a search for the name alone would find `git ls-tree` in `quiet`
///  and could not tell a step of the add from a gap in one;
/// a step and a work entry are the only members spelled `{"ms":...}`.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const states = (record, name) => record.includes(`"${name}":{"ms":`);
/// ```
fn the_record_states(
    record: &str,
    name: &str,
) -> bool {
    return record.contains(format!("\"{name}\":{{\"ms\":").as_str());
}

/// How many calls the record counts under the step or work entry `name`,
/// or nothing when it states none.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const calls = (record, name) => JSON.parse(record).steps[name]?.calls;
/// ```
fn the_calls(
    record: &str,
    name: &str,
) -> Option<u32> {
    let (_before, entry) = record.split_once(format!("\"{name}\":{{\"ms\":").as_str())?;
    let (_milliseconds, counted) = entry.split_once("\"calls\":")?;
    let (calls, _rest) = counted.split_once('}')?;
    return calls.parse::<u32>().ok();
}

/// Both halves of the snapshot rung's fence for a source the check proved,
/// with the read this add is holding.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const fence = fenceTheCloneWithTheReadBesideTheCheck(source, context, started);
/// ```
fn the_fence(
    repo: &Path,
    context: &GitContext,
    started: &mut Option<SizeReadBesideTheCheck>,
) -> Result<Fence, String> {
    let identity: WorktreeIdentity = main_identity(repo);
    let source: SnapshotSource = source_refusal(context, &identity).expect("the source is clean");
    return fence_the_clone_with_the_read_beside_the_check(&source, context, started);
}

/// A settled `HEAD` is the positive control:
/// the fence takes the read,
///  pays no second `git ls-tree`,
///  and the record states the read's own cost.
#[test]
fn a_settled_head_uses_the_read_beside_the_check() {
    // What:     `run_the_body_in_a_child_of_its_own` starts this same test in a child process of this test binary, which
    //  holds that one test and no other, and runs the body given to it there; the parent never runs it, and the child's
    //  one passing test is the whole assertion. `module_path!()` is this module's path and the second argument this
    //  test's name in it.
    //  Its sibling is a body run here, beside every other test of the module, which is what it replaces.
    // Why:      the add-timing record of a process belongs to the one add that process runs, so the reading this
    //  control states is the record's own work only where no other test of the run is recording; beside them it lost
    //  its work entries to theirs and took theirs for its own (issue 6493).
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // if (runTheBodyInAChildOfItsOwn(import.meta.url, 'a_settled_head_uses_the_read_beside_the_check', () => {
    // ```
    run_the_body_in_a_child_of_its_own(
        module_path!(),
        "a_settled_head_uses_the_read_beside_the_check",
        || {
            let root: PathBuf = fixture("settled");
            let repo: PathBuf = a_clean_source(root.as_path(), "settled");
            let context: GitContext = git_context();
            // As in an add, the record is begun before the read, so the read's own Git run is one of its steps.
            begin_timing(repo.join(".git"), true);
            let started: SizeReadBesideTheCheck =
                start_beside_the_check(&context, &main_identity(repo.as_path()))
                    .expect("a read starts");
            let mut held: Option<SizeReadBesideTheCheck> = Some(started);
            let fence: Fence =
                the_fence(repo.as_path(), &context, &mut held).expect("the fence decides");
            finish_timing(0);
            assert!(held.is_none(), "the fence took the read the check proved");
            let record: String = the_record(repo.as_path());
            assert_eq!(
                the_calls(record.as_str(), "git ls-tree"),
                Some(1),
                "the fence paid no second read: {record}"
            );
            assert!(
                the_record_states(record.as_str(), "fenceSizesBesideTheCheck"),
                "the read's own cost is the record's work: {record}"
            );
            assert!(
                the_record_states(record.as_str(), "fenceSizesWaitingForTheRead"),
                "the join's wait is a step: {record}"
            );
            let source: SnapshotSource = source_refusal(&context, &main_identity(repo.as_path()))
                .expect("the source is clean");
            let serial: Fence =
                fence_the_clone(&source, &context).expect("the serial fence decides");
            assert_eq!(
                (fence.git_writes, fence.carried),
                (serial.git_writes, serial.carried),
                "the same map decides the same paths"
            );
            remove(root.as_path());
        },
    );
}

/// What:
///  What one `HEAD` shape does between the read's start and the source check.
/// Why:
///   The window the guard covers is exactly the moves here,
/// and each shape writes the reference differently.
type MoveHead = fn(&Path);

/// A commit with a different tree,
/// so the commit the check proves is not a name for the read's tree.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// tracked(repo, 'dir/three.txt', 'three\n'); commitAll(repo, 'another tree');
/// ```
fn commit_of_another_tree(repo: &Path) {
    tracked(repo, "dir/three.txt", b"three\n");
    commit_all(repo, "another tree");
}

/// A commit of the same tree,
/// so only the commit id differs.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// git(repo, ['commit', '--allow-empty', '--quiet', '--message=same tree']);
/// ```
fn commit_of_the_same_tree(repo: &Path) {
    git(
        repo,
        &["commit", "--allow-empty", "--quiet", "--message=same tree"],
    );
}

/// The symbolic ref moves to a commit of the same tree.
fn the_symbolic_ref_moves(repo: &Path) {
    commit_of_the_same_tree(repo);
}

/// The branch lives only in `packed-refs`,
/// so the read has to resolve `HEAD` from there before a loose ref appears over it.
fn the_branch_lives_only_in_packed_refs(repo: &Path) {
    git(repo, &["pack-refs", "--all"]);
}

/// `HEAD` is detached,
/// so the read resolves a direct `HEAD` before it moves.
fn the_head_is_detached(repo: &Path) {
    git(repo, &["switch", "--quiet", "--detach"]);
}

/// `HEAD` moves to a commit whose tree is another one.
fn the_head_moves_to_another_tree(repo: &Path) {
    commit_of_another_tree(repo);
}

/// What:
///  The one control of a stale read:
/// the read lists the commit before the move,
///  the check proves the one after,
///  and the fence must read the proved commit itself.
/// Why:
///   The guard compares commits,
/// and the map is a function of the commit and of nothing else,
///  so the destination is the one the serial order decides for the proved commit.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const started = startBesideTheCheck(context, identity); moveHead(repo); const fence = theFence(repo, context, started);
/// expect(fence.gitWrites).toEqual(serial.gitWrites);
/// ```
fn the_stale_read_is_dropped(
    repo: &Path,
    prepare: Option<MoveHead>,
    move_head: MoveHead,
) {
    if let Some(before) = prepare {
        before(repo);
    }
    let context: GitContext = git_context();
    let started: SizeReadBesideTheCheck =
        start_beside_the_check(&context, &main_identity(repo)).expect("a read starts");
    move_head(repo);
    begin_timing(repo.join(".git"), true);
    let mut held: Option<SizeReadBesideTheCheck> = Some(started);
    let fence: Fence =
        the_fence(repo, &context, &mut held).expect("the fence decides the proved commit");
    finish_timing(0);
    assert!(
        held.is_none(),
        "the fence ended the read of the earlier commit where it decided not to use it"
    );
    let record: String = the_record(repo);
    assert!(
        the_record_states(record.as_str(), "git ls-tree"),
        "the fence read the proved commit itself: {record}"
    );
    let source: SnapshotSource =
        source_refusal(&context, &main_identity(repo)).expect("the source is clean");
    let serial: Fence = fence_the_clone(&source, &context).expect("the serial fence decides");
    assert_eq!(
        (fence.git_writes, fence.carried),
        (serial.git_writes, serial.carried),
        "the proved commit's own map decides the paths"
    );
}

/// The symbolic ref moving to another commit of the same tree drops the read.
#[test]
fn a_moved_symbolic_ref_drops_the_read_beside_the_check() {
    // What: the body runs in a child of its own (see the import's file). Why: the record this control writes belongs to
    //  the whole process.
    run_the_body_in_a_child_of_its_own(
        module_path!(),
        "a_moved_symbolic_ref_drops_the_read_beside_the_check",
        || {
            let root: PathBuf = fixture("moved-symbolic");
            let repo: PathBuf = a_clean_source(root.as_path(), "moved");
            the_stale_read_is_dropped(repo.as_path(), None, the_symbolic_ref_moves);
            remove(root.as_path());
        },
    );
}

/// A loose ref appearing over the branch `packed-refs` held drops the read.
#[test]
fn a_packed_ref_overlaid_by_a_loose_one_drops_the_read_beside_the_check() {
    // What: the body runs in a child of its own (see the import's file). Why: the record this control writes belongs to
    //  the whole process.
    run_the_body_in_a_child_of_its_own(
        module_path!(),
        "a_packed_ref_overlaid_by_a_loose_one_drops_the_read_beside_the_check",
        || {
            let root: PathBuf = fixture("moved-packed");
            let repo: PathBuf = a_clean_source(root.as_path(), "moved");
            the_stale_read_is_dropped(
                repo.as_path(),
                Some(the_branch_lives_only_in_packed_refs),
                commit_of_the_same_tree,
            );
            remove(root.as_path());
        },
    );
}

/// A moving detached `HEAD` drops the read.
#[test]
fn a_detached_head_moving_drops_the_read_beside_the_check() {
    // What: the body runs in a child of its own (see the import's file). Why: the record this control writes belongs to
    //  the whole process.
    run_the_body_in_a_child_of_its_own(
        module_path!(),
        "a_detached_head_moving_drops_the_read_beside_the_check",
        || {
            let root: PathBuf = fixture("moved-detached");
            let repo: PathBuf = a_clean_source(root.as_path(), "moved");
            the_stale_read_is_dropped(
                repo.as_path(),
                Some(the_head_is_detached),
                commit_of_the_same_tree,
            );
            remove(root.as_path());
        },
    );
}

/// `HEAD` moving to a commit of another tree drops the read,
/// and the tree the check proved decides the paths.
#[test]
fn a_head_moved_to_another_tree_drops_the_read_beside_the_check() {
    // What: the body runs in a child of its own (see the import's file). Why: the record this control writes belongs to
    //  the whole process.
    run_the_body_in_a_child_of_its_own(
        module_path!(),
        "a_head_moved_to_another_tree_drops_the_read_beside_the_check",
        || {
            let root: PathBuf = fixture("moved-tree");
            let repo: PathBuf = a_clean_source(root.as_path(), "moved");
            the_stale_read_is_dropped(repo.as_path(), None, the_head_moves_to_another_tree);
            remove(root.as_path());
        },
    );
}

/// A linked worktree's own `HEAD` moving drops the read.
#[test]
fn a_linked_worktrees_head_moving_drops_the_read_beside_the_check() {
    let root: PathBuf = fixture("moved-linked");
    let repo: PathBuf = a_clean_source(root.as_path(), "linked-main");
    let made: PathBuf = root.join("linked");
    git(
        repo.as_path(),
        &[
            "worktree",
            "add",
            "--quiet",
            "-b",
            "side",
            made.to_str().expect("utf8"),
        ],
    );
    let linked: PathBuf = std::fs::canonicalize(made).expect("canonical");
    // A checkout made a moment ago is racy against its own index, and the clean check refuses that until the files are older.
    age_every_file(linked.as_path());
    let common: PathBuf = repo.join(".git");
    let identity = WorktreeIdentity::LinkedWorktree {
        worktree_root: linked.clone(),
        git_dir: common.join("worktrees").join("linked"),
        common_dir: common,
    };
    let context: GitContext = git_context();
    let started: SizeReadBesideTheCheck =
        start_beside_the_check(&context, &identity).expect("a read starts");
    commit_of_the_same_tree(linked.as_path());
    let source: SnapshotSource =
        source_refusal(&context, &identity).expect("the linked source is clean");
    let mut held: Option<SizeReadBesideTheCheck> = Some(started);
    let fence: Fence = fence_the_clone_with_the_read_beside_the_check(&source, &context, &mut held)
        .expect("the fence decides");
    assert!(
        held.is_none(),
        "the fence ended the read of the commit before the move"
    );
    let serial: Fence = fence_the_clone(&source, &context).expect("the serial fence decides");
    assert_eq!(
        (fence.git_writes, fence.carried),
        (serial.git_writes, serial.carried)
    );
    remove(root.as_path());
}

/// A linked worktree's settled own `HEAD` is the positive control for its own resolution:
/// the read lists that `HEAD`,
/// not the main worktree's.
#[test]
fn a_linked_worktrees_settled_head_uses_the_read_beside_the_check() {
    // What: the body runs in a child of its own (see the import's file). Why: the record this control writes belongs to
    //  the whole process.
    run_the_body_in_a_child_of_its_own(
        module_path!(),
        "a_linked_worktrees_settled_head_uses_the_read_beside_the_check",
        || {
            let root: PathBuf = fixture("linked-settled");
            let repo: PathBuf = a_clean_source(root.as_path(), "linked-main");
            let first: String = the_head_commit(repo.as_path());
            // The main checkout moves on, so its `HEAD` names a commit the linked worktree's does not.
            commit_of_another_tree(repo.as_path());
            let made: PathBuf = root.join("linked");
            git(
                repo.as_path(),
                &[
                    "worktree",
                    "add",
                    "--quiet",
                    "-b",
                    "side",
                    made.to_str().expect("utf8"),
                    first.as_str(),
                ],
            );
            let linked: PathBuf = std::fs::canonicalize(made).expect("canonical");
            age_every_file(linked.as_path());
            // The checkout's index records the times the files had when it was written; refreshing them records the aged ones,
            // so every entry is older than the index that holds it.
            git(linked.as_path(), &["update-index", "--really-refresh"]);
            let common: PathBuf = repo.join(".git");
            let identity = WorktreeIdentity::LinkedWorktree {
                worktree_root: linked.clone(),
                git_dir: common.join("worktrees").join("linked"),
                common_dir: common,
            };
            let context: GitContext = git_context();
            // As in an add, the record is begun before the read, so the read's own Git run is one of its steps.
            begin_timing(repo.join(".git"), true);
            let started: SizeReadBesideTheCheck =
                start_beside_the_check(&context, &identity).expect("a read starts");
            let source: SnapshotSource =
                source_refusal(&context, &identity).expect("the linked source is clean");
            let mut held: Option<SizeReadBesideTheCheck> = Some(started);
            let fence: Fence =
                fence_the_clone_with_the_read_beside_the_check(&source, &context, &mut held)
                    .expect("the fence decides");
            finish_timing(0);
            assert!(
                held.is_none(),
                "the read listed the linked worktree's own HEAD, which is the commit the check proved"
            );
            let record: String = the_record(repo.as_path());
            assert_eq!(
                the_calls(record.as_str(), "git ls-tree"),
                Some(1),
                "a read of the main checkout's HEAD would have been dropped and read here: {record}"
            );
            let serial: Fence =
                fence_the_clone(&source, &context).expect("the serial fence decides");
            assert_eq!(
                (fence.git_writes, fence.carried),
                (serial.git_writes, serial.carried)
            );
            remove(root.as_path());
        },
    );
}

/// What:
///  The wait this control gives the join's deadline:
///  fifty milliseconds,
///  where the release's own wait is two minutes and seven seconds.
/// Why:
///   The join waits `THE_JOIN_DEADLINE`,
///  which is `PLUMBING_STEP_CEILING` plus `SHORT_EXTRA_WAIT`
///  (`worktree_clone_conversion_size_read_answer.rs`),
///  and a control that shows the sentence a deadline gives cannot spend two minutes on it;
/// the sentence names whatever deadline is in force,
///  so the assertion below is derived from this value and not from a copy of it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const THE_CONTROL_DEADLINE = 50; // ms
/// ```
const THE_CONTROL_DEADLINE: Duration = Duration::from_millis(50);

/// What:
///  A read that outlives the join's deadline refuses the rung in the sentence a failed read gives.
/// Why:
///   That deadline is measured from the join's own wait
///  (`SizeReadBesideTheCheck::answer_within_the_deadline` hands it to `recv_timeout`),
///  never from the read's start,
///  and the join runs after the source check and after `git check-attr`:
/// a read started before them can answer inside a window that begins later than it did,
///  which is what held the rung in a wide threaded run of the `worktree` module (issue 6603).
///  So the hold that keeps the read from answering covers the read's whole life:
///  it is taken before the read is started,
///  and its release waits until the fixture this control built is gone.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// test('a read that outlives its deadline refuses the rung', () => { /* the body is in a child of its own */ });
/// ```
#[test]
fn a_read_that_outlives_its_deadline_refuses_the_rung() {
    // What: the body runs in a child of its own (see the import's file). Why: the hold that makes this control's read
    //  outlive its deadline is a seam every read of the process waits at.
    run_the_body_in_a_child_of_its_own(
        module_path!(),
        "a_read_that_outlives_its_deadline_refuses_the_rung",
        || {
            let root: PathBuf = fixture("deadline");
            let repo: PathBuf = a_clean_source(root.as_path(), "deadline");
            let context: GitContext = git_context();
            // What: the hold that makes this read answer nothing, taken before the read it holds is started. Why: see
            //  the doc comment above; armed after the start, the read passes the seam unheld on a host that keeps this
            //  thread from reaching the arm, and answers inside a deadline that began after it did.
            let hold = a_control_holds_the_read();
            let started: SizeReadBesideTheCheck =
                start_beside_the_check(&context, &main_identity(repo.as_path()))
                    .expect("a read starts");
            let shortened = a_control_shortens_the_deadline_to(THE_CONTROL_DEADLINE);
            let mut held: Option<SizeReadBesideTheCheck> = Some(started);
            let refusal: String = match the_fence(repo.as_path(), &context, &mut held) {
                // What: the fence decided, which it does only with an answer the read sent inside the deadline. Why:
                //  a held read sends none, so this is the control's own failure and it names what the fence decided
                //  with.
                Ok(decided) => panic!(
                    "the rung is held rather than refused: the fence decided with {} path(s) for Git to write and {} it may carry, and the read it joined answered inside {THE_CONTROL_DEADLINE:?}",
                    decided.git_writes.len(),
                    decided.carried,
                ),
                // What: the sentence a fence whose read answered nothing gives. Why: the assertions below judge it.
                Err(reason) => reason,
            };
            assert!(
                refusal.starts_with("a Git run of the fence could not start ("),
                "{refusal}"
            );
            assert!(
                refusal
                    .contains(format!("did not answer within {THE_CONTROL_DEADLINE:?}").as_str()),
                "{refusal}"
            );
            // What: the fixture goes first, and the hold's release last. Why: the release hands the read on to its Git
            //  run, and a release before this line would let that run start inside a folder being deleted here.
            remove(root.as_path());
            drop(hold);
            drop(shortened);
        },
    );
}

/// A read whose task dies refuses the rung in the sentence a failed read gives.
#[test]
fn a_read_whose_task_dies_refuses_the_rung() {
    // What: the body runs in a child of its own (see the import's file). Why: the stand-in that makes this control's
    //  read die reaches every read of the process.
    run_the_body_in_a_child_of_its_own(
        module_path!(),
        "a_read_whose_task_dies_refuses_the_rung",
        || {
            let root: PathBuf = fixture("dies");
            let repo: PathBuf = a_clean_source(root.as_path(), "dies");
            let dies = a_control_makes_the_read_die();
            let context: GitContext = git_context();
            let started: SizeReadBesideTheCheck =
                start_beside_the_check(&context, &main_identity(repo.as_path()))
                    .expect("a read starts");
            let mut held: Option<SizeReadBesideTheCheck> = Some(started);
            let outcome: Result<Fence, String> = the_fence(repo.as_path(), &context, &mut held);
            let Err(reason) = outcome else {
                panic!("the rung is refused rather than held")
            };
            assert!(
                reason.starts_with("a Git run of the fence could not start ("),
                "{reason}"
            );
            drop(dies);
            remove(root.as_path());
        },
    );
}

/// A read that cannot start gives exactly the sentence the serial read gives.
#[test]
fn a_read_that_cannot_start_gives_the_serial_reads_sentence() {
    let root: PathBuf = fixture("cannot-start");
    let repo: PathBuf = a_clean_source(root.as_path(), "cannot-start");
    let mut broken: GitContext = git_context();
    broken.real_git = root.join("no-git-here");
    let identity: WorktreeIdentity = main_identity(repo.as_path());
    let early: String = start_beside_the_check(&broken, &identity)
        .expect("a read starts")
        .join()
        .expect_err("the read cannot start");
    let commit: String = String::from_utf8(git(repo.as_path(), &["rev-parse", "HEAD"]).stdout)
        .expect("utf8")
        .trim()
        .to_string();
    let serial: String = blob_sizes(&broken, repo.as_path(), commit.as_str())
        .expect_err("the serial read cannot start");
    assert_eq!(early, serial, "one sentence names both runs");
    remove(root.as_path());
}

/// Give every file below `root` the fixture's own past time,
/// so the index that was written a moment ago is newer than all of them.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// for (const entry of readdirSync(root, { withFileTypes: true })) { entry.isDirectory() ? ageEveryFile(join(root, entry.name)) : utimesSync(join(root, entry.name), past, past); }
/// ```
fn age_every_file(root: &Path) {
    for entry in std::fs::read_dir(root).expect("the checkout").flatten() {
        let path: PathBuf = entry.path();
        if entry.file_type().expect("a file type").is_dir() {
            if path.file_name() != Some(std::ffi::OsStr::new(".git")) {
                age_every_file(path.as_path());
            }
            continue;
        }
        monochromatic_disposable_test_folders::folders_child_processes_and_sinks_a_test_throws_away::disposable_test_folders::age(path.as_path());
    }
}

/// The commit `HEAD` names,
/// as a fixture's own Git spells it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const head = execFileSync(git, ['rev-parse', 'HEAD'], { cwd: repo }).toString().trim();
/// ```
fn the_head_commit(repo: &Path) -> String {
    return String::from_utf8(git(repo, &["rev-parse", "HEAD"]).stdout)
        .expect("utf8")
        .trim()
        .to_string();
}

/// The read leaves another step's failure note alone,
/// and asks Git for the sizes it decides with.
#[test]
fn the_read_beside_the_check_leaves_another_steps_note_alone() {
    // What: the body runs in a child of its own (see the import's file). Why: the note of the last failed Git step
    //  belongs to the whole process, so a test beside this one took it or wrote over it.
    run_the_body_in_a_child_of_its_own(
        module_path!(),
        "the_read_beside_the_check_leaves_another_steps_note_alone",
        || {
            let root: PathBuf = fixture("note");
            let repo: PathBuf = a_clean_source(root.as_path(), "note");
            crate::running_the_real_git_program::the_decisions_records_and_answer_of_one_git_step::git_step_failure::note_failed_step("git add", Some(1));
            let sizes: BlobSizes =
                start_beside_the_check(&git_context(), &main_identity(repo.as_path()))
                    .expect("a read starts")
                    .join()
                    .expect("the sizes");
            assert_eq!(sizes.len(), 2, "both tracked paths have a size");
            assert_eq!(
                crate::running_the_real_git_program::the_decisions_records_and_answer_of_one_git_step::git_step_failure::drain_failed_step(),
                Some(crate::running_the_real_git_program::the_decisions_records_and_answer_of_one_git_step::git_step_failure::FailedStep {
                    name: String::from("git add"),
                    status: Some(1)
                }),
                "the read took no note of its own"
            );
            remove(root.as_path());
        },
    );
}

/// The early read's request is the only thing that differs from the serial one,
/// and it carries the no-fetch variable on every source and no option.
#[test]
fn the_early_read_runs_without_lazy_fetch_and_outside_the_note() {
    let read: GitRequest = the_early_read_request(Path::new("/nowhere"), "HEAD");
    assert!(
        read.beside_another_step,
        "the read leaves the failed-step note alone"
    );
    assert!(
        read.end_with_the_starting_thread,
        "the read's child ends with the thread that starts it"
    );
    assert_eq!(
        read.environment,
        vec![(OsString::from("GIT_NO_LAZY_FETCH"), OsString::from("1"))],
        "every early read carries the variable, with no test of the source"
    );
    assert_eq!(
        read.arguments,
        vec![
            OsString::from("ls-tree"),
            OsString::from("-r"),
            OsString::from("-l"),
            OsString::from("-z"),
            OsString::from("HEAD")
        ],
        "the option is not used: an older Git refuses it and a plain source would fall to Git's checkout"
    );
}

/// The sizes both reads answer are the same map for the same commit.
#[test]
fn the_early_read_answers_the_map_the_serial_read_answers() {
    let root: PathBuf = fixture("same-map");
    let repo: PathBuf = a_clean_source(root.as_path(), "same-map");
    let context: GitContext = git_context();
    let early: BlobSizes = start_beside_the_check(&context, &main_identity(repo.as_path()))
        .expect("a read starts")
        .join()
        .expect("the sizes");
    let serial: BlobSizes = blob_sizes(
        &context,
        repo.as_path(),
        the_head_commit(repo.as_path()).as_str(),
    )
    .expect("the serial sizes");
    assert_eq!(early, serial);
    remove(root.as_path());
}

/// The read travels as the add's own value:
/// no process-wide slot holds it,
///  and the ladder carries it from the start to its own end.
#[test]
fn no_process_wide_slot_holds_the_read_beside_the_check() {
    let here: String = std::fs::read_to_string(concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/src/extra_working_folders_for_one_project/making_a_worktree_quickly/worktree_clone_conversion_size_read.rs"
    ))
    .expect("this module's source");
    // Each `static` declaration is read whole, up to its semicolon, whatever lines rustfmt breaks it over,
    //  so a type written on the line after the name is read with it; comment lines are not code.
    let code: String = here
        .lines()
        .filter(|line| {
            return !line.trim_start().starts_with("//");
        })
        .collect::<Vec<&str>>()
        .join(" ")
        .split_whitespace()
        .collect::<Vec<&str>>()
        .join(" ");
    for declaration in code.split("static ").skip(1) {
        let item: &str = declaration.split(';').next().unwrap_or(declaration);
        assert!(
            !item.contains("SizeReadBesideTheCheck"),
            "a process-wide slot would carry one command's read into another: static {item}"
        );
    }
    let ladder: String = std::fs::read_to_string(concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/src/extra_working_folders_for_one_project/making_a_worktree_quickly/worktree_ladder_run.rs"
    ))
    .expect("the ladder's source");
    // The field is read without its blanks, so the type rustfmt puts on the next line reads as the same field.
    let ladder_code: String = ladder.split_whitespace().collect();
    assert!(
        ladder_code.contains("pub(crate)sizes_beside:Option<crate::extra_working_folders_for_one_project::making_a_worktree_quickly::worktree_clone_conversion_size_read_answer::SizeReadBesideTheCheck>"),
        "the add owns its read"
    );
}

/// What:
///  The record a settle writes for a read with a chosen answer.
/// Why:
///   The two answers a settle can get are facts about the add,
///  and a hand-made receiver states each one without a running Git.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const settledRecord = (answer?: [number, Result]) => { const started = makeRead(answer); beginTiming(); started.settle(); finishTiming(0); return record(); };
/// ```
fn settle_with(answer: Option<ReadAnswer>) -> String {
    let root: PathBuf = fixture(if answer.is_some() {
        "settle-answered"
    } else {
        "settle-running"
    });
    let repo: PathBuf = a_clean_source(root.as_path(), "settle");
    let (sender, receiver) = std::sync::mpsc::channel();
    if let Some((spent, outcome)) = answer {
        sender.send((spent, outcome)).expect("the receiver is held");
    }
    let read: SizeReadBesideTheCheck = SizeReadBesideTheCheck {
        commit: String::from("the commit"),
        answer: receiver,
        child: std::sync::Arc::new(std::sync::atomic::AtomicI32::new(0)),
    };
    begin_timing(repo.join(".git"), true);
    read.settle();
    finish_timing(0);
    let record: String = the_record(repo.as_path());
    drop(sender);
    remove(root.as_path());
    return record;
}

/// A read that has already answered is stated as the work it cost,
/// with no wait of the adding thread.
#[test]
fn a_read_that_already_answered_is_stated_as_work() {
    // What: the body runs in a child of its own (see the import's file). Why: the record this control writes belongs to
    //  the whole process, and beside other tests it lost its work entry.
    run_the_body_in_a_child_of_its_own(
        module_path!(),
        "a_read_that_already_answered_is_stated_as_work",
        || {
            let record: String =
                settle_with(Some((Duration::from_millis(7), Ok(BlobSizes::default()))));
            assert!(
                the_record_states(record.as_str(), WORK),
                "the read's own cost is the record's work: {record}"
            );
            assert!(
                record.contains("\"calls\":1"),
                "the work is one entry: {record}"
            );
            assert!(
                !the_record_states(record.as_str(), "fenceSizesWaitingForTheRead"),
                "the settle entered no wait: {record}"
            );
        },
    );
}

/// A read that has not answered is stated as started and not joined,
/// and the add ends without waiting for it.
#[test]
fn a_read_that_has_not_answered_is_started_and_not_joined() {
    // What: the body runs in a child of its own (see the import's file). Why: the record this control writes belongs to
    //  the whole process, and beside other tests it took their work entries for its own.
    run_the_body_in_a_child_of_its_own(
        module_path!(),
        "a_read_that_has_not_answered_is_started_and_not_joined",
        || {
            let began = std::time::Instant::now();
            let record: String = settle_with(None);
            let elapsed: Duration = began.elapsed();
            assert!(
                elapsed < Duration::from_secs(2),
                "the settle never waits for the read: {elapsed:?}"
            );
            assert!(
                record.contains("\"fenceSizesBesideTheCheck\":\"started and not joined\""),
                "the record states the read was started and not joined: {record}"
            );
            assert!(
                !the_record_states(record.as_str(), WORK),
                "a read still running has no cost to state: {record}"
            );
            assert!(
                !the_record_states(record.as_str(), "fenceSizesWaitingForTheRead"),
                "the settle entered no wait: {record}"
            );
        },
    );
}

/// An add that never reaches the fence states the read it holds as started and not joined,
/// and ends without waiting for it.
#[test]
fn an_add_that_never_reaches_the_fence_does_not_wait_for_the_read() {
    // What: the body runs in a child of its own (see the import's file). Why: the hold on the read and the record this
    //  control writes both belong to the whole process.
    run_the_body_in_a_child_of_its_own(
        module_path!(),
        "an_add_that_never_reaches_the_fence_does_not_wait_for_the_read",
        || {
            let root: PathBuf = fixture("settled-only");
            let repo: PathBuf = a_clean_source(root.as_path(), "settled-only");
            let destination: PathBuf = root.join("topic");
            let started: SizeReadBesideTheCheck =
                start_beside_the_check(&git_context(), &main_identity(repo.as_path()))
                    .expect("a read starts");
            let hold = a_control_holds_the_read();
            begin_timing(repo.join(".git"), true);
            let ladder: Ladder = Ladder {
                plan: None,
                rung: Rung::Git(None),
                slow: None,
                sizes_beside: Some(started),
            };
            let mut runner = no_runner();
            let began = std::time::Instant::now();
            let result = ladder.finish(
                GitStatus {
                    code: Some(0),
                },
                &mut runner,
                &git_context(),
                &mut std::io::sink(),
                &mut std::io::sink(),
            );
            let elapsed: Duration = began.elapsed();
            finish_timing(0);
            drop(hold);
            assert_eq!(
                result.git,
                GitStatus {
                    code: Some(0)
                }
            );
            assert!(
                elapsed < Duration::from_secs(2),
                "a held read does not hold the add: {elapsed:?}"
            );
            let record: String = the_record(repo.as_path());
            assert!(
                record.contains("\"fenceSizesBesideTheCheck\":\"started and not joined\""),
                "the add states the read it did not join: {record}"
            );
            assert!(
                !the_record_states(record.as_str(), "fenceSizesWaitingForTheRead"),
                "the add entered no wait: {record}"
            );
            assert!(
                !destination.exists(),
                "the read writes nothing where the worktree goes"
            );
            remove(root.as_path());
        },
    );
}

/// A sparse partial clone of `origin` with the cone on `dir0`,
/// so every blob of `dir1` is missing.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// git(root, ['clone', '--sparse', '--filter=blob:none', `file://${origin}`, clone]); git(clone, ['sparse-checkout', 'set', 'dir0']);
/// ```
fn a_sparse_partial_clone(
    origin: &Path,
    root: &Path,
    name: &str,
) -> PathBuf {
    let clone: PathBuf = root.join(name);
    let url: String = format!("file://{}", origin.display());
    git(
        root,
        &[
            "clone",
            "--quiet",
            "--sparse",
            "--filter=blob:none",
            url.as_str(),
            clone.to_str().expect("utf8"),
        ],
    );
    git(clone.as_path(), &["sparse-checkout", "set", "dir0"]);
    return std::fs::canonicalize(clone).expect("canonical");
}

/// What:
///  An origin with three blobs in each of `dir0` and `dir1`,
///  whose upload wants the filter a partial clone asks for.
/// Why:
///   Every shape below starts from a sparse partial clone of it,
/// so `dir1`'s six blobs are the ones a lazy fetch downloads.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// for (const d of ['dir0', 'dir1']) for (let i = 0; i < 3; i += 1) writeFile(join(origin, d, `f${i}.txt`), `${d}-${i}\n`); git(origin, ['add', '--all']); git(origin, ['commit', '-m', 'blobs']); git(origin, ['config', 'uploadpack.allowfilter', 'true']);
/// ```
fn a_partial_clone_origin(root: &Path) -> PathBuf {
    let origin: PathBuf = root.join("origin");
    for directory in ["dir0", "dir1"] {
        std::fs::create_dir_all(origin.join(directory)).expect("a directory");
        for index in 0..3 {
            std::fs::write(
                origin.join(directory).join(format!("f{index}.txt")),
                format!("{directory}-{index}\n"),
            )
            .expect("a blob");
        }
    }
    git(
        origin.as_path(),
        &["init", "--quiet", "--initial-branch=main"],
    );
    git(origin.as_path(), &["add", "--all"]);
    git(origin.as_path(), &["commit", "--quiet", "--message=blobs"]);
    git(
        origin.as_path(),
        &["config", "uploadpack.allowfilter", "true"],
    );
    return std::fs::canonicalize(origin).expect("canonical");
}

/// What:
///  How many objects the clone does not hold,
///  and how many packs it holds.
/// Why:
///   A lazy fetch writes a pack for what it downloads and makes the missing objects present,
/// so the pair answers whether a read fetched anything.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const missing = git(clone, ['rev-list', '--objects', '--all', '--missing=print']).split('\n').filter((line) => line.startsWith('?')).length;
/// const packs = readdirSync(join(clone, '.git/objects/pack')).filter((name) => name.endsWith('.pack')).length;
/// ```
fn missing_and_packs(clone: &Path) -> (usize, usize) {
    let listed: std::process::Output = git_output(
        clone,
        &["rev-list", "--objects", "--all", "--missing=print"],
    );
    let missing: usize = listed
        .stdout
        .split(|byte| return *byte == b'\n')
        .filter(|line| return line.first() == Some(&b'?'))
        .count();
    let packs: usize = std::fs::read_dir(clone.join(".git/objects/pack"))
        .map(|entries| {
            return entries
                .flatten()
                .filter(|entry| {
                    return entry.path().extension() == Some(std::ffi::OsStr::new("pack"));
                })
                .count();
        })
        .unwrap_or(0);
    return (missing, packs);
}

/// What:
///  Remove every `.promisor` marker from the clone's pack directory.
/// Why:
///   The integrated recheck's misses were promisor remotes with no marker in the pack directory
///  (the integration recheck's High 1 of 2026-11-22);
/// a control has to take the markers away to reproduce them.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// for (const name of readdirSync(join(clone, '.git/objects/pack'))) if (name.endsWith('.promisor')) rmSync(join(clone, '.git/objects/pack', name));
/// ```
fn remove_every_promisor_marker(clone: &Path) {
    let packs: PathBuf = clone.join(".git/objects/pack");
    for entry in std::fs::read_dir(packs)
        .expect("the pack directory")
        .flatten()
    {
        if entry.path().extension() == Some(std::ffi::OsStr::new("promisor")) {
            std::fs::remove_file(entry.path()).expect("the marker goes");
        }
    }
}

/// What:
///  Move the remote's promisor flags out of the common config and into `remote-flags.cfg`,
///  which the common config includes,
///  and take the pack markers away.
/// Why:
///   This is the shape the recheck made fetch:
/// a promisor remote whose flags arrive through an included file,
///  with no word `promisor` in the common config and no `.promisor` marker.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// git(clone, ['config', '--unset', 'remote.origin.promisor']); git(clone, ['config', '--unset', 'remote.origin.partialclonefilter']); git(clone, ['config', 'include.path', 'remote-flags.cfg']); git(clone, ['config', '--file', '.git/remote-flags.cfg', 'remote.origin.promisor', 'true']); git(clone, ['config', '--file', '.git/remote-flags.cfg', 'remote.origin.partialclonefilter', 'blob:none']); removeEveryPromisorMarker(clone);
/// ```
fn the_promisor_flags_in_an_included_file(clone: &Path) {
    let _unset_promisor: std::process::Output =
        git_output(clone, &["config", "--unset", "remote.origin.promisor"]);
    let _unset_filter: std::process::Output = git_output(
        clone,
        &["config", "--unset", "remote.origin.partialclonefilter"],
    );
    git(clone, &["config", "include.path", "remote-flags.cfg"]);
    let flags: PathBuf = clone.join(".git/remote-flags.cfg");
    git(
        clone,
        &[
            "config",
            "--file",
            flags.to_str().expect("utf8"),
            "remote.origin.promisor",
            "true",
        ],
    );
    git(
        clone,
        &[
            "config",
            "--file",
            flags.to_str().expect("utf8"),
            "remote.origin.partialclonefilter",
            "blob:none",
        ],
    );
    remove_every_promisor_marker(clone);
}

/// What:
///  A read started beside the check,
///  joined and counted:
///  the clone's missing objects and packs before and after,
///  which are equal when the read fetched nothing.
/// Why:
///   The join is what lets a late fetch land before the count;
/// the old control settled without waiting,
///  so a fetch could arrive after it looked
///  (the integration recheck's High 1 of 2026-11-22).
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const before = missingAndPacks(clone); startBesideTheCheck(context, identity).join(); return [before, missingAndPacks(clone)];
/// ```
fn an_early_read_joined_leaves_the_clone_alone(
    clone: &Path,
    context: &GitContext,
) -> ((usize, usize), (usize, usize)) {
    let before: (usize, usize) = missing_and_packs(clone);
    let _answer: Result<BlobSizes, String> = start_beside_the_check(context, &main_identity(clone))
        .expect("a read starts before the check")
        .join();
    return (before, missing_and_packs(clone));
}

/// A sparse partial clone the check refuses fetches nothing,
/// and the read without the variable is the positive control that its count can move.
#[test]
fn a_read_beside_the_check_writes_nothing_into_a_sparse_partial_clone_the_check_refuses() {
    let root: PathBuf = fixture("partial");
    let origin: PathBuf = a_partial_clone_origin(root.as_path());
    let context: GitContext = git_context();
    let refused: PathBuf = a_sparse_partial_clone(origin.as_path(), root.as_path(), "refused");
    let before: (usize, usize) = missing_and_packs(refused.as_path());
    assert!(
        before.0 > 0,
        "the clone is missing the blobs the cone leaves out: {before:?}"
    );
    let identity: WorktreeIdentity = main_identity(refused.as_path());
    let started: SizeReadBesideTheCheck =
        start_beside_the_check(&context, &identity).expect("a read starts before the check");
    let refusal =
        source_refusal(&context, &identity).expect_err("the check refuses the sparse checkout");
    assert!(
        refusal.reason.contains("sparse checkout"),
        "{}",
        refusal.reason
    );
    // The read is joined, not settled: a fetch that lands late must still be seen by the count.
    let _answer: Result<BlobSizes, String> = started.join();
    assert_eq!(
        missing_and_packs(refused.as_path()),
        before,
        "the read fetched nothing into the source the check refused"
    );
    // The positive control: the same read without GIT_NO_LAZY_FETCH fetches, so the count above is one that can move.
    let fetched: PathBuf = a_sparse_partial_clone(origin.as_path(), root.as_path(), "fetched");
    let before_the_serial_read: (usize, usize) = missing_and_packs(fetched.as_path());
    let _serial: BlobSizes = blob_sizes(
        &context,
        fetched.as_path(),
        the_head_commit(fetched.as_path()).as_str(),
    )
    .expect("the serial read");
    assert_ne!(
        missing_and_packs(fetched.as_path()),
        before_the_serial_read,
        "the serial read fetches, so the pair can move"
    );
    remove(root.as_path());
}

/// The promisor remote whose flags arrive through an included file fetches nothing.
#[test]
fn a_read_with_the_promisor_flags_in_an_included_file_fetches_nothing() {
    let root: PathBuf = fixture("promisor-include");
    let origin: PathBuf = a_partial_clone_origin(root.as_path());
    let clone: PathBuf = a_sparse_partial_clone(origin.as_path(), root.as_path(), "included");
    the_promisor_flags_in_an_included_file(clone.as_path());
    let (before, after) =
        an_early_read_joined_leaves_the_clone_alone(clone.as_path(), &git_context());
    assert!(
        before.0 > 0,
        "the clone is missing the blobs the cone leaves out: {before:?}"
    );
    assert_eq!(
        after, before,
        "the flags arriving through an include fetch nothing"
    );
    remove(root.as_path());
}

/// The promisor remote set only through `GIT_CONFIG_COUNT` and its keys fetches nothing.
#[test]
fn a_read_with_the_promisor_remote_from_the_environment_fetches_nothing() {
    // What: the body runs in a child of its own (see the import's file). Why: the variables that name the promisor
    //  remote are the environment of the whole process, which every other test's Git child inherits, and this control
    //  removed them only where its read returned.
    run_the_body_in_a_child_of_its_own(
        module_path!(),
        "a_read_with_the_promisor_remote_from_the_environment_fetches_nothing",
        || {
            let root: PathBuf = fixture("promisor-environment");
            let origin: PathBuf = a_partial_clone_origin(root.as_path());
            let clone: PathBuf =
                a_sparse_partial_clone(origin.as_path(), root.as_path(), "environment");
            let _unset_promisor: std::process::Output = git_output(
                clone.as_path(),
                &["config", "--unset", "remote.origin.promisor"],
            );
            let _unset_filter: std::process::Output = git_output(
                clone.as_path(),
                &["config", "--unset", "remote.origin.partialclonefilter"],
            );
            let _unset_default: std::process::Output = git_output(
                clone.as_path(),
                &["config", "--unset", "extensions.partialclone"],
            );
            remove_every_promisor_marker(clone.as_path());
            // SAFETY: nextest gives this control its own process, and no thread reads the environment before these are set.
            unsafe {
                std::env::set_var("GIT_CONFIG_COUNT", "2");
                std::env::set_var("GIT_CONFIG_KEY_0", "remote.origin.promisor");
                std::env::set_var("GIT_CONFIG_VALUE_0", "true");
                std::env::set_var("GIT_CONFIG_KEY_1", "remote.origin.partialclonefilter");
                std::env::set_var("GIT_CONFIG_VALUE_1", "blob:none");
            }
            let (before, after) =
                an_early_read_joined_leaves_the_clone_alone(clone.as_path(), &git_context());
            // SAFETY: this control's own process, and the read has ended.
            unsafe {
                std::env::remove_var("GIT_CONFIG_COUNT");
                std::env::remove_var("GIT_CONFIG_KEY_0");
                std::env::remove_var("GIT_CONFIG_VALUE_0");
                std::env::remove_var("GIT_CONFIG_KEY_1");
                std::env::remove_var("GIT_CONFIG_VALUE_1");
            }
            assert!(
                before.0 > 0,
                "the clone is missing the blobs the cone leaves out: {before:?}"
            );
            assert_eq!(
                after, before,
                "a remote from the environment fetches nothing"
            );
            remove(root.as_path());
        },
    );
}

/// A `--reference` clone of a partial clone,
/// with its promisor flags in an include,
/// fetches nothing.
#[test]
fn a_read_beside_a_reference_clone_of_a_partial_clone_fetches_nothing() {
    let root: PathBuf = fixture("promisor-reference");
    let origin: PathBuf = a_partial_clone_origin(root.as_path());
    let partial: PathBuf =
        a_sparse_partial_clone(origin.as_path(), root.as_path(), "reference-source");
    let reference: PathBuf = root.join("reference");
    let url: String = format!("file://{}", origin.display());
    git(
        root.as_path(),
        &[
            "clone",
            "--quiet",
            "--sparse",
            "--reference",
            partial.to_str().expect("utf8"),
            "--filter=blob:none",
            url.as_str(),
            reference.to_str().expect("utf8"),
        ],
    );
    git(reference.as_path(), &["sparse-checkout", "set", "dir0"]);
    let canonical_reference: PathBuf = std::fs::canonicalize(reference).expect("canonical");
    the_promisor_flags_in_an_included_file(canonical_reference.as_path());
    let (before, after) =
        an_early_read_joined_leaves_the_clone_alone(canonical_reference.as_path(), &git_context());
    assert!(
        before.0 > 0,
        "the reference clone is missing the blobs its alternate lacks: {before:?}"
    );
    assert_eq!(
        after, before,
        "the flags arriving through an include on a reference clone fetch nothing"
    );
    remove(root.as_path());
}

/// What:
///  Whether the process `pid` still exists.
/// Why:
///   A child that ended is a fact the kernel answers without a signal reaching anyone.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const alive = (pid) => { try { process.kill(pid, 0); return true; } catch { return false; } };
/// ```
fn alive(pid: i32) -> bool {
    return unsafe { libc::kill(pid, 0) } == 0;
}

/// The fake Git program of the child control:
/// an `ls-tree` run writes its own process id and then sleeps out any add,
/// and every other command is the fixture's real Git.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const script = `#!/bin/sh\nfor arg in "$@"; do if [ "$arg" = ls-tree ]; then printf '%s' "$$" > '${marker}'; exec sleep 30; fi; done\nexec /usr/bin/git "$@"\n`;
/// ```
fn a_git_whose_size_read_holds(wrote: &Path) -> String {
    // The id goes to a temporary name and is renamed into place, so a reader never sees the file before it holds
    //  a whole process id (the integration recheck's Medium 2 of 2026-11-22).
    return format!(
        "#!/bin/sh\nfor arg in \"$@\"; do\n  if [ \"$arg\" = \"ls-tree\" ]; then\n    printf '%s' \"$$\" > '{wrote}.tmp'\n    mv '{wrote}.tmp' '{wrote}'\n    exec sleep 30\n  fi\ndone\nexec /usr/bin/git \"$@\"\n",
        wrote = wrote.display()
    );
}

/// Wait,
/// bounded,
/// until `path` holds a process id,
/// then answer it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const pidFrom = async (path) => { while (!exists(path) && Date.now() < deadline) await sleep(5); return Number(readFile(path)); };
/// ```
fn a_process_id_written_within(path: &Path) -> i32 {
    let deadline = std::time::Instant::now() + Duration::from_secs(5);
    while std::time::Instant::now() < deadline {
        if let Some(pid) = a_process_id_in(path) {
            return pid;
        }
        std::thread::sleep(Duration::from_millis(5));
    }
    panic!("the fake Git wrote a process id within 5 s");
}

/// What:
///  The process id `path` holds,
///  or nothing while the file is absent or holds no whole id.
/// Why:
///   The marker is written by another process,
///  and a reader that takes the file's existence for its content can read an empty file;
///  a whole,
/// parseable id is the only thing either side of the marker may act on.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const processIdIn = (path) => { try { const text = readFileSync(path, 'utf8').trim(); return /^\d+$/.test(text) ? Number(text) : undefined; } catch { return undefined; } };
/// ```
fn a_process_id_in(path: &Path) -> Option<i32> {
    let text: String = std::fs::read_to_string(path).ok()?;
    return text.trim().parse().ok();
}

/// Wait,
/// bounded,
/// for `pid` to be gone.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const goneWithin = async (pid, ms) => { const deadline = Date.now() + ms; while (alive(pid) && Date.now() < deadline) await sleep(10); return !alive(pid); };
/// ```
fn gone_within(
    pid: i32,
    within: Duration,
) -> bool {
    let deadline = std::time::Instant::now() + within;
    while alive(pid) && std::time::Instant::now() < deadline {
        std::thread::sleep(Duration::from_millis(10));
    }
    return !alive(pid);
}

/// What:
///  A context whose real Git is the fake that holds an `ls-tree` for 30 s.
/// Why:
///   The read's child is the thing an abandon must end,
/// and no fixture Git holds.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const holdingContext = (fake) => ({ ...gitContext(), realGit: fake });
/// ```
fn a_context_whose_git_holds_the_read(fake: &Path) -> GitContext {
    let mut context: GitContext = git_context();
    context.real_git = fake.to_path_buf();
    return context;
}

/// A read the add abandons ends its child while the adding process still lives,
/// the repository's record names that child start while it waited for it,
/// and the line the child left is swept once the child is gone.
#[test]
fn an_abandoned_read_ends_its_child_and_its_record_is_swept() {
    // What: the body runs in a child of its own (see the import's file). Why: the repository whose record every Git
    //  start is noted in, and the record file of the process, belong to the whole process, so a test beside this one
    //  noted its own children into this control's folder and kept it from being swept.
    run_the_body_in_a_child_of_its_own(
        module_path!(),
        "an_abandoned_read_ends_its_child_and_its_record_is_swept",
        || {
            let root: PathBuf = fixture("abandon");
            let repo: PathBuf = a_clean_source(root.as_path(), "abandon");
            // The repository's per-process record names every Git this process starts, so arm it before the read.
            crate::waits_logs_names_and_checksums_used_everywhere::the_proof_that_says_which_process_holds_a_lock::lock_holder_records::remember_repository(repo.join(".git").as_path());
            let fake: PathBuf = root.join("git-that-holds-the-size-read");
            let wrote: PathBuf = root.join("size-read-started");
            std::fs::write(fake.as_path(), a_git_whose_size_read_holds(wrote.as_path()))
                .expect("the fake Git");
            std::fs::set_permissions(
                fake.as_path(),
                std::os::unix::fs::PermissionsExt::from_mode(0o755),
            )
            .expect("an executable");
            // The positive control: this test starts the fake itself, and the probe finds it alive. The fake is owned
            //  like every other helper, so a failing assertion before the kill leaves nothing holding the run's output.
            let mut held = monochromatic_disposable_test_folders::folders_child_processes_and_sinks_a_test_throws_away::test_process_owner::spawn_owned(
                std::process::Command::new(fake.as_path()).args(["ls-tree", "HEAD"]),
            )
            .expect("the fake starts");
            let positive: i32 = a_process_id_written_within(wrote.as_path());
            assert!(
                alive(positive),
                "the probe finds a running fake Git, so the search can see one"
            );
            let _killed = held.kill();
            // What: `wait_within` collects the ending of the fake Git this control killed, under `FIXTURE_GIT_BOUND`.
            // Why:  the fake has to be gone before its marker is removed, and a stand-in that never ends must fail
            //  here instead of holding the run.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // const reaped = waitWithin(held, FIXTURE_GIT_BOUND);   // throws at the ceiling
            // ```
            let _reaped = wait_within(held, FIXTURE_GIT_BOUND);
            std::fs::remove_file(wrote.as_path()).expect("the positive control's marker is gone");
            let started: SizeReadBesideTheCheck = start_beside_the_check(
                &a_context_whose_git_holds_the_read(fake.as_path()),
                &main_identity(repo.as_path()),
            )
            .expect("a read starts");
            let child: i32 = a_process_id_written_within(wrote.as_path());
            assert!(alive(child), "the read's child runs before the abandon");
            started.abandon();
            assert!(
                gone_within(child, Duration::from_secs(5)),
                "the abandon ended the read's child while the adding process still lives"
            );
            let common: PathBuf = repo.join(".git");
            // What: wait, bounded, for the line the read's own thread writes when it starts its Git. Why: the note is
            //  written on that thread, so a control that read the folder the moment the child ended judged a record the
            //  read had not reached yet (issue 6535).
            wait_for_the_record_naming(common.as_path(), child, THE_RECORD_NAMES_THE_CHILD_WITHIN);
            // The sweep is the pass every command that may meet a lock runs; a record it can no longer explain goes.
            crate::waits_logs_names_and_checksums_used_everywhere::the_proof_that_says_which_process_holds_a_lock::lock_holder_record_reads::sweep(common.as_path(), &[]);
            assert!(
                !the_record_folder_exists(&common),
                "the line a killed read's child left is swept once every holder it names is gone"
            );
            remove(root.as_path());
        },
    );
}

/// How long the control gives the repository's record to name the child the read started.
/// Why:
///  The note is one small append the read's own thread writes before it publishes the child,
///  so it is already written by the time the control sees the child's ending;
///  this window is the failure bound behind that,
///  the same five seconds the other waits of this file give the read's own events,
///  so a record the release code never wrote fails the control with the sentence below
///  instead of holding the run until `CHILD_TEST_DEADLINE` ends it.
const THE_RECORD_NAMES_THE_CHILD_WITHIN: Duration = Duration::from_secs(5);

/// What:
///  Wait,
///  bounded,
///  until the repository's record names `child`,
///  the process id the read published,
///  and fail at the bound with what the folder held instead.
/// Why:
///  The note of a child start is written by the read's thread after it spawns the child and before it publishes that
///  child to the add,
///  so a control that read the folder at once judged a record that was still to come and failed with the folder's
///  absence rather than with the note it waited for (issue 6535).
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function waitForTheRecordNaming(common: string, child: number, within: number): void { const began = Date.now(); for (;;) { const text = recordsThatAreThere(common); if (text.includes(`child ${child} `)) return; if (Date.now() - began >= within) throw new Error(`the record never named child ${child} within ${within} ms: ${text}`); sleep(5); } }
/// ```
fn wait_for_the_record_naming(
    common: &Path,
    child: i32,
    within: Duration,
) {
    let folder: PathBuf = crate::waits_logs_names_and_checksums_used_everywhere::the_proof_that_says_which_process_holds_a_lock::lock_holder_records::folder_of(common);
    let began: std::time::Instant = std::time::Instant::now();
    loop {
        let text: String = the_records_that_are_there(folder.as_path());
        if text.contains(format!("child {child} ").as_str()) {
            return;
        }
        assert!(
            began.elapsed() < within,
            "the repository's record in {} never named the read's child {child} within {within:?}, and held: {text:?}",
            folder.display()
        );
        std::thread::sleep(Duration::from_millis(5));
    }
}

/// What:
///  Every record the repository's holder folder holds,
///  as one text,
///  and nothing while the folder is not there.
/// Why:
///  The folder is made by the first note a command writes,
///  so a command that has noted nothing yet has no folder to read,
///  and a reader that took the folder's absence for a failure could not wait for the note it came for.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const recordsThere = (folder) => existsSync(folder) ? readdirSync(folder).map((name) => readFileSync(join(folder, name), 'utf8')).join('') : '';
/// ```
fn the_records_that_are_there(folder: &Path) -> String {
    let entries = match std::fs::read_dir(folder) {
        Ok(entries) => entries,
        Err(_no_folder_yet) => return String::new(),
    };
    let mut text: String = String::new();
    for entry in entries.flatten() {
        text.push_str(
            std::fs::read_to_string(entry.path())
                .expect("a record")
                .as_str(),
        );
    }
    return text;
}

/// Whether the repository's holder folder still holds any record.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const held = (common) => existsSync(folderOf(common)) && readdirSync(folderOf(common)).length > 0;
/// ```
fn the_record_folder_exists(common: &Path) -> bool {
    let folder: PathBuf = crate::waits_logs_names_and_checksums_used_everywhere::the_proof_that_says_which_process_holds_a_lock::lock_holder_records::folder_of(common);
    return std::fs::read_dir(folder.as_path())
        .is_ok_and(|entries| return entries.flatten().next().is_some());
}

/// What:
///  A process that starts the read and ends the way an add does,
/// with its child still running.
/// Why:
///   A forked process is one process exit without starting this binary again,
///  which the wrapper's no-self-invocation rule forbids.
///  The parent starts no thread before the fork,
/// so the child has one thread when it forks.
///  The child ends by dropping the read it holds,
///  which is the add's own exit path:
/// the read's `Drop` ends the Git child,
///  and the process reaps it before it exits.
///  The kernel's parent-death signal cannot be relied on here:
/// the fake's `exec sleep 30` enters an AppArmor-enforced profile,
/// and such an exec clears the signal
/// (`doc/troubleshooting/pdeathsig-is-cleared-by-a-confined-exec.md`).
///  This control forks the test process,
/// which the crate's controls do only where each control gets a process of its own
/// (nextest's shape):
/// a fork of a process whose runtime threads are running loses the runtime's wake-up in the child,
/// so a run that puts this control in a module-wide process finds the test after it waiting on a read for ever
/// (measured on this host 2026-11-24:
///  the module runs in 11.6 s without this control and stops after it with it).
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const pid = fork(); if (pid === 0) { const read = startRead(); waitMarker(); drop(read); waitpid(-1); _exit(0); }
/// ```
fn fork_a_process_that_ends_with_the_read(
    fake: &Path,
    repo: &Path,
    marker: &Path,
) -> std::process::ExitStatus {
    // SAFETY: the parent has one thread here (nextest runs one test per process, and no thread is started
    // before this call), so the child's inherited state is consistent; it starts a read, drops it the way the add's
    // end does, reaps the child that end signalled, and exits with `_exit`.
    let pid: libc::pid_t = unsafe { libc::fork() };
    assert!(pid >= 0, "the fork starts a process");
    if pid == 0 {
        let context: GitContext = a_context_whose_git_holds_the_read(fake);
        let started = start_beside_the_check(&context, &main_identity(repo));
        if started.is_none() {
            unsafe { libc::_exit(1) };
        }
        let deadline = std::time::Instant::now() + Duration::from_secs(5);
        while std::time::Instant::now() < deadline {
            if a_process_id_in(marker).is_some() {
                drop(started);
                // The child the drop signalled is reaped here, so the absence is the kernel's and not a wait's, and the
                // wait is bounded: a read that never published a child leaves nothing to reap.
                let reap_deadline = std::time::Instant::now() + Duration::from_secs(5);
                let mut reaped: libc::c_int = 0;
                while std::time::Instant::now() < reap_deadline {
                    // SAFETY: the read's Git child is this process's only child, `-1` names any child, and `WNOHANG`
                    // returns at once; `reaped` is one `c_int` the call writes.
                    let answered: libc::pid_t =
                        unsafe { libc::waitpid(-1, &mut reaped, libc::WNOHANG) };
                    if answered != 0 {
                        break;
                    }
                    std::thread::sleep(Duration::from_millis(5));
                }
                unsafe { libc::_exit(0) };
            }
            std::thread::sleep(Duration::from_millis(5));
        }
        unsafe { libc::_exit(2) };
    }
    let mut status: libc::c_int = 0;
    // The wait is bounded, so a child that ends the way the add does but never returns `_exit`s into a failure this
    // control reports instead of holding the run.
    let wait_deadline = std::time::Instant::now() + Duration::from_secs(20);
    let waited: libc::pid_t = loop {
        // SAFETY: `pid` is the child this call just forked, and `status` is one `c_int` it writes; `WNOHANG` returns at
        // once.
        let answered: libc::pid_t = unsafe { libc::waitpid(pid, &mut status, libc::WNOHANG) };
        if answered != 0 {
            break answered;
        }
        assert!(
            std::time::Instant::now() < wait_deadline,
            "the add's own process ended after its read started"
        );
        std::thread::sleep(Duration::from_millis(5));
    };
    assert_eq!(waited, pid, "the child is the one just forked");
    return std::os::unix::process::ExitStatusExt::from_raw(status);
}

/// A process that ends while its early read still runs leaves no child behind,
/// does not wait for one,
/// and its exit is not delayed by one.
/// (Red without the read's `Drop`:
/// the exec of the fake's `sleep 30` clears the parent-death signal,
/// so nothing else ends the child on a host where AppArmor enforces a profile for it.)
#[test]
fn a_process_that_ends_with_a_running_read_leaves_no_child_behind() {
    // What: the body runs in a child of its own (see the import's file). Why: this control forks the test process, and
    //  a fork of a process whose runtime threads run loses the runtime's wake-up in the child, so the child of the
    //  fork could not start the read at all.
    run_the_body_in_a_child_of_its_own(
        module_path!(),
        "a_process_that_ends_with_a_running_read_leaves_no_child_behind",
        || {
            let root: PathBuf = fixture("process-exit");
            let repo: PathBuf = a_clean_source(root.as_path(), "process-exit");
            let fake: PathBuf = root.join("git-that-holds-the-size-read");
            let wrote: PathBuf = root.join("size-read-started");
            std::fs::write(fake.as_path(), a_git_whose_size_read_holds(wrote.as_path()))
                .expect("the fake Git");
            std::fs::set_permissions(
                fake.as_path(),
                std::os::unix::fs::PermissionsExt::from_mode(0o755),
            )
            .expect("an executable");
            let began = std::time::Instant::now();
            let status = fork_a_process_that_ends_with_the_read(
                fake.as_path(),
                repo.as_path(),
                wrote.as_path(),
            );
            let elapsed: Duration = began.elapsed();
            assert!(
                status.success(),
                "the add's own process ended after its read started"
            );
            assert!(
                elapsed < Duration::from_secs(20),
                "the process does not wait for a read that sleeps for 30 s: {elapsed:?}"
            );
            let child: i32 = a_process_id_written_within(wrote.as_path());
            assert!(
                gone_within(child, Duration::from_secs(5)),
                "the read's child ended with the process that started it, not after its 30 s sleep"
            );
            remove(root.as_path());
        },
    );
}

/// The fake Git program of the no-reused-id control:
/// an `ls-tree` run writes its own process id and exits at once,
/// and every other command is the fixture's real Git.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const script = `#!/bin/sh\nfor arg in "$@"; do if [ "$arg" = ls-tree ]; then printf '%s' "$$" > '${wrote}.tmp'; mv '${wrote}.tmp' '${wrote}'; exit 0; fi; done\nexec /usr/bin/git "$@"\n`;
/// ```
fn a_git_whose_size_read_ends_at_once(wrote: &Path) -> String {
    return format!(
        "#!/bin/sh\nfor arg in \"$@\"; do\n  if [ \"$arg\" = \"ls-tree\" ]; then\n    printf '%s' \"$$\" > '{wrote}.tmp'\n    mv '{wrote}.tmp' '{wrote}'\n    exit 0\n  fi\ndone\nexec /usr/bin/git \"$@\"\n",
        wrote = wrote.display()
    );
}

/// An abandon that comes before the read's thread reached its spawn does not leave a child running its whole length.
#[test]
fn an_abandon_before_the_child_is_published_leaves_no_child_running() {
    // What: the body runs in a child of its own (see the import's file). Why: the hold on the read is a seam every read
    //  of the process waits at.
    run_the_body_in_a_child_of_its_own(
        module_path!(),
        "an_abandon_before_the_child_is_published_leaves_no_child_running",
        || {
            let root: PathBuf = fixture("abandon-before-child");
            let repo: PathBuf = a_clean_source(root.as_path(), "abandon-before-child");
            let fake: PathBuf = root.join("git-that-holds-the-size-read");
            let wrote: PathBuf = root.join("size-read-started");
            std::fs::write(fake.as_path(), a_git_whose_size_read_holds(wrote.as_path()))
                .expect("the fake Git");
            std::fs::set_permissions(
                fake.as_path(),
                std::os::unix::fs::PermissionsExt::from_mode(0o755),
            )
            .expect("an executable");
            let hold = a_control_holds_the_read();
            let started: SizeReadBesideTheCheck = start_beside_the_check(
                &a_context_whose_git_holds_the_read(fake.as_path()),
                &main_identity(repo.as_path()),
            )
            .expect("a read starts");
            // The read is held before its Git run, so no child exists yet: this is exactly the abandon a check that refuses at once makes.
            started.abandon();
            drop(hold);
            // The read may start its child after the abandon; that child must be ended the moment it is published.
            // The marker is waited for, bounded, because the read's thread starts the fake after this thread released it:
            //  a check that looked once could miss a child that the old code then left for its whole 30 s sleep.
            let deadline = std::time::Instant::now() + Duration::from_secs(5);
            let mut child: Option<i32> = None;
            while child.is_none() && std::time::Instant::now() < deadline {
                child = a_process_id_in(wrote.as_path());
                if child.is_none() {
                    std::thread::sleep(Duration::from_millis(10));
                }
            }
            if let Some(published) = child {
                assert!(
                    gone_within(published, Duration::from_secs(5)),
                    "the child the abandon came before is ended at publication, not left for its 30 s sleep"
                );
            }
            // Nothing of the fake may still run, whether its marker was seen or the kill landed before it wrote one.
            let remaining = a_process_id_in(wrote.as_path());
            if let Some(remaining_id) = remaining {
                assert!(
                    gone_within(remaining_id, Duration::from_secs(1)),
                    "nothing of the abandoned read is alive afterwards"
                );
            }
            remove(root.as_path());
        },
    );
}

/// A child reaped before an abandon is not named by the read's cell,
/// so the abandon signals no reused process id.
#[test]
fn an_abandon_after_the_child_ended_names_no_child() {
    // What: the body runs in a child of its own (see the import's file). Why: the hold after the wait, and the note
    //  that a read reached it, belong to every read of the process.
    run_the_body_in_a_child_of_its_own(
        module_path!(),
        "an_abandon_after_the_child_ended_names_no_child",
        || {
            let root: PathBuf = fixture("no-reused-id");
            let repo: PathBuf = a_clean_source(root.as_path(), "no-reused-id");
            let fake: PathBuf = root.join("git-whose-size-read-ends");
            let wrote: PathBuf = root.join("size-read-started");
            std::fs::write(
                fake.as_path(),
                a_git_whose_size_read_ends_at_once(wrote.as_path()),
            )
            .expect("the fake Git");
            std::fs::set_permissions(
                fake.as_path(),
                std::os::unix::fs::PermissionsExt::from_mode(0o755),
            )
            .expect("an executable");
            let hold = a_control_holds_the_sizes_after_the_wait();
            let started: SizeReadBesideTheCheck = start_beside_the_check(
                &a_context_whose_git_holds_the_read(fake.as_path()),
                &main_identity(repo.as_path()),
            )
            .expect("a read starts");
            let child: i32 = a_process_id_written_within(wrote.as_path());
            assert!(
                gone_within(child, Duration::from_secs(5)),
                "the fake Git ends by itself"
            );
            let deadline = std::time::Instant::now() + Duration::from_secs(5);
            while !the_sizes_hold_was_reached() && std::time::Instant::now() < deadline {
                std::thread::sleep(Duration::from_millis(5));
            }
            assert!(
                the_sizes_hold_was_reached(),
                "the read reached the seam after its wait"
            );
            assert_eq!(
                started.published_child_for_a_control(),
                0,
                "the cell names no reaped child, so an abandon here signals nothing"
            );
            drop(hold);
            drop(started);
            remove(root.as_path());
        },
    );
}

/// An abandon of a read that already answered frees its map off the adding thread,
/// and frees it at all.
#[test]
fn the_abandon_frees_the_answered_map_off_the_adding_thread() {
    // What: the body runs in a child of its own (see the import's file). Why: the note that a read answered and the
    //  counters of freed maps belong to the whole process, so beside other tests this control abandoned before its own
    //  read answered and counted their frees.
    run_the_body_in_a_child_of_its_own(
        module_path!(),
        "the_abandon_frees_the_answered_map_off_the_adding_thread",
        || {
            let root: PathBuf = fixture("freed-beside-the-add");
            let repo: PathBuf = a_clean_source(root.as_path(), "freed-beside-the-add");
            let fake: PathBuf = root.join("git-whose-size-read-ends");
            let wrote: PathBuf = root.join("size-read-started");
            std::fs::write(
                fake.as_path(),
                a_git_whose_size_read_ends_at_once(wrote.as_path()),
            )
            .expect("the fake Git");
            std::fs::set_permissions(
                fake.as_path(),
                std::os::unix::fs::PermissionsExt::from_mode(0o755),
            )
            .expect("an executable");
            let started: SizeReadBesideTheCheck = start_beside_the_check(
                &a_context_whose_git_holds_the_read(fake.as_path()),
                &main_identity(repo.as_path()),
            )
            .expect("a read starts");
            // The control abandons a read that has answered, so the abandon takes the map rather than stating a read still running.
            let deadline = std::time::Instant::now() + Duration::from_secs(5);
            while !the_answer_was_sent_for_a_control() && std::time::Instant::now() < deadline {
                std::thread::sleep(Duration::from_millis(5));
            }
            assert!(
                the_answer_was_sent_for_a_control(),
                "the read answered before the abandon"
            );
            let before: (usize, usize) = answered_maps_freed_for_a_control();
            started.abandon();
            // The free runs on a thread of its own, so the control waits for it rather than reading the counters at once.
            let freed_by = std::time::Instant::now() + Duration::from_secs(5);
            let mut after: (usize, usize) = answered_maps_freed_for_a_control();
            while after.0 == before.0 && std::time::Instant::now() < freed_by {
                std::thread::sleep(Duration::from_millis(5));
                after = answered_maps_freed_for_a_control();
            }
            assert_eq!(
                after.0,
                before.0 + 1,
                "the abandoned answer was freed, not leaked"
            );
            assert_eq!(
                after.1, before.1,
                "the adding thread freed no answered map of its own"
            );
            remove(root.as_path());
        },
    );
}

/// An abandon that comes between the child's end and the runner's clear is not erased by that clear.
#[test]
fn the_clear_keeps_an_abandon_that_comes_before_it() {
    // What: the body runs in a child of its own (see the import's file). Why: the hold before the runner's clear is a
    //  seam every watched Git run of the process waits at.
    run_the_body_in_a_child_of_its_own(
        module_path!(),
        "the_clear_keeps_an_abandon_that_comes_before_it",
        || {
            let root: PathBuf = fixture("clear-keeps-the-abandon");
            let repo: PathBuf = a_clean_source(root.as_path(), "clear-keeps-the-abandon");
            let fake: PathBuf = root.join("git-whose-size-read-ends");
            let wrote: PathBuf = root.join("size-read-started");
            std::fs::write(
                fake.as_path(),
                a_git_whose_size_read_ends_at_once(wrote.as_path()),
            )
            .expect("the fake Git");
            std::fs::set_permissions(
                fake.as_path(),
                std::os::unix::fs::PermissionsExt::from_mode(0o755),
            )
            .expect("an executable");
            let hold = monochromatic_starting_and_watching_programs::watching_a_started_program_until_it_stops_making_progress::child_watch_one_shot_clear_hold::a_control_holds_the_clear();
            let started: SizeReadBesideTheCheck = start_beside_the_check(
                &a_context_whose_git_holds_the_read(fake.as_path()),
                &main_identity(repo.as_path()),
            )
            .expect("a read starts");
            let cell: std::sync::Arc<std::sync::atomic::AtomicI32> =
                started.child_cell_for_a_control();
            let deadline = std::time::Instant::now() + Duration::from_secs(5);
            while !monochromatic_starting_and_watching_programs::watching_a_started_program_until_it_stops_making_progress::child_watch_one_shot_clear_hold::the_clear_hold_was_reached()
                && std::time::Instant::now() < deadline
            {
                std::thread::sleep(Duration::from_millis(5));
            }
            assert!(
                monochromatic_starting_and_watching_programs::watching_a_started_program_until_it_stops_making_progress::child_watch_one_shot_clear_hold::the_clear_hold_was_reached(),
                "the runner reached the seam before its clear"
            );
            let published: i32 = cell.load(std::sync::atomic::Ordering::SeqCst);
            assert!(
                published > 0,
                "the cell names the child the runner published: {published}"
            );
            // The abandon comes in the window the clear leaves, and must survive that clear.
            started.abandon();
            assert_eq!(
                cell.load(std::sync::atomic::Ordering::SeqCst),
                crate::waits_logs_names_and_checksums_used_everywhere::the_hooks_off_arguments_and_the_request_and_reply_of_one_git_run::transaction_git_request_and_reply_types::ABANDONED_CHILD,
                "the abandon wrote its marker while the runner was held"
            );
            drop(hold);
            std::thread::sleep(Duration::from_millis(200));
            assert_eq!(
                cell.load(std::sync::atomic::Ordering::SeqCst),
                crate::waits_logs_names_and_checksums_used_everywhere::the_hooks_off_arguments_and_the_request_and_reply_of_one_git_run::transaction_git_request_and_reply_types::ABANDONED_CHILD,
                "the runner's clear left the abandon marker alone"
            );
            remove(root.as_path());
        },
    );
}

/// A fence with no path to size ends the read it started rather than leaving it to run to the process's end.
#[test]
fn the_fence_ends_a_read_no_path_needs() {
    // What: the body runs in a child of its own (see the import's file). Why: the record this control writes belongs to
    //  the whole process.
    run_the_body_in_a_child_of_its_own(
        module_path!(),
        "the_fence_ends_a_read_no_path_needs",
        || {
            let root: PathBuf = fixture("no-sizes");
            let repo: PathBuf = a_clean_source(root.as_path(), "no-sizes");
            // Every tracked path converts to CRLF on checkout, so no path needs a blob size at all.
            git(repo.as_path(), &["config", "core.autocrlf", "true"]);
            let fake: PathBuf = root.join("git-that-holds-the-size-read");
            let wrote: PathBuf = root.join("size-read-started");
            std::fs::write(fake.as_path(), a_git_whose_size_read_holds(wrote.as_path()))
                .expect("the fake Git");
            std::fs::set_permissions(
                fake.as_path(),
                std::os::unix::fs::PermissionsExt::from_mode(0o755),
            )
            .expect("an executable");
            let context: GitContext = a_context_whose_git_holds_the_read(fake.as_path());
            let started: SizeReadBesideTheCheck =
                start_beside_the_check(&context, &main_identity(repo.as_path()))
                    .expect("a read starts");
            let child: i32 = a_process_id_written_within(wrote.as_path());
            assert!(alive(child), "the read's child runs before the fence");
            let mut held: Option<SizeReadBesideTheCheck> = Some(started);
            begin_timing(repo.join(".git"), true);
            let fence: Fence = the_fence(repo.as_path(), &context, &mut held)
                .expect("the fence decides without sizes");
            finish_timing(0);
            assert!(held.is_none(), "the fence ended the read no path needs");
            assert!(
                gone_within(child, Duration::from_secs(5)),
                "the child is ended where the fence decides it has no use for it"
            );
            let record: String = the_record(repo.as_path());
            assert!(
                !the_record_states(record.as_str(), "git ls-tree"),
                "the fence read no sizes: {record}"
            );
            // Nothing needed a size: every path converts to CRLF, so the fence hands each one to Git's writing.
            assert!(
                !fence.git_writes.is_empty(),
                "a path that converts to CRLF is written by Git"
            );
            remove(root.as_path());
        },
    );
}

/// A refused thread start loses only the overlap:
/// the fence reads where it stands.
#[test]
fn a_refused_thread_start_reads_where_it_stands() {
    // What: the body runs in a child of its own (see the import's file). Why: the refusal of thread starts is a seam of
    //  the whole process, and the record this control writes belongs to it too.
    run_the_body_in_a_child_of_its_own(
        module_path!(),
        "a_refused_thread_start_reads_where_it_stands",
        || {
            let root: PathBuf = fixture("refused-start");
            let repo: PathBuf = a_clean_source(root.as_path(), "refused-start");
            let context: GitContext = git_context();
            let identity: WorktreeIdentity = main_identity(repo.as_path());
            let refused = monochromatic_parallel_work_within_a_budget::running_independent_jobs_side_by_side::starting_a_job_on_a_helper_thread::RefusedStarts::here();
            let started: Option<SizeReadBesideTheCheck> =
                start_beside_the_check(&context, &identity);
            assert!(
                started.is_none(),
                "a start the system refuses answers no read"
            );
            let mut held: Option<SizeReadBesideTheCheck> = started;
            begin_timing(repo.join(".git"), true);
            let fence: Fence = the_fence(repo.as_path(), &context, &mut held)
                .expect("the fence reads where it stands");
            finish_timing(0);
            drop(refused);
            assert!(held.is_none(), "no read is left for the add to settle");
            let record: String = the_record(repo.as_path());
            assert!(
                the_record_states(record.as_str(), "git ls-tree"),
                "the fence read the sizes itself: {record}"
            );
            assert!(
                !the_record_states(record.as_str(), "fenceSizesWaitingForTheRead"),
                "no join was entered: {record}"
            );
            let source: SnapshotSource = source_refusal(&context, &main_identity(repo.as_path()))
                .expect("the source is clean");
            let serial: Fence =
                fence_the_clone(&source, &context).expect("the serial fence decides");
            assert_eq!(
                (fence.git_writes, fence.carried),
                (serial.git_writes, serial.carried),
                "the refused start decides the same paths"
            );
            remove(root.as_path());
        },
    );
}

/// What:
///  The variable that makes the multi-thread runtime's build miss its deadline.
/// Why:
///   It is the shipped seam for the current-thread stand-in,
/// and a control sets it before the first need.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// process.env.CLI_GIT_TEST_ONLY_RUNTIME_BUILD_MILLIS = '1500';
/// ```
const THE_SLOW_RUNTIME_BUILD_OF_THE_CONTROL: &str = "CLI_GIT_TEST_ONLY_RUNTIME_BUILD_MILLIS";

/// The early read and the fence complete on the current-thread runtime stand-in.
#[test]
fn a_read_and_the_fence_complete_on_the_current_thread_stand_in() {
    // What: the body runs in a child of its own (see the import's file). Why: the runtime the process builds, and the
    //  variable that makes its build miss the deadline, belong to the whole process.
    run_the_body_in_a_child_of_its_own(
        module_path!(),
        "a_read_and_the_fence_complete_on_the_current_thread_stand_in",
        || {
            let root: PathBuf = fixture("stand-in");
            let repo: PathBuf = a_clean_source(root.as_path(), "stand-in");
            // SAFETY: nextest gives this control its own process, and this runs before the runtime is built or any
            // thread of the control starts, so no other reader of the environment exists yet.
            unsafe { std::env::set_var(THE_SLOW_RUNTIME_BUILD_OF_THE_CONTROL, "1500") };
            // What: the pause the program reads from that switch at its start, stated here because a control's own
            //       process starts no command.
            // Why:  the library that builds the runtime reads no environment since this round, so a control that only
            //       set the variable would build a runtime that meets its deadline.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // stateThePause(thePauseAControlStates());
            // ```
            monochromatic_parallel_work_within_a_budget::running_independent_jobs_side_by_side::the_build_of_the_process_runtime::state_the_pause(
                crate::what_happens_when_you_type_a_command::reading_a_typed_command_and_deciding_what_runs::deciding_what_one_git_command_does::the_pause_a_control_states(),
            );
            let context: GitContext = git_context();
            let identity: WorktreeIdentity = main_identity(repo.as_path());
            let started: SizeReadBesideTheCheck =
                start_beside_the_check(&context, &identity).expect("a read starts");
            let source: SnapshotSource =
                source_refusal(&context, &identity).expect("the source is clean");
            // The read is handed to the fence, which joins it here: the read's Git run and the fence's own run are then
            //  concurrent on the stand-in, which is the shape the earlier control never reached by joining first.
            let mut held: Option<SizeReadBesideTheCheck> = Some(started);
            let fence: Fence =
                fence_the_clone_with_the_read_beside_the_check(&source, &context, &mut held)
                    .expect("the fence decides under the stand-in");
            assert!(
                held.is_none(),
                "the fence took the read and joined it under the stand-in"
            );
            let serial: Fence =
                fence_the_clone(&source, &context).expect("the serial fence decides");
            assert_eq!(
                (fence.git_writes, fence.carried),
                (serial.git_writes, serial.carried),
                "the stand-in decides the same paths"
            );
            assert_eq!(
                monochromatic_parallel_work_within_a_budget::running_independent_jobs_side_by_side::lazy_runtime::built_flavor(),
                Some(monochromatic_parallel_work_within_a_budget::running_independent_jobs_side_by_side::what_a_built_runtime_is::BuiltFlavor::CurrentThreadAfterDeadline),
                "the process ran on the stand-in"
            );
            remove(root.as_path());
        },
    );
}

// ===== The integration recheck's six promisor shapes, taken into the branch =====

/// Take every promisor flag of the clone's own configuration away (the remote's two keys and the extension),
/// and the pack markers with them,
/// so only the shape under test can name a promisor remote.
fn the_clone_without_promisor_flags_of_its_own(clone: &Path) {
    let _unset_promisor: std::process::Output =
        git_output(clone, &["config", "--unset", "remote.origin.promisor"]);
    let _unset_filter: std::process::Output = git_output(
        clone,
        &["config", "--unset", "remote.origin.partialclonefilter"],
    );
    let _unset_extension: std::process::Output =
        git_output(clone, &["config", "--unset", "extensions.partialclone"]);
    remove_every_promisor_marker(clone);
}

/// The fixture context with some variables of its overlay set or replaced.
fn a_context_with(pairs: &[(&str, &str)]) -> GitContext {
    let mut context: GitContext = git_context();
    for (name, value) in pairs {
        context
            .overlay
            .retain(|(held, _)| return held != &OsString::from(*name));
        context
            .overlay
            .push((OsString::from(*name), OsString::from(*value)));
    }
    return context;
}

/// One shape,
/// counted twice:
/// the early read must leave the clone alone,
/// and the same read without the variable
/// (the serial read of the fence,
/// which carries none) must move the count on an identical twin,
/// so the count can move.
fn the_early_read_fetches_nothing_where_the_serial_read_does(
    shape: &str,
    build: fn(&Path, &Path, &str) -> (PathBuf, GitContext),
) {
    let root: PathBuf = fixture(shape);
    let origin: PathBuf = a_partial_clone_origin(root.as_path());
    let (clone, context): (PathBuf, GitContext) = build(origin.as_path(), root.as_path(), "early");
    let (before, after): ((usize, usize), (usize, usize)) =
        an_early_read_joined_leaves_the_clone_alone(clone.as_path(), &context);
    assert!(
        before.0 > 0,
        "{shape}: the clone is missing blobs the read could fetch: {before:?}"
    );
    assert_eq!(
        after, before,
        "{shape}: the early read fetched into the clone"
    );
    let (twin, twin_context): (PathBuf, GitContext) =
        build(origin.as_path(), root.as_path(), "twin");
    let before_twin: (usize, usize) = missing_and_packs(twin.as_path());
    let _serial: Result<BlobSizes, String> = blob_sizes(
        &twin_context,
        twin.as_path(),
        the_head_commit(twin.as_path()).as_str(),
    );
    assert_ne!(
        missing_and_packs(twin.as_path()),
        before_twin,
        "{shape}: the serial read, which has no variable, must fetch here, or this shape cannot show the early read's variable"
    );
    remove(root.as_path());
}

fn build_global_config(
    origin: &Path,
    root: &Path,
    name: &str,
) -> (PathBuf, GitContext) {
    let clone: PathBuf = a_sparse_partial_clone(origin, root, name);
    the_clone_without_promisor_flags_of_its_own(clone.as_path());
    let global: PathBuf = root.join(format!("global-{name}.cfg"));
    std::fs::write(
        global.as_path(),
        "[remote \"origin\"]\n\tpromisor = true\n\tpartialclonefilter = blob:none\n",
    )
    .expect("the global config");
    return (
        clone,
        a_context_with(&[("GIT_CONFIG_GLOBAL", global.to_str().expect("utf8"))]),
    );
}

/// A promisor remote that only the user's global configuration names fetches nothing.
#[test]
fn a_read_with_the_promisor_remote_in_the_global_config_fetches_nothing() {
    the_early_read_fetches_nothing_where_the_serial_read_does(
        "promisor-global",
        build_global_config,
    );
}

fn build_object_directory(
    origin: &Path,
    root: &Path,
    name: &str,
) -> (PathBuf, GitContext) {
    let clone: PathBuf = a_sparse_partial_clone(origin, root, name);
    the_promisor_flags_in_an_included_file(clone.as_path());
    let objects: PathBuf = clone.join(".git/objects");
    return (
        clone,
        a_context_with(&[("GIT_OBJECT_DIRECTORY", objects.to_str().expect("utf8"))]),
    );
}

/// A source whose environment sets `GIT_OBJECT_DIRECTORY`
/// (flags in an include,
/// no markers) fetches nothing.
#[test]
fn a_read_with_git_object_directory_set_fetches_nothing() {
    the_early_read_fetches_nothing_where_the_serial_read_does(
        "promisor-object-directory",
        build_object_directory,
    );
}

fn build_extension_only(
    origin: &Path,
    root: &Path,
    name: &str,
) -> (PathBuf, GitContext) {
    let clone: PathBuf = a_sparse_partial_clone(origin, root, name);
    let _unset_promisor: std::process::Output = git_output(
        clone.as_path(),
        &["config", "--unset", "remote.origin.promisor"],
    );
    let _unset_filter: std::process::Output = git_output(
        clone.as_path(),
        &["config", "--unset", "remote.origin.partialclonefilter"],
    );
    remove_every_promisor_marker(clone.as_path());
    // Git 2.56 writes the remote's own two keys and no extension, so the extension is set here:
    //  it is then the one key that names the promisor remote, and it holds no word `promisor`.
    git(
        clone.as_path(),
        &["config", "core.repositoryformatversion", "1"],
    );
    git(
        clone.as_path(),
        &["config", "extensions.partialclone", "origin"],
    );
    let kept: std::process::Output = git_output(
        clone.as_path(),
        &["config", "--get", "extensions.partialclone"],
    );
    assert_eq!(
        String::from_utf8_lossy(kept.stdout.as_slice()).trim(),
        "origin",
        "the extension is the one thing left naming the remote"
    );
    return (clone, git_context());
}

/// A promisor remote named only by `extensions.partialclone` fetches nothing.
#[test]
fn a_read_with_only_the_partial_clone_extension_fetches_nothing() {
    the_early_read_fetches_nothing_where_the_serial_read_does(
        "promisor-extension-only",
        build_extension_only,
    );
}

fn build_worktree_config(
    origin: &Path,
    root: &Path,
    name: &str,
) -> (PathBuf, GitContext) {
    let clone: PathBuf = a_sparse_partial_clone(origin, root, name);
    the_clone_without_promisor_flags_of_its_own(clone.as_path());
    git(
        clone.as_path(),
        &["config", "extensions.worktreeConfig", "true"],
    );
    git(
        clone.as_path(),
        &["config", "--worktree", "remote.origin.promisor", "true"],
    );
    git(
        clone.as_path(),
        &[
            "config",
            "--worktree",
            "remote.origin.partialclonefilter",
            "blob:none",
        ],
    );
    return (clone, git_context());
}

/// A promisor remote that only `config.worktree` names fetches nothing.
#[test]
fn a_read_with_the_promisor_flags_in_the_worktree_config_fetches_nothing() {
    the_early_read_fetches_nothing_where_the_serial_read_does(
        "promisor-worktree-config",
        build_worktree_config,
    );
}

fn build_inherited_zero(
    origin: &Path,
    root: &Path,
    name: &str,
) -> (PathBuf, GitContext) {
    let clone: PathBuf = a_sparse_partial_clone(origin, root, name);
    the_promisor_flags_in_an_included_file(clone.as_path());
    return (clone, a_context_with(&[("GIT_NO_LAZY_FETCH", "0")]));
}

/// A caller that exports `GIT_NO_LAZY_FETCH=0` does not turn the read's variable off:
/// the request's own pair is applied after the overlay.
/// The twin's serial read inherits the 0 and fetches,
/// which is the positive control.
#[test]
fn a_read_inheriting_git_no_lazy_fetch_zero_still_fetches_nothing() {
    the_early_read_fetches_nothing_where_the_serial_read_does(
        "promisor-inherited-zero",
        build_inherited_zero,
    );
}

fn build_alternate(
    origin: &Path,
    root: &Path,
    name: &str,
) -> (PathBuf, GitContext) {
    // `holder` is a sparse partial clone whose object store is the alternate;
    // the source itself holds no objects of its own and names the promisor remote only through an include.
    let holder: PathBuf = a_sparse_partial_clone(origin, root, format!("holder-{name}").as_str());
    let source: PathBuf = root.join(name);
    git(
        root,
        &[
            "init",
            "--quiet",
            "--initial-branch=main",
            source.to_str().expect("utf8"),
        ],
    );
    let alternates: PathBuf = source.join(".git/objects/info/alternates");
    std::fs::create_dir_all(alternates.parent().expect("a parent")).expect("info directory");
    std::fs::write(
        alternates.as_path(),
        format!("{}\n", holder.join(".git/objects").display()),
    )
    .expect("the alternates file");
    let head: String = the_head_commit(holder.as_path());
    git(
        source.as_path(),
        &["update-ref", "refs/heads/main", head.as_str()],
    );
    git(
        source.as_path(),
        &[
            "remote",
            "add",
            "origin",
            format!("file://{}", origin.display()).as_str(),
        ],
    );
    git(
        source.as_path(),
        &["config", "include.path", "remote-flags.cfg"],
    );
    let flags: PathBuf = source.join(".git/remote-flags.cfg");
    git(
        source.as_path(),
        &[
            "config",
            "--file",
            flags.to_str().expect("utf8"),
            "remote.origin.promisor",
            "true",
        ],
    );
    git(
        source.as_path(),
        &[
            "config",
            "--file",
            flags.to_str().expect("utf8"),
            "remote.origin.partialclonefilter",
            "blob:none",
        ],
    );
    return (
        std::fs::canonicalize(source).expect("canonical"),
        git_context(),
    );
}

/// A source whose objects live in an alternate that is a partial clone,
/// with the flags in an include,
/// fetches nothing.
#[test]
fn a_read_beside_a_source_whose_alternate_is_a_partial_clone_fetches_nothing() {
    the_early_read_fetches_nothing_where_the_serial_read_does(
        "promisor-alternate",
        build_alternate,
    );
}
