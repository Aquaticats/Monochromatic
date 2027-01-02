//! What:
//!  Controls of one new worktree's package hand-over:
//!  a folder without a chromapm plan queues and prints nothing,
//!  and a folder with a plan queues its record and prints what became of it.
//! Why:
//!  Both ways of an add call this one function,
//!  so these controls pin the answers both add routes report from it.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // const answer = handOverNewWorktreePackages({ destination, source, ... });
//! ```

use super::{
    NewWorktreePackageAnswer,
    NewWorktreePackageHandOver,
    hand_over_new_worktree_packages,
};
use crate::a_hidden_copy_of_git_data_for_preparing_commits::keeping_the_queue_of_work_a_landed_commit_leaves::work_item_record::work_directory;
use crate::the_real_git_and_the_stand_ins_a_control_starts::git_fixtures_shared_by_the_controls::git_context;
use crate::what_the_wrapper_and_the_commit_helper_say_to_each_other::the_names_states_lease_and_verdicts_of_a_queued_work_item::work_item_state_directories_and_claim_names::{
    PENDING,
    state_directory,
};
use monochromatic_disposable_test_folders::folders_child_processes_and_sinks_a_test_throws_away::disposable_test_folders::remove;
use monochromatic_git_policy_test_fixtures::the_fixtures_a_git_policy_test_starts::git_fixtures_shared_by_the_controls::fixture;
use std::path::{
    Path,
    PathBuf,
};

/// What:
///  The folders of one hand-over scene,
///  with a pnpm lockfile and node_modules in the new worktree and no plan file.
/// Why:
///  An ordinary repository of another package manager must stay silent,
///  and the fixture's source checkout is the folder it may borrow from.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const scene = (name) => { const root = fixture(name); const destination = join(root, 'topic'); const source = join(root, 'source'); const common = join(root, 'common'); mkdir(destination + '/node_modules', source, common); write(destination + '/pnpm-lock.yaml', "lockfileVersion: '9.0'\n"); return { root, destination, source, common }; };
/// ```
fn scene(name: &str) -> (PathBuf, PathBuf, PathBuf, PathBuf) {
    let root: PathBuf = fixture(name);
    let destination: PathBuf = root.join("topic");
    let source: PathBuf = root.join("source");
    let common: PathBuf = root.join("common");
    std::fs::create_dir_all(destination.join("node_modules").as_path()).expect("the new worktree");
    std::fs::create_dir_all(source.as_path()).expect("the source checkout");
    std::fs::create_dir_all(common.as_path()).expect("the common directory");
    std::fs::write(
        destination.join("pnpm-lock.yaml"),
        b"lockfileVersion: '9.0'\n",
    )
    .expect("the lockfile");
    return (root, destination, source, common);
}

/// What:
///  One new worktree's hand-over with the fixture's paths.
/// Why:
///  Both controls differ only in whether the plan file stands in the folder.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const handOver = (destination, source, common, notices) => handOverNewWorktreePackages({ realGit: gitContext().realGit, commonDir: common, destination, source, quiet: false, notices });
/// ```
fn hand_over(
    destination: &Path,
    source: &Path,
    common: &Path,
    notices: &mut dyn std::io::Write,
) -> NewWorktreePackageAnswer {
    let context = git_context();
    return hand_over_new_worktree_packages(NewWorktreePackageHandOver {
        real_git: context.real_git.as_path(),
        common_dir: common,
        destination,
        source,
        quiet: false,
        notices,
    });
}

/// What:
///  A folder without `chromapm.plan.jsonc` answers that it is no chromapm folder,
///  prints nothing and writes no queue record.
/// Why:
///  chromapm refuses such a folder with status 2,
///  and the add must not queue an install nothing can run.
#[test]
fn a_folder_without_a_plan_is_left_alone_and_says_nothing() {
    let (root, destination, source, common) = scene("new-worktree-hand-over-no-plan");
    let mut notices: Vec<u8> = Vec::new();
    let answer: NewWorktreePackageAnswer = hand_over(
        destination.as_path(),
        source.as_path(),
        common.as_path(),
        &mut notices,
    );
    assert_eq!(answer, NewWorktreePackageAnswer::NotAChromapmFolder);
    assert_eq!(
        notices,
        Vec::<u8>::new(),
        "the hand-over printed something: {}",
        String::from_utf8_lossy(notices.as_slice())
    );
    let pending: PathBuf = state_directory(work_directory(common.as_path()).as_path(), PENDING);
    assert!(
        !pending.exists(),
        "a record was queued for a folder with no plan: {}",
        pending.display()
    );
    remove(root.as_path());
}

/// What:
///  A folder with a plan queues its record and prints the one line naming it,
///  or the line naming why no service took it.
/// Why:
///  A plan is what makes chromapm install the folder;
///  in a test process no service route exists,
///  so the hand-over queues its record and answers that a step still needs running.
#[test]
fn a_folder_with_a_plan_queues_its_record_and_says_what_became_of_it() {
    let (root, destination, source, common) = scene("new-worktree-hand-over-plan");
    std::fs::write(
        destination.join("chromapm.plan.jsonc"),
        b"{\"schemaVersion\":1,\"tools\":{}}\n",
    )
    .expect("the plan");
    let mut notices: Vec<u8> = Vec::new();
    let answer: NewWorktreePackageAnswer = hand_over(
        destination.as_path(),
        source.as_path(),
        common.as_path(),
        &mut notices,
    );
    assert_eq!(answer, NewWorktreePackageAnswer::NeedsAStep);
    let printed: String = String::from_utf8_lossy(notices.as_slice()).into_owned();
    assert!(
        printed.contains("still needs one step"),
        "the hand-over printed the reason: {printed}"
    );
    let pending: PathBuf = state_directory(work_directory(common.as_path()).as_path(), PENDING);
    let count: usize = std::fs::read_dir(pending.as_path())
        .map(|entries| return entries.flatten().count())
        .unwrap_or(0);
    assert_eq!(count, 1, "the hand-over queued its one record: {printed}");
    remove(root.as_path());
}
