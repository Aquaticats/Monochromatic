//! What:
//!  Controls for the removal of the worktrees whose branches a merge landed.
//! Why:
//!   The removal happens without a person asking for it,
//!  so each condition that keeps a worktree needs a control that would catch it going,
//!  and the clean case needs one that proves the worktree really goes.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! const fixture = aRepositoryWithAWorktree(); const sweep = sweepLandedWorktrees(...); expect(sweep.removed).toHaveLength(1);
//! ```

use super::super::worktree_landed_removal_entry::{
    sweep_landed_worktrees,
    sweep_landed_worktrees_for_record,
};
use crate::extra_working_folders_for_one_project::removing_a_linked_worktree::worktree_landed_kept_retry::forget_kept;
use crate::extra_working_folders_for_one_project::making_a_worktree_quickly::worktree_landed_removal_landed_branches::holds_its_own_commits;
use crate::extra_working_folders_for_one_project::removing_a_linked_worktree::worktree_branch_which_was_made_from_which::Lineage;
use crate::waits_logs_names_and_checksums_used_everywhere::opening_only_a_plain_file_and_keeping_the_exact_bytes_of_a_path::plain_file::{
    take_bytes_read,
    take_reads,
};
use crate::extra_working_folders_for_one_project::making_a_worktree_quickly::worktree_landed_removal_one_candidate::{
    Examined,
    examine_and_remove,
};
use crate::the_fields_of_a_commit_kept_off_its_branch::held_commit_fields::Held;
use crate::what_the_wrapper_and_the_commit_helper_say_to_each_other::the_note_of_the_held_commit_and_the_scratch_an_open_batch_keeps::held_commit_record::{
    write,
};

use crate::what_the_wrapper_and_the_commit_helper_say_to_each_other::the_names_states_lease_and_verdicts_of_a_queued_work_item::work_item_kinds_and_their_names::Verdict;
/// The wait that runs one command of a control under a ceiling of the crate's own,
/// so a Git that never answers fails this control instead of holding the run.
use monochromatic_starting_and_watching_programs::starting_programs_catching_signals_and_keeping_their_output::captured_child_run_to_its_end::output_of_within_bound;
use crate::pushing_after_a_commit_and_pushing_by_hand::pushing_what_the_commit_service_saved::record_of_a_failed_backup_push::{
    orphaned_push_failures,
    record_push_failure,
};
use crate::pushing_after_a_commit_and_pushing_by_hand::pushing_what_the_commit_service_saved::push_failure_notice_record_text::notice_directory;
use crate::pushing_after_a_commit_and_pushing_by_hand::pushing_what_the_commit_service_saved::push_failure_notice_words::PushOutcome;
use crate::a_hidden_copy_of_git_data_for_preparing_commits::the_hidden_second_git_folder::shadow_pool::pool_root_for;
use crate::linux_file_and_disk_calls::file_operations_that_never_follow_a_link::fs_beneath_names::handle_path;
use monochromatic_git_policy_test_fixtures::the_fixtures_a_git_policy_test_starts::git_fixtures_shared_by_the_controls::fixture;
use monochromatic_disposable_test_folders::folders_child_processes_and_sinks_a_test_throws_away::disposable_test_folders::{
    age,
    an_empty_process_table,
    remove,
};
use monochromatic_git_policy_test_fixtures::the_fixtures_a_git_policy_test_starts::git_fixtures_shared_by_the_controls::fixture_git_commands::query_bounds::FIXTURE_GIT_BOUND;
use monochromatic_git_policy_test_fixtures::the_fixtures_a_git_policy_test_starts::git_fixtures_shared_by_the_controls::fixture_git_commands::with_no_account_setting::git;
use monochromatic_git_policy_test_fixtures::the_fixtures_a_git_policy_test_starts::git_fixtures_shared_by_the_controls::fixture_repository_makers::repository;
use monochromatic_git_policy_test_fixtures::the_fixtures_a_git_policy_test_starts::git_fixtures_shared_by_the_controls::{
    REAL_GIT,
    git_text,
};
use monochromatic_git_policy_test_fixtures::the_fixtures_a_git_policy_test_starts::git_fixtures_shared_by_the_controls::{
    git_context,
    shown_notices,
};
use crate::extra_working_folders_for_one_project::planning_a_worktree_add_and_what_git_made::worktree_added_by_the_wrapper::record;
use crate::running_the_real_git_program::deciding_whether_one_worktree_is_clean_enough_to_copy_from::worktree_clean::check_clean;
use crate::extra_working_folders_for_one_project::filling_one_worktree_from_the_whole_source_and_reading_the_worktrees_already_there::worktree_landed_registrations::{
    RegisteredBefore,
    RegisteredWorktree,
    registered_before,
    registered_worktrees,
};
use crate::extra_working_folders_for_one_project::making_a_worktree_quickly::worktree_landed_removal_records::{
    LandedPlace,
    LandedSweep,
    LandedSweepControl,
};
use crate::extra_working_folders_for_one_project::removing_a_linked_worktree::worktree_removal_holds_the_worktree::Held as HeldDirectories;
use crate::extra_working_folders_for_one_project::removing_a_linked_worktree::worktree_removal_rescue::{
    SNAPSHOT_DIRECTORY,
    settle_removals,
    snapshot_linked_worktrees,
};
use crate::extra_working_folders_for_one_project::removing_a_linked_worktree::worktree_removal_snapshot_promotion::files_of;
use crate::extra_working_folders_for_one_project::removing_a_linked_worktree::worktree_remove_operations::{
    LinuxOperations,
    RemoveOperations,
};
use crate::extra_working_folders_for_one_project::removing_a_linked_worktree::worktree_remove_request_and_last_look::RemoveRequest;
use monochromatic_parallel_work_within_a_budget::running_independent_jobs_side_by_side::process_wide_state_child_test_support::run_the_body_with_an_environment_of_its_own;
use std::path::{
    Path,
    PathBuf,
};

/// A repository with one linked worktree whose branch holds a commit of its own.
struct Landed {
    /// The fixture directory that holds both.
    root: PathBuf,
    /// The main checkout,
    /// where the merge runs.
    main: PathBuf,
    /// Its common Git directory.
    common: PathBuf,
    /// The linked worktree,
    /// on branch `feature`.
    worktree: PathBuf,
}

/// What:
///  A repository whose branch `feature` is checked out in a linked worktree and holds one commit.
/// Why:
///   Every control starts from a repository where one merge lands one branch.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const landed = aRepositoryWithAWorktreeWhoseBranchHasACommit(name);
/// ```
fn a_repository_with_a_worktree(name: &str) -> Landed {
    return a_repository_with_a_worktree_and_ignore_rules(name, "");
}

/// What:
///  The same repository,
///  whose first commit also carries the ignore rules a control writes.
/// Why:
///   An ignored file the person wrote is the one state a landed sweep may not take,
///  and Git only calls a file ignored where a rule says so,
///  which both trees must carry for the worktree's own listing to see it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const landed = aRepositoryWithAWorktreeAndIgnoreRules(name, '.env\n');
/// ```
fn a_repository_with_a_worktree_and_ignore_rules(
    name: &str,
    rules: &str,
) -> Landed {
    // What: `the_run_states_this()` hands the library this run's statements before its first fixture is made:
    //       the root the run named, which folders it keeps, and which absences it acknowledges.
    // Why: The library answers its own default root under the build folder until a program states the run, and a
    //      fixture made below that default is on no btrfs, so the three controls of a volume under a landed worktree
    //      would fail although the run named a root on btrfs.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // theRunStatesThis(); // idempotent: the first statement wins
    // ```
    monochromatic_git_policy_test_fixtures::the_fixtures_a_git_policy_test_starts::the_statements_of_the_run::the_run_states_this();
    let root: PathBuf = fixture(name);
    let main: PathBuf = repository(root.as_path(), "main");
    let tracked: PathBuf = main.join("README.md");
    std::fs::write(tracked.as_path(), b"# fixture\n").expect("a tracked file");
    // A file as new as the index proves nothing by its stat fields, and the cleanliness proof would then refuse
    // every worktree below (`test_support::age`).
    age(tracked.as_path());
    let mut committed: Vec<&str> = vec!["README.md"];
    if !rules.is_empty() {
        let ignored: PathBuf = main.join(".gitignore");
        std::fs::write(ignored.as_path(), rules.as_bytes()).expect("the ignore rules");
        age(ignored.as_path());
        committed.push(".gitignore");
    }
    let mut added: Vec<&str> = vec!["add", "--"];
    added.extend(committed);
    git(main.as_path(), added.as_slice());
    git(
        main.as_path(),
        &["commit", "--quiet", "--message=a tracked file"],
    );
    let worktree: PathBuf = root.join("worktree");
    git(
        main.as_path(),
        &[
            "worktree",
            "add",
            "--quiet",
            "-b",
            "feature",
            worktree.to_str().expect("a UTF-8 fixture path"),
        ],
    );
    git(
        worktree.as_path(),
        &[
            "commit",
            "--quiet",
            "--allow-empty",
            "--message=the feature work",
        ],
    );
    let common: PathBuf = main.join(".git");
    return Landed {
        root,
        main,
        common,
        worktree,
    };
}

/// What:
///  The answer of a wake in a control,
///  which reaches no commit service.
/// Why:
///  A real wake provisions the service of this machine's manager,
///  and no control may start one;
///  the record a hand-over writes is what the control reads instead.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const noServiceAnswers = () => Ok;
/// ```
fn no_service_answers(
    _context: &crate::waits_logs_names_and_checksums_used_everywhere::the_hooks_off_arguments_and_the_request_and_reply_of_one_git_run::transaction_git_request_and_reply_types::GitContext,
    _git_dir: &Path,
) -> Result<(), String> {
    return Ok(());
}

/// The place one control sweeps,
/// with the fixture's own process table.
fn place_of<'a>(
    landed: &'a Landed,
    context: &'a crate::waits_logs_names_and_checksums_used_everywhere::the_hooks_off_arguments_and_the_request_and_reply_of_one_git_run::transaction_git_request_and_reply_types::GitContext,
    registered_before: &'a RegisteredBefore,
    proc_root: &'a Path,
    git_dir: &'a Path,
) -> LandedPlace<'a> {
    return LandedPlace {
        context,
        cwd: landed.main.as_path(),
        common_dir: landed.common.as_path(),
        current_root: Some(landed.main.as_path()),
        proc_root,
        registered_before,
        git_dir,
        told: &no_service_answers,
    };
}

/// What:
///  The removals a sweep handed to the commit service,
///  performed by the call the service makes for each record.
/// Why:
///  Git's own removal reads every tracked file of a worktree and is a step that may not be run twice,
///  so the merge no longer waits for it:
///  every control that means "the worktree went" runs its record through that call.
///  The call reads the process table of the fixture it is handed,
///  so no program this machine runs beside the control decides what its removal does
///  (issue 6475),
///  and the Git setup of the fixture as well,
///  so the Git it starts records what it learns under the fixture's cache place and never this account's
///  (issue 6571).
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const letTheServiceFinish = (sweep, landed) => sweep.handedOver.map((one) => deleteSubvolumeOfWith(gitContext(), one.record, anEmptyProcessTable(landed.root)));
/// ```
fn let_the_service_finish(
    sweep: &LandedSweep,
    landed: &Landed,
) -> Vec<Verdict> {
    let table: PathBuf = an_empty_process_table(landed.root.as_path());
    let mut verdicts: Vec<Verdict> = Vec::new();
    for one in &sweep.handed_over {
        verdicts.push(
            crate::extra_working_folders_for_one_project::removing_a_linked_worktree::worktree_remove_hand_over_service_removal::delete_subvolume_of_with(
                Some(&git_context()),
                &one.record,
                table.as_path(),
            ),
        );
    }
    return verdicts;
}

/// The registrations the fixture's repository has now.
fn registrations_now(landed: &Landed) -> RegisteredBefore {
    return registered_before(landed.common.as_path()).expect("the registrations of the fixture");
}

/// The head of the main checkout now.
fn head_of(main: &Path) -> String {
    return git_text(main, &["rev-parse", "HEAD"]);
}

/// The commit as the notice text names it,
/// with no abbreviation to resolve.
fn plain(commit: &str) -> String {
    return commit.to_string();
}

/// Whether real Git still has the commit `commit` in the fixture's repository.
/// Why:
///  A removal that took every reference to a commit leaves it to Git's own maintenance,
///  and only a Git that answered is evidence that the commit really went.
fn commit_is_there(
    repository: &Path,
    commit: &str,
) -> bool {
    // What: `std::process::Command::new` builds the fixture Git that is asked whether an object is there.
    // Why:  only the Git that holds the object answers whether its own maintenance still holds it.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const command = commandOf(REAL_GIT).arg('-C').arg(repository).args(['cat-file', '-e', commit]).stdin('ignore');
    // ```
    let mut command: std::process::Command = std::process::Command::new(REAL_GIT);
    command
        .arg("-C")
        .arg(repository)
        .args(["cat-file", "-e", commit])
        .stdin(std::process::Stdio::null());
    // What: `output_of_within_bound` runs the question and ends it at `FIXTURE_GIT_BOUND`.
    // Why:  the status it answered is the evidence, and a Git that never answers must fail here instead of holding
    //  the run.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const answer = outputOfWithinBound(command, FIXTURE_GIT_BOUND);   // throws at the ceiling
    // ```
    let answer: std::process::Output = output_of_within_bound(&mut command, FIXTURE_GIT_BOUND)
        .expect("Git can be asked whether a commit is there");
    return answer.status.success();
}

/// Plant the lock file a refused update leaves on the reference `name`,
/// as a killed or a concurrent Git leaves it.
fn plant_lock(
    common_dir: &Path,
    name: &str,
) {
    let lock: PathBuf = common_dir.join(format!("{name}.lock"));
    std::fs::create_dir_all(lock.parent().expect("the directory of the lock"))
        .expect("the lock's directory");
    std::fs::write(lock.as_path(), b"").expect("the lock file");
}

/// The worktree's own Git directory,
/// as Git's pointer names it.
fn admin_of(worktree: &Path) -> PathBuf {
    let pointer: String =
        std::fs::read_to_string(worktree.join(".git")).expect("the worktree's pointer");
    let path: &str = pointer
        .trim()
        .strip_prefix("gitdir: ")
        .expect("a pointer to its Git directory");
    return PathBuf::from(path);
}

/// What:
///  The state a commit that met a reference lock leaves in the worktree:
///  a commit no branch names,
/// held by the worktree's own reference and named by a held record.
/// Why:
///   Both of those go with the removal,
///  so a sweep that removes the worktree without keeping the commit loses it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const held = holdACommitInTheWorktree(landed, 7);
/// ```
fn hold_a_commit_in_the_worktree(
    landed: &Landed,
    seq: u64,
) -> String {
    let tree: String = git_text(landed.worktree.as_path(), &["rev-parse", "HEAD^{tree}"]);
    let held: String = git_text(
        landed.worktree.as_path(),
        &[
            "commit-tree",
            tree.as_str(),
            "-p",
            "HEAD",
            "-m",
            "the held edit",
        ],
    );
    let reference: String = format!("refs/worktree/cli-git-service/{seq}");
    git(
        landed.worktree.as_path(),
        &[
            "update-ref",
            "--no-deref",
            reference.as_str(),
            held.as_str(),
        ],
    );
    // The branch, its reflog and every other ref were expired by the hold, so the worktree's own reference is the only thing
    //  that names the commit.
    git(
        landed.main.as_path(),
        &["reflog", "expire", "--expire=now", "--all"],
    );
    let admin: PathBuf = admin_of(landed.worktree.as_path());
    let record: Held = Held {
        seq,
        journal: landed.root.join("journal"),
        repository: landed.worktree.clone(),
        common_dir: landed.common.clone(),
        git_dir: admin.clone(),
        reference: crate::waits_logs_names_and_checksums_used_everywhere::what_a_commondir_file_says_and_a_ref_name_as_git_printed_it::ref_name::RefName::from_text("refs/heads/feature"),
        old: head_of(landed.worktree.as_path()),
        new: held.clone(),
        commits: vec![held.clone()],
        index: admin.join("index"),
        reflog: b"commit: the held edit".to_vec(),
        locks: vec![landed.common.join("refs/heads/feature.lock")],
        behind: Vec::new(),
        behind_seqs: Vec::new(),
        behind_captures: Vec::new(),
        captures: Vec::new(),
        created: String::from("2026-01-01T00:00:00+00:00"),
        named_paths: Vec::new(),
    };
    write(admin.as_path(), &record).expect("the record of the hold");
    assert_eq!(
        git_text(
            landed.worktree.as_path(),
            &[
                "for-each-ref",
                "--contains",
                held.as_str(),
                "--format=%(refname)"
            ]
        )
        .trim(),
        reference,
        "nothing but the worktree's own reference names the held commit"
    );
    return held;
}

/// What:
///  The shadow pool of the fixture's linked worktree,
///  holding one finished member as a fill leaves it.
/// Why:
///   A pool is named from the administrative directory of the worktree it serves,
///  which Git names after the worktree's own last folder and the removal deletes,
///  so this is the folder a removal either takes or leaves behind.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const pool = poolRootFor(common, join(common, 'worktrees', basename(worktree))); mkdirSync(join(pool, 'member', 'objects'), { recursive: true });
/// ```
fn planted_pool(landed: &Landed) -> PathBuf {
    let last: &std::ffi::OsStr = landed
        .worktree
        .file_name()
        .expect("the worktree's last folder names its administrative directory");
    let admin: PathBuf = landed.common.join("worktrees").join(last);
    let pool: PathBuf = pool_root_for(landed.common.as_path(), admin.as_path());
    std::fs::create_dir_all(pool.join("member").join("objects"))
        .expect("a pool as a fill leaves it");
    return pool;
}

/// What:
///  Land `feature` on `main` and answer the sweep of the worktrees it landed.
/// Why:
///   The merge is the event the sweep hangs on,
///  and its two heads are what the sweep compares.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const sweep = landFeature(landed);
/// ```
fn land_feature(landed: &Landed) -> LandedSweep {
    return land_feature_hearing(landed, &no_service_answers);
}

/// What:
///  The same merge and sweep,
///  with the answer a wake gets given here.
/// Why:
///  A control about the wake itself needs to read what a hand-over told the service,
///  and no control may reach one.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const sweep = landFeatureHearing(landed, told); // the sweep, with every wake answered by told
/// ```
fn land_feature_hearing(
    landed: &Landed,
    told: &dyn crate::extra_working_folders_for_one_project::removing_a_linked_worktree::worktree_remove_hand_over_queue_and_wake_hand_over::TheServiceTold,
) -> LandedSweep {
    let table: PathBuf = an_empty_process_table(landed.root.as_path());
    return land_feature_with_table_and_hearing(landed, table.as_path(), told);
}

/// Land `feature` and sweep the worktrees it landed with the process table the control writes.
fn land_feature_with_table(
    landed: &Landed,
    table: &Path,
) -> LandedSweep {
    return land_feature_with_table_and_hearing(landed, table, &no_service_answers);
}

/// The merge and sweep with a given process table and service answers.
fn land_feature_with_table_and_hearing(
    landed: &Landed,
    table: &Path,
    told: &dyn crate::extra_working_folders_for_one_project::removing_a_linked_worktree::worktree_remove_hand_over_queue_and_wake_hand_over::TheServiceTold,
) -> LandedSweep {
    let before: String = head_of(landed.main.as_path());
    // Taken before the merge starts, as the command that runs a merge takes it: a worktree added while the merge runs is
    // not one this merge ends.
    let registered_before: RegisteredBefore = registrations_now(landed);
    git(
        landed.main.as_path(),
        &[
            "merge",
            "--quiet",
            "--no-ff",
            "--message=land the feature",
            "feature",
        ],
    );
    let after: String = head_of(landed.main.as_path());
    let context: crate::waits_logs_names_and_checksums_used_everywhere::the_hooks_off_arguments_and_the_request_and_reply_of_one_git_run::transaction_git_request_and_reply_types::GitContext =
        git_context();
    let place: LandedPlace<'_> = LandedPlace {
        context: &context,
        cwd: landed.main.as_path(),
        common_dir: landed.common.as_path(),
        current_root: Some(landed.main.as_path()),
        proc_root: table,
        registered_before: &registered_before,
        git_dir: landed.common.as_path(),
        told,
    };
    return sweep_landed_worktrees(&place, before.as_str(), after.as_str(), "main");
}

/// What:
///  A repository,
///  a worktree on `feature` that a merge can run in,
///  and one on `task-z` that a person may move onto another branch's commit.
/// Why:
///  The controls of a branch that merely moved onto another branch's commit need the same two worktrees and the same
///  record of the task worktree,
///  so they are made in one place and none of them drifts from the state a person leaves.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const fixture = aTaskWorktreeBesideTheOneAMergeRunsIn('landed-reset-onto');
/// ```
struct TaskBesideAMerge {
    /// The fixture directory that holds the repository.
    root: PathBuf,
    /// The main checkout,
    /// whose branch a task may be reset onto.
    main: PathBuf,
    /// Its common Git directory.
    common: PathBuf,
    /// The worktree on `feature`,
    /// where a merge of main can run.
    merged_in: PathBuf,
    /// The worktree a person has on `task-z`.
    task: PathBuf,
}

/// What:
///  The fixture the moves of a task branch happen in.
/// Why:
///  See `TaskBesideAMerge`.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const fixture = aTaskWorktreeBesideTheOneAMergeRunsIn('landed-reset-onto');
/// ```
fn a_task_worktree_beside_the_one_a_merge_runs_in(name: &str) -> TaskBesideAMerge {
    let root: PathBuf = fixture(name);
    let main: PathBuf = repository(root.as_path(), "main");
    let common: PathBuf = main.join(".git");
    let merged_in: PathBuf = root.join("feature");
    let task: PathBuf = root.join("z");
    git(
        main.as_path(),
        &[
            "worktree",
            "add",
            "--quiet",
            "-b",
            "feature",
            merged_in.to_str().expect("a UTF-8 fixture path"),
        ],
    );
    git(
        main.as_path(),
        &[
            "worktree",
            "add",
            "--quiet",
            "-b",
            "task-z",
            task.to_str().expect("a UTF-8 fixture path"),
        ],
    );
    record(common.as_path(), task.as_path()).expect("the record of a worktree this program made");
    return TaskBesideAMerge {
        root,
        main,
        common,
        merged_in,
        task,
    };
}

/// What:
///  A commit of one file made in `directory`,
///  aged so the cleanliness proof can vouch for it.
/// Why:
///  Every fixture commit is made the way a person makes one,
///  and a file as new as the index proves nothing by its stat fields (`test_support::age`).
///
/// In TS you'd write (pseudocode):
/// ```ts
/// commitIn(main, 'more.txt', 'main\'s own commit\n');
/// ```
fn commit_in(
    directory: &Path,
    name: &str,
    bytes: &str,
) {
    let path: PathBuf = directory.join(name);
    std::fs::write(path.as_path(), bytes.as_bytes()).expect("a file the fixture commits");
    age(path.as_path());
    git(directory, &["add", "--", name]);
    git(
        directory,
        &["commit", "--quiet", "--message=fixture commit"],
    );
}

/// What:
///  One merge that has just run,
///  as its sweep reads it.
/// Why:
///  The sweep compares the head the branch held before the merge with the one it holds now,
///  and it asks the registrations the repository had before the merge started,
///  so a control names those three things and nothing else.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// sweepOf(fixture, { worktree: mergedIn, branch: 'feature', before, registeredBefore });
/// ```
struct MergeRun<'a> {
    /// The worktree the merge ran in,
    /// which the sweep never removes.
    worktree: &'a Path,
    /// The branch it ran in,
    /// which received the landed commits.
    branch: &'a str,
    /// The commit that branch held before the merge.
    before: &'a str,
    /// The registrations the repository had before the merge started.
    registered_before: &'a RegisteredBefore,
}

/// What:
///  The sweep of the merge `run` describes.
/// Why:
///  See `MergeRun`.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const sweep = sweepOf(fixture, run);
/// ```
fn sweep_of(
    fixture: &TaskBesideAMerge,
    run: MergeRun<'_>,
) -> LandedSweep {
    let now: String = head_of(run.worktree);
    let context: crate::waits_logs_names_and_checksums_used_everywhere::the_hooks_off_arguments_and_the_request_and_reply_of_one_git_run::transaction_git_request_and_reply_types::GitContext =
        git_context();
    let table: PathBuf = fixture.root.join("proc");
    std::fs::create_dir_all(table.as_path()).expect("an empty process table");
    let place: LandedPlace<'_> = LandedPlace {
        context: &context,
        cwd: run.worktree,
        common_dir: fixture.common.as_path(),
        current_root: Some(run.worktree),
        proc_root: table.as_path(),
        registered_before: run.registered_before,
        git_dir: fixture.common.as_path(),
        told: &no_service_answers,
    };
    return sweep_landed_worktrees(&place, run.before, now.as_str(), run.branch);
}

/// A repository,
/// a worktree on `feature` that a merge runs in,
/// and one on `task-z` that a person has just added and not started in:
/// its branch holds no commit of its own,
/// and its tip is main's.
/// Why:
///  Every control of a fresh worktree needs the two worktrees and the commit main moved by,
///  in one place,
/// so none of them drifts from the state a person leaves.
fn a_fresh_worktree_beside_the_one_a_merge_runs_in(
    name: &str
) -> (PathBuf, PathBuf, PathBuf, PathBuf) {
    let root: PathBuf = fixture(name);
    let main: PathBuf = repository(root.as_path(), "main");
    let tracked: PathBuf = main.join("README.md");
    std::fs::write(tracked.as_path(), b"# fixture\n").expect("a tracked file");
    age(tracked.as_path());
    git(main.as_path(), &["add", "--", "README.md"]);
    git(
        main.as_path(),
        &["commit", "--quiet", "--message=a tracked file"],
    );
    let common: PathBuf = main.join(".git");
    let merged_in: PathBuf = root.join("x");
    git(
        main.as_path(),
        &[
            "worktree",
            "add",
            "--quiet",
            "-b",
            "feature",
            merged_in.to_str().expect("a UTF-8 fixture path"),
        ],
    );
    record(common.as_path(), merged_in.as_path())
        .expect("the record of a worktree this program made");
    // main moves, as a person landing a commit in the main checkout makes it move.
    let moved: PathBuf = main.join("more.txt");
    std::fs::write(moved.as_path(), b"more\n").expect("a file main commits");
    age(moved.as_path());
    git(main.as_path(), &["add", "--", "more.txt"]);
    git(
        main.as_path(),
        &["commit", "--quiet", "--message=main moves"],
    );
    // A new task starts at main's tip: its branch has no commit of its own.
    let fresh: PathBuf = root.join("z");
    git(
        main.as_path(),
        &[
            "worktree",
            "add",
            "--quiet",
            "-b",
            "task-z",
            fresh.to_str().expect("a UTF-8 fixture path"),
        ],
    );
    record(common.as_path(), fresh.as_path()).expect("the record of a worktree this program made");
    return (root, main, merged_in, fresh);
}

/// What:
///  A worktree added for a branch that holds no commit of its own is not removed by a merge of another branch.
/// Why:
///  The merge `git merge main` inside a feature worktree brought in main's commits,
///  and the sweep counted every branch contained in the new head and not in the head before it,
///  so a branch that merely pointed at main's tip looked landed:
///  the worktree a person had just added went,
///  though nothing of it was in any merge
///  (a cross-vendor audit of `574063773d`,
///  finding F4).
///  What the removal deletes of a worktree it takes is a separate proof (`worktree_landed_ignored_files.rs`),
///  so this control holds no ignored file:
/// nothing may keep it but the rule about the branch's own commits.
#[test]
fn a_worktree_whose_branch_holds_no_commit_of_its_own_is_not_removed_by_another_branchs_merge() {
    let (root, main, merged_in, fresh) =
        a_fresh_worktree_beside_the_one_a_merge_runs_in("landed-fresh-branch");
    let common: PathBuf = main.join(".git");
    let before: String = head_of(merged_in.as_path());
    let registered_before: RegisteredBefore =
        registered_before(common.as_path()).expect("the registrations of the fixture");
    git(
        merged_in.as_path(),
        &[
            "merge",
            "--quiet",
            "--no-ff",
            "--message=update the branch from main",
            "main",
        ],
    );
    let now: String = head_of(merged_in.as_path());
    let context: crate::waits_logs_names_and_checksums_used_everywhere::the_hooks_off_arguments_and_the_request_and_reply_of_one_git_run::transaction_git_request_and_reply_types::GitContext =
        git_context();
    let table: PathBuf = root.join("proc");
    std::fs::create_dir_all(table.as_path()).expect("an empty process table");
    // The common Git directory, where a handed-over removal is recorded: the record a person's own removal writes names it too.
    let own_git_dir: PathBuf = common.clone();
    let place: LandedPlace<'_> = LandedPlace {
        context: &context,
        cwd: merged_in.as_path(),
        common_dir: common.as_path(),
        current_root: Some(merged_in.as_path()),
        proc_root: table.as_path(),
        registered_before: &registered_before,
        git_dir: own_git_dir.as_path(),
        told: &no_service_answers,
    };
    let sweep: LandedSweep =
        sweep_landed_worktrees(&place, before.as_str(), now.as_str(), "feature");
    assert!(
        fresh.exists(),
        "the worktree a person added and has not started in is still there: {sweep:?}"
    );
    assert!(
        sweep.removed.is_empty(),
        "a branch with no commit of its own landed in no merge: {sweep:?}"
    );
}

/// What:
///  The rule that keeps a fresh worktree out of the sweep answers both ways:
///  a branch that has moved since it was made holds a commit of its own,
///  and one that has not does not.
/// Why:
///  A rule that answered "no commit of its own" to every branch would remove nothing at all,
///  so the arm that keeps the worktree needs the arm that removes one beside it in the same control.
#[test]
fn a_branch_that_has_moved_since_it_was_made_holds_a_commit_of_its_own() {
    let (root, main, _merged_in, fresh) =
        a_fresh_worktree_beside_the_one_a_merge_runs_in("landed-branch-own-commits");
    let common: PathBuf = main.join(".git");
    let task: &str = "refs/heads/task-z";
    assert!(
        !holds_its_own_commits(
            &Lineage::read(&git_context(), common.as_path()),
            task,
            head_of(fresh.as_path()).trim()
        ),
        "a branch a person added and committed nothing on holds no commit of its own"
    );
    git(
        fresh.as_path(),
        &[
            "commit",
            "--quiet",
            "--allow-empty",
            "--message=the task's first work",
        ],
    );
    assert!(
        holds_its_own_commits(
            &Lineage::read(&git_context(), common.as_path()),
            task,
            head_of(fresh.as_path()).trim()
        ),
        "a branch that has a commit of its own is no longer a branch that never moved"
    );
    // A repository that keeps no reflog for the branch proves nothing, so the branch stays a candidate.
    let logs: PathBuf = common.join("logs/refs/heads/task-z");
    std::fs::remove_file(logs.as_path()).expect("the branch's own reflog");
    assert!(
        holds_its_own_commits(
            &Lineage::read(&git_context(), common.as_path()),
            task,
            head_of(fresh.as_path()).trim()
        ),
        "without a reflog nothing proves the branch never moved, so it is examined as it was before"
    );
    drop(root);
}

/// What:
///  A landed worktree that holds another registered worktree is kept,
///  and the worktree inside it keeps its uncommitted work.
/// Why:
///  A worktree can be added from inside another one,
///  and the nested checkout is a directory of the outer worktree under an ignored name,
///  so the removal took its modified tracked file and its untracked file with it and left its registration naming a path
///  that was gone
///  (a cross-vendor audit of `574063773d`,
///  finding F2).
#[test]
fn a_landed_worktree_holding_another_registered_worktree_stays() {
    let landed: Landed =
        a_repository_with_a_worktree_and_ignore_rules("landed-nested-worktree", ".claude/\n");
    record(landed.common.as_path(), landed.worktree.as_path())
        .expect("the record of a worktree this program made");
    let inside: PathBuf = landed.worktree.join(".claude/worktrees/b");
    git(
        landed.worktree.as_path(),
        &[
            "worktree",
            "add",
            "--quiet",
            "-b",
            "sub",
            inside.to_str().expect("a UTF-8 fixture path"),
        ],
    );
    record(landed.common.as_path(), inside.as_path())
        .expect("the record of a worktree this program made");
    let changed: PathBuf = inside.join("README.md");
    std::fs::write(
        changed.as_path(),
        b"# the fixture, edited in the nested worktree\n",
    )
    .expect("a tracked file the person changed there");
    let notes: PathBuf = inside.join("notes.txt");
    std::fs::write(notes.as_path(), b"work the person has not committed\n")
        .expect("an untracked file the person wrote there");
    let sweep: LandedSweep = land_feature(&landed);
    assert!(
        sweep.removed.is_empty(),
        "nothing is removed while a registered worktree is inside the one that landed: {sweep:?}"
    );
    assert_eq!(
        sweep.kept.len(),
        1,
        "the worktree that holds it is named as kept: {sweep:?}"
    );
    assert!(
        sweep.kept[0].why.contains("inside it"),
        "the reason says what is inside it: {}",
        sweep.kept[0].why
    );
    assert!(
        sweep.kept[0]
            .why
            .contains(inside.to_str().expect("a UTF-8 fixture path")),
        "the reason names the worktree inside: {}",
        sweep.kept[0].why
    );
    assert_eq!(
        std::fs::read(changed.as_path()).expect("the changed file is still there"),
        b"# the fixture, edited in the nested worktree\n"
    );
    assert_eq!(
        std::fs::read(notes.as_path()).expect("the untracked file is still there"),
        b"work the person has not committed\n"
    );
    assert!(inside.exists(), "the nested worktree is where it was");
}

/// What:
///  A landed sweep on a computer without chromapm writes no line about it.
/// Why:
///  The service's sweep ends a landed worktree's removal by calling `chromapm forget`;
///  with no chromapm installed there is no record to forget and nothing to report.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const entries = entriesOf(() => sweep);
/// expect(entries.some((entry) => entry.message.includes('chromapm'))).toBe(false);
/// ```
#[test]
fn a_landed_sweep_without_chromapm_writes_no_line_about_it() {
    run_the_body_with_an_environment_of_its_own(
        module_path!(),
        "a_landed_sweep_without_chromapm_writes_no_line_about_it",
        &[("PATH", std::ffi::OsStr::new("/usr/bin:/bin"))],
        &["MONOCHROMATIC_VERBOSE", "MONOCHROMATIC_WARN"],
        || {
            let landed: Landed = a_repository_with_a_worktree("landed-sweep-no-chromapm");
            record(landed.common.as_path(), landed.worktree.as_path())
                .expect("the record of a worktree this program made");
            let entries = crate::what_the_wrapper_and_the_commit_helper_say_to_each_other::log_lines_of_the_commit_service::service_timing_log_entry::capture::entries_of(|| {
                let sweep: LandedSweep = land_feature(&landed);
                assert!(
                    the_sweep_took_the_worktree(&sweep, landed.worktree.as_path()),
                    "the landed worktree goes: {sweep:?}"
                );
                if !sweep.handed_over.is_empty() {
                    let _ = let_the_service_finish(&sweep, &landed);
                }
            });
            assert!(
                entries
                    .iter()
                    .all(|entry| return !entry.message.contains("chromapm")),
                "no chromapm is installed, so the service log says nothing about it: {entries:?}"
            );
            remove(landed.root.as_path());
        },
    );
}

/// What:
///  The unshown push failure of a worktree the sweep removes reaches the person from the next command,
///  as it does when a person removes that worktree.
/// Why:
///  A worktree keeps its records in its own Git directory,
/// which the removal deletes;
///  the sweep ran no removal snapshot,
/// so a failed push nobody had seen vanished with no word
///  (a cross-vendor audit of `574063773d`,
///  finding F3).
#[test]
fn a_swept_worktrees_unshown_push_failure_is_shown_by_the_next_command() {
    let landed: Landed = a_repository_with_a_worktree("landed-push-notice");
    record(landed.common.as_path(), landed.worktree.as_path())
        .expect("the record of a worktree this program made");
    let admin: PathBuf = admin_of(landed.worktree.as_path());
    let commit: String = head_of(landed.worktree.as_path());
    crate::pushing_after_a_commit_and_pushing_by_hand::pushing_what_the_commit_service_saved::record_of_a_failed_backup_push::record_push_failure(
        admin.as_path(),
        "refs/heads/feature",
        commit.as_str(),
        crate::pushing_after_a_commit_and_pushing_by_hand::pushing_what_the_commit_service_saved::push_failure_notice_words::PushOutcome::Refused,
        "refused by test policy",
    )
    .expect("a failed push nobody has seen yet");
    let sweep: LandedSweep = land_feature(&landed);
    assert!(
        the_sweep_took_the_worktree(&sweep, landed.worktree.as_path()),
        "the landed worktree goes: {sweep:?}"
    );
    if !sweep.handed_over.is_empty() {
        assert_eq!(
            let_the_service_finish(&sweep, &landed),
            vec![Verdict::Done],
            "the service's own removal succeeds"
        );
    }
    assert!(
        !admin.exists(),
        "the removal took the record that named the failure"
    );
    // What the next command does with the removal this one made.
    crate::extra_working_folders_for_one_project::removing_a_linked_worktree::worktree_removal_rescue::settle_removals(landed.common.as_path());
    let texts: Vec<String> = crate::the_real_git_and_the_stand_ins_a_control_starts::git_fixtures_shared_by_the_controls::shown_notices(
        crate::pushing_after_a_commit_and_pushing_by_hand::pushing_what_the_commit_service_saved::record_of_a_failed_backup_push::orphaned_push_failures(
            landed.common.as_path(),
            &plain,
            &crate::pushing_after_a_commit_and_pushing_by_hand::pushing_what_the_commit_service_saved::held_push_commit_on_the_remote::NothingAsked,
        ),
    );
    assert!(
        texts.iter().any(|text| {
            return text.contains("branch feature")
                && text.contains(commit.as_str())
                && text.contains("refused by test policy");
        }),
        "the push failure the removal would have destroyed is shown: {texts:?}"
    );
}

/// What:
///  A merge run again after a refused sweep looks at no landed worktree,
///  and writes no kept reference,
///  which is why the notice names the removal that finishes the work instead.
/// Why:
///  The refusal used to prescribe the same command again,
///  and the command that reaches the sweep is a merge:
///  its branch already landed,
///  so the head does not move and the sweep is skipped,
///  and the person following the advice got silence and no preserved commit
///  (a cross-vendor review of the landed sweep,
///  finding 2).
///  This control pins that fact:
/// if the sweep ever gains a retry,
///  it fails,
/// and the notice that says a merge again removes nothing is read again.
#[test]
fn a_merge_run_again_after_a_refusal_looks_at_no_landed_worktree() {
    let landed: Landed = a_repository_with_a_worktree("landed-refusal-retry");
    record(landed.common.as_path(), landed.worktree.as_path())
        .expect("the record of a worktree this program made");
    let _held: String = hold_a_commit_in_the_worktree(&landed, 7);
    for name in ["refs/cli-git/kept/7", "refs/cli-git/kept/7-rescue"] {
        plant_lock(landed.common.as_path(), name);
    }
    let identity: crate::running_the_real_git_program::the_repository_locations_and_worktree_command_plans_of_one_command::worktree_identity::WorktreeIdentity =
        crate::running_the_real_git_program::the_repository_locations_and_worktree_command_plans_of_one_command::worktree_identity::WorktreeIdentity::MainWorktree {
            common_dir: landed.common.clone(),
            git_dir: landed.common.clone(),
            worktree_root: landed.main.clone(),
        };
    let (context, window) =
        crate::extra_working_folders_for_one_project::making_a_worktree_quickly::worktree_landed_after_a_merge::window(git_context(), &identity)
            .expect("the branch as the merge finds it");
    git(
        landed.main.as_path(),
        &[
            "merge",
            "--quiet",
            "--no-ff",
            "--message=land the feature",
            "feature",
        ],
    );
    let first: LandedSweep = crate::extra_working_folders_for_one_project::making_a_worktree_quickly::worktree_landed_after_a_merge::after_a_merge_telling(
        &context,
        &identity,
        &window,
        0,
        &no_service_answers,
    )
    .expect("the merge landed the branch");
    assert!(
        first.failed.is_none(),
        "the merge only records the sweep and returns: {first:?}"
    );
    let registered_before: &RegisteredBefore = window
        .registered
        .as_ref()
        .expect("the registrations before the merge");
    let table: PathBuf = an_empty_process_table(landed.root.as_path());
    let place: crate::extra_working_folders_for_one_project::making_a_worktree_quickly::worktree_landed_removal_records::LandedPlace<'_> =
        place_of(
            &landed,
            &context,
            registered_before,
            table.as_path(),
            landed.common.as_path(),
        );
    let attempted: LandedSweep = sweep_landed_worktrees(
        &place,
        window.before.as_str(),
        head_of(landed.main.as_path()).as_str(),
        "main",
    );
    assert!(
        attempted.failed.is_some(),
        "neither kept reference can be written: {attempted:?}"
    );
    assert!(
        landed.worktree.exists(),
        "the refusal leaves the worktree where it is"
    );
    for name in ["refs/cli-git/kept/7", "refs/cli-git/kept/7-rescue"] {
        std::fs::remove_file(landed.common.join(format!("{name}.lock")))
            .expect("the lock nothing holds is removed");
    }
    let (retry_context, retry_window) =
        crate::extra_working_folders_for_one_project::making_a_worktree_quickly::worktree_landed_after_a_merge::window(git_context(), &identity)
            .expect("the branch as the retry finds it");
    git(
        landed.main.as_path(),
        &[
            "merge",
            "--quiet",
            "--no-ff",
            "--message=land the feature",
            "feature",
        ],
    );
    let retry: Option<LandedSweep> = crate::extra_working_folders_for_one_project::making_a_worktree_quickly::worktree_landed_after_a_merge::after_a_merge_telling(
        &retry_context,
        &identity,
        &retry_window,
        0,
        &no_service_answers,
    );
    assert!(
        retry.is_none(),
        "a merge whose branch already landed moves nothing and looks at no worktree: {retry:?}"
    );
    assert!(
        landed.worktree.exists(),
        "the worktree is where the refusal left it"
    );
    assert!(
        !landed.common.join("refs/cli-git/kept/7").exists(),
        "the retry wrote no kept reference"
    );
}

#[test]
fn a_landed_clean_worktree_is_removed_and_its_branch_stays() {
    let landed: Landed = a_repository_with_a_worktree("landed-clean");
    record(landed.common.as_path(), landed.worktree.as_path())
        .expect("the record of a worktree this program made");
    let sweep: LandedSweep = land_feature(&landed);
    assert!(sweep.failed.is_none(), "{:?}", sweep.failed);
    assert!(
        the_sweep_took_the_worktree(&sweep, landed.worktree.as_path()),
        "the landed clean worktree goes: {sweep:?}"
    );
    assert!(
        sweep.kept.is_empty() && sweep.unproven.is_empty(),
        "{sweep:?}"
    );
    if !sweep.handed_over.is_empty() {
        assert_eq!(
            let_the_service_finish(&sweep, &landed),
            vec![Verdict::Done],
            "the service's own removal succeeds"
        );
    }
    assert!(!landed.worktree.exists(), "the worktree directory is gone");
    let branch: String = git_text(
        landed.main.as_path(),
        &["rev-parse", "--verify", "refs/heads/feature"],
    );
    assert_eq!(
        branch.len(),
        40,
        "the branch the worktree held stays: {branch}"
    );
    assert!(
        landed.root.join("main").exists(),
        "the repository itself stays"
    );
}

/// What:
///  A landed worktree whose removal the fast destroy cannot take is recorded for the commit service,
///  and the merge's own sweep removes nothing and runs no Git removal.
/// Why:
///  Git's own removal reads every tracked file of the worktree and is a step that may not be run twice,
///  so a merge that ran it waited for the whole deletion:
///  the coordinator's integration passes of 2026-11-11 printed
///  `still waiting for git worktree remove ..., a bulk step ... it is a step that may not be run twice`
///  twice and ended only when the deletion did.
///  The record is what outlives the command,
///  the service of the worktree the merge ran in performs the removal,
///  and the record's state is where its outcome is read.
#[test]
fn a_landed_worktree_is_handed_to_the_commit_service_instead_of_being_removed_by_the_merge() {
    let landed: Landed = a_repository_with_a_worktree("landed-handed-over");
    record(landed.common.as_path(), landed.worktree.as_path())
        .expect("the record of a worktree this program made");
    // A file an hour ahead of the index can never prove anything, so this worktree is always handed over.
    make_the_worktree_unproven(landed.worktree.as_path());
    let sweep: LandedSweep = land_feature(&landed);
    assert!(
        sweep.removed.is_empty(),
        "no removal runs on the merge's own thread: {sweep:?}"
    );
    assert!(
        sweep.kept.is_empty(),
        "nothing keeps the worktree, so nothing hands it to a person: {sweep:?}"
    );
    assert_eq!(
        sweep.handed_over.len(),
        1,
        "the landed worktree waits for the commit service: {sweep:?}"
    );
    let handed: &crate::extra_working_folders_for_one_project::making_a_worktree_quickly::worktree_landed_removal_records::HandedOverWorktree =
        &sweep.handed_over[0];
    assert_eq!(handed.worktree, landed.worktree);
    assert_eq!(handed.branch, "refs/heads/feature");
    assert!(
        landed.worktree.exists(),
        "the worktree is still there when the merge ends"
    );
    let item: &crate::a_hidden_copy_of_git_data_for_preparing_commits::keeping_the_queue_of_work_a_landed_commit_leaves::work_item_record::WorkItem = &handed.record;
    assert_eq!(
        item.kind,
        crate::what_the_wrapper_and_the_commit_helper_say_to_each_other::the_names_states_lease_and_verdicts_of_a_queued_work_item::work_item_kinds_and_their_names::WorkKind::SubvolumeDelete
    );
    assert_eq!(
        item.parent,
        landed.worktree.display().to_string(),
        "the record names the worktree to remove"
    );
    assert_eq!(
        item.git_dir, landed.common,
        "the record is read from the queue of the common Git directory"
    );
    assert_eq!(
        item.repository, landed.common,
        "the record names a directory that outlives the worktree the merge ran in"
    );
    assert_eq!(
        item.branch_ref,
        crate::extra_working_folders_for_one_project::removing_a_linked_worktree::worktree_remove_hand_over_queue_and_wake::WORKTREE_REMOVAL_REFERENCE,
        "the record says the removal is Git's own"
    );
    let pending: PathBuf =
        crate::extra_working_folders_for_one_project::removing_a_linked_worktree::worktree_remove_hand_over_queue_and_wake::pending_record_path(
            landed.common.as_path(),
            item,
        );
    assert!(
        pending.is_file(),
        "the record outlives the command: {}",
        pending.display()
    );
    assert_eq!(
        let_the_service_finish(&sweep, &landed),
        vec![Verdict::Done],
        "the service's own removal succeeds"
    );
    assert!(
        !landed.worktree.exists(),
        "the worktree is gone once the service has removed it"
    );
    let branch: String = git_text(
        landed.main.as_path(),
        &["rev-parse", "--verify", "refs/heads/feature"],
    );
    assert_eq!(
        branch.len(),
        40,
        "the branch the worktree held stays: {branch}"
    );
}

/// What:
///  The hand-over tells the commit service of the worktree the merge ran in,
///  which is the instance whose queue the record is read from.
/// Why:
///  One instance reads each worktree's queue,
///  and a record another instance reads is refused there,
///  so a wake that named the wrong directory would leave the removal to a command nobody runs.
#[test]
fn a_hand_over_wakes_the_service_of_the_queue_it_wrote_to() {
    let landed: Landed = a_repository_with_a_worktree("landed-hand-over-wake");
    record(landed.common.as_path(), landed.worktree.as_path())
        .expect("the record of a worktree this program made");
    // A file an hour ahead of the index can never prove anything, so this worktree is always handed over.
    make_the_worktree_unproven(landed.worktree.as_path());
    let woken: std::cell::RefCell<Vec<PathBuf>> = std::cell::RefCell::new(Vec::new());
    let told =
        |_context: &crate::waits_logs_names_and_checksums_used_everywhere::the_hooks_off_arguments_and_the_request_and_reply_of_one_git_run::transaction_git_request_and_reply_types::GitContext,
         git_dir: &Path|
         -> Result<(), String> {
            woken.borrow_mut().push(git_dir.to_path_buf());
            return Ok(());
        };
    let sweep: LandedSweep = land_feature_hearing(&landed, &told);
    assert_eq!(
        sweep.handed_over.len(),
        1,
        "the landed worktree waits for the commit service: {sweep:?}"
    );
    assert_eq!(
        woken.borrow().clone(),
        vec![landed.common.clone()],
        "the service of the queue the record was written to is told"
    );
}

/// What:
///  A landed worktree holding a file Git would keep is not removed,
///  and Git's own sentence for the refusal is the answer the service records.
/// Why:
///  The removal is Git's read of every tracked and untracked file of the worktree,
///  and it is that read which keeps a person's work:
///  the merge hands the removal over instead of running it,
///  so the control reads what the service's own call came to.
#[test]
fn a_landed_worktree_with_uncommitted_work_stays() {
    let landed: Landed = a_repository_with_a_worktree("landed-dirty");
    record(landed.common.as_path(), landed.worktree.as_path())
        .expect("the record of a worktree this program made");
    let notes: PathBuf = landed.worktree.join("notes.md");
    std::fs::write(notes.as_path(), b"what I was in the middle of\n")
        .expect("a file the person wrote");
    let sweep: LandedSweep = land_feature(&landed);
    assert!(
        sweep.removed.is_empty(),
        "nothing is removed while the worktree holds work: {sweep:?}"
    );
    assert_eq!(
        sweep.handed_over.len(),
        1,
        "the removal is Git's, so it waits for the commit service: {sweep:?}"
    );
    let verdicts: Vec<Verdict> = let_the_service_finish(&sweep, &landed);
    assert!(
        matches!(verdicts.as_slice(), [Verdict::Failed(words)] if words.contains("modified or untracked files")),
        "Git refuses to remove a worktree holding a file it would keep, in its own words: {verdicts:?}"
    );
    assert!(landed.worktree.exists(), "the worktree stays");
    assert_eq!(
        std::fs::read(notes.as_path()).expect("the file is still there"),
        b"what I was in the middle of\n"
    );
}

/// What:
///  A worktree the sweep removes takes its shadow pool with it,
///  and one it keeps keeps its pool.
/// Why:
///   The pool of a worktree is that worktree's own and sits in the common Git directory,
///  which no removal deletes,
///  so a removal that left it behind would hold a finished tree of every worktree this
///  sweep removes for as long as the repository lives
///  (`worktree_removal_clears_the_pool.rs`).
#[test]
fn a_removed_worktrees_shadow_pool_goes_with_it() {
    let landed: Landed = a_repository_with_a_worktree("landed-pool-gone");
    record(landed.common.as_path(), landed.worktree.as_path())
        .expect("the record of a worktree this program made");
    let pool: PathBuf = planted_pool(&landed);
    assert!(
        pool.exists(),
        "the pool is there before the sweep: {}",
        pool.display()
    );
    let sweep: LandedSweep = land_feature(&landed);
    assert!(
        the_sweep_took_the_worktree(&sweep, landed.worktree.as_path()),
        "one landed worktree goes: {sweep:?}"
    );
    if !sweep.handed_over.is_empty() {
        assert_eq!(
            let_the_service_finish(&sweep, &landed),
            vec![Verdict::Done],
            "the service's own removal succeeds"
        );
    }
    assert!(
        !pool.exists(),
        "the pool of the removed worktree goes with it: {}",
        pool.display()
    );
}

#[test]
fn a_kept_worktrees_shadow_pool_stays() {
    let landed: Landed = a_repository_with_a_worktree("landed-pool-kept");
    record(landed.common.as_path(), landed.worktree.as_path())
        .expect("the record of a worktree this program made");
    let pool: PathBuf = planted_pool(&landed);
    std::fs::write(
        landed.worktree.join("notes.md").as_path(),
        b"what I was in the middle of\n",
    )
    .expect("a file the person wrote");
    let sweep: LandedSweep = land_feature(&landed);
    assert!(
        sweep.removed.is_empty(),
        "nothing is removed while the worktree holds work: {sweep:?}"
    );
    assert!(
        pool.exists(),
        "the worktree stays, so its pool stays: {}",
        pool.display()
    );
}

/// What:
///  A stand-in process table with one process,
///  whose working folder is `working` when the table reports one and unreadable when it does not.
/// Why:
///   A control writes the state the sweep must read,
///  and the machine's own processes must not decide what a control sees.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const table = aTableWithOneProcessIn(landed, 4242); // path to the table
/// ```
fn a_table_with_one_process(
    landed: &Landed,
    pid: u32,
    working: Option<&Path>,
) -> PathBuf {
    let table: PathBuf = landed.root.join("proc");
    let entry: PathBuf = table.join(pid.to_string());
    std::fs::create_dir_all(entry.as_path()).expect("a process entry");
    match working {
        Some(directory) => {
            std::os::unix::fs::symlink(directory, entry.join("cwd"))
                .expect("the working folder of the process");
        }
        None => {
            std::fs::write(
                entry.join("cwd"),
                b"not a link, so nothing can be read from it",
            )
            .expect("a working folder that cannot be read");
        }
    }
    return table;
}

#[test]
fn a_landed_worktree_with_a_process_inside_stays() {
    let landed: Landed = a_repository_with_a_worktree("landed-busy");
    record(landed.common.as_path(), landed.worktree.as_path())
        .expect("the record of a worktree this program made");
    let table: PathBuf = a_table_with_one_process(&landed, 4242, Some(landed.worktree.as_path()));
    let registered_before: RegisteredBefore = registrations_now(&landed);
    let before: String = head_of(landed.main.as_path());
    git(
        landed.main.as_path(),
        &[
            "merge",
            "--quiet",
            "--no-ff",
            "--message=land the feature",
            "feature",
        ],
    );
    let after: String = head_of(landed.main.as_path());
    let context: crate::waits_logs_names_and_checksums_used_everywhere::the_hooks_off_arguments_and_the_request_and_reply_of_one_git_run::transaction_git_request_and_reply_types::GitContext =
        git_context();
    let place: LandedPlace<'_> = place_of(
        &landed,
        &context,
        &registered_before,
        table.as_path(),
        landed.common.as_path(),
    );
    // What: the sweep run while its service log entries are captured on this thread.
    // Why:  the complete list of processes belongs in the service's log once even though the message names a few.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // let sweep: LandedSweep | undefined;
    // const entries = entriesOf(() => { sweep = sweepLandedWorktrees(place, before, after, 'main'); });
    // ```
    let mut swept: Option<LandedSweep> = None;
    let entries = crate::what_the_wrapper_and_the_commit_helper_say_to_each_other::log_lines_of_the_commit_service::service_timing_log_entry::capture::entries_of(|| {
        swept = Some(sweep_landed_worktrees(
            &place,
            before.as_str(),
            after.as_str(),
            "main",
        ));
    });
    let sweep: LandedSweep = swept.expect("the sweep ran");
    assert!(
        sweep.removed.is_empty(),
        "nothing is removed while a process works there: {sweep:?}"
    );
    assert_eq!(sweep.kept.len(), 1, "{sweep:?}");
    assert!(
        sweep.kept[0].why.contains("process 4242 is working in it"),
        "{}",
        sweep.kept[0].why
    );
    let complete: Vec<_> = entries
        .iter()
        .filter(|entry| {
            return entry
                .message
                .starts_with("the complete list of processes keeping the worktree ");
        })
        .collect();
    assert_eq!(
        complete.len(),
        1,
        "the service logs the complete list once: {entries:?}"
    );
    assert!(
        complete[0].message.contains("process 4242"),
        "the service log names the process the message counted: {}",
        complete[0].message
    );
    assert!(landed.worktree.exists(), "the worktree stays");
}

/// What:
///  A hidden process with no readable evidence keeps no landed worktree.
/// Why:
///   Only readable evidence that a process works in the worktree keeps it;
///  a process that hides its working folder keeps nothing by itself.
#[test]
fn a_landed_worktree_with_only_a_hidden_process_is_removed() {
    let landed: Landed = a_repository_with_a_worktree("landed-hidden-process");
    record(landed.common.as_path(), landed.worktree.as_path())
        .expect("the record of a worktree this program made");
    let table: PathBuf = a_table_with_one_process(&landed, 4343, None);
    let sweep: LandedSweep = land_feature_with_table(&landed, table.as_path());
    assert!(
        sweep.kept.is_empty(),
        "a hidden process with no evidence keeps nothing: {sweep:?}"
    );
    assert_eq!(
        sweep.removed.len() + sweep.handed_over.len(),
        1,
        "{sweep:?}"
    );
}

/// What:
///  A hidden process whose readable command line names a path in the landed worktree keeps it.
/// Why:
///  A path its command line names in the worktree is readable evidence that it works there.
#[test]
fn a_landed_worktree_named_on_a_hidden_process_command_line_stays() {
    let landed: Landed = a_repository_with_a_worktree("landed-hidden-command-line");
    record(landed.common.as_path(), landed.worktree.as_path())
        .expect("the record of a worktree this program made");
    let table: PathBuf = a_table_with_one_process(&landed, 4343, None);
    let named_file: PathBuf = landed.worktree.join("README.md");
    let mut line: Vec<u8> = b"a-tool\0".to_vec();
    line.extend_from_slice(named_file.to_string_lossy().as_bytes());
    line.push(0);
    std::fs::write(table.join("4343").join("cmdline"), line).expect("the readable command line");
    let sweep: LandedSweep = land_feature_with_table(&landed, table.as_path());
    assert!(
        sweep.removed.is_empty() && sweep.handed_over.is_empty(),
        "nothing is removed while a process names a path there: {sweep:?}"
    );
    assert_eq!(sweep.kept.len(), 1, "{sweep:?}");
    assert!(
        sweep.kept[0]
            .why
            .contains("process 4343 names a path in it on its command line"),
        "{}",
        sweep.kept[0].why
    );
    assert!(landed.worktree.exists(), "the worktree stays");
}

/// What:
///  A landed worktree with a hidden process keeps whatever the process table holds when the worktree has uncommitted,
///  untracked or unpushed work.
/// Why:
///  Work the removal would lose keeps the worktree whichever processes are running,
///  and these controls prove the work itself,
///  not the process walk,
///  keeps it.
#[test]
fn a_landed_worktree_with_work_stays_though_a_hidden_process_is_there() {
    for (name, tracked) in [
        ("landed-modified-hidden", true),
        ("landed-untracked-hidden", false),
    ] {
        let landed: Landed = a_repository_with_a_worktree(name);
        record(landed.common.as_path(), landed.worktree.as_path())
            .expect("the record of a worktree this program made");
        let table: PathBuf = a_table_with_one_process(&landed, 4343, None);
        let path: PathBuf = landed
            .worktree
            .join(if tracked { "README.md" } else { "notes.md" });
        std::fs::write(path.as_path(), b"what I was in the middle of\n")
            .expect("work in the worktree");
        let sweep: LandedSweep = land_feature_with_table(&landed, table.as_path());
        assert!(sweep.removed.is_empty(), "{sweep:?}");
        assert_eq!(
            sweep.handed_over.len(),
            1,
            "the service checks the work: {sweep:?}"
        );
        let verdicts: Vec<Verdict> = let_the_service_finish(&sweep, &landed);
        assert!(
            matches!(verdicts.as_slice(), [Verdict::Failed(words)] if words.contains("modified or untracked files")),
            "{verdicts:?}"
        );
        assert!(landed.worktree.exists());
        assert_eq!(
            std::fs::read(path.as_path()).expect("the file stays"),
            b"what I was in the middle of\n"
        );
    }
}

/// What:
///  A landed worktree with a hundred hidden processes is removed.
/// Why:
///  A hidden process with no readable evidence keeps nothing,
///  however many there are.
#[test]
fn a_landed_worktree_with_a_hundred_hidden_processes_is_removed() {
    let landed: Landed = a_repository_with_a_worktree("landed-hundred-hidden");
    record(landed.common.as_path(), landed.worktree.as_path())
        .expect("the record of a worktree this program made");
    let table: PathBuf = a_table_with_one_process(&landed, 4343, None);
    for number in 4344..4443u32 {
        let entry: PathBuf = table.join(number.to_string());
        std::fs::create_dir_all(entry.as_path()).expect("a hidden process entry");
        std::fs::write(
            entry.join("cwd"),
            b"not a link, so nothing can be read from it",
        )
        .expect("a hidden working folder");
    }
    let sweep: LandedSweep = land_feature_with_table(&landed, table.as_path());
    assert!(
        sweep.kept.is_empty(),
        "hidden processes keep nothing: {sweep:?}"
    );
    assert!(
        the_sweep_took_the_worktree(&sweep, landed.worktree.as_path()),
        "the landed worktree goes: {sweep:?}"
    );
    if !sweep.handed_over.is_empty() {
        assert_eq!(let_the_service_finish(&sweep, &landed), vec![Verdict::Done]);
    }
    assert!(!landed.worktree.exists(), "the worktree directory is gone");
}

/// What:
///  A landed worktree whose claimant really is working in it stays,
///  whatever the program's name is.
/// Why:
///  A working folder this account can read is evidence,
///  and the program's name never decides the rule.
#[test]
fn a_landed_worktree_with_a_listed_process_working_inside_stays() {
    let landed: Landed = a_repository_with_a_worktree("landed-listed-inside");
    record(landed.common.as_path(), landed.worktree.as_path())
        .expect("the record of a worktree this program made");
    let table: PathBuf = a_table_with_one_process(&landed, 4343, Some(landed.worktree.as_path()));
    let sweep: LandedSweep = land_feature_with_table(&landed, table.as_path());
    assert!(
        sweep.removed.is_empty() && sweep.handed_over.is_empty(),
        "nothing is removed while a program works there: {sweep:?}"
    );
    assert_eq!(sweep.kept.len(), 1, "{sweep:?}");
    assert!(
        sweep.kept[0].why.contains("process 4343 is working in it"),
        "the reason says the process works there: {}",
        sweep.kept[0].why
    );
    assert!(landed.worktree.exists(), "the worktree stays");
}

/// What:
///  A landed worktree with a program working inside stays,
///  whatever another process hides.
/// Why:
///  A working folder the kernel shows is readable evidence,
///  and a hidden process changes nothing about it.
#[test]
fn a_landed_worktree_with_a_process_working_inside_stays_though_a_hidden_process_is_there() {
    let landed: Landed = a_repository_with_a_worktree("landed-working-and-hidden");
    record(landed.common.as_path(), landed.worktree.as_path())
        .expect("the record of a worktree this program made");
    let table: PathBuf = a_table_with_one_process(&landed, 4343, Some(landed.worktree.as_path()));
    let hidden: PathBuf = table.join("4344");
    std::fs::create_dir_all(hidden.as_path()).expect("a hidden process entry");
    std::fs::write(
        hidden.join("cwd"),
        b"not a link, so nothing can be read from it",
    )
    .expect("a hidden working folder");
    let sweep: LandedSweep = land_feature_with_table(&landed, table.as_path());
    assert!(
        sweep.removed.is_empty() && sweep.handed_over.is_empty(),
        "{sweep:?}"
    );
    assert_eq!(sweep.kept.len(), 1, "{sweep:?}");
    assert!(
        sweep.kept[0].why.contains("process 4343 is working in it"),
        "{}",
        sweep.kept[0].why
    );
    assert!(landed.worktree.exists());
}

/// What:
///  A landed worktree whose process holds a file open in it,
///  with its working folder elsewhere,
///  stays.
/// Why:
///  A program that opened a file in a worktree and went on,
///  an editor or a build started with `-C` from another directory,
///  works there without a working folder in it,
///  and the working-folder read alone removed the worktree with the file open
///  (a qwen4-max-preview audit of 0.6.1-alpha.10,
/// `574063773d`,
///  finding 2).
///  The process table is written by the control,
///  so no program on this machine decides the answer.
#[test]
fn a_landed_worktree_whose_file_is_held_open_from_elsewhere_stays() {
    let landed: Landed = a_repository_with_a_worktree("landed-open-file");
    record(landed.common.as_path(), landed.worktree.as_path())
        .expect("the record of a worktree this program made");
    let held: PathBuf = landed.worktree.join("work.txt");
    std::fs::write(held.as_path(), b"the file the process holds\n")
        .expect("the file the process holds open");
    let elsewhere: PathBuf = landed.root.join("elsewhere");
    std::fs::create_dir(elsewhere.as_path()).expect("a folder the process was started in");
    let table: PathBuf = a_table_with_one_process(&landed, 4343, Some(elsewhere.as_path()));
    let descriptors: PathBuf = table.join("4343").join("fd");
    std::fs::create_dir_all(descriptors.as_path()).expect("a descriptor directory");
    std::os::unix::fs::symlink(held.as_path(), descriptors.join("3"))
        .expect("the file the process holds open");
    let registered_before: RegisteredBefore = registrations_now(&landed);
    let before: String = head_of(landed.main.as_path());
    git(
        landed.main.as_path(),
        &[
            "merge",
            "--quiet",
            "--no-ff",
            "--message=land the feature",
            "feature",
        ],
    );
    let after: String = head_of(landed.main.as_path());
    let context: crate::waits_logs_names_and_checksums_used_everywhere::the_hooks_off_arguments_and_the_request_and_reply_of_one_git_run::transaction_git_request_and_reply_types::GitContext =
        git_context();
    let place: LandedPlace<'_> = place_of(
        &landed,
        &context,
        &registered_before,
        table.as_path(),
        landed.common.as_path(),
    );
    let sweep: LandedSweep =
        sweep_landed_worktrees(&place, before.as_str(), after.as_str(), "main");
    assert!(
        sweep.removed.is_empty() && sweep.handed_over.is_empty(),
        "nothing is removed while a process holds a file there: {sweep:?}"
    );
    assert_eq!(sweep.kept.len(), 1, "{sweep:?}");
    assert_eq!(
        sweep.kept[0].why,
        "process 4343 has a file open in it, though its working folder is elsewhere; `ps --pid 4343 --format lstart=,args=` shows its program and when it started to a person",
        "the reason names the process and what it holds"
    );
    assert!(landed.worktree.exists(), "the worktree stays");
}

/// What:
///  A landed worktree holding an unfinished bisect stays,
/// and so does its `BISECT_LOG`.
/// Why:
///  An unfinished bisect leaves `BISECT_LOG` in the worktree's own Git directory and moves nothing else:
///  the checkout stays on its branch and every file stays clean,
///  so no other condition of the sweep notices it,
///  and real Git's own `git worktree remove` deleted the worktree and the log without a word
///  (measured with Git 2.56 on a fixture:
/// exit 0,
/// the log gone).
///  The sweep's module doc lists a bisect among the operations that keep a worktree,
///  and the marks it checked did not include the one a bisect leaves
///  (a cross-vendor audit of the landed sweep).
#[test]
fn a_landed_worktree_with_a_bisect_in_progress_stays() {
    let landed: Landed = a_repository_with_a_worktree("landed-bisect");
    record(landed.common.as_path(), landed.worktree.as_path())
        .expect("the record of a worktree this program made");
    git(landed.worktree.as_path(), &["bisect", "start"]);
    let bisect_log: PathBuf = admin_of(landed.worktree.as_path()).join("BISECT_LOG");
    assert!(
        bisect_log.exists(),
        "the bisect leaves its log in the worktree"
    );
    let sweep: LandedSweep = land_feature(&landed);
    assert!(sweep.failed.is_none(), "{:?}", sweep.failed);
    assert!(
        sweep.removed.is_empty(),
        "nothing is removed while a bisect is unfinished there: {sweep:?}"
    );
    assert_eq!(sweep.kept.len(), 1, "{sweep:?}");
    assert!(
        sweep.kept[0].why.contains("a bisect is unfinished there"),
        "the reason says what holds it: {}",
        sweep.kept[0].why
    );
    assert!(
        bisect_log.exists(),
        "the bisect log stays with its worktree"
    );
    assert!(landed.worktree.exists(), "the worktree stays");
}

/// What:
///  A landed worktree holding a bisect that was killed before it opened its log stays,
///  and so do the files Git wrote before the kill.
/// Why:
///  `git bisect start` writes `BISECT_START`,
/// then `BISECT_NAMES`,
/// and only then opens `BISECT_LOG`
///  (measured with Git 2.56 under `strace`),
///  so a process killed between those writes leaves a bisect in progress whose marks are the two files it wrote first,
///  and a sweep that knew only the log removed the worktree with them
///  (a cross-vendor audit of the landed sweep).
///  The control takes the log away after real Git wrote it,
///  which leaves exactly the state the kill leaves and names the files after Git's own writing,
///  not after a guess about them.
#[test]
fn a_landed_worktree_with_a_bisect_killed_before_its_log_stays() {
    let landed: Landed = a_repository_with_a_worktree("landed-bisect-killed");
    record(landed.common.as_path(), landed.worktree.as_path())
        .expect("the record of a worktree this program made");
    git(landed.worktree.as_path(), &["bisect", "start"]);
    let admin: PathBuf = admin_of(landed.worktree.as_path());
    std::fs::remove_file(admin.join("BISECT_LOG"))
        .expect("the log Git opens last, as a kill before that open leaves the rest");
    assert!(
        admin.join("BISECT_START").exists() && admin.join("BISECT_NAMES").exists(),
        "the kill leaves the two files Git wrote first"
    );
    let sweep: LandedSweep = land_feature(&landed);
    assert!(sweep.failed.is_none(), "{:?}", sweep.failed);
    assert!(
        sweep.removed.is_empty(),
        "nothing is removed while a bisect is unfinished there: {sweep:?}"
    );
    assert_eq!(sweep.kept.len(), 1, "{sweep:?}");
    assert!(
        sweep.kept[0].why.contains("a bisect is unfinished there"),
        "the reason says what holds it: {}",
        sweep.kept[0].why
    );
    assert!(
        admin.join("BISECT_START").exists() && admin.join("BISECT_NAMES").exists(),
        "the bisect's own files stay with its worktree"
    );
    assert!(landed.worktree.exists(), "the worktree stays");
}

/// What:
///  A landed worktree the command itself was started in stays.
/// Why:
///  `-C` names the repository a command works on,
/// never its own working folder,
///  so a program that spawns a wrapped merge with the landed worktree as its working folder
///  left that worktree protected by no path at all,
///  and the only process in it was the command's own,
///  which the process read skipped:
///  the sweep removed the folder the program had set the command loose in
///  (a cross-vendor audit of the landed sweep).
#[test]
fn a_landed_worktree_the_command_itself_was_started_in_stays() {
    let landed: Landed = a_repository_with_a_worktree("landed-own-process");
    record(landed.common.as_path(), landed.worktree.as_path())
        .expect("the record of a worktree this program made");
    let own: u32 = std::process::id();
    let table: PathBuf = a_table_with_one_process(&landed, own, Some(landed.worktree.as_path()));
    let registered_before: RegisteredBefore = registrations_now(&landed);
    let before: String = head_of(landed.main.as_path());
    git(
        landed.main.as_path(),
        &[
            "merge",
            "--quiet",
            "--no-ff",
            "--message=land the feature",
            "feature",
        ],
    );
    let after: String = head_of(landed.main.as_path());
    let context: crate::waits_logs_names_and_checksums_used_everywhere::the_hooks_off_arguments_and_the_request_and_reply_of_one_git_run::transaction_git_request_and_reply_types::GitContext =
        git_context();
    let place: LandedPlace<'_> = place_of(
        &landed,
        &context,
        &registered_before,
        table.as_path(),
        landed.common.as_path(),
    );
    let sweep: LandedSweep =
        sweep_landed_worktrees(&place, before.as_str(), after.as_str(), "main");
    assert!(
        sweep.removed.is_empty(),
        "nothing is removed while the command itself works there: {sweep:?}"
    );
    assert_eq!(sweep.kept.len(), 1, "{sweep:?}");
    assert_eq!(
        sweep.kept[0].why,
        format!(
            "this command is working in it, because it was started in that folder; `ps --pid {} --format lstart=,args=` shows its program and when it started to a person",
            std::process::id()
        ),
        "the reason names the command itself rather than a number"
    );
    assert!(landed.worktree.exists(), "the worktree stays");
}

/// What:
///  An ignored file the person wrote in the worktree after the add keeps that worktree,
///  named in the reason the person reads.
/// Why:
///   This is the state Git's own removal deletes without a word,
///  and the owner's rule is that no command of this program discards a person's data.
#[test]
fn a_landed_worktree_holding_an_ignored_file_the_person_wrote_stays() {
    let landed: Landed =
        a_repository_with_a_worktree_and_ignore_rules("landed-ignored-own", ".env\n");
    record(landed.common.as_path(), landed.worktree.as_path())
        .expect("the record of a worktree this program made");
    let secret: PathBuf = landed.worktree.join(".env");
    std::fs::write(secret.as_path(), b"PASSWORD=the person's own\n")
        .expect("a file the person wrote after the add");
    let sweep: LandedSweep = land_feature(&landed);
    assert!(
        sweep.removed.is_empty(),
        "nothing is removed while the worktree holds the person's ignored file: {sweep:?}"
    );
    assert_eq!(sweep.kept.len(), 1, "{sweep:?}");
    assert!(
        sweep.kept[0].why.contains(".env"),
        "the reason names the file: {}",
        sweep.kept[0].why
    );
    assert_eq!(
        std::fs::read(secret.as_path()).expect("the file is still there"),
        b"PASSWORD=the person's own\n"
    );
}

/// What:
///  A worktree a sweep looked at and kept carries no proof of a queued removal.
/// Why:
///  The proof names the tip that landed,
///  and a removal the person types later reads it:
///  written for a worktree that stays,
///  it would refuse that removal as soon as the branch moved on.
#[test]
fn a_worktree_a_sweep_kept_carries_no_proof_of_a_queued_removal() {
    let landed: Landed =
        a_repository_with_a_worktree_and_ignore_rules("landed-kept-without-proof", ".env\n");
    record(landed.common.as_path(), landed.worktree.as_path())
        .expect("the record of a worktree this program made");
    let admin: PathBuf = admin_of(landed.worktree.as_path());
    std::fs::write(
        landed.worktree.join(".env").as_path(),
        b"PASSWORD=the person's own\n",
    )
    .expect("a file the person wrote after the add");
    let sweep: LandedSweep = land_feature(&landed);
    assert_eq!(sweep.kept.len(), 1, "the sweep kept it: {sweep:?}");
    let proofs = crate::extra_working_folders_for_one_project::removing_a_linked_worktree::worktree_landed_kept_retry::remembered_kept(
        admin.as_path(),
    );
    assert!(
        proofs.is_empty(),
        "no removal was queued, so nothing in {} says one was",
        admin.display()
    );
    remove(landed.root.as_path());
}

/// What:
///  An ignored file whose bytes this repository's own worktree holds too does not keep it.
/// Why:
///   The bytes are not lost with the worktree,
///  and a sweep that kept every worktree holding an ignored file would free nothing.
#[test]
fn a_landed_worktree_whose_ignored_file_the_repository_also_holds_is_removed() {
    let landed: Landed =
        a_repository_with_a_worktree_and_ignore_rules("landed-ignored-shared", ".env\n");
    record(landed.common.as_path(), landed.worktree.as_path())
        .expect("the record of a worktree this program made");
    std::fs::write(landed.main.join(".env").as_path(), b"A=1\n")
        .expect("the repository's own ignored file");
    std::fs::write(landed.worktree.join(".env").as_path(), b"A=1\n")
        .expect("the copy the add carries into the worktree");
    let sweep: LandedSweep = land_feature(&landed);
    assert!(
        the_sweep_took_the_worktree(&sweep, landed.worktree.as_path()),
        "the shared ignored file does not keep the worktree: {sweep:?}"
    );
    assert!(sweep.kept.is_empty(), "{sweep:?}");
    if !sweep.handed_over.is_empty() {
        assert_eq!(
            let_the_service_finish(&sweep, &landed),
            vec![Verdict::Done],
            "the service's own removal succeeds"
        );
    }
    assert!(!landed.worktree.exists(), "the worktree directory is gone");
}

/// What:
///  An ignored file changed between the remembered sweep look and the service's removal keeps the worktree.
/// Why:
///  A remembered equality must never decide a removal:
///  even when the stamps a remembered answer holds did not change,
///  the removal look reads the bytes afresh and sees the person's change.
#[test]
fn an_ignored_file_changed_after_the_remembered_look_keeps_the_worktree_at_removal() {
    let landed: Landed = a_repository_with_a_worktree_and_ignore_rules(
        "landed-ignored-changed-before-removal",
        ".env\n",
    );
    record(landed.common.as_path(), landed.worktree.as_path())
        .expect("the record of a worktree this program made");
    let watched: PathBuf = landed.worktree.join(".env");
    std::fs::write(landed.main.join(".env").as_path(), b"A=1\n")
        .expect("the repository's ignored file");
    std::fs::write(watched.as_path(), b"A=1\n").expect("the worktree's copied ignored file");
    std::thread::sleep(std::time::Duration::from_millis(50));
    let stayed_identity =
        crate::extra_working_folders_for_one_project::reading_the_ignored_files_and_stage_containers_standing_in_the_tree::worktree_landed_ignored_file_memory::identity_of_path(
            watched.as_path(),
        )
        .expect("the watched file's identity");
    let _pinned =
        crate::extra_working_folders_for_one_project::reading_the_ignored_files_and_stage_containers_standing_in_the_tree::worktree_landed_ignored_file_memory::identity_reads(
            stayed_identity,
        );
    // A file an hour ahead of the index can never prove anything, so this worktree is always handed over.
    make_the_worktree_unproven(landed.worktree.as_path());
    let sweep: LandedSweep = land_feature(&landed);
    assert_eq!(
        sweep.handed_over.len(),
        1,
        "the unchanged file hands the removal to the service: {sweep:?}"
    );
    std::fs::write(watched.as_path(), b"B=1\n")
        .expect("the person's change after the remembered look");
    let verdicts: Vec<Verdict> = let_the_service_finish(&sweep, &landed);
    assert!(
        matches!(verdicts.as_slice(), [Verdict::Failed(words)] if words.contains(".env")),
        "the service's removal look keeps the worktree and names the file: {verdicts:?}"
    );
    assert!(landed.worktree.exists(), "the worktree stays");
    assert_eq!(
        std::fs::read(watched.as_path()).expect("the person's file is still there"),
        b"B=1\n"
    );
    remove(landed.root.as_path());
}

/// What:
///  An ignored file of the worktree the repository holds with other bytes keeps it.
/// Why:
///   The person edited it in the worktree,
///  and the bytes that go with the worktree are not the ones this repository keeps.
#[test]
fn a_landed_worktree_whose_ignored_file_the_person_changed_stays() {
    let landed: Landed =
        a_repository_with_a_worktree_and_ignore_rules("landed-ignored-changed", ".env\n");
    record(landed.common.as_path(), landed.worktree.as_path())
        .expect("the record of a worktree this program made");
    std::fs::write(landed.main.join(".env").as_path(), b"PORT=3000\n")
        .expect("the repository's own ignored file");
    std::fs::write(landed.worktree.join(".env").as_path(), b"PORT=3001\n")
        .expect("the person's own port in the worktree");
    let sweep: LandedSweep = land_feature(&landed);
    assert!(
        sweep.removed.is_empty(),
        "the edited file stays with its worktree: {sweep:?}"
    );
    assert_eq!(sweep.kept.len(), 1, "{sweep:?}");
    assert!(sweep.kept[0].why.contains(".env"), "{}", sweep.kept[0].why);
}

/// What:
///  An ignored directory a build wrote into the worktree alone does not keep it.
/// Why:
///   The ignored build state is what the sweep exists to give back,
///  so the removal line says directories go and the space comes back.
#[test]
fn a_landed_worktree_holding_an_ignored_build_directory_is_removed() {
    let landed: Landed =
        a_repository_with_a_worktree_and_ignore_rules("landed-ignored-build", "build/\n");
    record(landed.common.as_path(), landed.worktree.as_path())
        .expect("the record of a worktree this program made");
    std::fs::create_dir(landed.worktree.join("build").as_path())
        .expect("a build directory of the worktree's own");
    std::fs::write(
        landed.worktree.join("build").join("output.o").as_path(),
        b"build output\n",
    )
    .expect("a file of that directory");
    let sweep: LandedSweep = land_feature(&landed);
    assert!(
        the_sweep_took_the_worktree(&sweep, landed.worktree.as_path()),
        "the ignored build directory does not keep the worktree: {sweep:?}"
    );
    if !sweep.handed_over.is_empty() {
        assert_eq!(
            let_the_service_finish(&sweep, &landed),
            vec![Verdict::Done],
            "the service's own removal succeeds"
        );
    }
    assert!(!landed.worktree.exists(), "the worktree directory is gone");
}

/// What:
///  A commit no branch or reflog names,
///  put into the worktree's `FETCH_HEAD` as one line from `address`.
/// Why:
///  The line has the shape Git 2.56.1's `append_fetch_head` writes,
///  and only `FETCH_HEAD` names the commit,
///  so the sweep's answer is about that record alone.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const fetched = commitTree(treeOfHead); writeFile(admin/FETCH_HEAD, `${fetched}\t\tbranch 'main' of ${address}\n`);
/// ```
fn a_commit_only_a_fetch_head_line_names(
    landed: &Landed,
    address: &str,
) -> String {
    let tree: String = git_text(landed.worktree.as_path(), &["rev-parse", "HEAD^{tree}"]);
    let fetched: String = git_text(
        landed.worktree.as_path(),
        &[
            "commit-tree",
            tree.as_str(),
            "-p",
            "HEAD",
            "-m",
            "the fetched commit",
        ],
    );
    let admin: PathBuf = admin_of(landed.worktree.as_path());
    let line: String = format!("{fetched}\t\tbranch 'main' of {address}\n");
    std::fs::write(admin.join("FETCH_HEAD").as_path(), line.as_bytes())
        .expect("the fetched head line");
    return fetched;
}

/// What:
///  A landed worktree whose only other name is a `FETCH_HEAD` line from a network remote is removed.
/// Why:
///  Fetching that commit again costs nothing,
///  while keeping the worktree for it kept it for ever.
#[test]
fn a_network_fetched_commit_does_not_keep_a_landed_worktree() {
    let landed: Landed = a_repository_with_a_worktree("landed-fetch-head-network");
    record(landed.common.as_path(), landed.worktree.as_path())
        .expect("the record of a worktree this program made");
    a_commit_only_a_fetch_head_line_names(&landed, "https://example.invalid/owner/repo.git");
    let sweep: LandedSweep = land_feature(&landed);
    assert!(
        sweep.kept.is_empty(),
        "a network fetched commit keeps no landed worktree: {sweep:?}"
    );
    assert_eq!(
        sweep.removed.len() + sweep.handed_over.len(),
        1,
        "the landed worktree is removed or handed over: {sweep:?}"
    );
    if !sweep.handed_over.is_empty() {
        assert_eq!(
            let_the_service_finish(&sweep, &landed),
            vec![Verdict::Done],
            "the service's own removal succeeds"
        );
    }
    assert!(!landed.worktree.exists(), "the worktree is gone");
}

/// What:
///  A landed worktree whose `FETCH_HEAD` has an unknown ext::
///  line naming a commit a branch holds is removed.
/// Why:
///  The line is not proven to come from a network remote,
///  so it stays for the object-name question,
///  and the branch holds the object,
///  so no commit is stranded.
#[test]
fn an_unknown_fetch_head_line_names_a_branch_commit_and_the_landed_worktree_goes() {
    let landed: Landed = a_repository_with_a_worktree("landed-fetch-head-ext-helper");
    record(landed.common.as_path(), landed.worktree.as_path())
        .expect("the record of a worktree this program made");
    let branch_tip: String = git_text(landed.worktree.as_path(), &["rev-parse", "HEAD"]);
    let admin: PathBuf = admin_of(landed.worktree.as_path());
    let line: String = format!("{branch_tip}\t\tbranch 'main' of ext::sh -c helper\n");
    std::fs::write(admin.join("FETCH_HEAD").as_path(), line.as_bytes())
        .expect("the unknown fetched head line");
    let sweep: LandedSweep = land_feature(&landed);
    assert!(
        sweep.kept.is_empty(),
        "the unknown line names a branch commit and keeps no landed worktree: {sweep:?}"
    );
    assert_eq!(
        sweep.removed.len() + sweep.handed_over.len(),
        1,
        "the landed worktree is removed or handed over: {sweep:?}"
    );
    if !sweep.handed_over.is_empty() {
        assert_eq!(
            let_the_service_finish(&sweep, &landed),
            vec![Verdict::Done],
            "the service's own removal succeeds"
        );
    }
    assert!(!landed.worktree.exists(), "the worktree is gone");
}

/// What:
///  A landed worktree whose only other name is a `FETCH_HEAD` line from a folder on this computer stays.
/// Why:
///  That folder may be gone,
///  so the commit cannot be fetched again.
#[test]
fn a_local_fetched_commit_keeps_a_landed_worktree() {
    let landed: Landed = a_repository_with_a_worktree("landed-fetch-head-local");
    record(landed.common.as_path(), landed.worktree.as_path())
        .expect("the record of a worktree this program made");
    a_commit_only_a_fetch_head_line_names(&landed, "/a/folder/on/this/computer/remote.git");
    let sweep: LandedSweep = land_feature(&landed);
    assert_eq!(
        sweep.kept.len(),
        1,
        "a local fetched commit keeps the landed worktree: {sweep:?}"
    );
    assert!(
        sweep.kept[0].why.contains("FETCH_HEAD"),
        "the reason names the record that holds it: {}",
        sweep.kept[0].why
    );
    assert!(landed.worktree.exists(), "the worktree stays");
}

/// What:
///  The commit a reference lock holds in a landed worktree reaches a reference of this repository
///  before the sweep removes that worktree,
///  and real Git's maintenance then leaves it alone.
/// Why:
///   The hold's record and its per-worktree reference live in the worktree's own Git directory,
///  which the removal deletes,
///  so a sweep that skipped this lost a commit the wrapper said it kept
///  (a cross-vendor review of the landed sweep).
#[test]
fn a_landed_worktree_holding_a_commit_keeps_it_on_a_side_reference() {
    let landed: Landed = a_repository_with_a_worktree("landed-held-commit");
    record(landed.common.as_path(), landed.worktree.as_path())
        .expect("the record of a worktree this program made");
    let held: String = hold_a_commit_in_the_worktree(&landed, 7);
    let sweep: LandedSweep = land_feature(&landed);
    assert!(
        the_sweep_took_the_worktree(&sweep, landed.worktree.as_path()),
        "the landed worktree goes once its commit is kept: {sweep:?}"
    );
    assert_eq!(
        sweep.kept_commits.len(),
        1,
        "the person is told about the one held commit: {sweep:?}"
    );
    let kept: String = String::from("refs/cli-git/kept/7");
    assert!(
        sweep.kept_commits[0].contains(kept.as_str()),
        "the line names where the commit is kept: {}",
        sweep.kept_commits[0]
    );
    assert_eq!(
        git_text(landed.main.as_path(), &["rev-parse", kept.as_str()]),
        held,
        "the kept reference names the held commit"
    );
    git(landed.main.as_path(), &["gc", "--prune=now"]);
    assert_eq!(
        git_text(landed.main.as_path(), &["cat-file", "-t", held.as_str()]),
        "commit",
        "the commit is not lost with the worktree"
    );
}

/// What:
///  A landed worktree whose held record this build cannot read keeps the commit that record named,
///  from the worktree's own reference,
///  and only then is removed.
/// Why:
///  `keep_held_commits` read every record it could parse and dropped the ones it could not,
///  so a batch whose record another release wrote,
///  or a record cut short,
///  was kept on no reference at all.
///  The sweep then removed the worktree,
///  and its own Git directory and its per-worktree reference,
///  the commit's last two holders,
///  went with it until `git gc --prune=now` took the commit
///  (a review of the landed sweep,
///  round 210).
#[test]
fn a_landed_worktree_whose_held_record_cannot_be_read_keeps_its_commit() {
    let landed: Landed = a_repository_with_a_worktree("landed-held-commit-unreadable");
    record(landed.common.as_path(), landed.worktree.as_path())
        .expect("the record of a worktree this program made");
    let held: String = hold_a_commit_in_the_worktree(&landed, 8);
    let admin: PathBuf = admin_of(landed.worktree.as_path());
    let record_path: PathBuf = crate::what_the_wrapper_and_the_commit_helper_say_to_each_other::the_note_of_the_held_commit_and_the_scratch_an_open_batch_keeps::held_commit_record::path_of(admin.as_path(), 8);
    // The record another release wrote: this build cannot parse it, and its file name is the only field it can read.
    std::fs::write(record_path.as_path(), b"a record another release wrote\n")
        .expect("a record this build cannot read");
    let sweep: LandedSweep = land_feature(&landed);
    assert!(
        the_sweep_took_the_worktree(&sweep, landed.worktree.as_path()),
        "the landed worktree goes once its commit is kept: {sweep:?}"
    );
    if !sweep.handed_over.is_empty() {
        assert_eq!(
            let_the_service_finish(&sweep, &landed),
            vec![Verdict::Done],
            "the service's own removal succeeds"
        );
    }
    assert!(
        sweep
            .kept_commits
            .iter()
            .any(|line| return line.contains(record_path.display().to_string().as_str())),
        "the person reads which record could not be read: {sweep:?}"
    );
    let kept: String = String::from("refs/cli-git/kept/8");
    assert_eq!(
        git_text(landed.main.as_path(), &["rev-parse", kept.as_str()]),
        held,
        "the commit behind the unreadable record is kept"
    );
    // Real Git's maintenance is what takes a commit no reference names, so the proof runs it.
    git(
        landed.main.as_path(),
        &["reflog", "expire", "--expire=now", "--all"],
    );
    git(landed.main.as_path(), &["gc", "--prune=now"]);
    assert_eq!(
        git_text(landed.main.as_path(), &["cat-file", "-t", held.as_str()]),
        "commit",
        "the commit is still there after the removal"
    );
}

/// What:
///  A landed worktree whose batch kept reference already names another commit keeps its held commit on the reference
///  beside it,
/// so that commit survives the removal and Git's own maintenance.
/// Why:
///  A kept reference another batch's commit is kept under is left where it is,
///  and the sweep read the collision as a line the person reads rather than as a commit nothing holds:
///  the worktree went,
/// its per-worktree reference went with it,
///  and `git gc --prune=now` then took a commit this program said it kept
///  (a cross-vendor review of the landed sweep,
///  finding 1).
#[test]
fn a_landed_worktree_whose_kept_reference_names_another_commit_keeps_its_commit_beside_it() {
    let landed: Landed = a_repository_with_a_worktree("landed-held-commit-name-taken");
    record(landed.common.as_path(), landed.worktree.as_path())
        .expect("the record of a worktree this program made");
    let held: String = hold_a_commit_in_the_worktree(&landed, 7);
    let elsewhere: String = head_of(landed.main.as_path());
    assert_ne!(elsewhere, held, "the control keeps two different commits");
    let taken: String = String::from("refs/cli-git/kept/7");
    let beside: String = String::from("refs/cli-git/kept/7-rescue");
    git(
        landed.main.as_path(),
        &["update-ref", taken.as_str(), elsewhere.as_str()],
    );
    let named_before: String = git_text(
        landed.main.as_path(),
        &[
            "for-each-ref",
            "--contains",
            held.as_str(),
            "--format=%(refname)",
        ],
    );
    let sweep: LandedSweep = land_feature(&landed);
    git(landed.main.as_path(), &["gc", "--prune=now"]);
    let survived: bool = commit_is_there(landed.main.as_path(), held.as_str());
    assert!(
        survived,
        "the commit {held} was held by the worktree alone ({named_before:?}), the sweep handed {} worktree(s) over, and a collection then deleted it: {sweep:?}",
        sweep.handed_over.len()
    );
    let holders: String = git_text(
        landed.main.as_path(),
        &[
            "for-each-ref",
            "--contains",
            held.as_str(),
            "--format=%(refname)",
        ],
    );
    assert_eq!(
        holders.trim(),
        beside,
        "the held commit is kept on the reference beside the taken one: {sweep:?}"
    );
    assert_eq!(
        git_text(landed.main.as_path(), &["rev-parse", taken.as_str()]),
        elsewhere,
        "the commit the taken name already held stays named"
    );
    assert!(
        the_sweep_took_the_worktree(&sweep, landed.worktree.as_path()),
        "the landed worktree goes once its commit is kept: {sweep:?}"
    );
}

/// What:
///  A landed sweep that could keep a held commit on no reference names the command that finishes the removal,
///  and that command keeps the commit before Git removes the worktree.
/// Why:
///  The refusal told the person to run the same command again,
///  and a merge whose branch already landed is up to date:
/// the retry looked at no worktree,
///  wrote no kept reference and said nothing at all,
///  so the one remedy the notice named did nothing
///  (a cross-vendor review of the landed sweep,
///  finding 2).
#[test]
fn a_refused_landed_sweep_names_a_command_that_finishes_the_removal() {
    let landed: Landed = a_repository_with_a_worktree("landed-held-commit-refusal-remedy");
    record(landed.common.as_path(), landed.worktree.as_path())
        .expect("the record of a worktree this program made");
    let held: String = hold_a_commit_in_the_worktree(&landed, 7);
    let taken: String = String::from("refs/cli-git/kept/7");
    let beside: String = String::from("refs/cli-git/kept/7-rescue");
    for name in [taken.as_str(), beside.as_str()] {
        plant_lock(landed.common.as_path(), name);
    }
    let sweep: LandedSweep = land_feature(&landed);
    assert!(
        sweep.failed.is_some(),
        "neither kept reference can be written, so the sweep refuses: {sweep:?}"
    );
    assert!(
        landed.worktree.exists(),
        "the refusal leaves the worktree and its commit where they are"
    );
    let notice: String =
        crate::extra_working_folders_for_one_project::making_a_worktree_quickly::worktree_landed_sweep_notice::landed_sweep_lines(&sweep).join("\n");
    println!("{notice}");
    let quoted: String = monochromatic_quoting_a_word_for_every_shell::shell_quotes::operand_after_the_end_of_options(
        landed.worktree.as_os_str().as_encoded_bytes(),
    );
    let finishes: String = format!("git worktree remove {quoted}");
    assert!(
        notice.contains(finishes.as_str()),
        "the notice names the command that finishes the removal, `{finishes}`: {notice}"
    );
    assert!(
        notice.contains("up to date"),
        "the notice says a merge run again removes nothing: {notice}"
    );
    // The remedy the notice names, run as the removal route runs it: the locks go, the records are snapshotted, the commit is
    //  kept, and real Git removes the worktree.
    for name in [taken.as_str(), beside.as_str()] {
        std::fs::remove_file(landed.common.join(format!("{name}.lock")))
            .expect("the lock nothing holds is removed");
    }
    let context: crate::waits_logs_names_and_checksums_used_everywhere::the_hooks_off_arguments_and_the_request_and_reply_of_one_git_run::transaction_git_request_and_reply_types::GitContext =
        git_context();
    crate::extra_working_folders_for_one_project::removing_a_linked_worktree::worktree_removal_rescue::snapshot_linked_worktrees(landed.common.as_path());
    let kept: crate::extra_working_folders_for_one_project::removing_a_linked_worktree::worktree_removal_held_commits::KeptCommits =
        crate::extra_working_folders_for_one_project::removing_a_linked_worktree::worktree_removal_held_commits::keep_held_commits(
            landed.common.as_path(),
            &context,
        );
    assert!(
        kept.refused.is_empty(),
        "the reference can be written again: {:?}",
        kept.refused
    );
    let linked: String = landed.worktree.display().to_string();
    git(
        landed.main.as_path(),
        &["worktree", "remove", linked.as_str()],
    );
    assert!(
        !landed.worktree.exists(),
        "the command the notice names removes the worktree"
    );
    git(landed.main.as_path(), &["gc", "--prune=now"]);
    assert!(
        commit_is_there(landed.main.as_path(), held.as_str()),
        "the commit is kept before the worktree goes"
    );
    assert_eq!(
        git_text(landed.main.as_path(), &["rev-parse", taken.as_str()]),
        held,
        "the kept reference names the held commit"
    );
}

/// What:
///  A worktree a command adds for the branch a merge just landed,
///  after that merge ended,
///  is not the sweep's to remove.
/// Why:
///   The sweep reads the registrations after the merge commit exists,
///  so a registration that was not there when the merge landed was in its candidate set
///  and the worktree it names went with a merge that could not have landed it
///  (a cross-vendor review of the landed sweep).
#[test]
fn a_worktree_added_after_the_merge_is_not_removed_by_its_sweep() {
    let landed: Landed = a_repository_with_a_worktree("landed-late-add");
    // The branch must be free for the late add, so the worktree the fixture made goes before the merge.
    git(
        landed.main.as_path(),
        &[
            "worktree",
            "remove",
            landed.worktree.to_str().expect("a UTF-8 fixture path"),
        ],
    );
    let before: String = head_of(landed.main.as_path());
    let registered_before: RegisteredBefore = registrations_now(&landed);
    git(
        landed.main.as_path(),
        &[
            "merge",
            "--quiet",
            "--no-ff",
            "--message=land the feature",
            "feature",
        ],
    );
    let now: String = head_of(landed.main.as_path());
    let late: PathBuf = landed.root.join("late");
    git(
        landed.main.as_path(),
        &[
            "worktree",
            "add",
            "--quiet",
            late.to_str().expect("a UTF-8 fixture path"),
            "feature",
        ],
    );
    record(landed.common.as_path(), late.as_path())
        .expect("the record of a worktree this program made");
    let context: crate::waits_logs_names_and_checksums_used_everywhere::the_hooks_off_arguments_and_the_request_and_reply_of_one_git_run::transaction_git_request_and_reply_types::GitContext =
        git_context();
    let table: PathBuf = an_empty_process_table(landed.root.as_path());
    let place: LandedPlace<'_> = place_of(
        &landed,
        &context,
        &registered_before,
        table.as_path(),
        landed.common.as_path(),
    );
    let sweep: LandedSweep = sweep_landed_worktrees(&place, before.as_str(), now.as_str(), "main");
    assert!(
        sweep.removed.is_empty(),
        "a worktree added after the merge landed is not removed: {sweep:?}"
    );
    assert!(
        sweep.kept.is_empty() && sweep.unproven.is_empty(),
        "it was no candidate at all: {sweep:?}"
    );
    assert!(
        late.exists(),
        "the worktree the late add made is still there"
    );
}

#[test]
fn a_landed_worktree_this_program_cannot_prove_it_made_is_left() {
    let landed: Landed = a_repository_with_a_worktree("landed-unproven");
    let sweep: LandedSweep = land_feature(&landed);
    assert!(
        sweep.removed.is_empty(),
        "nothing is removed without the record: {sweep:?}"
    );
    assert_eq!(sweep.unproven.len(), 1, "{sweep:?}");
    assert_eq!(sweep.unproven[0].branch, "refs/heads/feature");
    assert!(landed.worktree.exists(), "the worktree stays");
}

#[test]
fn a_branch_that_merely_sat_on_an_older_commit_is_no_candidate() {
    let landed: Landed = a_repository_with_a_worktree("landed-older");
    record(landed.common.as_path(), landed.worktree.as_path())
        .expect("the record of a worktree this program made");
    let older: PathBuf = landed.root.join("older");
    let first: String = git_text(landed.main.as_path(), &["rev-parse", "HEAD"]);
    git(
        landed.main.as_path(),
        &[
            "worktree",
            "add",
            "--quiet",
            "-b",
            "older",
            older.to_str().expect("a UTF-8 fixture path"),
            first.as_str(),
        ],
    );
    record(landed.common.as_path(), older.as_path())
        .expect("the record of a worktree this program made");
    let sweep: LandedSweep = land_feature(&landed);
    assert!(
        the_sweep_took_the_worktree(&sweep, landed.worktree.as_path()),
        "only the branch the merge landed goes: {sweep:?}"
    );
    if !sweep.handed_over.is_empty() {
        assert_eq!(
            let_the_service_finish(&sweep, &landed),
            vec![Verdict::Done],
            "the service's own removal succeeds"
        );
    }
    assert!(
        older.exists(),
        "a branch that sat on an older commit is no work this merge brought in"
    );
}

/// The words of every notice a person sees after a removal snapshot was settled.
fn orphaned_notice_texts(landed: &Landed) -> Vec<String> {
    return shown_notices(orphaned_push_failures(
        landed.common.as_path(),
        &plain,
        &crate::pushing_after_a_commit_and_pushing_by_hand::pushing_what_the_commit_service_saved::held_push_commit_on_the_remote::NothingAsked,
    ));
}

/// What:
///  A worktree a command adds inside a landed one after the sweep read the registrations keeps the worktree that
///  holds it,
/// and the edited and untracked files in it stay.
/// Why:
///  The registrations are read once,
///  before the candidates are examined,
///  and a command that adds a worktree inside a candidate while the sweep runs is not in that list.
///  The check that would have kept the candidate rests on that list alone,
///  and the ignored directory the nested checkout sits in is never read,
/// so the removal took the nested worktree's modified tracked file and its untracked file with it
///  (a cross-vendor review of the landed sweep,
///  round 208).
#[test]
fn a_nested_worktree_added_after_the_registrations_were_read_keeps_the_worktree_that_holds_it() {
    let landed: Landed = a_repository_with_a_worktree_and_ignore_rules(
        "landed-nested-late-registration",
        ".claude/\n",
    );
    record(landed.common.as_path(), landed.worktree.as_path())
        .expect("the record of a worktree this program made");
    let registered_before: RegisteredBefore = registrations_now(&landed);
    // The list the sweep read before it began to examine candidates,
    // which names the worktree this merge landed and not the one a command adds below.
    let registered: Vec<RegisteredWorktree> =
        registered_worktrees(landed.common.as_path()).expect("the registrations the sweep read");
    let outer: RegisteredWorktree = registered
        .iter()
        .find(|one| return one.worktree == landed.worktree)
        .expect("the registration of the worktree this program made")
        .clone();
    // A command that adds a worktree inside this one finishes after that read and exits.
    let inside: PathBuf = landed.worktree.join(".claude/worktrees/b");
    git(
        landed.worktree.as_path(),
        &[
            "worktree",
            "add",
            "--quiet",
            "-b",
            "sub",
            inside.to_str().expect("a UTF-8 fixture path"),
        ],
    );
    let changed: PathBuf = inside.join("README.md");
    std::fs::write(
        changed.as_path(),
        b"# the fixture, edited in the nested worktree\n",
    )
    .expect("a tracked file the person changed there");
    let notes: PathBuf = inside.join("notes.txt");
    std::fs::write(notes.as_path(), b"work the person has not committed\n")
        .expect("an untracked file the person wrote there");
    let context: crate::waits_logs_names_and_checksums_used_everywhere::the_hooks_off_arguments_and_the_request_and_reply_of_one_git_run::transaction_git_request_and_reply_types::GitContext =
        git_context();
    let table: PathBuf = an_empty_process_table(landed.root.as_path());
    let place: LandedPlace<'_> = place_of(
        &landed,
        &context,
        &registered_before,
        table.as_path(),
        landed.common.as_path(),
    );
    // The programs a proof went past are words for a person, and this control reads the answer alone.
    let examined: Examined = examine_and_remove(
        &place,
        &no_service_answers,
        &outer,
        registered.as_slice(),
        &LinuxOperations,
        None,
    );
    assert_eq!(
        std::fs::read(changed.as_path()).expect("the changed file is still there"),
        b"# the fixture, edited in the nested worktree\n",
        "the tracked file the person changed in the nested worktree is still there"
    );
    assert_eq!(
        std::fs::read(notes.as_path()).expect("the untracked file is still there"),
        b"work the person has not committed\n",
        "the untracked file the person wrote in the nested worktree is still there"
    );
    assert!(
        matches!(examined, Examined::Kept(_)),
        "a worktree that holds another worktree stays, whatever list was read before it arrived"
    );
}

/// What:
///  A stand-in for the kernel and Git whose proof of cleanliness is the moment a command adds a worktree inside the
///  worktree a removal is about to take.
/// Why:
///  The window between the sweep's own last look and the destroy is that proof,
///  which starts Git and walks the tree,
///  so an add placed there is the state a person's concurrent command leaves.
///  A stand-in reaches it without a fault injection in the shipped code,
///  and the destroy deletes the directory as the kernel call does,
///  so a removal that does not look again loses the nested worktree exactly as a person's would.
struct AddingInsideTheProof {
    /// The worktree whose directory holds the nested one.
    worktree: PathBuf,
    /// Where the nested worktree is added.
    inside: PathBuf,
    /// Whether the proof this removal asks for ran at all,
    /// which is what tells a removal that looked again from one that never got that far.
    proof_ran: std::cell::Cell<bool>,
    /// The reason the real proof refused,
    /// when it did,
    /// which is what tells a removal that fell back to Git from one that destroyed the tree itself.
    proof_refusal: std::cell::RefCell<Option<String>>,
}

impl RemoveOperations for AddingInsideTheProof {
    fn is_subvolume_root(
        &self,
        _path: &Path,
    ) -> bool {
        return true;
    }

    fn removal_allowed(
        &self,
        _path: &Path,
    ) -> bool {
        return true;
    }

    fn check_clean(
        &self,
        request: &RemoveRequest<'_>,
        admin: &Path,
        _common_dir: &Path,
    ) -> Result<(), String> {
        self.proof_ran.set(true);
        // The proof is made against the repository the worktree's own pointers name, as the real one is.
        let own_common_dir: &Path = admin
            .parent()
            .and_then(Path::parent)
            .ok_or_else(|| return String::from("no common directory"))?;
        if let Err(refusal) = check_clean(
            request.context,
            request.plan.target.as_path(),
            admin,
            own_common_dir,
        ) {
            self.proof_refusal
                .borrow_mut()
                .replace(refusal.reason.clone());
            return Err(refusal.reason);
        }
        git(
            self.worktree.as_path(),
            &[
                "worktree",
                "add",
                "--quiet",
                "-b",
                "sub",
                self.inside.to_str().expect("a UTF-8 fixture path"),
            ],
        );
        std::fs::write(
            self.inside.join("README.md"),
            b"# the fixture, edited in the nested worktree\n",
        )
        .expect("a tracked file the person changed there");
        std::fs::write(
            self.inside.join("notes.txt"),
            b"work the person has not committed\n",
        )
        .expect("an untracked file the person wrote there");
        return Ok(());
    }

    fn destroy(
        &self,
        held: &HeldDirectories,
    ) -> Result<(), String> {
        // Below the held parent, as the kernel call is, so taking the tree is what the removal really does.
        return std::fs::remove_dir_all(handle_path(&held.parent).join(held.name.as_os_str()))
            .map_err(|error| return error.to_string());
    }
}

/// What:
///  A worktree a command adds inside the candidate while the removal proves it clean keeps the worktree that holds it,
///  and the files written in the nested one stay.
/// Why:
///  The sweep read the registrations again before it removed,
///  and the removal then proves the worktree clean by starting Git and walking the tree,
///  which takes long enough for a `git worktree add` to finish inside it.
///  The add was in no list the sweep had read,
///  the destroy took the nested worktree's changed and untracked files with the parent,
///  and its registration was left naming a path that is gone
///  (a cross-vendor review of the landed sweep,
///  round 208).
#[test]
fn a_nested_worktree_added_while_the_removal_proves_the_worktree_clean_keeps_the_worktree_that_holds_it()
 {
    let landed: Landed = a_repository_with_a_worktree_and_ignore_rules(
        "landed-nested-during-the-proof",
        ".claude/\n",
    );
    record(landed.common.as_path(), landed.worktree.as_path())
        .expect("the record of a worktree this program made");
    let registered_before: RegisteredBefore = registrations_now(&landed);
    let registered: Vec<RegisteredWorktree> =
        registered_worktrees(landed.common.as_path()).expect("the registrations the sweep read");
    let outer: RegisteredWorktree = registered
        .iter()
        .find(|one| return one.worktree == landed.worktree)
        .expect("the registration of the worktree this program made")
        .clone();
    let inside: PathBuf = landed.worktree.join(".claude/worktrees/b");
    // An entry as new as the index proves nothing by its stat fields, and the proof a destroy makes would refuse this
    // worktree before a command could add anything inside it: the files are aged and the index records those older times
    // (`test_support::age`).
    for tracked in ["README.md", ".gitignore"] {
        age(landed.worktree.join(tracked).as_path());
    }
    git(
        landed.worktree.as_path(),
        &["update-index", "--really-refresh"],
    );
    let stand: AddingInsideTheProof = AddingInsideTheProof {
        worktree: landed.worktree.clone(),
        inside: inside.clone(),
        proof_ran: std::cell::Cell::new(false),
        proof_refusal: std::cell::RefCell::new(None),
    };
    let context: crate::waits_logs_names_and_checksums_used_everywhere::the_hooks_off_arguments_and_the_request_and_reply_of_one_git_run::transaction_git_request_and_reply_types::GitContext =
        git_context();
    let table: PathBuf = an_empty_process_table(landed.root.as_path());
    let place: LandedPlace<'_> = place_of(
        &landed,
        &context,
        &registered_before,
        table.as_path(),
        landed.common.as_path(),
    );
    // The programs a proof went past are words for a person, and this control reads the answer alone.
    let examined: Examined = examine_and_remove(
        &place,
        &no_service_answers,
        &outer,
        registered.as_slice(),
        &stand,
        None,
    );
    let came_to: String = match &examined {
        Examined::Removed => String::from("removed"),
        Examined::Refused(why) => format!("refused: {why}"),
        Examined::Unfinished(why) => format!("unfinished: {why}"),
        Examined::Handed(record) => format!("handed: {}", record.oid),
        Examined::Kept(why) => format!("kept: {why}"),
        Examined::RemovedAround(left) => format!("removed-around {}", left.len()),
        Examined::EmptiedAround => String::from("emptied-around"),
        Examined::Unproven => String::from("unproven"),
        Examined::Held => String::from("held"),
    };
    assert!(
        matches!(examined, Examined::Kept(_) | Examined::Refused(_)),
        "a worktree that holds another worktree stays, whatever list was read before it arrived (it came to {came_to}, the proof ran: {}, and its refusal: {:?})",
        stand.proof_ran.get(),
        stand.proof_refusal.borrow()
    );
    assert!(
        landed.worktree.exists(),
        "the worktree the person has is where it was"
    );
    assert_eq!(
        std::fs::read(inside.join("README.md")).expect("the changed file is still there"),
        b"# the fixture, edited in the nested worktree\n",
        "the tracked file the person changed in the nested worktree is still there"
    );
    assert_eq!(
        std::fs::read(inside.join("notes.txt")).expect("the untracked file is still there"),
        b"work the person has not committed\n",
        "the untracked file the person wrote in the nested worktree is still there"
    );
}

/// What:
///  An unshown push failure recorded after the sweep took its removal snapshot still reaches the person from the next
///  command.
/// Why:
///  The snapshot is taken once,
///  before any candidate is examined,
///  and the push service records a refused push in the candidate's own Git directory at any moment.
///  A record written after that one copy and before the removal was in no snapshot,
///  and the removal deleted its only copy with the Git directory
///  (a cross-vendor review of the landed sweep,
///  round 208).
#[test]
fn a_push_failure_recorded_after_the_removal_snapshot_reaches_the_person() {
    let landed: Landed = a_repository_with_a_worktree("landed-push-notice-after-snapshot");
    record(landed.common.as_path(), landed.worktree.as_path())
        .expect("the record of a worktree this program made");
    let registered_before: RegisteredBefore = registrations_now(&landed);
    let registered: Vec<RegisteredWorktree> =
        registered_worktrees(landed.common.as_path()).expect("the registrations the sweep read");
    let outer: RegisteredWorktree = registered
        .iter()
        .find(|one| return one.worktree == landed.worktree)
        .expect("the registration of the worktree this program made")
        .clone();
    // The one snapshot the sweep takes before it examines a candidate, when there was nothing to copy yet.
    assert!(
        snapshot_linked_worktrees(landed.common.as_path()).is_empty(),
        "a worktree with no records needs no snapshot"
    );
    let admin: PathBuf = admin_of(landed.worktree.as_path());
    let commit: String = head_of(landed.worktree.as_path());
    record_push_failure(
        admin.as_path(),
        "refs/heads/feature",
        commit.as_str(),
        PushOutcome::Refused,
        "refused after the removal snapshot",
    )
    .expect("a failed push nobody has seen yet, recorded after the snapshot");
    let context: crate::waits_logs_names_and_checksums_used_everywhere::the_hooks_off_arguments_and_the_request_and_reply_of_one_git_run::transaction_git_request_and_reply_types::GitContext =
        git_context();
    let table: PathBuf = an_empty_process_table(landed.root.as_path());
    let place: LandedPlace<'_> = place_of(
        &landed,
        &context,
        &registered_before,
        table.as_path(),
        landed.common.as_path(),
    );
    // A file an hour ahead of the index can never prove anything, so this worktree is always handed over.
    make_the_worktree_unproven(landed.worktree.as_path());
    // The programs a proof went past are words for a person, and this control reads the answer alone.
    let examined: Examined = examine_and_remove(
        &place,
        &no_service_answers,
        &outer,
        registered.as_slice(),
        &LinuxOperations,
        None,
    );
    // The removal is Git's own read of every tracked file of the worktree, so the sweep records it and returns, and the
    //  service's call is where the worktree goes. The snapshot of the records it holds is taken before that record is
    //  written, which is what carries the failure recorded here.
    let Examined::Handed(record) = examined else {
        panic!("the account is clean, so its removal waits for the service: not a handed record")
    };
    assert_eq!(
        crate::extra_working_folders_for_one_project::removing_a_linked_worktree::worktree_remove_hand_over_service_removal::delete_subvolume_of_with(
            Some(&git_context()),
            &record,
            table.as_path()
        ),
        Verdict::Done,
        "Git removes the worktree the record names"
    );
    assert!(
        !admin.exists(),
        "the removal took the record's original with the Git directory"
    );
    // What the next command does with the removal this one made.
    settle_removals(landed.common.as_path());
    let texts: Vec<String> = orphaned_notice_texts(&landed);
    assert!(
        texts.iter().any(|text| {
            return text.contains("refused after the removal snapshot");
        }),
        "the push failure written after the snapshot is shown to the person: {texts:?}"
    );
}

/// What:
///  A landed worktree whose unshown push failures cannot be copied into a removal snapshot stays,
///  and the record is still in its own Git directory.
/// Why:
///  The snapshot is the only thing that keeps a record whose Git directory the removal deletes.
///  A copy that could not be made was reported and the removal went on anyway,
/// so neither the original nor a snapshot was left for the person to read
///  (a cross-vendor review of the landed sweep,
///  round 208).
#[test]
fn a_landed_worktree_whose_unshown_push_failure_cannot_be_saved_stays() {
    let landed: Landed = a_repository_with_a_worktree("landed-push-notice-unsavable");
    record(landed.common.as_path(), landed.worktree.as_path())
        .expect("the record of a worktree this program made");
    let admin: PathBuf = admin_of(landed.worktree.as_path());
    let commit: String = head_of(landed.worktree.as_path());
    record_push_failure(
        admin.as_path(),
        "refs/heads/feature",
        commit.as_str(),
        PushOutcome::Refused,
        "refused by a policy somebody wrote",
    )
    .expect("a failed push nobody has seen yet");
    // A file stands where the snapshots go, so no snapshot of any worktree can be made.
    let blocked: PathBuf = landed.common.join(SNAPSHOT_DIRECTORY);
    std::fs::create_dir_all(
        blocked
            .parent()
            .expect("the parent of the snapshot directory"),
    )
    .expect("the snapshot directory's parent");
    std::fs::write(
        blocked.as_path(),
        b"a file where the snapshots of removals go",
    )
    .expect("the file that blocks every snapshot");
    let table: PathBuf = a_table_with_one_process(&landed, 4343, None);
    let sweep: LandedSweep = land_feature_with_table(&landed, table.as_path());
    assert!(
        sweep.removed.is_empty(),
        "a worktree whose records could not be saved stays: {sweep:?}"
    );
    assert_eq!(
        sweep.kept.len(),
        1,
        "the worktree that stays is named: {sweep:?}"
    );
    assert!(
        !sweep.rescue_problems.is_empty(),
        "the failed copy is reported: {sweep:?}"
    );
    assert!(
        sweep.kept[0]
            .why
            .contains(admin.display().to_string().as_str()),
        "the reason names the Git directory the records stay in: {}",
        sweep.kept[0].why
    );
    assert!(
        landed.worktree.exists(),
        "the worktree stays, so its records stay where the reason names them"
    );
    let records: Vec<PathBuf> = files_of(notice_directory(admin.as_path()).as_path());
    assert_eq!(
        records.len(),
        1,
        "the one record is still the only copy: {records:?}"
    );
    let kept: String =
        std::fs::read_to_string(records[0].as_path()).expect("the record is still readable");
    assert!(
        kept.contains("refused by a policy somebody wrote"),
        "the record still holds Git's words: {kept}"
    );
}

/// What:
///  A worktree whose branch a person reset onto another branch's commit is not removed by a merge that later takes
///  that commit in.
/// Why:
///  The oldest entry of a branch's own reflog names the commit it was made at,
///  and the sweep read a tip that differs from it as the branch's own work.
///  A branch moved onto a commit another branch already holds moved without making anything,
///  so a merge that brings that other branch in landed none of its work,
/// and the worktree went with a merge it had nothing to do with
///  (a cross-vendor review of the landed sweep,
///  round 208).
#[test]
fn a_worktree_whose_branch_was_reset_onto_another_branchs_commit_is_not_removed() {
    let root: PathBuf = fixture("landed-reset-onto-another-branch");
    let main: PathBuf = repository(root.as_path(), "main");
    let common: PathBuf = main.join(".git");
    let merged_in: PathBuf = root.join("feature");
    let task: PathBuf = root.join("z");
    git(
        main.as_path(),
        &[
            "worktree",
            "add",
            "--quiet",
            "-b",
            "feature",
            merged_in.to_str().expect("a UTF-8 fixture path"),
        ],
    );
    git(
        main.as_path(),
        &[
            "worktree",
            "add",
            "--quiet",
            "-b",
            "task-z",
            task.to_str().expect("a UTF-8 fixture path"),
        ],
    );
    record(common.as_path(), task.as_path()).expect("the record of a worktree this program made");
    // The main checkout commits, which is work of main's and of no other branch.
    let moved: PathBuf = main.join("more.txt");
    std::fs::write(moved.as_path(), b"main's own commit\n").expect("a file main commits");
    age(moved.as_path());
    git(main.as_path(), &["add", "--", "more.txt"]);
    git(
        main.as_path(),
        &["commit", "--quiet", "--message=main moves"],
    );
    // The person moves the task's branch onto main's commit without making anything of its own.
    git(task.as_path(), &["reset", "--hard", "--quiet", "main"]);
    let before: String = head_of(merged_in.as_path());
    let registered_before: RegisteredBefore =
        registered_before(common.as_path()).expect("the registrations of the fixture");
    git(
        merged_in.as_path(),
        &[
            "merge",
            "--quiet",
            "--no-ff",
            "--message=bring main in",
            "main",
        ],
    );
    let now: String = head_of(merged_in.as_path());
    let context: crate::waits_logs_names_and_checksums_used_everywhere::the_hooks_off_arguments_and_the_request_and_reply_of_one_git_run::transaction_git_request_and_reply_types::GitContext =
        git_context();
    let table: PathBuf = root.join("proc");
    std::fs::create_dir_all(table.as_path()).expect("an empty process table");
    let place: LandedPlace<'_> = LandedPlace {
        context: &context,
        cwd: merged_in.as_path(),
        common_dir: common.as_path(),
        current_root: Some(merged_in.as_path()),
        proc_root: table.as_path(),
        registered_before: &registered_before,
        git_dir: common.as_path(),
        told: &no_service_answers,
    };
    let sweep: LandedSweep =
        sweep_landed_worktrees(&place, before.as_str(), now.as_str(), "feature");
    assert!(
        sweep.removed.is_empty(),
        "a branch the person reset onto another branch's commit landed no work of its own: {sweep:?}"
    );
    assert!(
        sweep.kept.is_empty() && sweep.unproven.is_empty(),
        "it was no candidate at all: {sweep:?}"
    );
    assert!(task.exists(), "the worktree the person has is where it was");
}

/// What:
///  A worktree whose branch a person reset onto another branch's commit stays when that other branch moves on after
///  the reset.
/// Why:
///  The sweep asked whether another landed branch sat on the same tip as the candidate,
///  and the branch the person reset onto no longer sits there once it commits again.
///  The tip then differed from the commit the candidate's own reflog names it was made at,
///  no witness was left,
///  and the merge that brought that branch in took a worktree holding no commit of its own
///  (a cross-vendor review of the landed sweep,
///  round 208).
#[test]
fn a_worktree_whose_branch_was_reset_onto_a_commit_that_moved_on_is_not_removed() {
    let fixture: TaskBesideAMerge =
        a_task_worktree_beside_the_one_a_merge_runs_in("landed-reset-onto-a-commit-that-moved-on");
    // The main checkout commits, which is work of main's and of no other branch.
    commit_in(fixture.main.as_path(), "more.txt", "main's own commit\n");
    // The person moves the task's branch onto main's commit without making anything of its own.
    git(
        fixture.task.as_path(),
        &["reset", "--hard", "--quiet", "main"],
    );
    // main commits again, so it no longer sits on the commit the task's branch was moved onto.
    commit_in(fixture.main.as_path(), "again.txt", "main moves again\n");
    let before: String = head_of(fixture.merged_in.as_path());
    let registered_before: RegisteredBefore =
        registered_before(fixture.common.as_path()).expect("the registrations of the fixture");
    git(
        fixture.merged_in.as_path(),
        &[
            "merge",
            "--quiet",
            "--no-ff",
            "--message=bring main in",
            "main",
        ],
    );
    let sweep: LandedSweep = sweep_of(
        &fixture,
        MergeRun {
            worktree: fixture.merged_in.as_path(),
            branch: "feature",
            before: before.as_str(),
            registered_before: &registered_before,
        },
    );
    assert!(
        sweep.removed.is_empty(),
        "a branch the person reset onto another branch's commit landed no work of its own, whether that branch moved on or not: {sweep:?}"
    );
    assert!(
        sweep.kept.is_empty() && sweep.unproven.is_empty(),
        "it was no candidate at all: {sweep:?}"
    );
    assert!(
        fixture.task.exists(),
        "the worktree the person has is where it was"
    );
}

/// What:
///  A worktree whose branch a person reset onto the tip a merge lands stays when that merge is a fast-forward.
/// Why:
///  A fast-forward leaves the branch the merge ran in on the tip the landed branch has,
///  and the sweep exempted every landed branch sitting on the head it landed,
///  which is every branch in a fast-forward:
///  nothing was left to prove the candidate merely moved onto another branch's commit,
///  and the merge took its worktree
///  (a cross-vendor review of the landed sweep,
///  round 208).
///  The landed worktree stays with it,
///  because the task's own reflog moved onto its tip and Git records no owner of a commit:
///  that is the cost of keeping every worktree the rule cannot prove it may remove.
#[test]
fn a_worktree_whose_branch_was_reset_onto_a_fast_forwarded_tip_is_not_removed() {
    let fixture: TaskBesideAMerge =
        a_task_worktree_beside_the_one_a_merge_runs_in("landed-reset-onto-a-fast-forwarded-tip");
    commit_in(
        fixture.merged_in.as_path(),
        "feature.txt",
        "the feature's own work\n",
    );
    // The person moves the task's branch onto the feature's commit without making anything of its own.
    git(
        fixture.task.as_path(),
        &["reset", "--hard", "--quiet", "feature"],
    );
    let before: String = head_of(fixture.main.as_path());
    let registered_before: RegisteredBefore =
        registered_before(fixture.common.as_path()).expect("the registrations of the fixture");
    git(
        fixture.main.as_path(),
        &["merge", "--quiet", "--message=land the feature", "feature"],
    );
    assert_eq!(
        head_of(fixture.main.as_path()),
        head_of(fixture.merged_in.as_path()),
        "the merge fast-forwarded main onto the feature's own commit"
    );
    let sweep: LandedSweep = sweep_of(
        &fixture,
        MergeRun {
            worktree: fixture.main.as_path(),
            branch: "main",
            before: before.as_str(),
            registered_before: &registered_before,
        },
    );
    assert!(
        sweep.removed.is_empty(),
        "a branch the person reset onto the landed tip landed no work of its own: {sweep:?}"
    );
    assert!(
        fixture.task.exists(),
        "the worktree the person has is where it was"
    );
    assert!(
        fixture.merged_in.exists(),
        "and the landed worktree stays with it, because nothing proves which of the two made the commit"
    );
}

/// What:
///  A landed worktree is still removed when another branch was made at its tip,
///  as `git worktree add -b` makes one.
/// Why:
///  The rule that keeps a worktree whose branch moved onto another branch's commit asks the other branch's own reflog,
///  and a branch made at a commit records no commit as the value before its first line.
///  A rule that read a shared tip as another branch's work would keep every landed worktree a person had just branched
///  from,
///  which is what the program's own `git worktree add` does on every task.
#[test]
fn a_landed_worktree_whose_tip_another_branch_was_made_at_is_removed() {
    let landed: Landed = a_repository_with_a_worktree("landed-branch-made-at-the-tip");
    record(landed.common.as_path(), landed.worktree.as_path())
        .expect("the record of a worktree this program made");
    let tip: String = head_of(landed.worktree.as_path());
    let child: PathBuf = landed.root.join("child");
    git(
        landed.worktree.as_path(),
        &[
            "worktree",
            "add",
            "--quiet",
            "-b",
            "child",
            child.to_str().expect("a UTF-8 fixture path"),
        ],
    );
    assert_eq!(
        head_of(child.as_path()).trim(),
        tip.trim(),
        "the branch a person made at the tip starts on the same commit"
    );
    let sweep: LandedSweep = land_feature(&landed);
    assert!(sweep.kept.is_empty(), "nothing keeps it: {sweep:?}");
    assert!(
        the_sweep_took_the_worktree(&sweep, landed.worktree.as_path()),
        "the landed worktree goes: {sweep:?}"
    );
    if !sweep.handed_over.is_empty() {
        assert_eq!(
            let_the_service_finish(&sweep, &landed),
            vec![Verdict::Done],
            "the service's own removal succeeds"
        );
    }
    assert!(
        !landed.worktree.exists(),
        "the worktree whose branch landed is gone"
    );
    assert!(
        child.exists(),
        "the branch made at its tip holds no landed work, so its worktree stays"
    );
}

/// The path of the host's Git,
/// named so a control can say which Git it used.
#[test]
fn the_fixture_git_is_the_host_git() {
    assert!(Path::new(REAL_GIT).exists(), "{REAL_GIT}");
}

/// What:
///  A landed worktree whose files the sweep removed and whose registration it could not is not reported as left in
///  place.
/// Why:
///   A removal that destroyed the files and could not empty the registration is what a sweep reported as "left the
///  worktree ... in place" while the path was gone,
/// which sends the person to a worktree that is no longer
///  there and says nothing about the registration the printer would have to finish (a Sonnet finding,
/// F1).
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const lines = landedSweepLines(sweep).join('\n'); expect(lines).not.toContain('in place');
/// ```
#[test]
fn a_landed_worktree_whose_files_went_and_whose_registration_stayed_is_not_reported_in_place() {
    use std::os::unix::fs::PermissionsExt as _;
    let Some(landed) = a_repository_with_a_subvolume_worktree("landed-unfinished") else {
        return;
    };
    if !crate::linux_file_and_disk_calls::file_operations_that_never_follow_a_link::fs_btrfs_test_support::removal_allowed(landed.root.as_path()) {
        // Nothing on this mount can destroy a subvolume, so the sweep is Git's and no registration is left behind.
        return;
    }
    record(landed.common.as_path(), landed.worktree.as_path())
        .expect("the record of a worktree this program made");
    let admin: PathBuf = admin_of(landed.worktree.as_path());
    let worktrees: PathBuf = admin
        .parent()
        .expect("the directory of the registrations")
        .to_path_buf();
    // A registration that cannot be removed after the destroy: its files are gone and it stays, which is the state no
    // line may call "in place".
    std::fs::set_permissions(worktrees.as_path(), std::fs::Permissions::from_mode(0o555))
        .expect("read-only registrations");
    let sweep: LandedSweep = land_feature(&landed);
    std::fs::set_permissions(worktrees.as_path(), std::fs::Permissions::from_mode(0o755))
        .expect("restore");
    let lines: String =
        crate::extra_working_folders_for_one_project::making_a_worktree_quickly::worktree_landed_sweep_notice::landed_sweep_lines(&sweep).join("\n");
    assert!(
        !landed.worktree.exists(),
        "the destroy took the files of the worktree: {lines}"
    );
    assert!(admin.is_dir(), "the registration stayed: {lines}");
    assert!(
        !lines.contains("in place"),
        "a worktree whose files are gone is not reported as left in place: {lines}"
    );
    assert!(
        lines.contains(admin.to_str().expect("UTF-8")),
        "the line names the registration that stayed: {lines}"
    );
    assert!(
        lines.contains("refs/heads/feature"),
        "and the branch that landed: {lines}"
    );
}

/// What:
///  A repository whose branch `feature` is checked out in a linked worktree that is a subvolume of its own,
///  so that a sweep may take the destroy route.
/// Why:
///   The destroy route is the one the sweep takes on btrfs,
/// and it is the one that can leave a registration behind:
///  a worktree that is an ordinary directory is always Git's.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const landed = aRepositoryWithASubvolumeWorktree('landed-unfinished'); // undefined off btrfs
/// ```
fn a_repository_with_a_subvolume_worktree(name: &str) -> Option<Landed> {
    let root: PathBuf = crate::removing_a_worktree_clone_and_settling_what_it_leaves::proving_a_zfs_clone_may_be_removed::the_btrfs_fixture_root_a_run_states::btrfs_fixture(name)?;
    let main: PathBuf = repository(root.as_path(), "main");
    let tracked: PathBuf = main.join("README.md");
    std::fs::write(tracked.as_path(), b"# fixture\n").expect("a tracked file");
    age(tracked.as_path());
    git(main.as_path(), &["add", "--", "README.md"]);
    git(
        main.as_path(),
        &["commit", "--quiet", "--message=a tracked file"],
    );
    let worktree: PathBuf = root.join("worktree");
    crate::linux_file_and_disk_calls::fast_copies_and_swaps_on_linux::btrfs_folder_copy_calls::subvolume_create_at(worktree.as_path())
        .expect("the subvolume of the worktree");
    git(
        main.as_path(),
        &[
            "worktree",
            "add",
            "--quiet",
            "-b",
            "feature",
            worktree.to_str().expect("a UTF-8 fixture path"),
        ],
    );
    git(
        worktree.as_path(),
        &[
            "commit",
            "--quiet",
            "--allow-empty",
            "--message=the feature work",
        ],
    );
    age(worktree.join("README.md").as_path());
    git(worktree.as_path(), &["update-index", "--refresh"]);
    let common: PathBuf = main.join(".git");
    return Some(Landed {
        root,
        main,
        common,
        worktree,
    });
}

/// What:
///  A repository whose linked worktree on `feature` is a subvolume this program made,
///  on a btrfs fixture,
///  with the record that says so and the fields the sweep reads.
/// Why:
///   The sweep's removal route is the one a merge runs,
/// and only a subvolume worktree reaches the destroy that a pool of snapshots ahead stands in the way of,
///  so the route that has no person behind it needs a control of its own.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const landed = aBtrfsLandedWorktree(name); // undefined with no btrfs fixture root
/// ```
fn a_btrfs_landed_worktree(name: &str) -> Option<Landed> {
    let root: PathBuf = crate::removing_a_worktree_clone_and_settling_what_it_leaves::proving_a_zfs_clone_may_be_removed::the_btrfs_fixture_root_a_run_states::btrfs_fixture(name)?;
    let main: PathBuf = repository(root.as_path(), "main");
    let tracked: PathBuf = main.join("README.md");
    std::fs::write(tracked.as_path(), b"# fixture\n").expect("a tracked file");
    // A file as new as the index proves nothing by its stat fields, and the sweep's cleanliness proof would then refuse.
    age(tracked.as_path());
    git(main.as_path(), &["add", "--", "README.md"]);
    git(
        main.as_path(),
        &["commit", "--quiet", "--message=a tracked file"],
    );
    let worktree: PathBuf = root.join("worktree");
    crate::linux_file_and_disk_calls::fast_copies_and_swaps_on_linux::btrfs_folder_copy_calls::subvolume_create_at(worktree.as_path())
        .expect("the subvolume of the worktree");
    git(
        main.as_path(),
        &[
            "worktree",
            "add",
            "--quiet",
            "-b",
            "feature",
            worktree.to_str().expect("a UTF-8 fixture path"),
        ],
    );
    git(
        worktree.as_path(),
        &[
            "commit",
            "--quiet",
            "--allow-empty",
            "--message=the feature work",
        ],
    );
    age(worktree.join("README.md").as_path());
    git(worktree.as_path(), &["update-index", "--refresh"]);
    let common: PathBuf = main.join(".git");
    record(common.as_path(), worktree.as_path())
        .expect("the record of a worktree this program made");
    return Some(Landed {
        root,
        main,
        common,
        worktree,
    });
}

/// What:
///  A worktree the sweep removes takes the snapshot this program made ahead of an add with it,
///  and the sweep reports it as removed rather than as one whose removal could not finish.
/// Why:
///   A landed sweep runs without a person,
///  so a removal it cannot finish leaves them a notice on every later command about a registration nothing can empty,
///  and the pool of snapshots ahead is the one thing below that registration this program made.
///  The sweep removes the worktree in place only where the mount allows the destroy;
///  on any other mount it hands the removal to the commit service
///  (`remove_here_or_hand_over`,
///  `worktree_landed_removal_one_candidate.rs`),
///  so the pool's own fate there is the service's and not this control's.
#[test]
fn btrfs_a_swept_worktree_takes_a_pool_a_killed_clear_left_with_it() {
    let Some(landed) = a_btrfs_landed_worktree("landed-btrfs-pool-left-taken") else {
        return;
    };
    if !crate::linux_file_and_disk_calls::file_operations_that_never_follow_a_link::fs_btrfs_test_support::removal_allowed(landed.root.as_path()) {
        // Nothing on this mount can destroy a subvolume, so the sweep hands the removal over and removes nothing here.
        remove(landed.root.as_path());
        return;
    }
    let admin: PathBuf = landed.common.join("worktrees/worktree");
    let data: PathBuf = admin.join("monochromatic-git-policy-cli");
    let left: PathBuf = data.join("removing-0f0e0d0c-0b0a-4908-8706-050403020100");
    std::fs::create_dir_all(left.as_path()).expect("the folder a killed clear had renamed");
    let member: PathBuf = left.join(".cli-git-worktree-ahead-0123456789abcdef-000001a1cae683dc-0123456789abcdef0123456789abcdef");
    crate::linux_file_and_disk_calls::fast_copies_and_swaps_on_linux::btrfs_folder_copy_calls::subvolume_create_at(member.as_path())
        .expect("the member a killed clear left under its taken name");
    std::fs::write(member.join("tracked.txt"), b"a copy of the worktree\n").expect("its files");
    let sweep: LandedSweep = land_feature(&landed);
    assert!(sweep.failed.is_none(), "{:?}", sweep.failed);
    assert!(
        sweep.unfinished.is_empty(),
        "the sweep finishes what it removes: {sweep:?}"
    );
    assert!(
        sweep.refused.is_empty(),
        "and nothing of the wrapper's own stands in its way: {sweep:?}"
    );
    assert_eq!(
        sweep.removed.len(),
        1,
        "one landed worktree is removed: {sweep:?}"
    );
    assert!(!landed.worktree.exists(), "the worktree directory is gone");
    assert!(!admin.exists(), "the registration went with it");
    assert!(
        !left.exists(),
        "and the pool the killed clear left went with it"
    );
    remove(landed.root.as_path());
}

/// What:
///  A merge whose service does not answer tells that service once and hands the rest of the candidates over without
///  waiting for it again.
/// Why:
///  Every hand-over waits `HAND_OVER_GREETING_WAIT` for the service's greeting,
///  and a merge with four candidates against a stopped service took about two seconds each,
///  which is a merge waiting on a removal
///  (an audit of the release changeover,
///  finding 7).
///  The record is what outlives the command,
///  and the next commit of the repository wakes the same service,
///  so one failed wake says what the rest would say.
#[test]
fn a_merge_whose_service_does_not_answer_tells_it_once() {
    let landed: Landed = a_repository_with_a_worktree("landed-service-silent");
    // A second worktree whose branch this one merge lands too, so the sweep has two candidates to hand over.
    let other: PathBuf = landed.root.join("second");
    git(
        landed.main.as_path(),
        &[
            "worktree",
            "add",
            "--quiet",
            "-b",
            "second",
            other.to_str().expect("a UTF-8 fixture path"),
        ],
    );
    let work: PathBuf = other.join("second.md");
    std::fs::write(work.as_path(), b"the second branch's work\n")
        .expect("a file the second branch commits");
    age(work.as_path());
    git(other.as_path(), &["add", "--", "second.md"]);
    git(
        other.as_path(),
        &["commit", "--quiet", "--message=the second branch's work"],
    );
    record(landed.common.as_path(), landed.worktree.as_path())
        .expect("the record of a worktree this program made");
    let second: PathBuf =
        std::fs::canonicalize(other.as_path()).expect("the second worktree's real path");
    record(landed.common.as_path(), second.as_path())
        .expect("the record of the other worktree this program made");
    // A folder whose file times prove it clean goes at once and never reaches the service, and on a machine that writes the
    //  index a clock tick after the files the times prove it. A time the index does not hold leaves the proof to a read of
    //  the file on every machine, so both folders are handed over.
    for tree in [landed.worktree.as_path(), second.as_path()] {
        age(tree.join("README.md").as_path());
    }
    let before: String = head_of(landed.main.as_path());
    let registered_before: RegisteredBefore = registrations_now(&landed);
    git(
        landed.main.as_path(),
        &[
            "merge",
            "--quiet",
            "--no-ff",
            "--message=land both",
            "feature",
            "second",
        ],
    );
    let after: String = head_of(landed.main.as_path());
    let context: crate::waits_logs_names_and_checksums_used_everywhere::the_hooks_off_arguments_and_the_request_and_reply_of_one_git_run::transaction_git_request_and_reply_types::GitContext =
        git_context();
    let table: PathBuf = an_empty_process_table(landed.root.as_path());
    let asked: std::cell::RefCell<usize> = std::cell::RefCell::new(0);
    let silent =
        |_context: &crate::waits_logs_names_and_checksums_used_everywhere::the_hooks_off_arguments_and_the_request_and_reply_of_one_git_run::transaction_git_request_and_reply_types::GitContext,
         _git_dir: &Path|
         -> Result<(), String> {
            *asked.borrow_mut() += 1;
            return Err(String::from("no service answers here"));
        };
    let place: LandedPlace<'_> = LandedPlace {
        context: &context,
        cwd: landed.main.as_path(),
        common_dir: landed.common.as_path(),
        current_root: Some(landed.main.as_path()),
        proc_root: table.as_path(),
        registered_before: &registered_before,
        git_dir: landed.common.as_path(),
        told: &silent,
    };
    let sweep: LandedSweep =
        sweep_landed_worktrees(&place, before.as_str(), after.as_str(), "main");
    assert_eq!(
        sweep.handed_over.len(),
        2,
        "both landed worktrees wait for the commit service: {sweep:?}"
    );
    assert_eq!(
        *asked.borrow(),
        1,
        "the merge waits for the service once and not once per candidate"
    );
}

/// Whether this run's fixtures are on btrfs,
/// or the reason the control did not run.
fn a_btrfs_fixture_root(
    root: &Path,
    control: &str,
) -> bool {
    if crate::linux_file_and_disk_calls::which_disk_a_folder_is_on::which_kind_of_disk_a_folder_is_on::filesystem_kind(root)
        == Ok(crate::linux_file_and_disk_calls::which_disk_a_folder_is_on::which_kind_of_disk_a_folder_is_on::FilesystemKind::Btrfs)
    {
        return true;
    }
    let acknowledged: bool = std::env::var_os(
        crate::removing_a_worktree_clone_and_settling_what_it_leaves::proving_a_zfs_clone_may_be_removed::the_btrfs_fixture_root_a_run_states::BTRFS_ABSENT_ACKNOWLEDGED_VARIABLE,
    )
    .is_some_and(|value| return !value.is_empty());
    assert!(
        acknowledged,
        "the control {control} needs a btrfs fixture root, but {} is on another filesystem; set CLI_GIT_TEST_ROOT to a \
         directory on btrfs, or set {} to state that this run has none",
        root.display(),
        crate::removing_a_worktree_clone_and_settling_what_it_leaves::proving_a_zfs_clone_may_be_removed::the_btrfs_fixture_root_a_run_states::BTRFS_ABSENT_ACKNOWLEDGED_VARIABLE
    );
    eprintln!(
        "BTRFS CONTROL NOT RUN: {control} (the fixture root {} is on another filesystem)",
        root.display()
    );
    return false;
}

/// What:
///  The registration directories a repository holds now,
///  by name.
/// Why:
///  A removal of the last worktree removes the `worktrees` folder itself,
///  as Git does,
///  so a control that listed it unconditionally would fail on the state it means to prove.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const names = registrationsUnder(common); // [] when the folder is gone
/// ```
fn registrations_under(common: &Path) -> Vec<String> {
    let Ok(listed) = std::fs::read_dir(common.join("worktrees")) else {
        return Vec::new();
    };
    let mut names: Vec<String> = listed
        .flatten()
        .map(|found| return found.file_name().to_string_lossy().into_owned())
        .collect();
    names.sort();
    return names;
}

/// What:
///  Age the tracked files of a worktree a control made,
///  so the cleanliness proof judges their stat data instead of refusing them as new as the index.
/// Why:
///  A worktree Git made holds files whose times are the moment of the add,
///  and a file as new as the index proves nothing by its stat fields:
/// every removal of one through the proof needs them aged first.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// ageWhatTheWorktreeHolds('/fixture/worktree'); // the files Git reads are 120 s old
/// ```
fn age_what_the_worktree_holds(worktree: &Path) {
    for name in ["README.md", ".gitignore"] {
        let path: PathBuf = worktree.join(name);
        if path.is_file() {
            age(path.as_path());
        }
    }
    // What: `std::process::Command::new` builds the fixture Git that refreshes the index the proof reads.
    // Why:  the aged times are only the proof's evidence once Git has recorded them in the index.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const command = commandOf(REAL_GIT).args(['update-index', '--refresh']).cwd(worktree).stdin('ignore');
    // ```
    let mut command: std::process::Command = std::process::Command::new(REAL_GIT);
    command
        .args(["update-index", "--refresh"])
        .current_dir(worktree)
        .stdin(std::process::Stdio::null());
    // What: `output_of_within_bound` runs the refresh and ends it at `FIXTURE_GIT_BOUND`.
    // Why:  a best-effort refresh changes nothing a control asserts on, and a Git that never answers must still not
    //  hold the run, so the answer is let go.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // outputOfWithinBound(command, FIXTURE_GIT_BOUND);
    // ```
    let _refreshed = output_of_within_bound(&mut command, FIXTURE_GIT_BOUND);
}

/// What:
///  Whether the sweep took `worktree` out of the way,
///  here or by handing it over to the commit service.
/// Why:
///  A worktree whose stat data proves it clean is removed here,
///  and one whose stat data proves nothing is handed over;
///  both end it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const took = theSweepTookTheWorktree(sweep, worktree);
/// ```
fn the_sweep_took_the_worktree(
    sweep: &LandedSweep,
    worktree: &Path,
) -> bool {
    return sweep
        .removed
        .iter()
        .any(|one| return one.worktree == worktree)
        || sweep
            .handed_over
            .iter()
            .any(|one| return one.worktree == worktree);
}

/// What:
///  Move a worktree's tracked file an hour ahead of its index,
///  so its stat proof can never hold.
/// Why:
///  A control about the hand-over needs the removal handed to the commit service in any second of the clock.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// makeTheWorktreeUnproven('/fixture/worktree'); // README.md is an hour ahead of its index
/// ```
fn make_the_worktree_unproven(worktree: &Path) {
    let path: PathBuf = worktree.join("README.md");
    let file: std::fs::File = std::fs::File::options()
        .write(true)
        .open(path.as_path())
        .expect("the tracked file");
    file.set_modified(std::time::SystemTime::now() + std::time::Duration::from_secs(3600))
        .expect("a file time an hour ahead of the index");
}

/// What:
///  A worktree whose branch landed and which holds a subvolume the removal did not make is removed around it:
///  the volume and the directories that lead to it stay,
///  the rest is gone,
///  Git forgets the worktree,
///  and the sweep's line says what was left and what frees the path.
/// Why:
///   This is the automatic removal,
///  which nobody can refuse to:
///  a volume there is not a reason to keep the worktree,
///  and it is not the removal's to delete.
#[test]
fn a_landed_worktree_holding_a_volume_is_removed_around_it_and_the_volume_stays() {
    let landed: Landed =
        a_repository_with_a_worktree_and_ignore_rules("landed-around-volume", "snap/\n");
    if !a_btrfs_fixture_root(landed.root.as_path(), "landed-around-volume") {
        remove(landed.root.as_path());
        return;
    }
    record(landed.common.as_path(), landed.worktree.as_path())
        .expect("the record of a worktree this program made");
    let volume: PathBuf = landed.worktree.join("snap");
    crate::linux_file_and_disk_calls::fast_copies_and_swaps_on_linux::btrfs_folder_copy_calls::subvolume_create_at(volume.as_path())
        .expect("a subvolume the removal did not make");
    std::fs::write(volume.join("precious.txt"), b"what I put there\n")
        .expect("a file the person put there");
    let before: Vec<u8> = std::fs::read(volume.join("precious.txt")).expect("the file");
    let mode_before: u32 = std::os::unix::fs::MetadataExt::mode(
        &std::fs::metadata(volume.as_path()).expect("the volume"),
    ) & 0o7777;
    age_what_the_worktree_holds(landed.worktree.as_path());

    let sweep: LandedSweep = land_feature(&landed);
    assert!(
        sweep.removed.is_empty(),
        "nothing is reported as plainly removed: {sweep:?}"
    );
    assert_eq!(
        sweep.removed_around.len(),
        1,
        "the worktree is removed around the volume: {sweep:?}"
    );
    assert_eq!(sweep.removed_around[0].worktree, landed.worktree);
    assert_eq!(
        sweep.removed_around[0].left.len(),
        1,
        "and the volume is named: {sweep:?}"
    );
    assert_eq!(
        std::fs::read(volume.join("precious.txt")).expect("the file is still there"),
        before,
        "the volume is untouched"
    );
    assert_eq!(
        std::os::unix::fs::MetadataExt::mode(
            &std::fs::metadata(volume.as_path()).expect("the volume")
        ) & 0o7777,
        mode_before,
        "and its mode is what it was"
    );
    assert_eq!(
        std::fs::read_dir(landed.worktree.as_path())
            .expect("the worktree")
            .flatten()
            .map(|found| return found.file_name())
            .collect::<Vec<_>>(),
        vec![std::ffi::OsString::from("snap")],
        "nothing but the volume is left in it"
    );
    assert_eq!(
        registrations_under(landed.common.as_path()),
        Vec::<String>::new(),
        "the worktree's registration is gone"
    );
    let lines: Vec<String> =
        crate::extra_working_folders_for_one_project::making_a_worktree_quickly::worktree_landed_sweep_notice::landed_sweep_lines(&sweep);
    assert!(
        lines
            .iter()
            .any(|line| return line.contains("Git no longer lists it")),
        "a line says the worktree is gone from Git: {lines:?}"
    );
    assert!(
        lines
            .iter()
            .any(|line| return line.contains(volume.to_str().expect("a UTF-8 fixture path"))),
        "and names the volume: {lines:?}"
    );
    assert!(
        lines
            .iter()
            .any(|line| return line.contains("free for `git worktree add`")),
        "and what frees the path: {lines:?}"
    );
    remove(landed.root.as_path());
}

/// What:
///  The commit service's own removal goes around a volume that appeared after the merge handed the removal over,
///  so the volume is not deleted through,
///  and the person reads what is left on their next command.
/// Why:
///   The record was written before the volume existed,
///  and Git's own removal would delete what is mounted at a mount point:
///  a service that ran it anyway destroyed a person's snapshot (an audit of the release 0.6.1-alpha.14,
///  finding F4).
#[test]
fn the_service_goes_around_a_volume_that_appeared_after_the_hand_over() {
    let landed: Landed =
        a_repository_with_a_worktree_and_ignore_rules("landed-around-hand-over", "snap/\n");
    if !a_btrfs_fixture_root(landed.root.as_path(), "landed-around-hand-over") {
        remove(landed.root.as_path());
        return;
    }
    record(landed.common.as_path(), landed.worktree.as_path())
        .expect("the record of a worktree this program made");
    let sweep: LandedSweep = land_feature(&landed);
    assert_eq!(
        sweep.handed_over.len(),
        1,
        "the removal waits for the commit service: {sweep:?}"
    );
    let volume: PathBuf = landed.worktree.join("snap");
    crate::linux_file_and_disk_calls::fast_copies_and_swaps_on_linux::btrfs_folder_copy_calls::subvolume_create_at(volume.as_path())
        .expect("a subvolume nobody handed over");
    std::fs::write(volume.join("precious.txt"), b"what I put there\n")
        .expect("a file the person put there");
    age_what_the_worktree_holds(landed.worktree.as_path());

    let verdicts: Vec<Verdict> = let_the_service_finish(&sweep, &landed);
    assert_eq!(
        verdicts,
        vec![Verdict::Done],
        "the service finished the removal: {verdicts:?}"
    );
    assert_eq!(
        std::fs::read(volume.join("precious.txt")).expect("the file is still there"),
        b"what I put there\n",
        "the volume is untouched"
    );
    assert_eq!(
        std::fs::read_dir(landed.worktree.as_path())
            .expect("the worktree")
            .flatten()
            .map(|found| return found.file_name())
            .collect::<Vec<_>>(),
        vec![std::ffi::OsString::from("snap")],
        "nothing but the volume is left in it"
    );
    assert_eq!(
        registrations_under(landed.common.as_path()),
        Vec::<String>::new(),
        "the worktree's registration is gone"
    );
    let notices: Vec<String> = shown_notices(
        crate::extra_working_folders_for_one_project::removing_a_linked_worktree::worktree_removal_goes_around_a_foreign_volume_records::left_in_place_notices(
            landed.common.as_path(),
        ),
    );
    assert_eq!(
        notices.len(),
        1,
        "the person reads what was left once: {notices:?}"
    );
    assert!(
        notices[0].contains(volume.to_str().expect("a UTF-8 fixture path")),
        "the notice names the volume: {}",
        notices[0]
    );
    assert!(
        notices[0].contains("free for `git worktree add`"),
        "and what frees the path: {}",
        notices[0]
    );
    remove(landed.root.as_path());
}

/// What:
///  A landed removal whose volume went away during its pass says what that path did,
///  and never that the ignored files that went with the worktree are what freed the space its snapshot held.
/// Why:
///   On that path the subvolume had already gone by another command's delete,
/// so the space went with that delete and not with this removal's own deletions;
/// a person told otherwise looks for a freeing that this command did
///  not make (left for later in my report of 2026-11-13,
/// and read again in the third review).
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const line = lines.find((one) => one.includes(worktree));
/// expect(line).toContain('the emptied root went with one `rmdir`');
/// expect(line).not.toContain('which is what frees the space its snapshot held');
/// ```
#[test]
fn btrfs_a_landed_removal_whose_volume_went_away_says_what_that_path_did() {
    let landed: Landed =
        a_repository_with_a_worktree_and_ignore_rules("landed-around-emptied", "snap/\n");
    if !a_btrfs_fixture_root(landed.root.as_path(), "landed-around-emptied") {
        remove(landed.root.as_path());
        return;
    }
    record(landed.common.as_path(), landed.worktree.as_path())
        .expect("the record of a worktree this program made");
    let volume: PathBuf = landed.worktree.join("snap");
    crate::linux_file_and_disk_calls::fast_copies_and_swaps_on_linux::btrfs_folder_copy_calls::subvolume_create_at(volume.as_path())
        .expect("a subvolume the removal did not make");
    std::fs::write(volume.join("precious.txt"), b"what I put there\n")
        .expect("a file the person put there");
    age_what_the_worktree_holds(landed.worktree.as_path());
    let emptied: PathBuf = volume.clone();
    crate::linux_file_and_disk_calls::file_operations_that_never_follow_a_link::subvolume_remove_listing_test_support::act_after_the_around_pass(
        move |_target: &Path| {
            // Another command deletes the volume while the pass runs: its file first, then the empty root.
            std::fs::remove_file(emptied.join("precious.txt"))
                .expect("the file the person put there");
            std::fs::remove_dir(emptied.as_path())
                .expect("an empty subvolume root goes with rmdir");
        },
    );
    let sweep: LandedSweep = land_feature(&landed);
    crate::linux_file_and_disk_calls::file_operations_that_never_follow_a_link::subvolume_remove_listing_test_support::stop_acting();
    let lines: Vec<String> =
        crate::extra_working_folders_for_one_project::making_a_worktree_quickly::worktree_landed_sweep_notice::landed_sweep_lines(&sweep);
    let about: &String = lines
        .iter()
        .find(|line| return line.contains(landed.worktree.to_str().expect("a UTF-8 fixture path")))
        .expect("a line says what became of the worktree");
    assert!(
        about.contains("the emptied root went with one `rmdir`"),
        "the line says how the emptied root went: {about}"
    );
    assert!(
        about.contains("had gone by the time"),
        "and that the volume was gone when its pass ended: {about}"
    );
    assert!(
        !about.contains("which is what frees the space its snapshot held"),
        "and never that this removal's deletions freed the space the snapshot held: {about}"
    );
    assert!(!landed.worktree.exists(), "the emptied root is gone");
    assert_eq!(
        registrations_under(landed.common.as_path()),
        Vec::<String>::new(),
        "and its registration is gone"
    );
    remove(landed.root.as_path());
}

/// What:
///  Two merges that bring in the same branches at the same tips write one sweep record and one work item.
/// Why:
///   The item's id is the idempotency key of the work,
///  and two merges of different target branches or worktrees still hand over one piece of work.
#[test]
fn two_sweeps_of_the_same_branches_write_one_record() {
    let landed: Landed = a_repository_with_a_worktree("landed-sweep-record-once");
    let common: &Path = landed.common.as_path();
    let candidates: Vec<crate::extra_working_folders_for_one_project::making_a_worktree_quickly::worktree_landed_sweep_record::LandedCandidate> =
        vec![
            crate::extra_working_folders_for_one_project::making_a_worktree_quickly::worktree_landed_sweep_record::LandedCandidate {
                reference: String::from("refs/heads/feature"),
                tip: String::from("1111111111111111111111111111111111111111"),
                kept_reason: None,
            },
        ];
    let first_record = crate::extra_working_folders_for_one_project::making_a_worktree_quickly::worktree_landed_sweep_record::LandedSweepRecord {
        landed_branch: String::from("main"),
        before: String::from("2222222222222222222222222222222222222222"),
        after: String::from("3333333333333333333333333333333333333333"),
        source_root: Some(landed.main.clone()),
        candidates: candidates.clone(),
        registered_before: vec![landed.common.join("worktrees/linked")],
    };
    let first = crate::extra_working_folders_for_one_project::making_a_worktree_quickly::worktree_landed_sweep_record::record_sweep(
        common,
        &first_record,
    )
    .expect("the first sweep record is written");
    let second_record = crate::extra_working_folders_for_one_project::making_a_worktree_quickly::worktree_landed_sweep_record::LandedSweepRecord {
        landed_branch: String::from("other"),
        before: String::from("4444444444444444444444444444444444444444"),
        after: String::from("5555555555555555555555555555555555555555"),
        source_root: None,
        candidates,
        registered_before: Vec::new(),
    };
    let second = crate::extra_working_folders_for_one_project::making_a_worktree_quickly::worktree_landed_sweep_record::record_sweep(
        common,
        &second_record,
    )
    .expect("the second sweep record is known");
    assert_eq!(
        first.id(),
        second.id(),
        "two sweeps of the same branches have the same id"
    );
    let work = crate::a_hidden_copy_of_git_data_for_preparing_commits::keeping_the_queue_of_work_a_landed_commit_leaves::work_item_record::work_directory(common);
    let pending = crate::what_the_wrapper_and_the_commit_helper_say_to_each_other::the_names_states_lease_and_verdicts_of_a_queued_work_item::work_item_state_directories_and_claim_names::state_directory(
        work.as_path(),
        crate::what_the_wrapper_and_the_commit_helper_say_to_each_other::the_names_states_lease_and_verdicts_of_a_queued_work_item::work_item_state_directories_and_claim_names::PENDING,
    );
    let mut count: usize = 0;
    for entry in std::fs::read_dir(pending.as_path())
        .expect("the pending folder")
        .flatten()
    {
        if entry
            .file_name()
            .to_string_lossy()
            .starts_with("landed-sweep-")
        {
            count += 1;
        }
    }
    assert_eq!(count, 1, "one pending work item stands for both merges");
    let read = crate::extra_working_folders_for_one_project::making_a_worktree_quickly::worktree_landed_sweep_record::read_sweep_record(
        common,
        first.id().as_str(),
    )
    .expect("the record the merge wrote is read back");
    assert_eq!(read.candidates, first_record.candidates);
    remove(landed.root.as_path());
}

/// What:
///  Sweep one recorded set of candidate branches over a fixture repository.
/// Why:
///   A later landed sweep is the service's run of a durable sweep record,
///  so a control that asks what a later sweep does calls the same entry point the service does.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const sweep = sweepWithRecordedCandidates(fixture, [['refs/heads/feature', tip]], '/proc');
/// ```
fn sweep_with_recorded_candidates(
    landed: &Landed,
    candidates: &[(&str, &str)],
    proc_root: &Path,
) -> LandedSweep {
    return sweep_with_table(landed, candidates, proc_root);
}

/// The same sweep over a process table the control names.
fn sweep_with_table(
    landed: &Landed,
    candidates: &[(&str, &str)],
    proc_root: &Path,
) -> LandedSweep {
    // What: the registrations the later merge saw before it started.
    // Why:  the sweep only examines worktrees that existed when its merge did.
    let registered_before: RegisteredBefore = registrations_now(landed);
    return sweep_with_registrations(landed, candidates, proc_root, &registered_before);
}

/// What:
///  Run a queued sweep with the set of registrations its merge actually saw.
/// Why:
///  A delayed service may see worktrees added after that merge.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const result = sweepWithRegistrations(fixture, branches, processTable, beforeMerge);
/// ```
fn sweep_with_registrations(
    landed: &Landed,
    candidates: &[(&str, &str)],
    proc_root: &Path,
    registered_before: &RegisteredBefore,
) -> LandedSweep {
    // What: the durable sweep record the service reads.
    // Why:  a later sweep has no merge command to ask for heads or the source worktree.
    let record = crate::extra_working_folders_for_one_project::making_a_worktree_quickly::worktree_landed_sweep_record::LandedSweepRecord {
        landed_branch: String::from("main"),
        before: head_of(landed.main.as_path()),
        after: head_of(landed.main.as_path()),
        source_root: Some(landed.main.clone()),
        candidates: candidates
            .iter()
            .map(|(reference, tip)| {
                return crate::extra_working_folders_for_one_project::making_a_worktree_quickly::worktree_landed_sweep_record::LandedCandidate {
                    reference: (*reference).to_owned(),
                    tip: (*tip).to_owned(),
                    kept_reason: None,
                };
            })
            .collect(),
        registered_before: registered_before.admins(),
    };
    let context: crate::waits_logs_names_and_checksums_used_everywhere::the_hooks_off_arguments_and_the_request_and_reply_of_one_git_run::transaction_git_request_and_reply_types::GitContext =
        git_context();
    let place: LandedPlace<'_> = place_of(
        landed,
        &context,
        registered_before,
        proc_root,
        landed.common.as_path(),
    );
    return sweep_landed_worktrees_for_record(&place, &record, &LandedSweepControl::none(), None);
}

/// What:
///  A landed worktree stays when the process table cannot be listed during the sweep,
///  and one line in the service log says so.
/// Why:
///  A table nobody can list proves no process is working there,
///  so the worktree stays with its reason.
#[test]
fn a_landed_worktree_stays_when_the_process_table_cannot_be_listed_and_logs_one_line() {
    let landed: Landed = a_repository_with_a_worktree("landed-process-table-unreadable");
    merge_for_retry(&landed);
    record(landed.common.as_path(), landed.worktree.as_path())
        .expect("the record of a worktree this program made");
    let lost_table: PathBuf = landed.root.join("lost-process-table");
    std::fs::write(lost_table.as_path(), b"not a directory")
        .expect("a file where the process table belongs");
    let feature_tip: String = head_of(landed.worktree.as_path());
    let mut swept: Option<LandedSweep> = None;
    let entries = crate::what_the_wrapper_and_the_commit_helper_say_to_each_other::log_lines_of_the_commit_service::service_timing_log_entry::capture::entries_of(|| {
        swept = Some(sweep_with_table(
            &landed,
            &[("refs/heads/feature", feature_tip.as_str())],
            lost_table.as_path(),
        ));
    });
    let first: LandedSweep = swept.expect("the sweep ran");
    assert!(
        first.removed.is_empty() && first.handed_over.is_empty(),
        "nothing is removed when the process table cannot be listed: {first:?}"
    );
    assert_eq!(first.kept.len(), 1, "{first:?}");
    assert!(
        first.kept[0].why.contains("could not be listed"),
        "the reason says the process table could not be listed: {}",
        first.kept[0].why
    );
    let logged: Vec<_> = entries
        .iter()
        .filter(|entry| {
            return entry.message.contains("stays for a later pass")
                && entry.message.contains("could not be listed");
        })
        .collect();
    assert_eq!(
        logged.len(),
        1,
        "the service log has one line saying the worktree stays for a later pass: {entries:?}"
    );
    assert!(
        landed.worktree.exists(),
        "the worktree stays for the next pass"
    );
    let readable: PathBuf = an_empty_process_table(landed.root.as_path());
    let later_tip: String = head_of(landed.main.as_path());
    let later: LandedSweep = sweep_with_recorded_candidates(
        &landed,
        &[("refs/heads/other", later_tip.as_str())],
        readable.as_path(),
    );
    assert!(
        later.kept.is_empty() && (!later.handed_over.is_empty() || !later.removed.is_empty()),
        "the later sweep with a readable table takes the kept worktree: {later:?}"
    );
    if !later.handed_over.is_empty() {
        assert_eq!(let_the_service_finish(&later, &landed), vec![Verdict::Done]);
    }
    assert!(
        !landed.worktree.exists(),
        "the retried removal takes the worktree"
    );
    remove(landed.root.as_path());
}

/// What:
///  A landed worktree a sweep kept for an ignored file is tried again by a later sweep,
///  and goes once that file is gone.
/// Why:
///   A sweep's candidates are the branches its merge brought in,
///  so without a retry record a worktree kept by one sweep is never a candidate again
///  and holds its snapshot for ever.
///  The later sweep's record has another candidate and no feature worktree,
///  so only the kept-worktree record can make it look at the worktree again.
#[test]
fn a_kept_landed_worktree_is_retried_by_a_later_sweep_after_its_blocker_goes() {
    let landed: Landed =
        a_repository_with_a_worktree_and_ignore_rules("landed-kept-retry", ".env\n");
    merge_for_retry(&landed);
    record(landed.common.as_path(), landed.worktree.as_path())
        .expect("the record of a worktree this program made");
    let secret: PathBuf = landed.worktree.join(".env");
    std::fs::write(secret.as_path(), b"PASSWORD=the person's own\n")
        .expect("an ignored file the person wrote after the add");
    let table: PathBuf = an_empty_process_table(landed.root.as_path());
    let feature_tip: String = head_of(landed.worktree.as_path());
    let first: LandedSweep = sweep_with_recorded_candidates(
        &landed,
        &[("refs/heads/feature", feature_tip.as_str())],
        table.as_path(),
    );
    assert_eq!(
        first.kept.len(),
        1,
        "the ignored file keeps the worktree: {first:?}"
    );
    assert!(landed.worktree.is_dir(), "the kept worktree stays");
    std::fs::remove_file(secret.as_path()).expect("the ignored file that kept it goes");
    let later_tip: String = head_of(landed.main.as_path());
    let later: LandedSweep = sweep_with_recorded_candidates(
        &landed,
        &[("refs/heads/other", later_tip.as_str())],
        table.as_path(),
    );
    assert!(
        later.kept.is_empty() && (!later.handed_over.is_empty() || !later.removed.is_empty()),
        "the later sweep tries the kept worktree again and takes it once its blocker went: {later:?}"
    );
    if !later.handed_over.is_empty() {
        let verdicts: Vec<Verdict> = let_the_service_finish(&later, &landed);
        assert_eq!(
            verdicts,
            vec![Verdict::Done],
            "the service finishes the retried removal"
        );
    }
    assert!(
        !landed.worktree.exists(),
        "the retried removal takes the worktree"
    );
    remove(landed.root.as_path());
}

/// What:
///  A worktree the service keeps after a sweep handed it over is tried again by a later sweep,
///  and goes once the file that kept it goes.
/// Why:
///  Most ordinary worktrees reach the service instead of being destroyed by the sweep,
///  and a service that keeps one must leave the same retry record the sweep's own keep leaves.
#[test]
fn a_worktree_kept_by_the_service_after_a_hand_over_is_retried_by_a_later_sweep() {
    let landed: Landed =
        a_repository_with_a_worktree_and_ignore_rules("landed-kept-retry-service", ".env\n");
    merge_for_retry(&landed);
    record(landed.common.as_path(), landed.worktree.as_path())
        .expect("the record of a worktree this program made");
    let table: PathBuf = an_empty_process_table(landed.root.as_path());
    let feature_tip: String = head_of(landed.worktree.as_path());
    // A file an hour ahead of the index can never prove anything, so this worktree is always handed over.
    make_the_worktree_unproven(landed.worktree.as_path());
    let first: LandedSweep = sweep_with_recorded_candidates(
        &landed,
        &[("refs/heads/feature", feature_tip.as_str())],
        table.as_path(),
    );
    assert_eq!(
        first.handed_over.len(),
        1,
        "the clean worktree's removal waits for the service: {first:?}"
    );
    let late: PathBuf = landed.worktree.join(".env");
    std::fs::write(late.as_path(), b"written after the hand-over\n")
        .expect("an ignored file written before the service's second look");
    let verdicts: Vec<Verdict> = let_the_service_finish(&first, &landed);
    assert!(
        matches!(verdicts.as_slice(), [Verdict::Failed(_)]),
        "the service keeps the worktree because the ignored file is not in the merge worktree: {verdicts:?}"
    );
    assert!(landed.worktree.is_dir(), "the kept worktree stays");
    std::fs::remove_file(late.as_path()).expect("the ignored file that kept it goes");
    let later_tip: String = head_of(landed.main.as_path());
    let later: LandedSweep = sweep_with_recorded_candidates(
        &landed,
        &[("refs/heads/other", later_tip.as_str())],
        table.as_path(),
    );
    assert!(
        later.kept.is_empty() && (!later.handed_over.is_empty() || !later.removed.is_empty()),
        "the later sweep retries the worktree the service kept: {later:?}"
    );
    if !later.handed_over.is_empty() {
        assert_eq!(
            let_the_service_finish(&later, &landed),
            vec![Verdict::Done],
            "the service finishes the retried removal"
        );
    }
    assert!(
        !landed.worktree.exists(),
        "the retried removal takes the worktree"
    );
    remove(landed.root.as_path());
}

/// What:
///  A worktree kept again by a later sweep is named again on the next command.
/// Why:
///  The kept notice is shown once and taken away,
///  so the owner's "named again each time it is kept" needs the later sweep to write its notice again.
#[test]
fn a_kept_worktree_kept_again_is_named_again() {
    let landed: Landed =
        a_repository_with_a_worktree_and_ignore_rules("landed-kept-retry-named-again", ".env\n");
    merge_for_retry(&landed);
    record(landed.common.as_path(), landed.worktree.as_path())
        .expect("the record of a worktree this program made");
    let secret: PathBuf = landed.worktree.join(".env");
    std::fs::write(secret.as_path(), b"PASSWORD=the person's own\n")
        .expect("an ignored file the person wrote after the add");
    let table: PathBuf = an_empty_process_table(landed.root.as_path());
    let feature_tip: String = head_of(landed.worktree.as_path());
    let first_record = crate::extra_working_folders_for_one_project::making_a_worktree_quickly::worktree_landed_sweep_record::LandedSweepRecord {
        landed_branch: String::from("main"),
        before: head_of(landed.main.as_path()),
        after: head_of(landed.main.as_path()),
        source_root: Some(landed.main.clone()),
        candidates: vec![
            crate::extra_working_folders_for_one_project::making_a_worktree_quickly::worktree_landed_sweep_record::LandedCandidate {
                reference: String::from("refs/heads/feature"),
                tip: feature_tip,
                kept_reason: None,
            },
        ],
        registered_before: registrations_now(&landed).admins(),
    };
    let first = crate::extra_working_folders_for_one_project::making_a_worktree_quickly::worktree_landed_sweep_record::record_sweep(
        landed.common.as_path(),
        &first_record,
    )
    .expect("the first sweep record");
    let first_verdict: Verdict =
        crate::the_background_commit_helper::after_commit_work_of_the_service::service_work_landed_sweep::handle_landed_sweep(
            Some(&git_context()),
            &first,
            table.as_path(),
        );
    assert_eq!(first_verdict, Verdict::Done, "the first sweep finished");
    let first_notices: Vec<String> = shown_notices(
        crate::extra_working_folders_for_one_project::filling_one_worktree_from_the_whole_source_and_reading_the_worktrees_already_there::worktree_kept_notices::kept_worktree_notices(
            landed.common.as_path(),
        ),
    );
    assert_eq!(
        first_notices.len(),
        1,
        "the first keep names it: {first_notices:?}"
    );
    assert!(
        first_notices[0].contains(landed.worktree.display().to_string().as_str()),
        "the first line names the worktree: {first_notices:?}"
    );
    let other_tip: String = head_of(landed.main.as_path());
    let later_record = crate::extra_working_folders_for_one_project::making_a_worktree_quickly::worktree_landed_sweep_record::LandedSweepRecord {
        landed_branch: String::from("main"),
        before: head_of(landed.main.as_path()),
        after: head_of(landed.main.as_path()),
        source_root: Some(landed.main.clone()),
        candidates: vec![
            crate::extra_working_folders_for_one_project::making_a_worktree_quickly::worktree_landed_sweep_record::LandedCandidate {
                reference: String::from("refs/heads/other"),
                tip: other_tip,
                kept_reason: None,
            },
        ],
        registered_before: registrations_now(&landed).admins(),
    };
    let later = crate::extra_working_folders_for_one_project::making_a_worktree_quickly::worktree_landed_sweep_record::record_sweep(
        landed.common.as_path(),
        &later_record,
    )
    .expect("the later sweep record");
    let later_verdict: Verdict =
        crate::the_background_commit_helper::after_commit_work_of_the_service::service_work_landed_sweep::handle_landed_sweep(
            Some(&git_context()),
            &later,
            table.as_path(),
        );
    assert_eq!(later_verdict, Verdict::Done, "the later sweep finished");
    let later_notices: Vec<String> = shown_notices(
        crate::extra_working_folders_for_one_project::filling_one_worktree_from_the_whole_source_and_reading_the_worktrees_already_there::worktree_kept_notices::kept_worktree_notices(
            landed.common.as_path(),
        ),
    );
    assert_eq!(
        later_notices.len(),
        1,
        "a worktree kept again is named again: {later_notices:?}"
    );
    assert!(
        later_notices[0].contains(landed.worktree.display().to_string().as_str()),
        "the later line names the worktree: {later_notices:?}"
    );
    remove(landed.root.as_path());
}

/// What:
///  A new worktree a person added at the path of a kept one is not taken by the older retry record.
/// Why:
///  The path is the same and its branch and tip can be the same,
///  so only the registration identity keeps the newer worktree out of the earlier sweep's retry.
#[test]
fn a_new_worktree_at_a_kept_path_is_not_taken_by_the_older_retry_record() {
    let landed: Landed =
        a_repository_with_a_worktree_and_ignore_rules("landed-kept-retry-new-identity", ".env\n");
    merge_for_retry(&landed);
    record(landed.common.as_path(), landed.worktree.as_path())
        .expect("the record of a worktree this program made");
    let secret: PathBuf = landed.worktree.join(".env");
    std::fs::write(secret.as_path(), b"PASSWORD=the person's own\n")
        .expect("an ignored file the person wrote after the add");
    let table: PathBuf = an_empty_process_table(landed.root.as_path());
    let feature_tip: String = head_of(landed.worktree.as_path());
    let first: LandedSweep = sweep_with_recorded_candidates(
        &landed,
        &[("refs/heads/feature", feature_tip.as_str())],
        table.as_path(),
    );
    assert_eq!(first.kept.len(), 1, "the first sweep kept it: {first:?}");
    assert_eq!(
        crate::extra_working_folders_for_one_project::removing_a_linked_worktree::worktree_landed_kept_retry::remembered_kept(
            landed.common.as_path()
        )
        .len(),
        1,
        "one retry record stands"
    );
    std::fs::remove_file(secret.as_path()).expect("the ignored file that kept it goes");
    let linked: String = landed.worktree.display().to_string();
    git(
        landed.main.as_path(),
        &["worktree", "remove", linked.as_str()],
    );
    git(
        landed.main.as_path(),
        &["worktree", "add", linked.as_str(), "feature"],
    );
    merge_for_retry(&landed);
    record(landed.common.as_path(), landed.worktree.as_path())
        .expect("the record of the new worktree this program made");
    let later_tip: String = head_of(landed.main.as_path());
    let later: LandedSweep = sweep_with_recorded_candidates(
        &landed,
        &[("refs/heads/other", later_tip.as_str())],
        table.as_path(),
    );
    assert!(
        later.removed.is_empty() && later.handed_over.is_empty(),
        "the new worktree is not removed or handed over: {later:?}"
    );
    assert_eq!(
        later.kept.len(),
        1,
        "the changed identity keeps it with a reason: {later:?}"
    );
    assert!(
        later.kept[0].why.contains("registration") || later.kept[0].why.contains("identity"),
        "the reason names the identity check: {}",
        later.kept[0].why
    );
    assert!(
        landed.worktree.is_dir() && landed.worktree.join("README.md").is_file(),
        "the new worktree and its files stand"
    );
    assert!(
        crate::extra_working_folders_for_one_project::removing_a_linked_worktree::worktree_landed_kept_retry::remembered_kept(
            landed.common.as_path()
        )
        .is_empty(),
        "the old record is dropped once another worktree stands at its path"
    );
    remove(landed.root.as_path());
}

/// What:
///  A kept worktree whose registration changed identity is left alone by a later sweep.
/// Why:
///  The worktree root and its branch are the same,
///  and the registration directory is another directory at the same path;
///  the changed registration is the state the specification says stays even when an earlier request settles as done.
#[test]
fn a_kept_worktree_whose_registration_changed_identity_is_left_alone() {
    let landed: Landed = a_repository_with_a_worktree_and_ignore_rules(
        "landed-kept-retry-changed-identity",
        ".env\n",
    );
    merge_for_retry(&landed);
    record(landed.common.as_path(), landed.worktree.as_path())
        .expect("the record of a worktree this program made");
    let secret: PathBuf = landed.worktree.join(".env");
    std::fs::write(secret.as_path(), b"PASSWORD=the person's own\n")
        .expect("an ignored file the person wrote after the add");
    let table: PathBuf = an_empty_process_table(landed.root.as_path());
    let feature_tip: String = head_of(landed.worktree.as_path());
    let first: LandedSweep = sweep_with_recorded_candidates(
        &landed,
        &[("refs/heads/feature", feature_tip.as_str())],
        table.as_path(),
    );
    assert_eq!(first.kept.len(), 1, "the first sweep kept it: {first:?}");
    std::fs::remove_file(secret.as_path()).expect("the ignored file that kept it goes");
    let admin: PathBuf = admin_of(landed.worktree.as_path());
    let aside: PathBuf = landed.root.join("registration-before-copy");
    std::fs::rename(admin.as_path(), aside.as_path()).expect("the registration moves aside");
    monochromatic_disposable_test_folders::folders_child_processes_and_sinks_a_test_throws_away::fixture_repository_copy::copy_a_fixture_repository(
        aside.as_path(),
        admin.as_path(),
        None,
    );
    let later_tip: String = head_of(landed.main.as_path());
    let later: LandedSweep = sweep_with_recorded_candidates(
        &landed,
        &[("refs/heads/other", later_tip.as_str())],
        table.as_path(),
    );
    assert!(
        later.removed.is_empty() && later.handed_over.is_empty(),
        "the worktree whose registration changed is not removed or handed over: {later:?}"
    );
    assert_eq!(
        later.kept.len(),
        1,
        "the changed identity keeps it with a reason: {later:?}"
    );
    assert!(
        later.kept[0].why.contains("identity"),
        "the reason names the changed identity: {}",
        later.kept[0].why
    );
    assert!(
        landed.worktree.is_dir() && landed.worktree.join("README.md").is_file(),
        "the worktree and its files stand"
    );
    assert!(
        crate::extra_working_folders_for_one_project::removing_a_linked_worktree::worktree_landed_kept_retry::remembered_kept(
            landed.common.as_path()
        )
        .is_empty(),
        "the old record is dropped once the registration changed"
    );
    remove(landed.root.as_path());
}

/// What:
///  An older sweep that only runs after another merge cannot remove that merge's new worktree.
/// Why:
///  A durable retry can be newer than the queued sweep looking at it.
///  Both new and retried candidates must belong to the set the merge saw before it started.
#[test]
fn a_kept_worktree_added_after_the_retrying_merge_stays_for_a_later_sweep() {
    let landed: Landed =
        a_repository_with_a_worktree_and_ignore_rules("landed-kept-retry-late-add", ".env\n");
    merge_for_retry(&landed);
    record(landed.common.as_path(), landed.worktree.as_path())
        .expect("the record of a worktree this program made");
    let draft: PathBuf = landed.worktree.join(".env");
    std::fs::write(draft.as_path(), b"uncommitted draft\n").expect("an ignored draft");
    let table: PathBuf = an_empty_process_table(landed.root.as_path());
    let tip: String = head_of(landed.worktree.as_path());
    let first: LandedSweep = sweep_with_recorded_candidates(
        &landed,
        &[("refs/heads/feature", tip.as_str())],
        table.as_path(),
    );
    assert_eq!(first.kept.len(), 1, "the draft kept the worktree");
    std::fs::remove_file(draft.as_path()).expect("the draft has been moved elsewhere");
    let before_add: RegisteredBefore = RegisteredBefore::default();
    let queued: LandedSweep = sweep_with_registrations(
        &landed,
        &[("refs/heads/other", tip.as_str())],
        table.as_path(),
        &before_add,
    );
    assert!(
        queued.handed_over.is_empty() && queued.removed.is_empty() && landed.worktree.is_dir(),
        "the sweep started without this registration: {queued:?}"
    );
    let later: LandedSweep = sweep_with_recorded_candidates(
        &landed,
        &[("refs/heads/other", tip.as_str())],
        table.as_path(),
    );
    assert!(
        !later.handed_over.is_empty() || !later.removed.is_empty(),
        "a sweep whose merge knew the registration can still retry: {later:?}"
    );
    remove(landed.root.as_path());
}

/// What:
///  A later sweep respects a lock and then a new commit made in the kept worktree.
/// Why:
///  Neither a clean status nor removal of the original blocker proves the worktree is finished.
#[test]
fn a_kept_worktree_that_was_locked_then_used_again_stays() {
    let landed: Landed = a_repository_with_a_worktree("landed-kept-retry-new-work");
    merge_for_retry(&landed);
    record(landed.common.as_path(), landed.worktree.as_path())
        .expect("the record of a worktree this program made");
    let lock: PathBuf = admin_of(landed.worktree.as_path()).join("locked");
    std::fs::write(lock.as_path(), b"still in use\n").expect("a private lock");
    let table: PathBuf = an_empty_process_table(landed.root.as_path());
    let tip: String = head_of(landed.worktree.as_path());
    let first: LandedSweep = sweep_with_recorded_candidates(
        &landed,
        &[("refs/heads/feature", tip.as_str())],
        table.as_path(),
    );
    assert_eq!(first.kept.len(), 1, "the worktree lock prevents removal");
    let other: [(&str, &str); 1] = [("refs/heads/other", tip.as_str())];
    let locked: LandedSweep = sweep_with_recorded_candidates(&landed, &other, table.as_path());
    assert_eq!(locked.kept.len(), 1, "the lock still holds on retry");
    std::fs::remove_file(lock.as_path()).expect("the user released the lock");
    git(
        landed.worktree.as_path(),
        &["commit", "--quiet", "--allow-empty", "--message=new work"],
    );
    let next: String = head_of(landed.worktree.as_path());
    assert_ne!(next, tip, "the user advanced the branch");
    let changed: LandedSweep = sweep_with_recorded_candidates(&landed, &other, table.as_path());
    assert!(changed.removed.is_empty() && changed.handed_over.is_empty());
    assert_eq!(changed.kept.len(), 1);
    assert!(changed.kept[0].why.contains("moved"));
    let said: String = said_of(&changed);
    assert!(said.contains("landed on main earlier"), "{said}");
    assert!(said.contains("has moved since"), "{said}");
    assert!(!said.contains("is now on"), "{said}");
    assert!(!said.contains("this merge landed it"), "{said}");
    assert_eq!(head_of(landed.worktree.as_path()), next);
    let later: LandedSweep = sweep_with_recorded_candidates(&landed, &other, table.as_path());
    assert!(later.kept.is_empty() && later.handed_over.is_empty() && later.removed.is_empty());
    assert_eq!(head_of(landed.worktree.as_path()), next);
    remove(landed.root.as_path());
}

/// The lines a person reads about one sweep.
fn said_of(sweep: &LandedSweep) -> String {
    return crate::extra_working_folders_for_one_project::making_a_worktree_quickly::worktree_landed_sweep_notice::landed_sweep_lines(sweep).join("\n");
}

/// What:
///  Record the actual merge that justifies a future removal.
/// Why:
///  A fixture cannot demonstrate that the original destination still contains
///  the candidate just by listing that candidate in the service request.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// git(fixture.main, ['merge', '--ff-only', 'feature']);
/// ```
fn merge_for_retry(landed: &Landed) {
    git(
        landed.main.as_path(),
        &["merge", "--quiet", "--ff-only", "feature"],
    );
}

/// What:
///  A kept worktree stays when the original destination loses the merge.
/// Why:
///  The source branch,
///  checkout and recorded tip can all look unchanged
///  after somebody undoes the merge on the other branch.
#[test]
fn a_kept_worktree_is_not_removed_after_the_landing_was_undone() {
    let landed: Landed =
        a_repository_with_a_worktree_and_ignore_rules("kept-after-undone-landing", ".env\n");
    let before: String = head_of(landed.main.as_path());
    merge_for_retry(&landed);
    let tip: String = head_of(landed.worktree.as_path());
    assert_ne!(tip, before);
    assert_eq!(head_of(landed.main.as_path()), tip);
    record(landed.common.as_path(), landed.worktree.as_path()).expect("the add record");
    let draft: PathBuf = landed.worktree.join(".env");
    std::fs::write(&draft, b"new files keep a landed worktree\n").expect("an ignored file");
    let table: PathBuf = an_empty_process_table(landed.root.as_path());
    let first: LandedSweep = sweep_with_recorded_candidates(
        &landed,
        &[("refs/heads/feature", tip.as_str())],
        table.as_path(),
    );
    assert_eq!(first.kept.len(), 1);
    std::fs::remove_file(&draft).expect("the user saved the draft elsewhere");
    git(landed.main.as_path(), &["reset", "--soft", before.as_str()]);
    let later: LandedSweep = sweep_with_recorded_candidates(
        &landed,
        &[("refs/heads/other", before.as_str())],
        table.as_path(),
    );
    assert!(
        later.removed.is_empty() && later.handed_over.is_empty(),
        "the destination no longer includes the commit: {later:?}"
    );
    assert_eq!(later.kept.len(), 1);
    assert!(later.kept[0].why.contains("main"), "{later:?}");
    let said: String = said_of(&later);
    assert!(said.contains("landed on main earlier"), "{said}");
    assert!(said.contains("no longer contains"), "{said}");
    assert!(!said.contains("is now on"), "{said}");
    assert_eq!(head_of(landed.worktree.as_path()), tip);
    remove(landed.root.as_path());
}

/// A transient detachment must not permanently cancel a retry.
#[test]
fn a_kept_worktree_is_reconsidered_after_a_temporary_detachment() {
    let landed: Landed =
        a_repository_with_a_worktree_and_ignore_rules("kept-after-detach", ".env\n");
    merge_for_retry(&landed);
    record(landed.common.as_path(), landed.worktree.as_path()).expect("the add record");
    let draft: PathBuf = landed.worktree.join(".env");
    std::fs::write(&draft, b"not yet done\n").expect("an ignored file");
    let tip: String = head_of(landed.worktree.as_path());
    let table: PathBuf = an_empty_process_table(landed.root.as_path());
    let first: LandedSweep = sweep_with_recorded_candidates(
        &landed,
        &[("refs/heads/feature", tip.as_str())],
        table.as_path(),
    );
    assert_eq!(first.kept.len(), 1);
    std::fs::remove_file(&draft).expect("the ignored file no longer blocks removal");
    git(
        landed.worktree.as_path(),
        &["switch", "--quiet", "--detach"],
    );
    let sweep_again = || {
        return sweep_with_recorded_candidates(
            &landed,
            &[("refs/heads/other", tip.as_str())],
            table.as_path(),
        );
    };
    let detached: LandedSweep = sweep_again();
    assert!(detached.handed_over.is_empty() && detached.removed.is_empty());
    assert_eq!(detached.kept.len(), 1);
    git(landed.worktree.as_path(), &["switch", "--quiet", "feature"]);
    let back: LandedSweep = sweep_again();
    assert!(
        !back.removed.is_empty() || !back.handed_over.is_empty(),
        "the restored branch must still get a retry: {back:?}"
    );
    remove(landed.root.as_path());
}

/// The merge can be undone after a clean sweep and before its service runs.
/// A queued retry must still find the original tip on its destination.
#[test]
fn the_service_keeps_a_worktree_after_the_destination_lost_the_landing() {
    let landed: Landed = a_repository_with_a_worktree("kept-after-service-rewind");
    let before = head_of(landed.main.as_path());
    merge_for_retry(&landed);
    record(landed.common.as_path(), landed.worktree.as_path()).expect("creation record");
    let tip: String = head_of(landed.worktree.as_path());
    let table: PathBuf = an_empty_process_table(landed.root.as_path());
    // A file an hour ahead of the index can never prove anything, so this worktree is always handed over.
    make_the_worktree_unproven(landed.worktree.as_path());
    let queued: LandedSweep = sweep_with_recorded_candidates(
        &landed,
        &[("refs/heads/feature", tip.as_str())],
        table.as_path(),
    );
    assert_eq!(queued.handed_over.len(), 1);
    git(landed.main.as_path(), &["reset", "--soft", before.as_str()]);
    // A sweep can retire the shared retry while the service still has its request.
    forget_kept(&landed.common, &landed.worktree);
    let verdicts = let_the_service_finish(&queued, &landed);
    assert!(
        matches!(verdicts.as_slice(), [Verdict::Failed(_)]),
        "the service must refuse to remove a worktree whose merge was undone: {verdicts:?}"
    );
    assert_eq!(head_of(landed.worktree.as_path()), tip);
    remove(landed.root.as_path());
}

/// An older queued sweep cannot infer a landing from an unchanged source
/// after the destination has moved away from the merge.
#[test]
fn a_delayed_sweep_keeps_a_worktree_if_the_recorded_landing_was_undone() {
    let landed = a_repository_with_a_worktree("delayed-sweep-undo");
    let before = head_of(&landed.main);
    merge_for_retry(&landed);
    record(&landed.common, &landed.worktree).expect("creation record");
    let tip = head_of(&landed.worktree);
    let table = an_empty_process_table(&landed.root);
    git(&landed.main, &["reset", "--soft", &before]);
    let sweep =
        sweep_with_recorded_candidates(&landed, &[("refs/heads/feature", tip.as_str())], &table);
    assert!(
        sweep.removed.is_empty() && sweep.handed_over.is_empty(),
        "{sweep:?}"
    );
    assert_eq!(head_of(&landed.worktree), tip);
    remove(&landed.root);
}

/// The hand-over of a landed worktree whose fast removal wrote the deletion record and then could neither hand over nor destroy its subvolume writes no second line for the same entries.
/// Why:
///  The service records what Git is about to delete from the same worktree,
///  and that first attempt already named the unchanged entries before anything went.
///  A duplicate line would say the same removal named its entries twice.
#[test]
fn a_landed_hand_over_does_not_repeat_the_deletion_record_a_failed_destroy_attempt_wrote() {
    let landed: Landed =
        a_repository_with_a_worktree_and_ignore_rules("landed-deletion-record-retry", ".env\n");
    let secret: &[u8] = b"SECRET=1\n";
    std::fs::write(landed.main.join(".env"), secret).expect("the source worktree's ignored file");
    std::fs::write(landed.worktree.join(".env"), secret)
        .expect("the handed-over worktree's ignored file");
    record(landed.common.as_path(), landed.worktree.as_path())
        .expect("the record of a worktree this program made");
    let registered_before: RegisteredBefore = registrations_now(&landed);
    let registered: Vec<RegisteredWorktree> =
        registered_worktrees(landed.common.as_path()).expect("the registrations the sweep read");
    let outer: RegisteredWorktree = registered
        .iter()
        .find(|one| return one.worktree == landed.worktree)
        .expect("the registration of the worktree this program made")
        .clone();
    let context: crate::waits_logs_names_and_checksums_used_everywhere::the_hooks_off_arguments_and_the_request_and_reply_of_one_git_run::transaction_git_request_and_reply_types::GitContext =
        git_context();
    let table: PathBuf = an_empty_process_table(landed.root.as_path());
    let place: LandedPlace<'_> = place_of(
        &landed,
        &context,
        &registered_before,
        table.as_path(),
        landed.common.as_path(),
    );
    let stand: RefusingHandOverAndDestroy = RefusingHandOverAndDestroy;
    let examined: Examined = examine_and_remove(
        &place,
        &no_service_answers,
        &outer,
        registered.as_slice(),
        &stand,
        None,
    );
    let Examined::Handed(item) = examined else {
        panic!("the failed fast removal hands the worktree over");
    };
    let log: PathBuf = landed.common.join(
        crate::extra_working_folders_for_one_project::removing_a_linked_worktree::worktree_removal_deletions::DELETIONS_LOG,
    );
    let first: String =
        std::fs::read_to_string(log.as_path()).expect("the failed fast removal wrote the record");
    assert_eq!(
        first.lines().count(),
        1,
        "the failed fast removal writes one line for the one ignored entry: {first}"
    );
    let parsed: serde_json::Value = serde_json::from_str(first.lines().next().expect("one line"))
        .expect("the deletion line is JSON");
    assert_eq!(parsed["takes"].as_str(), Some(".env"));
    assert_eq!(parsed["worktree"].as_str(), landed.worktree.to_str());
    assert_eq!(
        crate::extra_working_folders_for_one_project::removing_a_linked_worktree::worktree_remove_hand_over_service_removal::delete_subvolume_of_with(
            Some(&git_context()),
            &item,
            table.as_path()
        ),
        Verdict::Done,
        "the service removes the worktree the handed-over record names"
    );
    assert!(!landed.worktree.exists(), "the worktree directory is gone");
    let after: String =
        std::fs::read_to_string(log.as_path()).expect("the deletion record still stands");
    assert_eq!(
        after.lines().count(),
        1,
        "the service does not write the same unchanged entries a second time: {after}"
    );
    remove(landed.root.as_path());
}

/// A stand-in for the kernel whose subvolume hand-over and destroy both refuse.
/// Why:
///  A landed removal reaches the recorded fallback only when both the rename aside and the destroy in place fail,
///  and the fixture cannot make a real btrfs call fail on demand.
struct RefusingHandOverAndDestroy;

impl RemoveOperations for RefusingHandOverAndDestroy {
    fn is_subvolume_root(
        &self,
        _path: &Path,
    ) -> bool {
        return true;
    }

    fn removal_allowed(
        &self,
        _path: &Path,
    ) -> bool {
        return true;
    }

    fn check_clean(
        &self,
        _request: &RemoveRequest<'_>,
        _admin: &Path,
        _common_dir: &Path,
    ) -> Result<(), String> {
        return Ok(());
    }

    fn destroy(
        &self,
        _held: &HeldDirectories,
    ) -> Result<(), String> {
        return Err(String::from("a control's destroy refusal"));
    }

    fn hand_over(
        &self,
        _context: &crate::waits_logs_names_and_checksums_used_everywhere::the_hooks_off_arguments_and_the_request_and_reply_of_one_git_run::transaction_git_request_and_reply_types::GitContext,
        _common_dir: &Path,
        _held: &HeldDirectories,
        _target: &Path,
        _registration: &std::ffi::OsStr,
    ) -> Result<(), String> {
        return Err(String::from("a control's hand-over refusal"));
    }
}

/// What:
///  A service cleaning up an add interrupted before the index exists gets the same
///  entry evidence as a landed sweep if a failed destroy hands the work to Git.
/// Why:
///  A second failure starting Git leaves a retry of this very request.
///  It must recognize the ignored entries it already named even without a landing check.
#[test]
fn a_cut_off_add_returns_the_record_to_the_service_after_a_failed_destroy() {
    use crate::extra_working_folders_for_one_project::removing_a_linked_worktree::worktree_remove_outcome::RemoveOutcome;
    use crate::extra_working_folders_for_one_project::removing_a_linked_worktree::worktree_remove_when_every_condition_holds::remove_with;
    use crate::running_the_real_git_program::the_repository_locations_and_worktree_command_plans_of_one_command::worktree_command_facts::RemovePlan;
    let made = a_repository_with_a_worktree_and_ignore_rules("service-cut-off-retry", ".env\n");
    let registration = registered_worktrees(&made.common)
        .expect("registered worktrees")
        .into_iter()
        .find(|one| return one.worktree == made.worktree)
        .expect("the created worktree");
    std::fs::remove_file(registration.admin.join("index")).expect("simulate the interrupted add");
    std::fs::write(made.worktree.join(".env"), b"ignored\n").expect("ignored entry");
    let context = git_context();
    let plan = RemovePlan {
        target: made.worktree.clone(),
        operand: made.worktree.as_os_str().to_os_string(),
        force: false,
    };
    let request = RemoveRequest {
        context: &context,
        plan: &plan,
        common_dir: &made.common,
        last_look: None,
        remote_fetch_is_no_reason: false,
    };
    let outcome = remove_with(&RefusingHandOverAndDestroy, &request);
    assert!(
        matches!(outcome, RemoveOutcome::LeftToGitAfterRecording(Some(_))),
        "the service must be able to recognize the same entries on retry: {outcome:?}"
    );
    assert!(made.worktree.join(".env").is_file());
    remove(&made.root);
}

/// What:
///  A repository whose feature branch landed,
///  a process table holding one process inside the linked worktree,
///  and the queued landed-sweep record for that merge.
/// Why:
///  Every control of the service's user-namespace answer starts from the same state,
///  where judging as today keeps the worktree and leaves the notice naming the holder.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const { landed, table, item } = aLandedSweepWithAHolderInTheWorktree(name);
/// ```
fn a_landed_sweep_with_a_holder_in_the_worktree(
    name: &str
) -> (Landed, PathBuf, crate::a_hidden_copy_of_git_data_for_preparing_commits::keeping_the_queue_of_work_a_landed_commit_leaves::work_item_record::WorkItem){
    // What: the repository whose linked worktree holds a landed commit.
    // Why:  the sweep record names its branch and tip.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const landed = aRepositoryWithAWorktree(name);
    // ```
    let landed: Landed = a_repository_with_a_worktree(name);
    record(landed.common.as_path(), landed.worktree.as_path())
        .expect("the record of a worktree this program made");
    // What: the process table with the one process standing in the linked worktree.
    // Why:  a service that judges the worktree keeps it and names this process.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const table = aTableWithOneProcess(landed, 4242, landed.worktree);
    // ```
    let table: PathBuf = a_table_with_one_process(&landed, 4242, Some(landed.worktree.as_path()));
    let before: String = head_of(landed.main.as_path());
    let registered_before: RegisteredBefore = registrations_now(&landed);
    git(
        landed.main.as_path(),
        &[
            "merge",
            "--quiet",
            "--no-ff",
            "--message=land the feature",
            "feature",
        ],
    );
    let after: String = head_of(landed.main.as_path());
    let tip: String = head_of(landed.worktree.as_path());
    let record = crate::extra_working_folders_for_one_project::making_a_worktree_quickly::worktree_landed_sweep_record::LandedSweepRecord {
        landed_branch: String::from("main"),
        before,
        after,
        source_root: Some(landed.main.clone()),
        candidates: vec![crate::extra_working_folders_for_one_project::making_a_worktree_quickly::worktree_landed_sweep_record::LandedCandidate {
            reference: String::from("refs/heads/feature"),
            tip,
            kept_reason: None,
        }],
        registered_before: registered_before.admins(),
    };
    let item = crate::extra_working_folders_for_one_project::making_a_worktree_quickly::worktree_landed_sweep_record::record_sweep(
        landed.common.as_path(),
        &record,
    )
    .expect("the landed sweep record and its queued item");
    return (landed, table, item);
}

/// The link a process in another user namespace than the first one reads for its own.
const ANOTHER_USER_NAMESPACE: &str = "user:[4026532392]";

/// What:
///  A service in another user namespace keeps the landed worktree whose process it sees,
///  and names that process in the kept notice.
/// Why:
///  The process table the service reads shows the process in the worktree,
///  and evidence that a program uses the folder keeps it wherever the service stands.
#[test]
fn another_user_namespace_keeps_the_landed_worktree_with_the_visible_process_named() {
    let (landed, table, item) =
        a_landed_sweep_with_a_holder_in_the_worktree("landed-another-user-namespace");
    std::fs::create_dir_all(table.join("self").join("ns")).expect("the namespace folder");
    std::os::unix::fs::symlink(
        ANOTHER_USER_NAMESPACE,
        table.join("self").join("ns").join("user"),
    )
    .expect("the namespace link of another namespace");
    let verdict = crate::the_background_commit_helper::after_commit_work_of_the_service::service_work_landed_sweep::handle_landed_sweep(
        Some(&git_context()),
        &item,
        table.as_path(),
    );
    assert_eq!(verdict, Verdict::Done, "{verdict:?}");
    assert!(landed.worktree.exists(), "the held worktree stays");
    let kept: Vec<String> = shown_notices(
        crate::extra_working_folders_for_one_project::filling_one_worktree_from_the_whole_source_and_reading_the_worktrees_already_there::worktree_kept_notices::kept_worktree_notices(
            landed.common.as_path(),
        ),
    );
    assert_eq!(kept.len(), 1, "the process kept and was named: {kept:?}");
    assert!(
        kept[0].contains("process 4242 is working in it"),
        "the notice names the holder: {}",
        kept[0]
    );
    remove(landed.root.as_path());
}

/// What:
///  A service keeps the landed worktree whose process its table shows,
///  and names that process in the kept notice.
/// Why:
///  A visible process working in the folder is evidence that keeps it.
#[test]
fn a_service_removes_the_landed_worktree_of_a_clean_repository() {
    let (landed, table, item) =
        a_landed_sweep_with_a_holder_in_the_worktree("landed-first-user-namespace");
    let verdict = crate::the_background_commit_helper::after_commit_work_of_the_service::service_work_landed_sweep::handle_landed_sweep(
        Some(&git_context()),
        &item,
        table.as_path(),
    );
    assert_eq!(verdict, Verdict::Done, "the sweep finished as today");
    let kept: Vec<String> = shown_notices(
        crate::extra_working_folders_for_one_project::filling_one_worktree_from_the_whole_source_and_reading_the_worktrees_already_there::worktree_kept_notices::kept_worktree_notices(
            landed.common.as_path(),
        ),
    );
    assert_eq!(
        kept.len(),
        1,
        "the sweep kept and named the worktree: {kept:?}"
    );
    assert!(
        kept[0].contains("process 4242 is working in it"),
        "the notice names the holder as today: {}",
        kept[0]
    );
    assert!(landed.worktree.exists(), "the held worktree stays");
    remove(landed.root.as_path());
}

/// What:
///  A service whose namespace link cannot be read still keeps the landed worktree
///  whose process the table shows,
///  and names that process.
/// Why:
///  The namespace answer no longer stops the removal;
///  the table's visible process is evidence that keeps the worktree.
#[test]
fn a_service_without_a_namespace_link_keeps_the_landed_worktree_with_the_visible_process_named() {
    let (landed, table, item) =
        a_landed_sweep_with_a_holder_in_the_worktree("landed-unreadable-user-namespace");
    let verdict = crate::the_background_commit_helper::after_commit_work_of_the_service::service_work_landed_sweep::handle_landed_sweep(
        Some(&git_context()),
        &item,
        table.as_path(),
    );
    assert_eq!(verdict, Verdict::Done, "{verdict:?}");
    assert!(landed.worktree.exists(), "the held worktree stays");
    let kept: Vec<String> = shown_notices(
        crate::extra_working_folders_for_one_project::filling_one_worktree_from_the_whole_source_and_reading_the_worktrees_already_there::worktree_kept_notices::kept_worktree_notices(
            landed.common.as_path(),
        ),
    );
    assert_eq!(kept.len(), 1, "the process kept and was named: {kept:?}");
    assert!(
        kept[0].contains("process 4242 is working in it"),
        "the notice names the holder: {}",
        kept[0]
    );
    remove(landed.root.as_path());
}

/// What:
///  A repository where `integration` was made from `main`,
///  `feature` was made from `integration` in a linked worktree that this program made,
///  `topic` was made from `feature`,
///  and `integration` and `topic` both hold `feature`'s commit.
/// Why:
///  `integration` is where `feature`'s work landed,
///  and `topic` only took its base's state (issue 7271).
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const landed = aFeatureWithABaseAndABranchMadeFromIt(name);
/// ```
fn a_feature_between_a_base_and_a_branch_made_from_it(name: &str) -> Landed {
    monochromatic_git_policy_test_fixtures::the_fixtures_a_git_policy_test_starts::the_statements_of_the_run::the_run_states_this();
    let root: PathBuf = fixture(name);
    let main: PathBuf = repository(root.as_path(), "main");
    let worktree: PathBuf = root.join("worktree");
    git(main.as_path(), &["branch", "integration", "main"]);
    git(
        main.as_path(),
        &[
            "worktree",
            "add",
            "--quiet",
            "-b",
            "feature",
            worktree.to_str().expect("a UTF-8 fixture path"),
            "integration",
        ],
    );
    git(
        worktree.as_path(),
        &[
            "commit",
            "--quiet",
            "--allow-empty",
            "--message=the feature work",
        ],
    );
    git(main.as_path(), &["branch", "topic", "feature"]);
    // Moving the reference is what a merge leaves behind: both branches hold the feature's commit.
    git(
        main.as_path(),
        &["branch", "--force", "integration", "feature"],
    );
    let common: PathBuf = main.join(".git");
    record(common.as_path(), worktree.as_path())
        .expect("the record of a worktree this program made");
    return Landed {
        root,
        main,
        common,
        worktree,
    };
}

/// What:
///  The kept-worktree record an earlier sweep wrote for `feature`'s worktree,
///  naming `destination`.
/// Why:
///  A later sweep and a queued removal both act on such a record.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// keptFeature(landed, 'integration')
/// ```
fn kept_feature(
    landed: &Landed,
    destination: &str,
) -> crate::extra_working_folders_for_one_project::removing_a_linked_worktree::worktree_branch_tips_merged_into_a_destination::RememberedKept{
    let registration: PathBuf = admin_of(landed.worktree.as_path());
    let identity: String = crate::extra_working_folders_for_one_project::removing_a_linked_worktree::worktree_remove_hand_over_records_beside_the_registration::identity_standing_there(
        landed.worktree.as_path(),
        registration.as_path(),
    )
    .expect("the identity of the worktree");
    return crate::extra_working_folders_for_one_project::removing_a_linked_worktree::worktree_branch_tips_merged_into_a_destination::RememberedKept {
        worktree: landed.worktree.clone(),
        registration,
        identity,
        branch: String::from("refs/heads/feature"),
        destination: String::from(destination),
        tip: head_of(landed.worktree.as_path()).trim().to_string(),
        landed_commit: None,
        source_root: Some(landed.main.clone()),
        notice: None,
        tip_kept_reason: None,
    };
}

/// A later sweep of a merge into `main` that brought in a branch with no worktree,
/// which is what makes it try the kept worktrees again.
fn a_later_sweep_on_main(landed: &Landed) -> LandedSweep {
    git(landed.main.as_path(), &["branch", "other", "main"]);
    let other_tip: String = head_of(landed.main.as_path());
    let table: PathBuf = an_empty_process_table(landed.root.as_path());
    return sweep_with_recorded_candidates(
        landed,
        &[("refs/heads/other", other_tip.trim())],
        table.as_path(),
    );
}

/// A removal tried again by a later sweep names the branch the work landed on,
/// which is not the branch that later merge ran in.
#[test]
fn one_retry_pass_reads_the_finished_branches_once_for_many_remembered_worktrees() {
    monochromatic_git_policy_test_fixtures::the_fixtures_a_git_policy_test_starts::the_statements_of_the_run::the_run_states_this();
    let root: PathBuf = fixture("landed-retry-finished-branches-once");
    let main: PathBuf = repository(root.as_path(), "main");
    commit_file_in(main.as_path(), "README.md", "# fixture\n");
    let ignore: PathBuf = main.join(".gitignore");
    std::fs::write(ignore.as_path(), b".env\n").expect("the ignore rule");
    age(ignore.as_path());
    git(main.as_path(), &["add", "--", ".gitignore"]);
    git(main.as_path(), &["commit", "--quiet", "--message=ignore"]);
    let common: PathBuf = main.join(".git");
    let count: usize = 3;
    let mut worktrees: Vec<PathBuf> = Vec::new();
    let mut tips: Vec<String> = Vec::new();
    for index in 0..count {
        let branch: String = format!("feature-{index}");
        let worktree: PathBuf = root.join(branch.as_str());
        git(
            main.as_path(),
            &[
                "worktree",
                "add",
                "--quiet",
                "-b",
                branch.as_str(),
                worktree.to_str().expect("a UTF-8 fixture path"),
                "main",
            ],
        );
        commit_file_in(worktree.as_path(), "file.txt", "work\n");
        record(common.as_path(), worktree.as_path()).expect("the wrapper's record");
        std::fs::write(worktree.join(".env").as_path(), b"A=1\n").expect("the ignored file");
        tips.push(head_of(worktree.as_path()).trim().to_string());
        worktrees.push(worktree);
    }
    for index in 0..count {
        let branch: String = format!("feature-{index}");
        git(
            main.as_path(),
            &[
                "merge",
                "--quiet",
                "--no-ff",
                "--message=land",
                branch.as_str(),
            ],
        );
    }
    git(main.as_path(), &["branch", "other", "main"]);
    let other_tip: String = head_of(main.as_path()).trim().to_string();
    let table: PathBuf = an_empty_process_table(root.as_path());
    let record_kept = |worktree: &Path, index: usize| {
        let registration: PathBuf = admin_of(worktree);
        let identity: String = crate::extra_working_folders_for_one_project::removing_a_linked_worktree::worktree_remove_hand_over_records_beside_the_registration::identity_standing_there(
            worktree,
            registration.as_path(),
        )
        .expect("the identity");
        crate::extra_working_folders_for_one_project::removing_a_linked_worktree::worktree_landed_kept_retry::remember_kept(
            common.as_path(),
            &crate::extra_working_folders_for_one_project::removing_a_linked_worktree::worktree_branch_tips_merged_into_a_destination::RememberedKept {
                worktree: worktree.to_path_buf(),
                registration,
                identity,
                branch: format!("refs/heads/feature-{index}"),
                destination: String::from("main"),
                tip: tips[index].clone(),
                landed_commit: Some(other_tip.clone()),
                source_root: Some(main.clone()),
                notice: None,
                tip_kept_reason: None,
            },
        )
        .expect("the retry record");
    };
    record_kept(worktrees[0].as_path(), 0);
    let (context, log) =
        crate::the_real_git_and_the_stand_ins_a_control_starts::recording_git::recording_context(
            root.as_path(),
        );
    let registered_before: RegisteredBefore = registrations_now(&Landed {
        root: root.clone(),
        main: main.clone(),
        common: common.clone(),
        worktree: worktrees[0].clone(),
    });
    let landed = Landed {
        root: root.clone(),
        main: main.clone(),
        common: common.clone(),
        worktree: worktrees[0].clone(),
    };
    let sweep_with_context = |with_context: &crate::waits_logs_names_and_checksums_used_everywhere::the_hooks_off_arguments_and_the_request_and_reply_of_one_git_run::transaction_git_request_and_reply_types::GitContext| {
        let record = crate::extra_working_folders_for_one_project::making_a_worktree_quickly::worktree_landed_sweep_record::LandedSweepRecord {
            landed_branch: String::from("main"),
            before: other_tip.clone(),
            after: other_tip.clone(),
            source_root: Some(main.clone()),
            candidates: vec![crate::extra_working_folders_for_one_project::making_a_worktree_quickly::worktree_landed_sweep_record::LandedCandidate {
                reference: String::from("refs/heads/other"),
                tip: other_tip.clone(),
                kept_reason: None,
            }],
            registered_before: registered_before.admins(),
        };
        let place: LandedPlace<'_> = place_of(&landed, with_context, &registered_before, table.as_path(), common.as_path());
        return sweep_landed_worktrees_for_record(&place, &record, &LandedSweepControl::none(), None);
    };
    let _first: LandedSweep = sweep_with_context(&context);
    let starts_one: usize =
        crate::the_real_git_and_the_stand_ins_a_control_starts::recording_git::recorded_starts(
            log.as_path(),
        )
        .iter()
        .filter(|line| return line.contains("for-each-ref --merged"))
        .count();
    for (index, worktree) in worktrees.iter().enumerate().skip(1) {
        record_kept(worktree.as_path(), index);
    }
    let _cleared = std::fs::remove_file(log.as_path());
    let _many: LandedSweep = sweep_with_context(&context);
    let starts_many: usize =
        crate::the_real_git_and_the_stand_ins_a_control_starts::recording_git::recorded_starts(
            log.as_path(),
        )
        .iter()
        .filter(|line| return line.contains("for-each-ref --merged"))
        .count();
    assert!(
        starts_one > 0,
        "the first pass asked which branches finished"
    );
    // Each remembered worktree asks landing_still_stands twice: before its files are read, and again after that,
    // because the reading can take minutes and the branch can move meanwhile. The finished-branches pair is cached.
    let asked_for_each_worktree: usize = 2;
    assert_eq!(
        starts_many,
        starts_one + asked_for_each_worktree * (count - 1),
        "the pass asks the finished-branches question once for one destination, not once per remembered worktree"
    );
    remove(root.as_path());
}

#[test]
fn a_kept_worktree_tried_again_names_the_branch_its_work_landed_on() {
    let landed: Landed =
        a_feature_between_a_base_and_a_branch_made_from_it("landed-retry-names-the-destination");
    crate::extra_working_folders_for_one_project::removing_a_linked_worktree::worktree_landed_kept_retry::remember_kept(
        landed.common.as_path(),
        &kept_feature(&landed, "integration"),
    )
    .expect("the record of the kept worktree");
    let later: LandedSweep = a_later_sweep_on_main(&landed);
    assert_eq!(
        later.handed_over.len() + later.removed.len(),
        1,
        "the retry removes it: {later:?}"
    );
    let said: String = crate::extra_working_folders_for_one_project::making_a_worktree_quickly::worktree_landed_sweep_notice::landed_sweep_lines(&later).join("\n");
    assert!(said.contains("is now on integration"), "{said}");
    assert!(!said.contains("is now on main"), "{said}");
    remove(landed.root.as_path());
}

/// A record an earlier release wrote for a base that a branch made from it was brought up to date with
/// removes nothing and is dropped.
#[test]
fn a_kept_record_of_a_base_brought_into_a_branch_made_from_it_is_dropped() {
    let landed: Landed =
        a_feature_between_a_base_and_a_branch_made_from_it("landed-retry-base-record");
    crate::extra_working_folders_for_one_project::removing_a_linked_worktree::worktree_landed_kept_retry::remember_kept(
        landed.common.as_path(),
        &kept_feature(&landed, "topic"),
    )
    .expect("the record of the kept worktree");
    let later: LandedSweep = a_later_sweep_on_main(&landed);
    assert!(
        later.handed_over.is_empty() && later.removed.is_empty() && landed.worktree.is_dir(),
        "the base stays: {later:?}"
    );
    assert!(
        crate::extra_working_folders_for_one_project::removing_a_linked_worktree::worktree_landed_kept_retry::remembered_kept(
            landed.common.as_path()
        )
        .is_empty(),
        "and nothing tries it again"
    );
    remove(landed.root.as_path());
}

/// A removal queued on such a record is refused when the service looks again.
#[test]
fn a_queued_removal_of_a_base_brought_into_a_branch_made_from_it_is_refused() {
    let landed: Landed =
        a_feature_between_a_base_and_a_branch_made_from_it("landed-queued-base-record");
    let registration: PathBuf = admin_of(landed.worktree.as_path());
    for (destination, stands) in [("integration", true), ("topic", false)] {
        crate::extra_working_folders_for_one_project::removing_a_linked_worktree::worktree_landed_kept_retry::remember_kept(
            registration.as_path(),
            &kept_feature(&landed, destination),
        )
        .expect("the proof beside the registration");
        let checked: Result<(), String> = crate::extra_working_folders_for_one_project::removing_a_linked_worktree::worktree_landed_kept_retry_queued_landing::check_queued_landing(
            &git_context(),
            landed.common.as_path(),
            landed.worktree.as_path(),
            registration.as_path(),
        );
        assert_eq!(checked.is_ok(), stands, "{destination}: {checked:?}");
    }
    remove(landed.root.as_path());
}

/// A sweep record an earlier release wrote,
/// listing the base of the branch the merge ran in,
/// examines nothing;
/// the same candidate recorded for `integration` is examined.
#[test]
fn a_sweep_record_listing_a_base_of_the_receiving_branch_examines_nothing() {
    let landed: Landed =
        a_feature_between_a_base_and_a_branch_made_from_it("landed-record-lists-a-base");
    let tip: String = head_of(landed.worktree.as_path()).trim().to_string();
    let registered_before: RegisteredBefore = registrations_now(&landed);
    for (receiving, examined) in [("topic", 0), ("integration", 1)] {
        let table: PathBuf = an_empty_process_table(landed.root.as_path());
        let context = git_context();
        let place: LandedPlace<'_> = place_of(
            &landed,
            &context,
            &registered_before,
            table.as_path(),
            landed.common.as_path(),
        );
        let sweep: LandedSweep = sweep_landed_worktrees_for_record(
            &place,
            &crate::extra_working_folders_for_one_project::making_a_worktree_quickly::worktree_landed_sweep_record::LandedSweepRecord {
                landed_branch: String::from(receiving),
                before: head_of(landed.main.as_path()),
                after: head_of(landed.main.as_path()),
                source_root: Some(landed.main.clone()),
                candidates: vec![crate::extra_working_folders_for_one_project::making_a_worktree_quickly::worktree_landed_sweep_record::LandedCandidate {
                    reference: String::from("refs/heads/feature"),
                    tip: tip.clone(),
                    kept_reason: None,
                }],
                registered_before: registered_before.admins(),
            },
            &LandedSweepControl::none(),
            None,
        );
        assert_eq!(
            sweep.handed_over.len() + sweep.removed.len() + sweep.kept.len(),
            examined,
            "{receiving}: {sweep:?}"
        );
    }
    remove(landed.root.as_path());
}

/// One merge that lands several branches at once,
/// some of them bases of others.
#[test]
fn one_merge_of_several_branches_lands_only_what_was_made_for_the_receiving_one() {
    monochromatic_git_policy_test_fixtures::the_fixtures_a_git_policy_test_starts::the_statements_of_the_run::the_run_states_this();
    let root: PathBuf = fixture("landed-several-at-once");
    let main: PathBuf = repository(root.as_path(), "main");
    let commit_on = |branch: &str, from: &str| {
        git(
            main.as_path(),
            &["switch", "--quiet", "--create", branch, from],
        );
        std::fs::write(main.join(branch), branch).expect("a file of the branch");
        git(main.as_path(), &["add", "--", branch]);
        git(main.as_path(), &["commit", "--quiet", "--message=work"]);
    };
    commit_on("integration", "main");
    commit_on("lower", "integration");
    commit_on("upper", "lower");
    commit_on("elsewhere", "main");
    commit_on("receiver", "main");
    let landed_by = |receiving: &str, merged: &[&str]| -> Vec<String> {
        git(main.as_path(), &["switch", "--quiet", receiving]);
        let before: String = head_of(main.as_path()).trim().to_string();
        let mut arguments: Vec<&str> = vec!["merge", "--quiet", "--no-ff", "--message=land"];
        arguments.extend_from_slice(merged);
        git(main.as_path(), arguments.as_slice());
        let now: String = head_of(main.as_path()).trim().to_string();
        let common: PathBuf = main.join(".git");
        let context = git_context();
        let lineage = Lineage::read(&context, common.as_path());
        let found = crate::extra_working_folders_for_one_project::making_a_worktree_quickly::worktree_landed_removal_landed_branches::candidates_landed_by_merge(
            &context,
            main.as_path(),
            common.as_path(),
            before.as_str(),
            now.as_str(),
            receiving,
            &lineage,
        )
        .expect("the landed branches");
        // Put the branch back, so each case starts from the same graph.
        git(
            main.as_path(),
            &["reset", "--quiet", "--hard", before.as_str()],
        );
        return found.into_iter().map(|one| return one.reference).collect();
    };
    // The main checkout stays on the receiving branch only while it merges; `main` is judged as its own branch.
    git(main.as_path(), &["switch", "--quiet", "main"]);
    assert_eq!(
        landed_by("main", &["upper", "elsewhere"]),
        [
            "refs/heads/elsewhere",
            "refs/heads/integration",
            "refs/heads/lower",
            "refs/heads/upper",
        ],
        "work landed on main lands whatever it was made from"
    );
    assert_eq!(
        landed_by("integration", &["upper", "elsewhere"]),
        ["refs/heads/lower", "refs/heads/upper"],
        "only the branches made for integration, through one another"
    );
    assert_eq!(
        landed_by("receiver", &["upper"]),
        Vec::<String>::new(),
        "nothing there was made for receiver"
    );
    remove(root.as_path());
}

/// What:
///  The bytes one sweep over three hundred landed branches takes,
///  with a main reflog of the measured size,
///  counted by the test's own counters.
/// Why:
///  The repository's main reflog is 2,285,957 bytes and a merge can land hundreds of branches;
///  the sweep asks the witness question of every landed branch beside every candidate.
///  A sweep that reads the main reflog again for every candidate reads hundreds of megabytes.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const before = takeBytesRead(); const opens = takeReads();
/// candidatesLandedByMerge(...);
/// console.log({ bytes: takeBytesRead() - before, opens: takeReads().length });
/// ```
#[test]
fn a_sweep_over_three_hundred_branches_reads_the_main_reflog_once() {
    let root: PathBuf = fixture("landed-three-hundred-reflogs");
    let main: PathBuf = repository(root.as_path(), "main");
    let common: PathBuf = main.join(".git");
    let base: String = head_of(main.as_path()).trim().to_string();
    let tree: String = git_text(main.as_path(), &["rev-parse", "HEAD^{tree}"]);
    let branch_count: usize = 300;
    let main_reflog_bytes: usize = 2_285_957;
    let zero: String = "0".repeat(40);
    let mut branch_tips: Vec<String> = Vec::new();
    let mut branch_reflog_total: u64 = 0;
    for index in 0..branch_count {
        let tip: String = git_text(
            main.as_path(),
            &[
                "commit-tree",
                tree.as_str(),
                "-p",
                base.as_str(),
                "-m",
                format!("work {index}").as_str(),
            ],
        );
        let branch: String = format!("refs/heads/landed-{index:03}");
        git(
            main.as_path(),
            &["update-ref", branch.as_str(), tip.as_str()],
        );
        let reflog: PathBuf = common
            .join("logs/refs/heads")
            .join(format!("landed-{index:03}"));
        let text: String = format!(
            "{zero} {base} Fixture <fixture@example.invalid> 1796410458 +0000\tbranch: Created from main\n{base} {tip} Fixture <fixture@example.invalid> 1796410459 +0000\tcommit: work\n"
        );
        std::fs::write(reflog.as_path(), text.as_bytes()).expect("the branch's reflog");
        branch_reflog_total += text.len() as u64;
        branch_tips.push(tip);
    }
    let mut parent_arguments: Vec<String> = vec![
        "commit-tree".to_owned(),
        tree.clone(),
        "-p".to_owned(),
        base.clone(),
    ];
    for tip in &branch_tips {
        parent_arguments.push("-p".to_owned());
        parent_arguments.push(tip.clone());
    }
    parent_arguments.push("-m".to_owned());
    parent_arguments.push("land".to_owned());
    let parent_arguments_refs: Vec<&str> = parent_arguments.iter().map(String::as_str).collect();
    let merge: String = git_text(main.as_path(), &parent_arguments_refs);
    git(
        main.as_path(),
        &["update-ref", "refs/heads/main", merge.as_str()],
    );
    let main_reflog: PathBuf = common.join("logs/refs/heads/main");
    let first_line: String = format!(
        "{zero} {base} Fixture <fixture@example.invalid> 1796410458 +0000\tcommit (initial): initial\n"
    );
    let filler_line: String = format!(
        "{base} {base} Fixture <fixture@example.invalid> 1796410459 +0000\tcommit: filler\n"
    );
    let mut main_text: String = first_line;
    while main_text.len() + filler_line.len() <= main_reflog_bytes {
        main_text.push_str(filler_line.as_str());
    }
    while main_text.len() < main_reflog_bytes {
        main_text.push('x');
    }
    std::fs::write(main_reflog.as_path(), main_text.as_bytes()).expect("the main reflog");
    let context = git_context();
    let _cleared_reads_300: Vec<PathBuf> = take_reads();
    let _cleared_bytes_300: u64 = take_bytes_read();
    let lineage: Lineage<'_> = Lineage::read(&context, common.as_path());
    let found = crate::extra_working_folders_for_one_project::making_a_worktree_quickly::worktree_landed_removal_landed_branches::candidates_landed_by_merge(
        &context,
        main.as_path(),
        common.as_path(),
        base.as_str(),
        merge.as_str(),
        "main",
        &lineage,
    )
    .expect("the landed branches");
    let reads: Vec<PathBuf> = take_reads();
    let bytes: u64 = take_bytes_read();
    assert_eq!(found.len(), branch_count, "every branch landed: {found:?}");
    let expected_limit: u64 =
        main_reflog_bytes as u64 + branch_reflog_total * 2 + 4096 * (branch_count as u64 + 2);
    eprintln!(
        "measurement: branches={branch_count} main_reflog_bytes={main_reflog_bytes} opens={} bytes={bytes}",
        reads.len()
    );
    assert!(
        bytes <= expected_limit,
        "one sweep took {bytes} bytes, which is more than the {expected_limit} a first-line sweep costs"
    );
    // Each candidate's witness question starts one Git program to ask whether its tip is an ancestor of
    // the value before its move, and that start reads the repository's commondir once.
    // The new opened file is that same `commondir` for one branch and for three hundred,
    // so the bound allows one commondir open for each branch beside the reflog reads of a remembering sweep.
    let branch_opens_limit: usize = 3 * branch_count + 4;
    assert!(
        reads.len() <= branch_opens_limit,
        "one sweep opened {} files, more than the {branch_opens_limit} a remembering sweep opens",
        reads.len()
    );
    remove(root.as_path());
}

/// What:
///  One sweep over several landed branches reads each branch's reflog at most twice:
///  once for its first line and once for its whole text.
/// Why:
///  Every candidate's witness question walks every landed branch,
///  so without a sweep's memory each branch's reflog was read once per candidate.
#[test]
fn one_sweep_reads_each_landed_branchs_reflog_without_repeating_it() {
    let root: PathBuf = fixture("landed-reflog-one-sweep");
    let main: PathBuf = repository(root.as_path(), "main");
    let branches: &[&str] = &["one", "two", "three", "four"];
    for branch in branches {
        git(
            main.as_path(),
            &["switch", "--quiet", "--create", branch, "main"],
        );
        std::fs::write(main.join(branch), branch).expect("a file of the branch");
        git(main.as_path(), &["add", "--", branch]);
        git(main.as_path(), &["commit", "--quiet", "--message=work"]);
    }
    git(main.as_path(), &["switch", "--quiet", "main"]);
    let before: String = head_of(main.as_path()).trim().to_string();
    let mut merge_arguments: Vec<&str> = vec!["merge", "--quiet", "--no-ff", "--message=land"];
    merge_arguments.extend_from_slice(branches);
    git(main.as_path(), merge_arguments.as_slice());
    let now: String = head_of(main.as_path()).trim().to_string();
    let common: PathBuf = main.join(".git");
    let context = git_context();
    let lineage: Lineage<'_> = Lineage::read(&context, common.as_path());
    let _cleared_reads_four: Vec<PathBuf> = take_reads();
    let found = crate::extra_working_folders_for_one_project::making_a_worktree_quickly::worktree_landed_removal_landed_branches::candidates_landed_by_merge(
        &context,
        main.as_path(),
        common.as_path(),
        before.as_str(),
        now.as_str(),
        "main",
        &lineage,
    )
    .expect("the landed branches");
    let reads: Vec<PathBuf> = take_reads();
    assert_eq!(
        found.len(),
        branches.len(),
        "every branch landed: {found:?}"
    );
    let logs: PathBuf = common.join("logs");
    let questions_of_one_branch: usize = 2;
    for branch in branches {
        let reflog: PathBuf = logs.join("refs/heads").join(branch);
        let opened: usize = reads
            .iter()
            .filter(|path| return path.as_path() == reflog.as_path())
            .count();
        assert!(opened > 0, "the sweep read {branch}'s reflog");
        assert!(
            opened <= questions_of_one_branch,
            "{branch}'s reflog was opened {opened} times in one sweep"
        );
    }
    remove(root.as_path());
}

/// What:
///  Sweep one merge that ran in `receiving`,
///  keeping that worktree out of the candidates.
/// Why:
///  A merge on a branch other than main runs in its own worktree,
///  and the sweep must treat that worktree as the command's own.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const sweep = sweepMergeRunIn(root, main, common, receiving, branch, before, registeredBefore);
/// ```
fn sweep_merge_run_in(
    root: &Path,
    main: &Path,
    common: &Path,
    receiving: &Path,
    branch: &str,
    before: &str,
    registered_before: &RegisteredBefore,
) -> LandedSweep {
    let context: crate::waits_logs_names_and_checksums_used_everywhere::the_hooks_off_arguments_and_the_request_and_reply_of_one_git_run::transaction_git_request_and_reply_types::GitContext =
        git_context();
    let table: PathBuf = an_empty_process_table(root);
    let place: LandedPlace<'_> = LandedPlace {
        context: &context,
        cwd: receiving,
        common_dir: common,
        current_root: Some(receiving),
        proc_root: table.as_path(),
        registered_before,
        git_dir: common,
        told: &no_service_answers,
    };
    let after: String = head_of(receiving);
    let _main: &Path = main;
    return sweep_landed_worktrees(&place, before, after.as_str(), branch);
}

/// A file committed in `directory`,
/// aged so the cleanliness proof can vouch for it.
fn commit_file_in(
    directory: &Path,
    name: &str,
    bytes: &str,
) {
    let path: PathBuf = directory.join(name);
    std::fs::write(path.as_path(), bytes.as_bytes()).expect("a file the fixture commits");
    age(path.as_path());
    git(directory, &["add", "--", name]);
    git(
        directory,
        &["commit", "--quiet", "--message=fixture commit"],
    );
}

/// What:
///  The 2026-12-25 case with the third branch that had already been built on the gate:
///  the older branch fast-forwards onto the gate's tip,
///  which lands the gate on the older branch,
///  but the branch built on the gate's tip keeps the gate's worktree and the reason names that branch.
/// Why:
///  A branch whose tip another working branch contains is still built on,
///  so removing its worktree would take the folder another branch's work stands on.
#[test]
fn a_landed_branch_built_on_by_another_keeps_its_worktree_and_names_it() {
    monochromatic_git_policy_test_fixtures::the_fixtures_a_git_policy_test_starts::the_statements_of_the_run::the_run_states_this();
    let root: PathBuf = fixture("landed-built-on-by-another");
    let main: PathBuf = repository(root.as_path(), "main");
    commit_file_in(main.as_path(), "README.md", "# fixture\n");
    let common: PathBuf = main.join(".git");
    let older: PathBuf = root.join("older");
    let gate: PathBuf = root.join("gate");
    let child: PathBuf = root.join("child");
    git(main.as_path(), &["branch", "older", "main"]);
    git(
        main.as_path(),
        &[
            "worktree",
            "add",
            "--quiet",
            older.to_str().expect("a UTF-8 fixture path"),
            "older",
        ],
    );
    git(
        main.as_path(),
        &[
            "worktree",
            "add",
            "--quiet",
            "-b",
            "gate",
            gate.to_str().expect("a UTF-8 fixture path"),
            "older",
        ],
    );
    git(
        main.as_path(),
        &[
            "worktree",
            "add",
            "--quiet",
            "-b",
            "child",
            child.to_str().expect("a UTF-8 fixture path"),
            "main",
        ],
    );
    record(common.as_path(), older.as_path()).expect("the older worktree's record");
    record(common.as_path(), gate.as_path()).expect("the gate worktree's record");
    commit_file_in(gate.as_path(), "gate.txt", "the gate's work\n");
    // Another branch took the gate's tip and went on from it, as the four branches in the live case did.
    git(child.as_path(), &["merge", "--quiet", "gate"]);
    commit_file_in(child.as_path(), "child.txt", "work built on the gate\n");
    let before: String = head_of(older.as_path());
    let registered_before: RegisteredBefore = registrations_now(&Landed {
        root: root.clone(),
        main: main.clone(),
        common: common.clone(),
        worktree: gate.clone(),
    });
    git(older.as_path(), &["merge", "--quiet", "gate"]);
    let sweep: LandedSweep = sweep_merge_run_in(
        root.as_path(),
        main.as_path(),
        common.as_path(),
        older.as_path(),
        "older",
        before.as_str(),
        &registered_before,
    );
    assert!(
        sweep.handed_over.is_empty() && sweep.removed.is_empty(),
        "the branch built on keeps the worktree: {sweep:?}"
    );
    assert_eq!(sweep.kept.len(), 1, "the kept line is written: {sweep:?}");
    assert!(
        sweep.kept[0].why.contains("child"),
        "the kept reason names the branch built on it: {sweep:?}"
    );
    assert!(gate.exists() && older.exists() && child.exists());
    remove(root.as_path());
}

/// What:
///  The same merge without a branch built on the gate loses the gate's worktree,
///  and a branch that holds only an earlier commit of the gate does not keep it.
/// Why:
///  The gate landed on the older branch,
///  and no working branch contains the gate's tip.
#[test]
fn a_worktree_kept_for_a_branch_built_on_it_is_remembered_and_goes_once_that_branch_finishes() {
    monochromatic_git_policy_test_fixtures::the_fixtures_a_git_policy_test_starts::the_statements_of_the_run::the_run_states_this();
    let root: PathBuf = fixture("landed-built-on-remembered");
    let main: PathBuf = repository(root.as_path(), "main");
    commit_file_in(
        main.as_path(),
        "README.md",
        "# fixture
",
    );
    let common: PathBuf = main.join(".git");
    let older: PathBuf = root.join("older");
    let gate: PathBuf = root.join("gate");
    let child: PathBuf = root.join("child");
    git(main.as_path(), &["branch", "older", "main"]);
    git(
        main.as_path(),
        &[
            "worktree",
            "add",
            "--quiet",
            older.to_str().expect("a UTF-8 fixture path"),
            "older",
        ],
    );
    git(
        main.as_path(),
        &[
            "worktree",
            "add",
            "--quiet",
            "-b",
            "gate",
            gate.to_str().expect("a UTF-8 fixture path"),
            "older",
        ],
    );
    git(
        main.as_path(),
        &[
            "worktree",
            "add",
            "--quiet",
            "-b",
            "child",
            child.to_str().expect("a UTF-8 fixture path"),
            "main",
        ],
    );
    record(common.as_path(), older.as_path()).expect("the older worktree's record");
    record(common.as_path(), gate.as_path()).expect("the gate worktree's record");
    commit_file_in(
        gate.as_path(),
        "gate.txt",
        "the gate's work
",
    );
    git(child.as_path(), &["merge", "--quiet", "gate"]);
    commit_file_in(
        child.as_path(),
        "child.txt",
        "work built on the gate
",
    );
    let before: String = head_of(older.as_path());
    let registered_before: RegisteredBefore = registrations_now(&Landed {
        root: root.clone(),
        main: main.clone(),
        common: common.clone(),
        worktree: gate.clone(),
    });
    git(older.as_path(), &["merge", "--quiet", "gate"]);
    let first: LandedSweep = sweep_merge_run_in(
        root.as_path(),
        main.as_path(),
        common.as_path(),
        older.as_path(),
        "older",
        before.as_str(),
        &registered_before,
    );
    assert_eq!(
        first.kept.len(),
        1,
        "the builder keeps the worktree: {first:?}"
    );
    assert!(gate.exists(), "the worktree stands after the first sweep");
    let kept = crate::extra_working_folders_for_one_project::removing_a_linked_worktree::worktree_landed_kept_retry::remembered_kept(
        common.as_path(),
    );
    assert!(
        kept.iter().any(|record| return record.worktree == gate),
        "the kept worktree leaves a record for a later sweep: {kept:?}"
    );
    git(older.as_path(), &["merge", "--quiet", "child"]);
    let landed = Landed {
        root: root.clone(),
        main: main.clone(),
        common: common.clone(),
        worktree: gate.clone(),
    };
    let later: LandedSweep = a_later_sweep_on_main(&landed);
    assert!(
        later.kept.is_empty() && (!later.handed_over.is_empty() || !later.removed.is_empty()),
        "the later sweep takes the remembered worktree once the built-on branch finished: {later:?}"
    );
    if !later.handed_over.is_empty() {
        assert_eq!(let_the_service_finish(&later, &landed), vec![Verdict::Done]);
    }
    assert!(!gate.exists(), "the remembered worktree went");
    remove(root.as_path());
}

#[test]
fn a_branch_made_from_a_collecting_branch_before_its_next_merge_is_not_built_on_the_landed_one() {
    monochromatic_git_policy_test_fixtures::the_fixtures_a_git_policy_test_starts::the_statements_of_the_run::the_run_states_this();
    let root: PathBuf = fixture("landed-collecting-later-merge");
    let main: PathBuf = repository(root.as_path(), "main");
    commit_file_in(main.as_path(), "README.md", "# fixture\n");
    let common: PathBuf = main.join(".git");
    let integration: PathBuf = root.join("integration");
    let gate: PathBuf = root.join("gate");
    let sibling: PathBuf = root.join("sibling");
    git(main.as_path(), &["branch", "integration", "main"]);
    git(
        main.as_path(),
        &[
            "worktree",
            "add",
            "--quiet",
            integration.to_str().expect("a UTF-8 fixture path"),
            "integration",
        ],
    );
    git(
        main.as_path(),
        &[
            "worktree",
            "add",
            "--quiet",
            "-b",
            "gate",
            gate.to_str().expect("a UTF-8 fixture path"),
            "integration",
        ],
    );
    record(common.as_path(), gate.as_path()).expect("the gate worktree's record");
    commit_file_in(gate.as_path(), "gate.txt", "the gate's work\n");
    let gate_tip: String = head_of(gate.as_path()).trim().to_string();
    git(
        integration.as_path(),
        &[
            "merge",
            "--quiet",
            "--no-ff",
            "--message=collect the gate",
            "gate",
        ],
    );
    let landing_commit: String = head_of(integration.as_path()).trim().to_string();
    git(
        main.as_path(),
        &[
            "worktree",
            "add",
            "--quiet",
            "-b",
            "sibling",
            sibling.to_str().expect("a UTF-8 fixture path"),
            "integration",
        ],
    );
    commit_file_in(
        sibling.as_path(),
        "sibling.txt",
        "a sibling of the collecting branch\n",
    );
    commit_file_in(
        integration.as_path(),
        "next.txt",
        "the next merge into the collecting branch\n",
    );
    let registration: PathBuf = admin_of(gate.as_path());
    let identity: String = crate::extra_working_folders_for_one_project::removing_a_linked_worktree::worktree_remove_hand_over_records_beside_the_registration::identity_standing_there(
        gate.as_path(),
        registration.as_path(),
    )
    .expect("the identity of the worktree");
    crate::extra_working_folders_for_one_project::removing_a_linked_worktree::worktree_landed_kept_retry::remember_kept(
        common.as_path(),
        &crate::extra_working_folders_for_one_project::removing_a_linked_worktree::worktree_branch_tips_merged_into_a_destination::RememberedKept {
            worktree: gate.clone(),
            registration,
            identity,
            branch: String::from("refs/heads/gate"),
            destination: String::from("integration"),
            tip: gate_tip,
            landed_commit: Some(landing_commit),
            source_root: Some(integration.clone()),
            notice: None,
            tip_kept_reason: None,
        },
    )
    .expect("the kept worktree's record");
    let landed = Landed {
        root: root.clone(),
        main: main.clone(),
        common: common.clone(),
        worktree: gate.clone(),
    };
    let later: LandedSweep = a_later_sweep_on_main(&landed);
    assert!(
        later.kept.is_empty() && (!later.handed_over.is_empty() || !later.removed.is_empty()),
        "the sibling contains the landing commit, so it is no builder of the gate: {later:?}"
    );
    if !later.handed_over.is_empty() {
        assert_eq!(let_the_service_finish(&later, &landed), vec![Verdict::Done]);
    }
    assert!(!gate.exists(), "the remembered worktree went");
    remove(root.as_path());
}

#[test]
fn a_landed_branch_with_no_branch_built_on_it_loses_its_worktree() {
    monochromatic_git_policy_test_fixtures::the_fixtures_a_git_policy_test_starts::the_statements_of_the_run::the_run_states_this();
    let root: PathBuf = fixture("landed-no-builder");
    let main: PathBuf = repository(root.as_path(), "main");
    commit_file_in(main.as_path(), "README.md", "# fixture\n");
    let common: PathBuf = main.join(".git");
    let older: PathBuf = root.join("older");
    let gate: PathBuf = root.join("gate");
    let earlier: PathBuf = root.join("earlier");
    git(main.as_path(), &["branch", "older", "main"]);
    git(
        main.as_path(),
        &[
            "worktree",
            "add",
            "--quiet",
            older.to_str().expect("a UTF-8 fixture path"),
            "older",
        ],
    );
    git(
        main.as_path(),
        &[
            "worktree",
            "add",
            "--quiet",
            "-b",
            "gate",
            gate.to_str().expect("a UTF-8 fixture path"),
            "older",
        ],
    );
    git(
        main.as_path(),
        &[
            "worktree",
            "add",
            "--quiet",
            "-b",
            "earlier",
            earlier.to_str().expect("a UTF-8 fixture path"),
            "main",
        ],
    );
    record(common.as_path(), older.as_path()).expect("the older worktree's record");
    record(common.as_path(), gate.as_path()).expect("the gate worktree's record");
    commit_file_in(gate.as_path(), "gate-one.txt", "the gate's first work\n");
    // A branch that holds only an earlier commit of the gate and goes on from that does not contain its tip.
    git(earlier.as_path(), &["merge", "--quiet", "gate"]);
    commit_file_in(
        earlier.as_path(),
        "earlier.txt",
        "work on an earlier gate commit\n",
    );
    commit_file_in(gate.as_path(), "gate-two.txt", "the gate's second work\n");
    let before: String = head_of(older.as_path());
    let registered_before: RegisteredBefore = registrations_now(&Landed {
        root: root.clone(),
        main: main.clone(),
        common: common.clone(),
        worktree: gate.clone(),
    });
    git(older.as_path(), &["merge", "--quiet", "gate"]);
    let sweep: LandedSweep = sweep_merge_run_in(
        root.as_path(),
        main.as_path(),
        common.as_path(),
        older.as_path(),
        "older",
        before.as_str(),
        &registered_before,
    );
    // A folder that is proven clean from its times alone goes at once, and any other is handed to the service: which of
    //  the two it is depends on how fast this machine wrote the files, and both end the worktree.
    let mut gone: Vec<PathBuf> = Vec::new();
    for removed in &sweep.removed {
        gone.push(removed.worktree.clone());
    }
    for handed in &sweep.handed_over {
        gone.push(handed.worktree.clone());
    }
    assert_eq!(
        gone,
        vec![gate],
        "the gate landed on the older branch and is removed or handed over: {sweep:?}"
    );
    assert!(sweep.kept.is_empty(), "nothing keeps it: {sweep:?}");
    remove(root.as_path());
}

/// What:
///  A branch made from main after main holds the landed work keeps no other worktree.
/// Why:
///  Every branch made from main contains main's commits,
///  so counting such a branch would keep every landed worktree forever;
///  main holding the tip is a landing.
#[test]
fn a_branch_main_holds_is_not_kept_by_a_branch_made_from_main() {
    monochromatic_git_policy_test_fixtures::the_fixtures_a_git_policy_test_starts::the_statements_of_the_run::the_run_states_this();
    let root: PathBuf = fixture("landed-main-holds-the-tip");
    let main: PathBuf = repository(root.as_path(), "main");
    commit_file_in(main.as_path(), "README.md", "# fixture\n");
    let common: PathBuf = main.join(".git");
    let integration: PathBuf = root.join("integration");
    let feature: PathBuf = root.join("feature");
    let later: PathBuf = root.join("later");
    git(main.as_path(), &["branch", "integration", "main"]);
    git(
        main.as_path(),
        &[
            "worktree",
            "add",
            "--quiet",
            integration.to_str().expect("a UTF-8 fixture path"),
            "integration",
        ],
    );
    git(
        integration.as_path(),
        &[
            "worktree",
            "add",
            "--quiet",
            "-b",
            "feature",
            feature.to_str().expect("a UTF-8 fixture path"),
            "integration",
        ],
    );
    record(common.as_path(), feature.as_path()).expect("the feature worktree's record");
    commit_file_in(feature.as_path(), "feature.txt", "the feature work\n");
    let before: String = head_of(integration.as_path());
    let registered_before: RegisteredBefore = registrations_now(&Landed {
        root: root.clone(),
        main: main.clone(),
        common: common.clone(),
        worktree: feature.clone(),
    });
    git(
        integration.as_path(),
        &[
            "merge",
            "--quiet",
            "--no-ff",
            "--message=collect the feature",
            "feature",
        ],
    );
    // Main holds the feature tip by its own landing, so every branch made from main contains it.
    git(
        main.as_path(),
        &[
            "merge",
            "--quiet",
            "--no-ff",
            "--message=land the feature on main",
            "feature",
        ],
    );
    git(
        main.as_path(),
        &[
            "worktree",
            "add",
            "--quiet",
            "-b",
            "later",
            later.to_str().expect("a UTF-8 fixture path"),
            "main",
        ],
    );
    commit_file_in(later.as_path(), "later.txt", "work after the landing\n");
    // Move main on so the branch made from it does not contain the receiving branch's present tip.
    commit_file_in(main.as_path(), "after.txt", "main after later was made\n");
    // The worktree checkout wrote README.md with the index, so whether the index's whole second comes after the file's
    // depends on how fast the machine wrote them: age the file and refresh the index so the proof always judges their
    // stat data, the order in which this worktree goes by plain removal instead of being handed to the service.
    age_what_the_worktree_holds(feature.as_path());
    let sweep: LandedSweep = sweep_merge_run_in(
        root.as_path(),
        main.as_path(),
        common.as_path(),
        integration.as_path(),
        "integration",
        before.as_str(),
        &registered_before,
    );
    // A folder proven clean by its file times goes at once, and any other is handed to the service: both end the
    // worktree, and the notice must still name the branch main holds as where it landed.
    let mut gone: Vec<PathBuf> = Vec::new();
    for removed in &sweep.removed {
        gone.push(removed.worktree.clone());
    }
    for handed in &sweep.handed_over {
        gone.push(handed.worktree.clone());
    }
    assert_eq!(
        gone,
        vec![feature.clone()],
        "main holding the work is a landing: {sweep:?}"
    );
    assert_eq!(
        sweep.landed_on(feature.as_path()),
        "main",
        "the sweep says the work landed on main: {sweep:?}"
    );
    assert!(
        sweep.kept.is_empty(),
        "the later branch keeps nothing: {sweep:?}"
    );
    if !sweep.handed_over.is_empty() {
        let landed = Landed {
            root: root.clone(),
            main: main.clone(),
            common: common.clone(),
            worktree: feature.clone(),
        };
        assert_eq!(let_the_service_finish(&sweep, &landed), vec![Verdict::Done]);
    }
    assert!(!feature.exists(), "the landed worktree went");
    remove(root.as_path());
}

#[test]
fn a_branch_the_receiving_branch_was_made_from_is_not_built_on_the_landed_one() {
    monochromatic_git_policy_test_fixtures::the_fixtures_a_git_policy_test_starts::the_statements_of_the_run::the_run_states_this();
    let root: PathBuf = fixture("landed-receiving-made-from-holder");
    let main: PathBuf = repository(root.as_path(), "main");
    commit_file_in(main.as_path(), "README.md", "# fixture\n");
    let common: PathBuf = main.join(".git");
    git(main.as_path(), &["branch", "base", "main"]);
    git(
        main.as_path(),
        &["switch", "--quiet", "--create", "topic", "base"],
    );
    commit_file_in(main.as_path(), "topic.txt", "the topic work\n");
    let tip: String = head_of(main.as_path()).trim().to_string();
    git(
        main.as_path(),
        &["switch", "--quiet", "--create", "other", "base"],
    );
    git(
        main.as_path(),
        &[
            "merge",
            "--quiet",
            "--no-ff",
            "--message=collect topic",
            "topic",
        ],
    );
    git(
        main.as_path(),
        &["switch", "--quiet", "--create", "receiving", "other"],
    );
    commit_file_in(main.as_path(), "receiving.txt", "receiving work\n");
    git(main.as_path(), &["switch", "--quiet", "main"]);
    let context = git_context();
    let lineage: Lineage<'_> = Lineage::read(&context, common.as_path());
    let finished: std::collections::HashSet<String> = std::collections::HashSet::new();
    let builder = crate::extra_working_folders_for_one_project::removing_a_linked_worktree::worktree_branch_others_still_build_on::a_branch_builds_on_tip(
        &context,
        main.as_path(),
        &lineage,
        "refs/heads/topic",
        tip.as_str(),
        "receiving",
        &finished,
        None,
    )
    .expect("the built-upon question");
    assert_eq!(
        builder, None,
        "other is the branch receiving was made from, so it is not built on topic"
    );
    remove(root.as_path());
}

#[test]
fn a_branch_that_moved_onto_the_tip_is_built_on_it() {
    monochromatic_git_policy_test_fixtures::the_fixtures_a_git_policy_test_starts::the_statements_of_the_run::the_run_states_this();
    let root: PathBuf = fixture("landed-branch-moved-onto-tip");
    let main: PathBuf = repository(root.as_path(), "main");
    commit_file_in(main.as_path(), "README.md", "# fixture\n");
    let common: PathBuf = main.join(".git");
    git(main.as_path(), &["branch", "integration", "main"]);
    git(
        main.as_path(),
        &["switch", "--quiet", "--create", "feature", "main"],
    );
    commit_file_in(main.as_path(), "feature.txt", "the feature work\n");
    let tip: String = head_of(main.as_path()).trim().to_string();
    git(main.as_path(), &["switch", "--quiet", "integration"]);
    git(
        main.as_path(),
        &[
            "merge",
            "--quiet",
            "--no-ff",
            "--message=collect feature",
            "feature",
        ],
    );
    let landing: String = head_of(main.as_path()).trim().to_string();
    git(main.as_path(), &["branch", "other", "main"]);
    git(main.as_path(), &["branch", "--force", "other", "feature"]);
    git(main.as_path(), &["switch", "--quiet", "main"]);
    let context = git_context();
    let lineage: Lineage<'_> = Lineage::read(&context, common.as_path());
    let finished: std::collections::HashSet<String> = std::collections::HashSet::new();
    let builder = crate::extra_working_folders_for_one_project::removing_a_linked_worktree::worktree_branch_others_still_build_on::a_branch_builds_on_tip(
        &context,
        main.as_path(),
        &lineage,
        "refs/heads/feature",
        tip.as_str(),
        "integration",
        &finished,
        Some(landing.as_str()),
    )
    .expect("the built-upon question");
    assert_eq!(
        builder.as_deref(),
        Some("refs/heads/other"),
        "a branch that moved onto the tip is built on it, unlike one merely made there"
    );
    remove(root.as_path());
}

#[test]
fn a_remembered_worktree_kept_again_names_the_branch_still_building_on_it() {
    monochromatic_git_policy_test_fixtures::the_fixtures_a_git_policy_test_starts::the_statements_of_the_run::the_run_states_this();
    let root: PathBuf = fixture("landed-retry-kept-by-builder");
    let main: PathBuf = repository(root.as_path(), "main");
    commit_file_in(main.as_path(), "README.md", "# fixture\n");
    let common: PathBuf = main.join(".git");
    let integration: PathBuf = root.join("integration");
    let feature: PathBuf = root.join("feature");
    let child: PathBuf = root.join("child");
    git(main.as_path(), &["branch", "integration", "main"]);
    git(
        main.as_path(),
        &[
            "worktree",
            "add",
            "--quiet",
            integration.to_str().expect("a UTF-8 fixture path"),
            "integration",
        ],
    );
    git(
        main.as_path(),
        &[
            "worktree",
            "add",
            "--quiet",
            "-b",
            "feature",
            feature.to_str().expect("a UTF-8 fixture path"),
            "integration",
        ],
    );
    record(common.as_path(), feature.as_path()).expect("the feature worktree's record");
    commit_file_in(feature.as_path(), "feature.txt", "the feature work\n");
    let feature_tip: String = head_of(feature.as_path()).trim().to_string();
    git(
        main.as_path(),
        &[
            "worktree",
            "add",
            "--quiet",
            "-b",
            "child",
            child.to_str().expect("a UTF-8 fixture path"),
            "integration",
        ],
    );
    git(child.as_path(), &["merge", "--quiet", "feature"]);
    commit_file_in(child.as_path(), "child.txt", "work built on the feature\n");
    git(
        integration.as_path(),
        &[
            "merge",
            "--quiet",
            "--no-ff",
            "--message=collect feature",
            "feature",
        ],
    );
    let landing: String = head_of(integration.as_path()).trim().to_string();
    let registration: PathBuf = admin_of(feature.as_path());
    let identity: String = crate::extra_working_folders_for_one_project::removing_a_linked_worktree::worktree_remove_hand_over_records_beside_the_registration::identity_standing_there(
        feature.as_path(),
        registration.as_path(),
    )
    .expect("the identity");
    let record = crate::extra_working_folders_for_one_project::removing_a_linked_worktree::worktree_branch_tips_merged_into_a_destination::RememberedKept {
        worktree: feature.clone(),
        registration,
        identity,
        branch: String::from("refs/heads/feature"),
        destination: String::from("integration"),
        tip: feature_tip,
        landed_commit: Some(landing),
        source_root: Some(integration.clone()),
        notice: None,
        tip_kept_reason: None,
    };
    crate::extra_working_folders_for_one_project::removing_a_linked_worktree::worktree_landed_kept_retry::remember_kept(
        common.as_path(),
        &record,
    )
    .expect("the remembered worktree");
    let landed = Landed {
        root: root.clone(),
        main: main.clone(),
        common: common.clone(),
        worktree: feature.clone(),
    };
    let later: LandedSweep = a_later_sweep_on_main(&landed);
    assert_eq!(
        later.kept.len(),
        1,
        "the builder keeps the remembered worktree again: {later:?}"
    );
    assert!(
        later.kept[0].why.contains("refs/heads/child"),
        "the kept line names the branch built on it: {later:?}"
    );
    assert!(feature.exists(), "the worktree stays");
    remove(root.as_path());
}

#[test]
fn a_queued_landing_refused_while_a_branch_still_builds_on_the_tip() {
    monochromatic_git_policy_test_fixtures::the_fixtures_a_git_policy_test_starts::the_statements_of_the_run::the_run_states_this();
    let root: PathBuf = fixture("landed-queued-kept-by-builder");
    let main: PathBuf = repository(root.as_path(), "main");
    commit_file_in(main.as_path(), "README.md", "# fixture\n");
    let common: PathBuf = main.join(".git");
    let integration: PathBuf = root.join("integration");
    let feature: PathBuf = root.join("feature");
    let child: PathBuf = root.join("child");
    git(main.as_path(), &["branch", "integration", "main"]);
    git(
        main.as_path(),
        &[
            "worktree",
            "add",
            "--quiet",
            integration.to_str().expect("a UTF-8 fixture path"),
            "integration",
        ],
    );
    git(
        main.as_path(),
        &[
            "worktree",
            "add",
            "--quiet",
            "-b",
            "feature",
            feature.to_str().expect("a UTF-8 fixture path"),
            "integration",
        ],
    );
    commit_file_in(feature.as_path(), "feature.txt", "the feature work\n");
    let feature_tip: String = head_of(feature.as_path()).trim().to_string();
    git(
        main.as_path(),
        &[
            "worktree",
            "add",
            "--quiet",
            "-b",
            "child",
            child.to_str().expect("a UTF-8 fixture path"),
            "integration",
        ],
    );
    git(child.as_path(), &["merge", "--quiet", "feature"]);
    commit_file_in(child.as_path(), "child.txt", "work built on the feature\n");
    git(
        integration.as_path(),
        &[
            "merge",
            "--quiet",
            "--no-ff",
            "--message=collect feature",
            "feature",
        ],
    );
    let landing: String = head_of(integration.as_path()).trim().to_string();
    let registration: PathBuf = admin_of(feature.as_path());
    let identity: String = crate::extra_working_folders_for_one_project::removing_a_linked_worktree::worktree_remove_hand_over_records_beside_the_registration::identity_standing_there(
        feature.as_path(),
        registration.as_path(),
    )
    .expect("the identity");
    let record = crate::extra_working_folders_for_one_project::removing_a_linked_worktree::worktree_branch_tips_merged_into_a_destination::RememberedKept {
        worktree: feature.clone(),
        registration: registration.clone(),
        identity,
        branch: String::from("refs/heads/feature"),
        destination: String::from("integration"),
        tip: feature_tip,
        landed_commit: Some(landing),
        source_root: Some(integration.clone()),
        notice: None,
        tip_kept_reason: None,
    };
    crate::extra_working_folders_for_one_project::removing_a_linked_worktree::worktree_landed_kept_retry::remember_kept(
        registration.as_path(),
        &record,
    )
    .expect("the queued proof");
    let checked: Result<(), String> = crate::extra_working_folders_for_one_project::removing_a_linked_worktree::worktree_landed_kept_retry_queued_landing::check_queued_landing(
        &git_context(),
        common.as_path(),
        feature.as_path(),
        registration.as_path(),
    );
    assert!(
        matches!(&checked, Err(reason) if reason.contains("refs/heads/child")),
        "the queued removal is refused while the child branch builds on it: {checked:?}"
    );
    remove(root.as_path());
}

#[test]
fn a_piece_landing_on_an_integration_branch_is_seen_by_merge_commit_and_fast_forward() {
    monochromatic_git_policy_test_fixtures::the_fixtures_a_git_policy_test_starts::the_statements_of_the_run::the_run_states_this();
    for (by_merge_commit, name) in [
        (true, "landed-integration-merge-commit"),
        (false, "landed-integration-fast-forward"),
    ] {
        let root: PathBuf = fixture(name);
        let main: PathBuf = repository(root.as_path(), "main");
        commit_file_in(main.as_path(), "README.md", "# fixture\n");
        let common: PathBuf = main.join(".git");
        let integration: PathBuf = root.join("integration");
        let feature: PathBuf = root.join("feature");
        git(main.as_path(), &["branch", "integration", "main"]);
        git(
            main.as_path(),
            &[
                "worktree",
                "add",
                "--quiet",
                integration.to_str().expect("a UTF-8 fixture path"),
                "integration",
            ],
        );
        git(
            main.as_path(),
            &[
                "worktree",
                "add",
                "--quiet",
                "-b",
                "feature",
                feature.to_str().expect("a UTF-8 fixture path"),
                "integration",
            ],
        );
        record(common.as_path(), feature.as_path()).expect("the feature worktree's record");
        commit_file_in(feature.as_path(), "feature.txt", "the finished piece\n");
        let feature_tip: String = head_of(feature.as_path());
        let before: String = head_of(integration.as_path());
        let registered_before: RegisteredBefore = registrations_now(&Landed {
            root: root.clone(),
            main: main.clone(),
            common: common.clone(),
            worktree: feature.clone(),
        });
        if by_merge_commit {
            git(
                integration.as_path(),
                &[
                    "merge",
                    "--quiet",
                    "--no-ff",
                    "--message=collect the piece",
                    "feature",
                ],
            );
        } else {
            git(integration.as_path(), &["merge", "--quiet", "feature"]);
        }
        let sweep: LandedSweep = sweep_merge_run_in(
            root.as_path(),
            main.as_path(),
            common.as_path(),
            integration.as_path(),
            "integration",
            before.as_str(),
            &registered_before,
        );
        assert!(
            sweep.kept.is_empty() && sweep.unproven.is_empty(),
            "the piece the integration branch collected landed: {sweep:?}"
        );
        assert_eq!(
            sweep.removed.len() + sweep.handed_over.len(),
            1,
            "the piece the integration branch collected landed: {sweep:?}"
        );
        if !sweep.handed_over.is_empty() {
            assert_eq!(sweep.handed_over[0].worktree, feature);
            let landed: Landed = Landed {
                root: root.clone(),
                main: main.clone(),
                common: common.clone(),
                worktree: feature.clone(),
            };
            assert_eq!(
                let_the_service_finish(&sweep, &landed),
                vec![Verdict::Done],
                "the service's own removal succeeds"
            );
        }
        if !sweep.removed.is_empty() {
            assert_eq!(sweep.removed[0].worktree, feature);
        }
        assert!(!feature.exists(), "the collected piece's worktree is gone");
        assert_eq!(
            git_text(
                main.as_path(),
                &["rev-parse", "--verify", "refs/heads/feature"]
            ),
            feature_tip,
            "the feature branch stays"
        );
        assert!(
            main.exists() && integration.exists(),
            "only the feature worktree went"
        );
        remove(root.as_path());
    }
}

/// A branch that lands on main by a fast-forward is still seen and its worktree goes.
#[test]
fn a_branch_that_lands_on_main_by_a_fast_forward_is_seen() {
    let landed: Landed = a_repository_with_a_worktree("landed-main-fast-forward");
    record(landed.common.as_path(), landed.worktree.as_path())
        .expect("the record of a worktree this program made");
    let before: String = head_of(landed.main.as_path());
    let registered_before: RegisteredBefore = registrations_now(&landed);
    git(landed.main.as_path(), &["merge", "--quiet", "feature"]);
    let sweep: LandedSweep = sweep_merge_run_in(
        landed.root.as_path(),
        landed.main.as_path(),
        landed.common.as_path(),
        landed.main.as_path(),
        "main",
        before.as_str(),
        &registered_before,
    );
    assert!(
        the_sweep_took_the_worktree(&sweep, landed.worktree.as_path()),
        "the branch that landed on main is seen: {sweep:?}"
    );
    if !sweep.handed_over.is_empty() {
        assert_eq!(
            let_the_service_finish(&sweep, &landed),
            vec![Verdict::Done],
            "the service's own removal succeeds"
        );
    }
    assert!(
        !landed.worktree.exists(),
        "the worktree that landed is gone"
    );
    remove(landed.root.as_path());
}

/// What:
///  In a chain of three branches,
///  the newest branch landing on the middle one loses its worktree,
///  also when Git only moves the middle branch forward.
/// Why:
///  The branch was made from the middle one and landed there.
#[test]
fn a_chain_of_three_branches_loses_the_newest_worktree_when_the_middle_one_lands() {
    monochromatic_git_policy_test_fixtures::the_fixtures_a_git_policy_test_starts::the_statements_of_the_run::the_run_states_this();
    let root: PathBuf = fixture("landed-chain-of-three");
    let main: PathBuf = repository(root.as_path(), "main");
    commit_file_in(main.as_path(), "README.md", "# fixture\n");
    let common: PathBuf = main.join(".git");
    let a_path: PathBuf = root.join("a");
    let b_path: PathBuf = root.join("b");
    let c_path: PathBuf = root.join("c");
    git(
        main.as_path(),
        &[
            "worktree",
            "add",
            "--quiet",
            "-b",
            "a",
            a_path.to_str().expect("a UTF-8 fixture path"),
            "main",
        ],
    );
    commit_file_in(a_path.as_path(), "a.txt", "a's work\n");
    git(
        main.as_path(),
        &[
            "worktree",
            "add",
            "--quiet",
            "-b",
            "b",
            b_path.to_str().expect("a UTF-8 fixture path"),
            "a",
        ],
    );
    commit_file_in(b_path.as_path(), "b.txt", "b's work\n");
    git(
        main.as_path(),
        &[
            "worktree",
            "add",
            "--quiet",
            "-b",
            "c",
            c_path.to_str().expect("a UTF-8 fixture path"),
            "b",
        ],
    );
    record(common.as_path(), c_path.as_path()).expect("the c worktree's record");
    commit_file_in(c_path.as_path(), "c.txt", "c's work\n");
    let c_tip: String = head_of(c_path.as_path());
    let before: String = head_of(b_path.as_path());
    let registered_before: RegisteredBefore = registrations_now(&Landed {
        root: root.clone(),
        main: main.clone(),
        common: common.clone(),
        worktree: c_path.clone(),
    });
    git(b_path.as_path(), &["merge", "--quiet", "c"]);
    let sweep: LandedSweep = sweep_merge_run_in(
        root.as_path(),
        main.as_path(),
        common.as_path(),
        b_path.as_path(),
        "b",
        before.as_str(),
        &registered_before,
    );
    assert!(
        sweep.kept.is_empty() && sweep.unproven.is_empty(),
        "the newest branch landed on the middle one: {sweep:?}"
    );
    assert_eq!(
        sweep.removed.len() + sweep.handed_over.len(),
        1,
        "the newest branch landed on the middle one: {sweep:?}"
    );
    if !sweep.handed_over.is_empty() {
        assert_eq!(sweep.handed_over[0].worktree, c_path);
        let landed: Landed = Landed {
            root: root.clone(),
            main: main.clone(),
            common: common.clone(),
            worktree: c_path.clone(),
        };
        assert_eq!(
            let_the_service_finish(&sweep, &landed),
            vec![Verdict::Done],
            "the service's own removal succeeds"
        );
    }
    if !sweep.removed.is_empty() {
        assert_eq!(sweep.removed[0].worktree, c_path);
    }
    assert!(!c_path.exists(), "the newest worktree is gone");
    assert_eq!(
        git_text(main.as_path(), &["rev-parse", "--verify", "refs/heads/c"]),
        c_tip,
        "the newest branch stays"
    );
    assert!(
        main.exists() && a_path.exists() && b_path.exists(),
        "only the newest worktree went"
    );
    remove(root.as_path());
}

/// What:
///  A sweep waits for the turn of the worktree it would remove.
/// Why:
///  The sweep's item names the main checkout,
///  while a filling of the candidate worktree holds that worktree's turn;
///  taking the candidate's turn in the sweep keeps a removal from running beside a write into its build folder.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const turn = await holdTheWorktreesTurn(c); const sweep = thread(sweepLandedWorktrees); expect(notDoneYet); turn.release(); expect(done);
/// ```
#[test]
fn a_sweep_waits_for_the_turn_of_the_worktree_it_removes() {
    monochromatic_git_policy_test_fixtures::the_fixtures_a_git_policy_test_starts::the_statements_of_the_run::the_run_states_this();
    let landed: Landed = a_repository_with_a_worktree("landed-sweep-waits-for-turn");
    record(landed.common.as_path(), landed.worktree.as_path())
        .expect("the record of a worktree this program made");
    let before: String = head_of(landed.main.as_path());
    let registered_before: RegisteredBefore = registrations_now(&landed);
    git(landed.main.as_path(), &["merge", "--quiet", "feature"]);
    let after: String = head_of(landed.main.as_path());
    let root: PathBuf = landed.root.clone();
    let main: PathBuf = landed.main.clone();
    let common: PathBuf = landed.common.clone();
    let runtime = tokio::runtime::Builder::new_current_thread()
        .build()
        .expect("a runtime to hold the turn");
    let turn = runtime.block_on(
        crate::a_hidden_copy_of_git_data_for_preparing_commits::keeping_the_queue_of_work_a_landed_commit_leaves::worktree_turn::hold_the_worktrees_turn(
            landed.worktree.as_path(),
        ),
    );
    let (started_tx, started_rx) = std::sync::mpsc::channel();
    let (done_tx, done_rx) = std::sync::mpsc::channel();
    let worker = std::thread::spawn(move || {
        let context = git_context();
        let table: PathBuf = an_empty_process_table(root.as_path());
        let place: LandedPlace<'_> = LandedPlace {
            context: &context,
            cwd: main.as_path(),
            common_dir: common.as_path(),
            current_root: Some(main.as_path()),
            proc_root: table.as_path(),
            registered_before: &registered_before,
            git_dir: common.as_path(),
            told: &no_service_answers,
        };
        started_tx.send(()).expect("the sweep thread starts");
        let sweep: LandedSweep =
            sweep_landed_worktrees(&place, before.as_str(), after.as_str(), "main");
        done_tx.send(sweep).expect("the sweep thread finishes");
    });
    started_rx
        .recv_timeout(std::time::Duration::from_secs(10))
        .expect("the sweep thread began");
    assert!(
        done_rx
            .recv_timeout(std::time::Duration::from_millis(250))
            .is_err(),
        "the sweep did not remove the worktree while its turn was held"
    );
    drop(turn);
    let sweep: LandedSweep = done_rx
        .recv_timeout(std::time::Duration::from_secs(10))
        .expect("the sweep ends once the turn is free");
    worker.join().expect("the sweep thread ends");
    assert_eq!(
        sweep.removed.len() + sweep.handed_over.len(),
        1,
        "the landed worktree is removed or handed over: {sweep:?}"
    );
    if !sweep.handed_over.is_empty() {
        assert_eq!(
            let_the_service_finish(&sweep, &landed),
            vec![Verdict::Done],
            "the service's own removal succeeds"
        );
    }
    assert!(!landed.worktree.exists(), "the worktree is gone");
    remove(landed.root.as_path());
}

/// Controls that a service in a user namespace of its own removes and keeps by evidence alone.
#[cfg(test)]
#[path = "service_work_removals_in_a_user_namespace_tests.rs"]
mod service_work_removals_in_a_user_namespace;

/// Set the timestamp of every reflog line of `branch` whose new value is `commit`.
/// Why:
///  Controls of the maker question need the same second or a fixed order,
///  and a real Git start is not bounded by a wall-clock second.
fn set_reflog_second(
    common: &Path,
    branch: &str,
    commit: &str,
    second: i64,
) {
    let path: PathBuf = match branch.starts_with("refs/") {
        true => common.join("logs").join(branch),
        false => common.join("logs/refs/heads").join(branch),
    };
    let text: String = std::fs::read_to_string(path.as_path()).expect("the branch reflog");
    let mut out: String = String::new();
    for line in text.lines() {
        let (before, message) = match line.split_once('\t') {
            Some((left, right)) => (left, Some(right)),
            None => (line, None),
        };
        let fields: Vec<&str> = before.split_whitespace().collect();
        let matches: bool = fields.len() >= 2 && fields[1] == commit;
        let mut rebuilt: String = before.to_owned();
        if matches {
            let timestamp: &str = fields[fields.len() - 2];
            if let Some(at) = before.rfind(timestamp) {
                rebuilt = format!(
                    "{}{}{}",
                    &before[..at],
                    second,
                    &before[at + timestamp.len()..]
                );
            }
        }
        out.push_str(rebuilt.as_str());
        if let Some(tail) = message {
            out.push('\t');
            out.push_str(tail);
        }
        out.push('\n');
    }
    std::fs::write(path.as_path(), out.as_bytes()).expect("the rewritten reflog");
}

/// Sweep one merge that just moved `main` from `before`.
/// Why:
///  Every control of the maker question asks what the merge's own sweep does with a fresh empty process table.
fn sweep_the_landed_merge(
    root: &Path,
    main: &Path,
    common: &Path,
    before: &str,
    registered_before: &RegisteredBefore,
) -> LandedSweep {
    let context: crate::waits_logs_names_and_checksums_used_everywhere::the_hooks_off_arguments_and_the_request_and_reply_of_one_git_run::transaction_git_request_and_reply_types::GitContext =
        git_context();
    let table: PathBuf = an_empty_process_table(root);
    let after: String = head_of(main);
    let place: LandedPlace<'_> = LandedPlace {
        context: &context,
        cwd: main,
        common_dir: common,
        current_root: Some(main),
        proc_root: table.as_path(),
        registered_before,
        git_dir: common,
        told: &no_service_answers,
    };
    return sweep_landed_worktrees(&place, before, after.trim(), "main");
}

/// A repository with a bare remote it pushes `main` to,
/// a task worktree created at that tip,
/// its branch updated from `origin/main`,
/// and the seconds written so the fetch,
/// the update and the landing keep their order.
/// Why:
///  The loss control needs a fresh worktree that only moved onto the destination's remote-tracking tip.
fn a_fresh_task_updated_from_the_remote(
    name: &str,
    update: &[&str],
) -> (PathBuf, PathBuf, PathBuf, PathBuf, String, String) {
    let root: PathBuf = fixture(name);
    let remote: PathBuf = root.join("remote.git");
    git(
        root.as_path(),
        &[
            "init",
            "--quiet",
            "--bare",
            "--initial-branch=main",
            remote.to_str().expect("a UTF-8 fixture path"),
        ],
    );
    let main: PathBuf = repository(root.as_path(), "main");
    let common: PathBuf = main.join(".git");
    git(
        main.as_path(),
        &[
            "remote",
            "add",
            "origin",
            remote.to_str().expect("a UTF-8 fixture path"),
        ],
    );
    git(
        main.as_path(),
        &["push", "--quiet", "--set-upstream", "origin", "main"],
    );
    let other_clone: PathBuf = root.join("other-clone");
    git(
        root.as_path(),
        &[
            "clone",
            "--quiet",
            remote.to_str().expect("a UTF-8 fixture path"),
            other_clone.to_str().expect("a UTF-8 fixture path"),
        ],
    );
    commit_in(other_clone.as_path(), "remote.txt", "remote main work\n");
    git(
        other_clone.as_path(),
        &["push", "--quiet", "origin", "main"],
    );
    let task: PathBuf = root.join("task");
    git(
        main.as_path(),
        &[
            "worktree",
            "add",
            "--quiet",
            "-b",
            "task",
            task.to_str().expect("a UTF-8 fixture path"),
        ],
    );
    record(common.as_path(), task.as_path()).expect("task's add record");
    git(task.as_path(), &["fetch", "--quiet", "origin"]);
    git(task.as_path(), update);
    let base: String = head_of(main.as_path()).trim().to_owned();
    let tip: String = head_of(task.as_path()).trim().to_owned();
    set_reflog_second(
        common.as_path(),
        "refs/remotes/origin/main",
        tip.as_str(),
        1_798_491_000,
    );
    set_reflog_second(common.as_path(), "task", tip.as_str(), 1_798_491_100);
    return (root, main, common, task, base, tip);
}

/// What:
///  A fresh worktree only moved onto the remote destination's tip stays silently when the main checkout then lands that tip.
/// Why:
///  The fresh task worktree took the tip from `origin/main`,
///  not from its own commit;
///  the main checkout's merge of the same tip must pass it over in silence,
///  with no removal and no record.
#[test]
fn a_fresh_task_updated_by_merge_from_remote_main_stays_silently() {
    let (root, main, common, task, base, tip) = a_fresh_task_updated_from_the_remote(
        "maker-fresh-merge",
        &["merge", "--quiet", "--ff-only", "origin/main"],
    );
    let seen_before: RegisteredBefore =
        registered_before(common.as_path()).expect("the registrations before the merge");
    git(
        main.as_path(),
        &["merge", "--quiet", "--ff-only", "origin/main"],
    );
    set_reflog_second(common.as_path(), "main", tip.as_str(), 1_798_491_200);
    let sweep: LandedSweep = sweep_the_landed_merge(
        root.as_path(),
        main.as_path(),
        common.as_path(),
        base.as_str(),
        &seen_before,
    );
    assert!(task.exists(), "the task worktree stands");
    assert!(
        !sweep.removed.iter().any(|one| return one.worktree == task)
            && !sweep
                .handed_over
                .iter()
                .any(|one| return one.worktree == task)
            && !sweep.kept.iter().any(|kept| return kept.worktree == task)
            && !sweep.unproven.iter().any(|one| return one.worktree == task),
        "the merge passes over the fresh task worktree in silence: {sweep:?}"
    );
    assert!(
        crate::extra_working_folders_for_one_project::removing_a_linked_worktree::worktree_landed_kept_retry::remembered_kept(
            common.as_path()
        )
        .iter()
        .all(|record| return record.worktree != task),
        "no retry record names the fresh task worktree"
    );
    remove(root.as_path());
}

/// What:
///  A fresh worktree only moved by `reset --hard` onto the remote destination's tip stays silently.
/// Why:
///  `git reset --hard` in a fresh worktree takes the tip from `origin/main` just as a merge does.
#[test]
fn a_fresh_task_updated_by_reset_from_remote_main_stays_silently() {
    let (root, main, common, task, base, tip) = a_fresh_task_updated_from_the_remote(
        "maker-fresh-reset",
        &["reset", "--hard", "--quiet", "origin/main"],
    );
    let seen_before: RegisteredBefore =
        registered_before(common.as_path()).expect("the registrations before the merge");
    git(
        main.as_path(),
        &["merge", "--quiet", "--ff-only", "origin/main"],
    );
    set_reflog_second(common.as_path(), "main", tip.as_str(), 1_798_491_200);
    let sweep: LandedSweep = sweep_the_landed_merge(
        root.as_path(),
        main.as_path(),
        common.as_path(),
        base.as_str(),
        &seen_before,
    );
    assert!(task.exists(), "the task worktree stands");
    assert!(
        sweep.kept.is_empty() && sweep.handed_over.is_empty() && sweep.removed.is_empty(),
        "the reset fresh worktree is passed over in silence: {sweep:?}"
    );
    remove(root.as_path());
}

/// What:
///  A fresh worktree where `git pull` fetched and moved within the landing second stays silently.
/// Why:
///  A fetch line in the same second as the branch moved names the tip from outside;
///  the pull typed in the fresh worktree must not be taken for its maker.
#[test]
fn a_fresh_task_updated_by_a_pull_stays_silently() {
    let (root, main, common, task, base, tip) = a_fresh_task_updated_from_the_remote(
        "maker-fresh-pull",
        &["pull", "--quiet", "--ff-only", "origin", "main"],
    );
    set_reflog_second(
        common.as_path(),
        "refs/remotes/origin/main",
        tip.as_str(),
        1_798_491_110,
    );
    set_reflog_second(common.as_path(), "task", tip.as_str(), 1_798_491_110);
    let seen_before: RegisteredBefore =
        registered_before(common.as_path()).expect("the registrations before the merge");
    git(
        main.as_path(),
        &["merge", "--quiet", "--ff-only", "origin/main"],
    );
    set_reflog_second(common.as_path(), "main", tip.as_str(), 1_798_491_200);
    let sweep: LandedSweep = sweep_the_landed_merge(
        root.as_path(),
        main.as_path(),
        common.as_path(),
        base.as_str(),
        &seen_before,
    );
    assert!(task.exists(), "the task worktree stands");
    assert!(
        sweep.kept.is_empty() && sweep.handed_over.is_empty() && sweep.removed.is_empty(),
        "the pull's fresh worktree is passed over in silence: {sweep:?}"
    );
    remove(root.as_path());
}

/// What:
///  A branch that made its tip is removed after another branch took its tip over by a fast-forward.
/// Why:
///  The earlier rule dropped a branch whenever another branch's reflog named its tip,
///  so the maker's finished worktree stayed without a word.
#[test]
fn a_maker_taken_over_by_a_fast_forward_is_removed() {
    let root: PathBuf = fixture("maker-taken-over-by-fast-forward");
    let main: PathBuf = repository(root.as_path(), "main");
    let common: PathBuf = main.join(".git");
    commit_in(main.as_path(), "README.md", "# fixture\n");
    let maker: PathBuf = root.join("maker");
    let lane: PathBuf = root.join("lane");
    git(
        main.as_path(),
        &[
            "worktree",
            "add",
            "--quiet",
            "-b",
            "maker",
            maker.to_str().expect("a UTF-8 fixture path"),
        ],
    );
    git(
        main.as_path(),
        &[
            "worktree",
            "add",
            "--quiet",
            "-b",
            "lane",
            lane.to_str().expect("a UTF-8 fixture path"),
        ],
    );
    record(common.as_path(), maker.as_path()).expect("maker's add record");
    record(common.as_path(), lane.as_path()).expect("lane's add record");
    commit_in(maker.as_path(), "own.txt", "the maker's own work\n");
    let made: String = head_of(maker.as_path()).trim().to_owned();
    set_reflog_second(common.as_path(), "maker", made.as_str(), 1_798_490_800);
    git(lane.as_path(), &["merge", "--quiet", "--ff-only", "maker"]);
    set_reflog_second(common.as_path(), "lane", made.as_str(), 1_798_490_810);
    commit_in(lane.as_path(), "lane.txt", "the lane's own work\n");
    let before: String = head_of(main.as_path());
    let seen_before: RegisteredBefore =
        registered_before(common.as_path()).expect("the registrations before the merge");
    git(main.as_path(), &["merge", "--quiet", "--ff-only", "lane"]);
    let sweep: LandedSweep = sweep_the_landed_merge(
        root.as_path(),
        main.as_path(),
        common.as_path(),
        before.as_str(),
        &seen_before,
    );
    let removed_or_handed = |worktree: &Path| {
        return sweep
            .removed
            .iter()
            .any(|one| return one.worktree == worktree)
            || sweep
                .handed_over
                .iter()
                .any(|one| return one.worktree == worktree);
    };
    assert!(
        removed_or_handed(maker.as_path()),
        "the branch that made its tip goes: {sweep:?}"
    );
    assert!(
        removed_or_handed(lane.as_path()),
        "the branch that made its own tip goes too: {sweep:?}"
    );
    assert!(sweep.kept.is_empty(), "neither branch is kept: {sweep:?}");
    remove(root.as_path());
}

/// What:
///  A branch that made its tip,
///  landed it and pushed it within one second still goes.
/// Why:
///  A push publishes what stood here and must not read as the branch having taken the tip from the remote.
#[test]
fn a_made_tip_landed_and_pushed_within_one_second_goes() {
    let root: PathBuf = fixture("maker-landed-and-pushed-one-second");
    let remote: PathBuf = root.join("remote.git");
    git(
        root.as_path(),
        &[
            "init",
            "--quiet",
            "--bare",
            "--initial-branch=main",
            remote.to_str().expect("a UTF-8 fixture path"),
        ],
    );
    let main: PathBuf = repository(root.as_path(), "main");
    let common: PathBuf = main.join(".git");
    git(
        main.as_path(),
        &[
            "remote",
            "add",
            "origin",
            remote.to_str().expect("a UTF-8 fixture path"),
        ],
    );
    git(
        main.as_path(),
        &["push", "--quiet", "--set-upstream", "origin", "main"],
    );
    let feature: PathBuf = root.join("feature");
    git(
        main.as_path(),
        &[
            "worktree",
            "add",
            "--quiet",
            "-b",
            "feature",
            feature.to_str().expect("a UTF-8 fixture path"),
        ],
    );
    record(common.as_path(), feature.as_path()).expect("feature's add record");
    commit_in(feature.as_path(), "feature.txt", "the feature's own work\n");
    let tip: String = head_of(feature.as_path()).trim().to_owned();
    let before: String = head_of(main.as_path());
    let seen_before: RegisteredBefore =
        registered_before(common.as_path()).expect("the registrations before the merge");
    git(main.as_path(), &["merge", "--quiet", "feature"]);
    let landed: String = head_of(main.as_path()).trim().to_owned();
    git(main.as_path(), &["push", "--quiet", "origin", "main"]);
    set_reflog_second(common.as_path(), "feature", tip.as_str(), 1_798_492_000);
    set_reflog_second(common.as_path(), "main", landed.as_str(), 1_798_492_000);
    set_reflog_second(
        common.as_path(),
        "refs/remotes/origin/main",
        landed.as_str(),
        1_798_492_000,
    );
    let sweep: LandedSweep = sweep_the_landed_merge(
        root.as_path(),
        main.as_path(),
        common.as_path(),
        before.as_str(),
        &seen_before,
    );
    assert!(
        sweep
            .removed
            .iter()
            .any(|one| return one.worktree == feature)
            || sweep
                .handed_over
                .iter()
                .any(|one| return one.worktree == feature),
        "the pushed maker branch goes: {sweep:?}"
    );
    remove(root.as_path());
}

/// What:
///  A branch landed behind a merge commit and pushed before the sweep still goes.
/// Why:
///  The landing's own merge line and the push line of `origin/main` both name the merge commit in the same second;
///  both are no evidence against the maker.
#[test]
fn a_tip_landed_behind_a_merge_commit_and_pushed_before_the_sweep_goes() {
    let root: PathBuf = fixture("maker-landed-merge-commit-pushed");
    let remote: PathBuf = root.join("remote.git");
    git(
        root.as_path(),
        &[
            "init",
            "--quiet",
            "--bare",
            "--initial-branch=main",
            remote.to_str().expect("a UTF-8 fixture path"),
        ],
    );
    let main: PathBuf = repository(root.as_path(), "main");
    let common: PathBuf = main.join(".git");
    git(
        main.as_path(),
        &[
            "remote",
            "add",
            "origin",
            remote.to_str().expect("a UTF-8 fixture path"),
        ],
    );
    git(
        main.as_path(),
        &["push", "--quiet", "--set-upstream", "origin", "main"],
    );
    let feature: PathBuf = root.join("feature");
    git(
        main.as_path(),
        &[
            "worktree",
            "add",
            "--quiet",
            "-b",
            "feature",
            feature.to_str().expect("a UTF-8 fixture path"),
        ],
    );
    record(common.as_path(), feature.as_path()).expect("feature's add record");
    commit_in(feature.as_path(), "feature.txt", "the feature's own work\n");
    let tip: String = head_of(feature.as_path()).trim().to_owned();
    let before: String = head_of(main.as_path());
    let seen_before: RegisteredBefore =
        registered_before(common.as_path()).expect("the registrations before the merge");
    git(
        main.as_path(),
        &[
            "merge",
            "--quiet",
            "--no-ff",
            "--message=land feature",
            "feature",
        ],
    );
    let landed: String = head_of(main.as_path()).trim().to_owned();
    git(main.as_path(), &["push", "--quiet", "origin", "main"]);
    set_reflog_second(common.as_path(), "feature", tip.as_str(), 1_798_492_100);
    set_reflog_second(common.as_path(), "main", landed.as_str(), 1_798_492_100);
    set_reflog_second(
        common.as_path(),
        "refs/remotes/origin/main",
        landed.as_str(),
        1_798_492_100,
    );
    let sweep: LandedSweep = sweep_the_landed_merge(
        root.as_path(),
        main.as_path(),
        common.as_path(),
        before.as_str(),
        &seen_before,
    );
    assert!(
        sweep
            .removed
            .iter()
            .any(|one| return one.worktree == feature)
            || sweep
                .handed_over
                .iter()
                .any(|one| return one.worktree == feature),
        "the maker behind a merge commit goes: {sweep:?}"
    );
    remove(root.as_path());
}

/// What:
///  A worktree kept for a file held open,
///  then pushed,
///  goes on the later retry once the file is let go.
/// Why:
///  The maker question is answered once,
///  at the landing;
///  a record decided as made is retried as today and a later sweep asks nothing about the maker.
#[test]
fn a_worktree_kept_for_an_open_file_pushed_then_retried_goes() {
    let root: PathBuf = fixture("maker-open-file-then-retried");
    let remote: PathBuf = root.join("remote.git");
    git(
        root.as_path(),
        &[
            "init",
            "--quiet",
            "--bare",
            "--initial-branch=main",
            remote.to_str().expect("a UTF-8 fixture path"),
        ],
    );
    let main: PathBuf = repository(root.as_path(), "main");
    let common: PathBuf = main.join(".git");
    commit_in(main.as_path(), "README.md", "# fixture\n");
    git(
        main.as_path(),
        &[
            "remote",
            "add",
            "origin",
            remote.to_str().expect("a UTF-8 fixture path"),
        ],
    );
    git(
        main.as_path(),
        &["push", "--quiet", "--set-upstream", "origin", "main"],
    );
    let feature: PathBuf = root.join("feature");
    git(
        main.as_path(),
        &[
            "worktree",
            "add",
            "--quiet",
            "-b",
            "feature",
            feature.to_str().expect("a UTF-8 fixture path"),
        ],
    );
    record(common.as_path(), feature.as_path()).expect("feature's add record");
    commit_in(feature.as_path(), "feature.txt", "the feature's own work\n");
    let held: PathBuf = feature.join("held.txt");
    std::fs::write(held.as_path(), b"the file a process holds open\n").expect("a held file");
    let elsewhere: PathBuf = root.join("elsewhere");
    std::fs::create_dir(elsewhere.as_path()).expect("a folder the process works in");
    let table: PathBuf = root.join("proc");
    let entry: PathBuf = table.join("4343");
    std::fs::create_dir_all(entry.join("fd").as_path()).expect("a process entry");
    std::os::unix::fs::symlink(elsewhere.as_path(), entry.join("cwd"))
        .expect("the process working folder");
    std::os::unix::fs::symlink(held.as_path(), entry.join("fd").join("3")).expect("the held file");
    let tip: String = head_of(feature.as_path()).trim().to_owned();
    let before: String = head_of(main.as_path());
    let seen_before: RegisteredBefore =
        registered_before(common.as_path()).expect("the registrations before the merge");
    git(main.as_path(), &["merge", "--quiet", "feature"]);
    let landed: String = head_of(main.as_path()).trim().to_owned();
    git(main.as_path(), &["push", "--quiet", "origin", "main"]);
    set_reflog_second(common.as_path(), "feature", tip.as_str(), 1_798_492_200);
    set_reflog_second(common.as_path(), "main", landed.as_str(), 1_798_492_200);
    set_reflog_second(
        common.as_path(),
        "refs/remotes/origin/main",
        landed.as_str(),
        1_798_492_200,
    );
    let context: crate::waits_logs_names_and_checksums_used_everywhere::the_hooks_off_arguments_and_the_request_and_reply_of_one_git_run::transaction_git_request_and_reply_types::GitContext =
        git_context();
    let place: LandedPlace<'_> = LandedPlace {
        context: &context,
        cwd: main.as_path(),
        common_dir: common.as_path(),
        current_root: Some(main.as_path()),
        proc_root: table.as_path(),
        registered_before: &seen_before,
        git_dir: common.as_path(),
        told: &no_service_answers,
    };
    let first: LandedSweep =
        sweep_landed_worktrees(&place, before.as_str(), landed.as_str(), "main");
    assert_eq!(
        first.kept.len(),
        1,
        "the open file keeps the worktree: {first:?}"
    );
    assert!(feature.exists(), "the kept worktree stays");
    std::fs::remove_dir_all(table.as_path()).expect("the process holding the file ends");
    let other: PathBuf = root.join("other");
    git(
        main.as_path(),
        &[
            "worktree",
            "add",
            "--quiet",
            "-b",
            "other",
            other.to_str().expect("a UTF-8 fixture path"),
        ],
    );
    commit_in(other.as_path(), "other.txt", "the other branch's work\n");
    let later_before: String = head_of(main.as_path());
    let later_registered: RegisteredBefore =
        registered_before(common.as_path()).expect("the registrations before the later merge");
    git(main.as_path(), &["merge", "--quiet", "other"]);
    let later: LandedSweep = sweep_the_landed_merge(
        root.as_path(),
        main.as_path(),
        common.as_path(),
        later_before.as_str(),
        &later_registered,
    );
    assert!(
        later
            .removed
            .iter()
            .any(|one| return one.worktree == feature)
            || later
                .handed_over
                .iter()
                .any(|one| return one.worktree == feature),
        "the kept worktree is retried and goes: {later:?}"
    );
    remove(root.as_path());
}

/// What:
///  A tie between two landing branches keeps both worktrees at the next landing too,
///  with one notice and one doctor line each.
/// Why:
///  A tie decided the worktree stays with its reason in the kept record;
///  later sweeps ask nothing about the maker and name it once.
#[test]
fn a_tie_keeps_both_worktrees_across_a_later_landing_with_one_notice_and_one_doctor_line() {
    let root: PathBuf = fixture("maker-tie");
    let main: PathBuf = repository(root.as_path(), "main");
    let common: PathBuf = main.join(".git");
    commit_in(main.as_path(), "README.md", "# fixture\n");
    let feature: PathBuf = root.join("feature");
    let task: PathBuf = root.join("task");
    git(
        main.as_path(),
        &[
            "worktree",
            "add",
            "--quiet",
            "-b",
            "feature",
            feature.to_str().expect("a UTF-8 fixture path"),
        ],
    );
    git(
        main.as_path(),
        &[
            "worktree",
            "add",
            "--quiet",
            "-b",
            "task",
            task.to_str().expect("a UTF-8 fixture path"),
        ],
    );
    record(common.as_path(), feature.as_path()).expect("feature's add record");
    record(common.as_path(), task.as_path()).expect("task's add record");
    commit_in(feature.as_path(), "feature.txt", "the feature's own work\n");
    let tip: String = head_of(feature.as_path()).trim().to_owned();
    git(task.as_path(), &["reset", "--hard", "--quiet", "feature"]);
    set_reflog_second(common.as_path(), "feature", tip.as_str(), 1_798_492_300);
    set_reflog_second(common.as_path(), "task", tip.as_str(), 1_798_492_300);
    let before: String = head_of(main.as_path());
    let seen_before: RegisteredBefore =
        registered_before(common.as_path()).expect("the registrations before the merge");
    git(
        main.as_path(),
        &["merge", "--quiet", "--ff-only", "feature"],
    );
    let after: String = head_of(main.as_path());
    let table: PathBuf = an_empty_process_table(root.as_path());
    let context = git_context();
    let lineage: Lineage<'_> = Lineage::read(&context, common.as_path());
    let found = crate::extra_working_folders_for_one_project::making_a_worktree_quickly::worktree_landed_removal_landed_branches::candidates_landed_by_merge_with_reasons(
        &context,
        main.as_path(),
        common.as_path(),
        before.as_str(),
        after.trim(),
        "main",
        &lineage,
    )
    .expect("the landed candidates");
    let candidates: Vec<_> = found
        .into_iter()
        .map(|one| {
            return crate::extra_working_folders_for_one_project::making_a_worktree_quickly::worktree_landed_sweep_record::LandedCandidate {
                reference: one.landing.reference,
                tip: one.landing.tip,
                kept_reason: one.kept_reason,
            };
        })
        .collect();
    assert_eq!(
        candidates.len(),
        2,
        "the feature and task branches: {candidates:?}"
    );
    let sweep_record = crate::extra_working_folders_for_one_project::making_a_worktree_quickly::worktree_landed_sweep_record::LandedSweepRecord {
        landed_branch: String::from("main"),
        before: before.clone(),
        after: after.trim().to_owned(),
        source_root: Some(main.clone()),
        candidates,
        registered_before: seen_before.admins(),
    };
    let item = crate::extra_working_folders_for_one_project::making_a_worktree_quickly::worktree_landed_sweep_record::record_sweep(
        common.as_path(),
        &sweep_record,
    )
    .expect("the sweep record");
    let verdict = crate::the_background_commit_helper::after_commit_work_of_the_service::service_work_landed_sweep::handle_landed_sweep(
        Some(&context),
        &item,
        table.as_path(),
    );
    assert_eq!(verdict, Verdict::Done, "the tie sweep finishes");
    let kept = crate::extra_working_folders_for_one_project::removing_a_linked_worktree::worktree_landed_kept_retry::remembered_kept(
        common.as_path(),
    );
    for worktree in [&feature, &task] {
        assert!(
            kept.iter().any(|record| {
                return record.worktree == *worktree && record.tip_kept_reason.is_some();
            }),
            "each tied worktree keeps its reason: {kept:?}"
        );
    }
    let notices = crate::extra_working_folders_for_one_project::filling_one_worktree_from_the_whole_source_and_reading_the_worktrees_already_there::worktree_kept_notices::kept_worktree_notices(
        common.as_path(),
    );
    assert_eq!(notices.len(), 2, "one notice for each tied worktree");
    for notice in &notices {
        crate::extra_working_folders_for_one_project::removing_a_linked_worktree::worktree_remove_hand_over_kept_worktree_notice::note_kept_notice_claimed(
            common.as_path(),
            notice,
        );
    }
    let texts: Vec<String> = shown_notices(notices);
    assert_eq!(texts.len(), 2, "both tied worktrees are named once");
    let other: PathBuf = root.join("other");
    git(
        main.as_path(),
        &[
            "worktree",
            "add",
            "--quiet",
            "-b",
            "other",
            other.to_str().expect("a UTF-8 fixture path"),
        ],
    );
    record(common.as_path(), other.as_path()).expect("other's add record");
    commit_in(other.as_path(), "other.txt", "the other branch's work\n");
    let other_tip: String = head_of(other.as_path()).trim().to_owned();
    let later_before: String = head_of(main.as_path());
    let later_registered: RegisteredBefore =
        registered_before(common.as_path()).expect("the registrations before the later merge");
    git(
        main.as_path(),
        &[
            "merge",
            "--quiet",
            "--no-ff",
            "--message=land other",
            "other",
        ],
    );
    let later_record = crate::extra_working_folders_for_one_project::making_a_worktree_quickly::worktree_landed_sweep_record::LandedSweepRecord {
        landed_branch: String::from("main"),
        before: later_before,
        after: head_of(main.as_path()),
        source_root: Some(main.clone()),
        candidates: vec![crate::extra_working_folders_for_one_project::making_a_worktree_quickly::worktree_landed_sweep_record::LandedCandidate {
            reference: String::from("refs/heads/other"),
            tip: other_tip,
            kept_reason: None,
        }],
        registered_before: later_registered.admins(),
    };
    let later_item = crate::extra_working_folders_for_one_project::making_a_worktree_quickly::worktree_landed_sweep_record::record_sweep(
        common.as_path(),
        &later_record,
    )
    .expect("the later sweep record");
    let later_verdict = crate::the_background_commit_helper::after_commit_work_of_the_service::service_work_landed_sweep::handle_landed_sweep(
        Some(&context),
        &later_item,
        table.as_path(),
    );
    assert_eq!(later_verdict, Verdict::Done, "the later sweep finishes");
    assert!(
        feature.exists() && task.exists(),
        "both tied worktrees stay at the next landing"
    );
    let kept_after = crate::extra_working_folders_for_one_project::removing_a_linked_worktree::worktree_landed_kept_retry::remembered_kept(
        common.as_path(),
    );
    for worktree in [&feature, &task] {
        assert!(
            kept_after.iter().any(|record| {
                return record.worktree == *worktree && record.tip_kept_reason.is_some();
            }),
            "the later landing never retries a tied worktree into a removal: {kept_after:?}"
        );
    }
    let work: PathBuf = crate::a_hidden_copy_of_git_data_for_preparing_commits::keeping_the_queue_of_work_a_landed_commit_leaves::work_item_record::work_directory(
        common.as_path(),
    );
    let pending: PathBuf = crate::what_the_wrapper_and_the_commit_helper_say_to_each_other::the_names_states_lease_and_verdicts_of_a_queued_work_item::work_item_state_directories_and_claim_names::state_directory(
        work.as_path(),
        crate::what_the_wrapper_and_the_commit_helper_say_to_each_other::the_names_states_lease_and_verdicts_of_a_queued_work_item::work_item_state_directories_and_claim_names::PENDING,
    );
    let mut tied_queued: usize = 0;
    if let Ok(entries) = std::fs::read_dir(pending.as_path()) {
        for entry in entries.flatten() {
            let text: String = std::fs::read_to_string(entry.path()).unwrap_or_default();
            for worktree in [&feature, &task] {
                if text.contains(worktree.display().to_string().as_str()) {
                    tied_queued += 1;
                }
            }
        }
    }
    assert_eq!(
        tied_queued, 0,
        "no tied worktree is retried into a removal, so none has a removal queued"
    );
    let later_notices = crate::extra_working_folders_for_one_project::filling_one_worktree_from_the_whole_source_and_reading_the_worktrees_already_there::worktree_kept_notices::kept_worktree_notices(
        common.as_path(),
    );
    assert!(
        later_notices.is_empty(),
        "the notice came once: {later_notices:?}"
    );
    let doctor = crate::extra_working_folders_for_one_project::removing_a_linked_worktree::worktree_remove_hand_over_kept_worktree_notice::doctor_kept_worktree_lines(
        common.as_path(),
    );
    for worktree in [&feature, &task] {
        let worktree_text: String = worktree.display().to_string();
        let line_count: usize = doctor
            .lines()
            .filter(|line| return line.contains(worktree_text.as_str()))
            .count();
        assert_eq!(
            line_count, 1,
            "doctor lists the tied worktree once: {doctor}"
        );
    }
    assert!(
        doctor.contains("git worktree remove"),
        "the doctor line gives the command that removes it: {doctor}"
    );
    remove(root.as_path());
}

/// What:
///  Run the service's landed sweep for one merge just made,
///  through the durable record its merge writes,
///  and answer the service journal lines it logged.
/// Why:
///  A control reads what the service records,
///  including the lines it says about a kept worktree.
fn sweep_merge_as_the_service(
    common_dir: &Path,
    receiving: &Path,
    landed_branch: &str,
    before: &str,
    after: &str,
    registered_before: &RegisteredBefore,
    proc_root: &Path,
) -> Vec<String> {
    let context = git_context();
    let lineage: Lineage<'_> = Lineage::read(&context, common_dir);
    let found = crate::extra_working_folders_for_one_project::making_a_worktree_quickly::worktree_landed_removal_landed_branches::candidates_landed_by_merge_with_reasons(
        &context,
        receiving,
        common_dir,
        before,
        after,
        landed_branch,
        &lineage,
    )
    .expect("the landed candidates");
    let candidates: Vec<crate::extra_working_folders_for_one_project::making_a_worktree_quickly::worktree_landed_sweep_record::LandedCandidate> = found
        .into_iter()
        .map(|one| {
            return crate::extra_working_folders_for_one_project::making_a_worktree_quickly::worktree_landed_sweep_record::LandedCandidate {
                reference: one.landing.reference,
                tip: one.landing.tip,
                kept_reason: one.kept_reason,
            };
        })
        .collect();
    let sweep_record = crate::extra_working_folders_for_one_project::making_a_worktree_quickly::worktree_landed_sweep_record::LandedSweepRecord {
        landed_branch: landed_branch.to_owned(),
        before: before.to_owned(),
        after: after.to_owned(),
        source_root: Some(receiving.to_path_buf()),
        candidates,
        registered_before: registered_before.admins(),
    };
    let item = crate::extra_working_folders_for_one_project::making_a_worktree_quickly::worktree_landed_sweep_record::record_sweep(
        common_dir,
        &sweep_record,
    )
    .expect("the sweep record");
    let mut verdict: Option<Verdict> = None;
    let entries = crate::what_the_wrapper_and_the_commit_helper_say_to_each_other::log_lines_of_the_commit_service::service_timing_log_entry::capture::entries_of(|| {
        verdict = Some(
            crate::the_background_commit_helper::after_commit_work_of_the_service::service_work_landed_sweep::handle_landed_sweep(
                Some(&context),
                &item,
                proc_root,
            ),
        );
    });
    assert_eq!(verdict, Some(Verdict::Done), "the sweep finishes");
    return entries
        .into_iter()
        .map(|entry| return entry.message)
        .collect();
}

/// What:
///  A worktree kept for a tip whose maker could not be told keeps its new record
///  when its branch commits again and a later landing cannot tell its maker either.
/// Why:
///  The retry pass read the earlier record before the candidate pass wrote the new one,
///  and treating the earlier record's older tip as a move deleted the new record,
///  so doctor stopped listing the worktree and the sweep said somebody began to work there again.
#[test]
fn a_kept_worktree_kept_again_for_its_tip_keeps_its_record_and_doctor_line() {
    monochromatic_git_policy_test_fixtures::the_fixtures_a_git_policy_test_starts::the_statements_of_the_run::the_run_states_this();
    let root: PathBuf = fixture("maker-tie-new-commit-kept-again");
    let main: PathBuf = repository(root.as_path(), "main");
    commit_in(main.as_path(), "README.md", "# fixture\n");
    let common: PathBuf = main.join(".git");
    let feature: PathBuf = root.join("feature");
    let task: PathBuf = root.join("task");
    git(
        main.as_path(),
        &[
            "worktree",
            "add",
            "--quiet",
            "-b",
            "feature",
            feature.to_str().expect("a UTF-8 fixture path"),
        ],
    );
    git(
        main.as_path(),
        &[
            "worktree",
            "add",
            "--quiet",
            "-b",
            "task",
            task.to_str().expect("a UTF-8 fixture path"),
        ],
    );
    record(common.as_path(), feature.as_path()).expect("feature's add record");
    record(common.as_path(), task.as_path()).expect("task's add record");
    commit_in(feature.as_path(), "feature.txt", "the feature's own work\n");
    let first_tip: String = head_of(feature.as_path()).trim().to_owned();
    git(task.as_path(), &["reset", "--hard", "--quiet", "feature"]);
    set_reflog_second(
        common.as_path(),
        "feature",
        first_tip.as_str(),
        1_798_493_100,
    );
    set_reflog_second(common.as_path(), "task", first_tip.as_str(), 1_798_493_100);
    let before: String = head_of(main.as_path());
    let seen_before: RegisteredBefore =
        registered_before(common.as_path()).expect("the registrations before the merge");
    git(
        main.as_path(),
        &["merge", "--quiet", "--ff-only", "feature"],
    );
    let after: String = head_of(main.as_path());
    let table: PathBuf = an_empty_process_table(root.as_path());
    let first_log: Vec<String> = sweep_merge_as_the_service(
        common.as_path(),
        main.as_path(),
        "main",
        before.trim(),
        after.trim(),
        &seen_before,
        table.as_path(),
    );
    assert!(
        first_log
            .iter()
            .all(|line| return !line.contains("somebody began to work there again")),
        "the first tie keeps both worktrees without saying they were worked in: {first_log:?}"
    );
    let first_notices = crate::extra_working_folders_for_one_project::filling_one_worktree_from_the_whole_source_and_reading_the_worktrees_already_there::worktree_kept_notices::kept_worktree_notices(
        common.as_path(),
    );
    for notice in &first_notices {
        crate::extra_working_folders_for_one_project::removing_a_linked_worktree::worktree_remove_hand_over_kept_worktree_notice::note_kept_notice_claimed(
            common.as_path(),
            notice,
        );
    }
    let _first_words: Vec<String> = shown_notices(first_notices);
    commit_in(
        feature.as_path(),
        "second.txt",
        "the feature's next commit\n",
    );
    let second_tip: String = head_of(feature.as_path()).trim().to_owned();
    let rival: PathBuf = root.join("rival");
    git(
        main.as_path(),
        &[
            "worktree",
            "add",
            "--quiet",
            "-b",
            "rival",
            rival.to_str().expect("a UTF-8 fixture path"),
            "main",
        ],
    );
    record(common.as_path(), rival.as_path()).expect("rival's add record");
    git(rival.as_path(), &["reset", "--hard", "--quiet", "feature"]);
    set_reflog_second(
        common.as_path(),
        "feature",
        second_tip.as_str(),
        1_798_493_200,
    );
    set_reflog_second(
        common.as_path(),
        "rival",
        second_tip.as_str(),
        1_798_493_200,
    );
    let second_before: String = head_of(main.as_path());
    let second_seen: RegisteredBefore =
        registered_before(common.as_path()).expect("the registrations before the next merge");
    git(
        main.as_path(),
        &["merge", "--quiet", "--ff-only", "feature"],
    );
    let second_after: String = head_of(main.as_path());
    let second_log: Vec<String> = sweep_merge_as_the_service(
        common.as_path(),
        main.as_path(),
        "main",
        second_before.trim(),
        second_after.trim(),
        &second_seen,
        table.as_path(),
    );
    assert!(
        second_log
            .iter()
            .all(|line| return !line.contains("somebody began to work there again")),
        "the next tie keeps the worktree without saying somebody worked there: {second_log:?}"
    );
    let second_notices = crate::extra_working_folders_for_one_project::filling_one_worktree_from_the_whole_source_and_reading_the_worktrees_already_there::worktree_kept_notices::kept_worktree_notices(
        common.as_path(),
    );
    for notice in &second_notices {
        crate::extra_working_folders_for_one_project::removing_a_linked_worktree::worktree_remove_hand_over_kept_worktree_notice::note_kept_notice_claimed(
            common.as_path(),
            notice,
        );
    }
    let second_words: Vec<String> = shown_notices(second_notices);
    assert!(
        second_words
            .iter()
            .all(|line| return !line.contains("somebody began to work there again")),
        "the notice names no work that did not happen: {second_words:?}"
    );
    let doctor: String = crate::extra_working_folders_for_one_project::removing_a_linked_worktree::worktree_remove_hand_over_kept_worktree_notice::doctor_kept_worktree_lines(
        common.as_path(),
    );
    let feature_word: String = feature.display().to_string();
    let feature_line: &str = doctor
        .lines()
        .find(|line| return line.contains(feature_word.as_str()))
        .unwrap_or_else(|| panic!("doctor still lists the worktree: {doctor}"));
    assert!(
        feature_line.contains("feature or rival"),
        "doctor lists the new reason: {feature_line}"
    );
    assert!(
        !doctor.contains("somebody began to work there again"),
        "doctor says nobody began to work there again: {doctor}"
    );
    let kept = crate::extra_working_folders_for_one_project::removing_a_linked_worktree::worktree_landed_kept_retry::remembered_kept(
        common.as_path(),
    );
    let record_of_feature = kept
        .iter()
        .find(|one| return one.worktree == feature)
        .expect("the worktree keeps its record");
    assert_eq!(
        record_of_feature.tip, second_tip,
        "the record names the new tip"
    );
    assert!(
        record_of_feature
            .tip_kept_reason
            .as_deref()
            .is_some_and(|why| return why.contains("feature or rival")),
        "the record names the new reason: {record_of_feature:?}"
    );
    remove(root.as_path());
}

/// What:
///  A worktree kept because another branch builds on its new tip keeps its new record
///  when the passing sweep's retry pass still holds the earlier record of its older tip.
/// Why:
///  The builder keep wrote its record before the retry pass,
///  and a retry that deleted by name removed it and said somebody began to work there again.
///  The child is made from main and merges the gate,
///  so it holds the gate's new tip and was not itself made at that tip,
///  which is the branch another one still builds on.
#[test]
fn a_kept_worktree_kept_again_for_a_builder_keeps_its_record_and_doctor_line() {
    monochromatic_git_policy_test_fixtures::the_fixtures_a_git_policy_test_starts::the_statements_of_the_run::the_run_states_this();
    let root: PathBuf = fixture("landed-kept-builder-new-commit");
    let main: PathBuf = repository(root.as_path(), "main");
    commit_in(main.as_path(), "README.md", "# fixture\n");
    let common: PathBuf = main.join(".git");
    let older: PathBuf = root.join("older");
    let gate: PathBuf = root.join("gate");
    let child: PathBuf = root.join("child");
    git(main.as_path(), &["branch", "older", "main"]);
    git(
        main.as_path(),
        &[
            "worktree",
            "add",
            "--quiet",
            older.to_str().expect("a UTF-8 fixture path"),
            "older",
        ],
    );
    git(
        main.as_path(),
        &[
            "worktree",
            "add",
            "--quiet",
            "-b",
            "gate",
            gate.to_str().expect("a UTF-8 fixture path"),
            "older",
        ],
    );
    record(common.as_path(), gate.as_path()).expect("the gate worktree's record");
    commit_in(gate.as_path(), "gate.txt", "the gate's work\n");
    let earlier_tip: String = head_of(gate.as_path()).trim().to_owned();
    let registration: PathBuf = admin_of(gate.as_path());
    let identity: String = crate::extra_working_folders_for_one_project::removing_a_linked_worktree::worktree_remove_hand_over_records_beside_the_registration::identity_standing_there(
        gate.as_path(),
        registration.as_path(),
    )
    .expect("the identity of the gate worktree");
    let earlier = crate::extra_working_folders_for_one_project::removing_a_linked_worktree::worktree_branch_tips_merged_into_a_destination::RememberedKept {
        worktree: gate.clone(),
        registration,
        identity,
        branch: String::from("refs/heads/gate"),
        destination: String::from("older"),
        tip: earlier_tip,
        landed_commit: None,
        source_root: Some(older.clone()),
        notice: None,
        tip_kept_reason: None,
    };
    crate::extra_working_folders_for_one_project::removing_a_linked_worktree::worktree_landed_kept_retry::remember_kept(
        common.as_path(),
        &earlier,
    )
    .expect("the earlier kept record");
    commit_in(gate.as_path(), "gate2.txt", "the gate's next work\n");
    let next_tip: String = head_of(gate.as_path()).trim().to_owned();
    git(
        main.as_path(),
        &[
            "worktree",
            "add",
            "--quiet",
            "-b",
            "child",
            child.to_str().expect("a UTF-8 fixture path"),
            "main",
        ],
    );
    git(child.as_path(), &["merge", "--quiet", "gate"]);
    record(common.as_path(), child.as_path()).expect("the child worktree's record");
    commit_in(child.as_path(), "child.txt", "work built on the gate\n");
    let before: String = head_of(older.as_path());
    let registered_before: RegisteredBefore = registrations_now(&Landed {
        root: root.clone(),
        main: main.clone(),
        common: common.clone(),
        worktree: gate.clone(),
    });
    git(older.as_path(), &["merge", "--quiet", "--ff-only", "gate"]);
    let after: String = head_of(older.as_path());
    let table: PathBuf = an_empty_process_table(root.as_path());
    let logged: Vec<String> = sweep_merge_as_the_service(
        common.as_path(),
        older.as_path(),
        "older",
        before.trim(),
        after.trim(),
        &registered_before,
        table.as_path(),
    );
    assert!(
        logged
            .iter()
            .all(|line| return !line.contains("somebody began to work there again")),
        "the builder keep says nobody began to work there: {logged:?}"
    );
    let notices = crate::extra_working_folders_for_one_project::filling_one_worktree_from_the_whole_source_and_reading_the_worktrees_already_there::worktree_kept_notices::kept_worktree_notices(
        common.as_path(),
    );
    for notice in &notices {
        crate::extra_working_folders_for_one_project::removing_a_linked_worktree::worktree_remove_hand_over_kept_worktree_notice::note_kept_notice_claimed(
            common.as_path(),
            notice,
        );
    }
    let words: Vec<String> = shown_notices(notices);
    assert!(
        words
            .iter()
            .all(|line| return !line.contains("somebody began to work there again")),
        "the notice names no work that did not happen: {words:?}"
    );
    let doctor: String = crate::extra_working_folders_for_one_project::removing_a_linked_worktree::worktree_remove_hand_over_kept_worktree_notice::doctor_kept_worktree_lines(
        common.as_path(),
    );
    let gate_word: String = gate.display().to_string();
    let gate_line: &str = doctor
        .lines()
        .find(|line| return line.contains(gate_word.as_str()))
        .unwrap_or_else(|| {
            panic!("doctor still lists the worktree: {doctor}; the sweep said {logged:?}, the notices {words:?}")
        });
    assert!(
        gate_line.contains("refs/heads/child") && gate_line.contains("still built on"),
        "doctor lists the builder reason: {gate_line}"
    );
    let kept = crate::extra_working_folders_for_one_project::removing_a_linked_worktree::worktree_landed_kept_retry::remembered_kept(
        common.as_path(),
    );
    let record_of_gate = kept
        .iter()
        .find(|one| return one.worktree == gate)
        .expect("the worktree keeps its record");
    assert_eq!(record_of_gate.tip, next_tip, "the record names the new tip");
    remove(root.as_path());
}

/// What:
///  The retry pass deletes a record only when it is the one it read.
/// Why:
///  A newer record written for the same worktree after the pass read the earlier one
///  is another sweep's statement and is not the pass's to delete.
#[test]
fn a_retry_only_deletes_the_record_it_read() {
    monochromatic_git_policy_test_fixtures::the_fixtures_a_git_policy_test_starts::the_statements_of_the_run::the_run_states_this();
    let landed: Landed = a_repository_with_a_worktree("landed-retry-record-read");
    let registration: PathBuf = admin_of(landed.worktree.as_path());
    let identity: String = crate::extra_working_folders_for_one_project::removing_a_linked_worktree::worktree_remove_hand_over_records_beside_the_registration::identity_standing_there(
        landed.worktree.as_path(),
        registration.as_path(),
    )
    .expect("the identity of the worktree");
    let earlier = crate::extra_working_folders_for_one_project::removing_a_linked_worktree::worktree_branch_tips_merged_into_a_destination::RememberedKept {
        worktree: landed.worktree.clone(),
        registration: registration.clone(),
        identity: identity.clone(),
        branch: String::from("refs/heads/feature"),
        destination: String::from("main"),
        tip: String::from("0000000000000000000000000000000000000000"),
        landed_commit: None,
        source_root: Some(landed.main.clone()),
        notice: None,
        tip_kept_reason: Some(String::from("the earlier reason")),
    };
    let current_tip: String = head_of(landed.worktree.as_path()).trim().to_owned();
    let newer = crate::extra_working_folders_for_one_project::removing_a_linked_worktree::worktree_branch_tips_merged_into_a_destination::RememberedKept {
        tip: current_tip,
        tip_kept_reason: Some(String::from("the newer reason")),
        ..earlier.clone()
    };
    crate::extra_working_folders_for_one_project::removing_a_linked_worktree::worktree_landed_kept_retry::remember_kept(
        landed.common.as_path(),
        &newer,
    )
    .expect("the newer record stands on disk");
    let context = git_context();
    let registered_before: RegisteredBefore = registrations_now(&landed);
    let table: PathBuf = an_empty_process_table(landed.root.as_path());
    let place: LandedPlace<'_> = place_of(
        &landed,
        &context,
        &registered_before,
        table.as_path(),
        landed.common.as_path(),
    );
    let lineage: Lineage<'_> = Lineage::read(&context, landed.common.as_path());
    let registered =
        registered_worktrees(landed.common.as_path()).expect("the registered worktrees");
    let control = LandedSweepControl::none();
    let already_looked: std::collections::HashSet<PathBuf> = std::collections::HashSet::new();
    let progress = crate::extra_working_folders_for_one_project::making_a_worktree_quickly::worktree_landed_removal_records::LandedSweepProgress {
        control: &control,
        already_looked: &already_looked,
        sweep_id: None,
    };
    let examined_this_sweep: std::collections::HashSet<PathBuf> = std::collections::HashSet::new();
    let mut sweep: LandedSweep = LandedSweep::default();
    crate::extra_working_folders_for_one_project::making_a_worktree_quickly::worktree_landed_removal_remembered_worktrees::retry_remembered(
        &place,
        &no_service_answers,
        &[earlier],
        registered.as_slice(),
        &examined_this_sweep,
        &lineage,
        &mut sweep,
        &progress,
    );
    let kept = crate::extra_working_folders_for_one_project::removing_a_linked_worktree::worktree_landed_kept_retry::remembered_kept(
        landed.common.as_path(),
    );
    assert_eq!(
        kept,
        vec![newer],
        "the newer record is not the one the retry read, so it stays"
    );
    remove(landed.root.as_path());
}

/// What:
///  After the maker's branch is deleted,
///  a later landing leaves the taker's worktree alone.
/// Why:
///  The taker was passed over in silence at the landing;
///  evidence only gets worse with time,
///  so no later landing looks again at worktrees an earlier one passed over.
#[test]
fn a_taker_stays_when_the_makers_branch_is_deleted_before_another_landing() {
    let root: PathBuf = fixture("maker-deleted-then-later-landing");
    let main: PathBuf = repository(root.as_path(), "main");
    let common: PathBuf = main.join(".git");
    commit_in(main.as_path(), "README.md", "# fixture\n");
    let maker: PathBuf = root.join("maker");
    let task: PathBuf = root.join("task");
    git(
        main.as_path(),
        &[
            "worktree",
            "add",
            "--quiet",
            "-b",
            "maker",
            maker.to_str().expect("a UTF-8 fixture path"),
        ],
    );
    git(
        main.as_path(),
        &[
            "worktree",
            "add",
            "--quiet",
            "-b",
            "task",
            task.to_str().expect("a UTF-8 fixture path"),
        ],
    );
    record(common.as_path(), maker.as_path()).expect("maker's add record");
    record(common.as_path(), task.as_path()).expect("task's add record");
    commit_in(maker.as_path(), "own.txt", "the maker's own work\n");
    let tip: String = head_of(maker.as_path()).trim().to_owned();
    git(task.as_path(), &["reset", "--hard", "--quiet", "maker"]);
    set_reflog_second(common.as_path(), "maker", tip.as_str(), 1_798_492_400);
    set_reflog_second(common.as_path(), "task", tip.as_str(), 1_798_492_410);
    let before: String = head_of(main.as_path());
    let seen_before: RegisteredBefore =
        registered_before(common.as_path()).expect("the registrations before the merge");
    git(main.as_path(), &["merge", "--quiet", "--ff-only", "maker"]);
    let first: LandedSweep = sweep_the_landed_merge(
        root.as_path(),
        main.as_path(),
        common.as_path(),
        before.as_str(),
        &seen_before,
    );
    assert!(
        !first.removed.iter().any(|one| return one.worktree == task)
            && !first
                .handed_over
                .iter()
                .any(|one| return one.worktree == task)
            && !first.kept.iter().any(|kept| return kept.worktree == task),
        "the taker is passed over in silence at the landing: {first:?}"
    );
    assert!(task.exists(), "the taker's worktree stands");
    // The landing removes a finished worktree on the spot where it can,
    // and hands it over where Git must do it (`remove_here_or_hand_over`).
    // Both are right, and this control only needs the maker gone.
    if maker.exists() {
        git(
            main.as_path(),
            &[
                "worktree",
                "remove",
                maker.to_str().expect("a UTF-8 fixture path"),
            ],
        );
    }
    git(main.as_path(), &["branch", "--delete", "--force", "maker"]);
    let other: PathBuf = root.join("other");
    git(
        main.as_path(),
        &[
            "worktree",
            "add",
            "--quiet",
            "-b",
            "other",
            other.to_str().expect("a UTF-8 fixture path"),
        ],
    );
    record(common.as_path(), other.as_path()).expect("other's add record");
    commit_in(other.as_path(), "other.txt", "the other branch's work\n");
    let later_before: String = head_of(main.as_path());
    let later_registered: RegisteredBefore =
        registered_before(common.as_path()).expect("the registrations before the later merge");
    git(
        main.as_path(),
        &[
            "merge",
            "--quiet",
            "--no-ff",
            "--message=land other",
            "other",
        ],
    );
    let later: LandedSweep = sweep_the_landed_merge(
        root.as_path(),
        main.as_path(),
        common.as_path(),
        later_before.as_str(),
        &later_registered,
    );
    assert!(
        task.exists(),
        "the taker's worktree stays at the later landing"
    );
    assert!(
        !later.removed.iter().any(|one| return one.worktree == task)
            && !later
                .handed_over
                .iter()
                .any(|one| return one.worktree == task)
            && !later.kept.iter().any(|kept| return kept.worktree == task)
            && !later.unproven.iter().any(|one| return one.worktree == task),
        "no later landing looks again at the taker: {later:?}"
    );
    assert!(
        crate::extra_working_folders_for_one_project::removing_a_linked_worktree::worktree_landed_kept_retry::remembered_kept(
            common.as_path()
        )
        .iter()
        .all(|record| return record.worktree != task),
        "the taker has no retry record"
    );
    remove(root.as_path());
}

/// What:
///  A fresh worktree updated from remote main stays kept with the remote named when the remote-tracking reflog is gone.
/// Why:
///  The only witness that could tell the tip came from outside holds it now but keeps no readable reflog,
///  so the maker cannot be told and the worktree stays with that reason in its kept record.
#[test]
fn a_fresh_task_stays_kept_when_the_remote_tracking_reflog_is_gone() {
    let (root, main, common, task, base, tip) = a_fresh_task_updated_from_the_remote(
        "maker-remote-reflog-gone",
        &["merge", "--quiet", "--ff-only", "origin/main"],
    );
    let origin_log: PathBuf = common.join("logs/refs/remotes/origin/main");
    std::fs::remove_file(origin_log.as_path()).expect("the remote-tracking reflog is gone");
    let seen_before: RegisteredBefore =
        registered_before(common.as_path()).expect("the registrations before the merge");
    git(
        main.as_path(),
        &["merge", "--quiet", "--ff-only", "origin/main"],
    );
    set_reflog_second(common.as_path(), "main", tip.as_str(), 1_798_491_300);
    let sweep: LandedSweep = sweep_the_landed_merge(
        root.as_path(),
        main.as_path(),
        common.as_path(),
        base.as_str(),
        &seen_before,
    );
    assert!(task.exists(), "the task worktree stays");
    assert!(
        sweep
            .kept
            .iter()
            .any(|kept| return kept.worktree == task && kept.why.contains("origin/main")),
        "the kept reason names the remote-tracking branch: {sweep:?}"
    );
    assert!(
        crate::extra_working_folders_for_one_project::removing_a_linked_worktree::worktree_landed_kept_retry::remembered_kept(
            common.as_path()
        )
        .iter()
        .any(|record| return record.worktree == task && record.tip_kept_reason.is_some()),
        "the worktree gets its retry record with the reason"
    );
    remove(root.as_path());
}

/// What:
///  A tied worktree whose branch makes one more commit and lands goes like any other finished worktree,
///  and its old kept record and doctor line go with it.
/// Why:
///  The record with a tip-kept reason is never retried into a removal while it names the old tip;
///  a later commit that lands is a new candidate and is removed like any other finished worktree.
#[test]
fn a_tied_worktree_that_commits_and_lands_goes_with_its_kept_record_and_doctor_line() {
    let root: PathBuf = fixture("maker-tie-then-commits-and-lands");
    let main: PathBuf = repository(root.as_path(), "main");
    let common: PathBuf = main.join(".git");
    commit_in(main.as_path(), "README.md", "# fixture\n");
    let feature: PathBuf = root.join("feature");
    let task: PathBuf = root.join("task");
    git(
        main.as_path(),
        &[
            "worktree",
            "add",
            "--quiet",
            "-b",
            "feature",
            feature.to_str().expect("a UTF-8 fixture path"),
        ],
    );
    git(
        main.as_path(),
        &[
            "worktree",
            "add",
            "--quiet",
            "-b",
            "task",
            task.to_str().expect("a UTF-8 fixture path"),
        ],
    );
    record(common.as_path(), feature.as_path()).expect("feature's add record");
    record(common.as_path(), task.as_path()).expect("task's add record");
    commit_in(feature.as_path(), "feature.txt", "the feature's own work\n");
    let tip: String = head_of(feature.as_path()).trim().to_owned();
    git(task.as_path(), &["reset", "--hard", "--quiet", "feature"]);
    set_reflog_second(common.as_path(), "feature", tip.as_str(), 1_798_492_500);
    set_reflog_second(common.as_path(), "task", tip.as_str(), 1_798_492_500);
    let before: String = head_of(main.as_path());
    let seen_before: RegisteredBefore =
        registered_before(common.as_path()).expect("the registrations before the merge");
    git(
        main.as_path(),
        &["merge", "--quiet", "--ff-only", "feature"],
    );
    let after: String = head_of(main.as_path());
    let table: PathBuf = an_empty_process_table(root.as_path());
    let context = git_context();
    let lineage: Lineage<'_> = Lineage::read(&context, common.as_path());
    let found = crate::extra_working_folders_for_one_project::making_a_worktree_quickly::worktree_landed_removal_landed_branches::candidates_landed_by_merge_with_reasons(
        &context,
        main.as_path(),
        common.as_path(),
        before.as_str(),
        after.trim(),
        "main",
        &lineage,
    )
    .expect("the landed candidates");
    let candidates: Vec<_> = found
        .into_iter()
        .map(|one| {
            return crate::extra_working_folders_for_one_project::making_a_worktree_quickly::worktree_landed_sweep_record::LandedCandidate {
                reference: one.landing.reference,
                tip: one.landing.tip,
                kept_reason: one.kept_reason,
            };
        })
        .collect();
    let sweep_record = crate::extra_working_folders_for_one_project::making_a_worktree_quickly::worktree_landed_sweep_record::LandedSweepRecord {
        landed_branch: String::from("main"),
        before: before.clone(),
        after: after.trim().to_owned(),
        source_root: Some(main.clone()),
        candidates,
        registered_before: seen_before.admins(),
    };
    let item = crate::extra_working_folders_for_one_project::making_a_worktree_quickly::worktree_landed_sweep_record::record_sweep(
        common.as_path(),
        &sweep_record,
    )
    .expect("the sweep record");
    let verdict = crate::the_background_commit_helper::after_commit_work_of_the_service::service_work_landed_sweep::handle_landed_sweep(
        Some(&context),
        &item,
        table.as_path(),
    );
    assert_eq!(verdict, Verdict::Done, "the tie sweep finishes");
    let notices = crate::extra_working_folders_for_one_project::filling_one_worktree_from_the_whole_source_and_reading_the_worktrees_already_there::worktree_kept_notices::kept_worktree_notices(
        common.as_path(),
    );
    for notice in &notices {
        crate::extra_working_folders_for_one_project::removing_a_linked_worktree::worktree_remove_hand_over_kept_worktree_notice::note_kept_notice_claimed(
            common.as_path(),
            notice,
        );
    }
    let _texts: Vec<String> = shown_notices(notices);
    let doctor_before = crate::extra_working_folders_for_one_project::removing_a_linked_worktree::worktree_remove_hand_over_kept_worktree_notice::doctor_kept_worktree_lines(
        common.as_path(),
    );
    assert!(
        doctor_before.contains(feature.display().to_string().as_str()),
        "doctor lists the tied feature worktree: {doctor_before}"
    );
    commit_in(
        feature.as_path(),
        "second.txt",
        "the feature's next commit\n",
    );
    let next_tip: String = head_of(feature.as_path()).trim().to_owned();
    set_reflog_second(
        common.as_path(),
        "feature",
        next_tip.as_str(),
        1_798_492_600,
    );
    let next_before: String = head_of(main.as_path());
    let next_seen: RegisteredBefore =
        registered_before(common.as_path()).expect("the registrations before the next merge");
    git(
        main.as_path(),
        &["merge", "--quiet", "--ff-only", "feature"],
    );
    let next_after: String = head_of(main.as_path());
    let place: LandedPlace<'_> = LandedPlace {
        context: &context,
        cwd: main.as_path(),
        common_dir: common.as_path(),
        current_root: Some(main.as_path()),
        proc_root: table.as_path(),
        registered_before: &next_seen,
        git_dir: common.as_path(),
        told: &no_service_answers,
    };
    let next_sweep: LandedSweep =
        sweep_landed_worktrees(&place, next_before.as_str(), next_after.as_str(), "main");
    assert!(
        the_sweep_took_the_worktree(&next_sweep, feature.as_path()),
        "the next commit of the tied branch lands and goes: {next_sweep:?}"
    );
    if let Some(handed) = next_sweep
        .handed_over
        .iter()
        .find(|one| return one.worktree == feature)
    {
        let removal_verdict = crate::extra_working_folders_for_one_project::removing_a_linked_worktree::worktree_remove_hand_over_service_removal::delete_subvolume_of_with(
            Some(&context),
            &handed.record,
            table.as_path(),
        );
        assert_eq!(removal_verdict, Verdict::Done, "the removal finishes");
    }
    assert!(
        !feature.exists(),
        "the worktree whose next commit landed is gone"
    );
    let kept = crate::extra_working_folders_for_one_project::removing_a_linked_worktree::worktree_landed_kept_retry::remembered_kept(
        common.as_path(),
    );
    assert!(
        kept.iter().all(|record| return record.worktree != feature),
        "the old kept record goes with the removal: {kept:?}"
    );
    let doctor_after = crate::extra_working_folders_for_one_project::removing_a_linked_worktree::worktree_remove_hand_over_kept_worktree_notice::doctor_kept_worktree_lines(
        common.as_path(),
    );
    assert!(
        !doctor_after.contains(feature.display().to_string().as_str()),
        "doctor no longer lists the removed worktree: {doctor_after}"
    );
    assert!(
        task.exists() && doctor_after.contains(task.display().to_string().as_str()),
        "the other tied worktree stays and is still listed: {doctor_after}"
    );
    remove(root.as_path());
}

/// What:
///  A branch whose commit was pushed to a remote that had no destination branch before,
///  with a later second push,
///  goes when it lands.
/// Why:
///  The first push writes the oldest line of `refs/remotes/<remote>/<destination>` with no commit before it,
///  and the second line starts at the pushed commit;
///  reading that start as a state held before the branch's move called the maker a taker.
#[test]
fn a_made_tip_pushed_to_a_new_remote_branch_with_a_second_push_goes() {
    let root: PathBuf = fixture("maker-pushed-new-remote-then-second-push");
    let remote: PathBuf = root.join("remote.git");
    git(
        root.as_path(),
        &[
            "init",
            "--quiet",
            "--bare",
            "--initial-branch=main",
            remote.to_str().expect("a UTF-8 fixture path"),
        ],
    );
    let main: PathBuf = repository(root.as_path(), "main");
    let common: PathBuf = main.join(".git");
    commit_in(main.as_path(), "README.md", "# fixture\n");
    git(
        main.as_path(),
        &[
            "remote",
            "add",
            "origin",
            remote.to_str().expect("a UTF-8 fixture path"),
        ],
    );
    let feature: PathBuf = root.join("feature");
    git(
        main.as_path(),
        &[
            "worktree",
            "add",
            "--quiet",
            "-b",
            "feature",
            feature.to_str().expect("a UTF-8 fixture path"),
        ],
    );
    record(common.as_path(), feature.as_path()).expect("feature's add record");
    commit_in(feature.as_path(), "feature.txt", "the feature's own work\n");
    let tip: String = head_of(feature.as_path()).trim().to_owned();
    set_reflog_second(common.as_path(), "feature", tip.as_str(), 1_798_492_700);
    git(
        feature.as_path(),
        &["push", "--quiet", "origin", "feature:main"],
    );
    set_reflog_second(
        common.as_path(),
        "refs/remotes/origin/main",
        tip.as_str(),
        1_798_492_800,
    );
    git(main.as_path(), &["branch", "later", "feature"]);
    git(main.as_path(), &["switch", "--quiet", "later"]);
    commit_in(main.as_path(), "later.txt", "the later work\n");
    let later: String = head_of(main.as_path()).trim().to_owned();
    git(main.as_path(), &["push", "--quiet", "origin", "later:main"]);
    set_reflog_second(
        common.as_path(),
        "refs/remotes/origin/main",
        later.as_str(),
        1_798_492_900,
    );
    git(main.as_path(), &["switch", "--quiet", "main"]);
    let before: String = head_of(main.as_path());
    let seen_before: RegisteredBefore =
        registered_before(common.as_path()).expect("the registrations before the merge");
    git(
        main.as_path(),
        &["merge", "--quiet", "--ff-only", "feature"],
    );
    let sweep: LandedSweep = sweep_the_landed_merge(
        root.as_path(),
        main.as_path(),
        common.as_path(),
        before.as_str(),
        &seen_before,
    );
    assert!(
        sweep
            .removed
            .iter()
            .any(|one| return one.worktree == feature)
            || sweep
                .handed_over
                .iter()
                .any(|one| return one.worktree == feature),
        "the pushed maker branch goes when it lands: {sweep:?}"
    );
    remove(root.as_path());
}
