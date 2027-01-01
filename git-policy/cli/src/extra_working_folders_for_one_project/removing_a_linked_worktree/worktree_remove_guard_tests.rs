//! Controls for the guards of the subvolume removal of a worktree,
//! run on a stand-in for the kernel so that they hold on any filesystem:
//! a worktree of another repository,
//! a name Git resolves by its last components,
//! a lock that cannot be looked up,
//! and objects swapped between the proof of cleanliness,
//! the destroy and the removal of the registration.

use crate::extra_working_folders_for_one_project::removing_a_linked_worktree::worktree_removal_holds_the_worktree::Held;
use crate::extra_working_folders_for_one_project::removing_a_linked_worktree::worktree_remove_operations::RemoveOperations;
use crate::extra_working_folders_for_one_project::removing_a_linked_worktree::worktree_remove_outcome::RemoveOutcome;
use crate::extra_working_folders_for_one_project::removing_a_linked_worktree::worktree_remove_request_and_last_look::RemoveRequest;
use crate::extra_working_folders_for_one_project::removing_a_linked_worktree::worktree_remove_when_every_condition_holds::remove_with;
// What:     `use crate::running_the_real_git_program::the_repository_locations_and_worktree_command_plans_of_one_command::worktree_command_facts::RemovePlan;` imports the record of the
//           one `git worktree remove` a control's request serves.
// Why:      The control builds requests itself, so it names the plan's type rather
//           than reading one the release code made.
//
// In TS you'd write (pseudocode):
// ```ts
// import type { RemovePlan } from '../worktree_command_facts';
// ```
use crate::pushing_after_a_commit_and_pushing_by_hand::pushing_what_the_commit_service_saved::record_of_a_failed_backup_push::{
    orphaned_push_failures,
    record_push_failure,
};
use crate::pushing_after_a_commit_and_pushing_by_hand::pushing_what_the_commit_service_saved::push_failure_notice_words::PushOutcome;
use crate::linux_file_and_disk_calls::file_operations_that_never_follow_a_link::fs_beneath_names::handle_path;
use monochromatic_git_policy_test_fixtures::the_fixtures_a_git_policy_test_starts::git_fixtures_shared_by_the_controls::fixture;
use monochromatic_disposable_test_folders::folders_child_processes_and_sinks_a_test_throws_away::disposable_test_folders::{
    age,
    remove,
    spawn_owned_quiet,
};
use monochromatic_git_policy_test_fixtures::the_fixtures_a_git_policy_test_starts::git_fixtures_shared_by_the_controls::fixture_git_commands::with_no_account_setting::{
    git,
    git_output,
};
use monochromatic_git_policy_test_fixtures::the_fixtures_a_git_policy_test_starts::git_fixtures_shared_by_the_controls::fixture_repository_makers::repository;
use crate::the_real_git_and_the_stand_ins_a_control_starts::git_fixtures_shared_by_the_controls::git_context;
use crate::running_the_real_git_program::deciding_whether_one_worktree_is_clean_enough_to_copy_from::worktree_clean::check_clean;
// What:     `use crate::running_the_real_git_program::deciding_whether_one_worktree_is_clean_enough_to_copy_from::worktree_clean_stat_verdicts::CleanRefusalKind;` imports the kinds a
//           cleanliness refusal names the state by.
// Why:      A control reads which state a proof refused by, so that a refusal for another
//           reason is a failure of the control rather than a pass.
//
// In TS you'd write (pseudocode):
// ```ts
// import type { CleanRefusalKind } from '../worktree_clean_stat_verdicts';
// ```
use crate::running_the_real_git_program::deciding_whether_one_worktree_is_clean_enough_to_copy_from::worktree_clean_stat_verdicts::CleanRefusalKind;
// What:     `use crate::extra_working_folders_for_one_project::reading_attribute_files_and_proving_removal_cleanliness::worktree_clean_a_removals_proof::{TheWorktreeToProve, check_clean_for_a_removal};`
//           imports the cleanliness proof a removal itself makes, and the three places it
//           reads.
// Why:      Every stand-in here answers for a removal, so its proof is the one the
//           removal makes: a stand-in that asked another face answered a state the
//           release would not, which is how this file's submodule control failed in
//           the whole library on 2026-11-30.
//
// In TS you'd write (pseudocode):
// ```ts
// import { checkCleanForARemoval, type TheWorktreeToProve } from '../worktree_clean_a_removals_proof';
// ```
use crate::extra_working_folders_for_one_project::reading_attribute_files_and_proving_removal_cleanliness::worktree_clean_a_removals_proof::{
    TheWorktreeToProve,
    check_clean_for_a_removal,
};
use crate::running_the_real_git_program::the_repository_locations_and_worktree_command_plans_of_one_command::worktree_command_facts::RemovePlan;
use crate::extra_working_folders_for_one_project::removing_a_linked_worktree::worktree_removal_finishes_an_interrupted_destroy::finish_interrupted_destroys;
use crate::extra_working_folders_for_one_project::removing_a_linked_worktree::worktree_removal_holds_the_worktree::lock_state;
use crate::extra_working_folders_for_one_project::removing_a_linked_worktree::worktree_removal_interrupted_destroy::{
    record_destroy_with_owner,
    record_destroyed,
};
use crate::extra_working_folders_for_one_project::removing_a_linked_worktree::worktree_remove_operations::LinuxOperations;
use crate::extra_working_folders_for_one_project::reading_attribute_files_and_proving_removal_cleanliness::worktree_clean_a_removals_proof::check_clean_for_a_removal_by_content_counting;
use crate::extra_working_folders_for_one_project::reading_attribute_files_and_proving_removal_cleanliness::the_slots_cleanliness::{
    TheLiveCleanliness,
    TheSlotToCheck,
    TheSlotsCleanliness,
};
use crate::running_the_real_git_program::deciding_whether_one_worktree_is_clean_enough_to_copy_from::worktree_clean_content::CONTENT_LIMIT;
use crate::running_the_real_git_program::deciding_whether_one_worktree_is_clean_enough_to_copy_from::worktree_clean_stat_verdicts::CleanRefusal;
use crate::waits_logs_names_and_checksums_used_everywhere::sha_1_and_sha_256_of_bytes::sha_1_and_sha_256::sha256;
use crate::waits_logs_names_and_checksums_used_everywhere::text_time_and_records_written_like_javascript::hexadecimal_of_bytes::hexadecimal_of_bytes;
use monochromatic_parallel_work_within_a_budget::running_independent_jobs_side_by_side::process_wide_state_child_test_support::run_the_body_with_an_environment_of_its_own;
use std::cell::RefCell;
use std::ffi::{
    OsStr,
    OsString,
};
use std::os::unix::fs::PermissionsExt;
use std::path::{
    Path,
    PathBuf,
};

/// What:
///  Whether a removal finished and took the worktree away,
///  whichever of the two endings it used:
///  `Removed` when the subvolume was handed to the commit service,
///  and `DestroyedInPlace` when this command destroyed it.
/// Why:
///   A stand-in here hands nothing to the service,
/// so a served removal always destroys the subvolume in this command;
/// a control whose subject is what the removal *did*
/// (the worktree gone,
/// a file of the person's left alone) states that,
/// and a control whose subject is the hand-over states the hand-over's ending alone.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// expect(removedHere(outcome)).toBe(true);
/// ```
fn removed_here(outcome: &RemoveOutcome) -> bool {
    return matches!(
        outcome,
        RemoveOutcome::Removed | RemoveOutcome::DestroyedInPlace
    );
}

/// A hook that runs once,
/// at a chosen step of the removal.
type Hook = RefCell<Option<Box<dyn FnOnce()>>>;

/// A stand-in for the kernel and the cleanliness proof:
/// the worktrees listed are "subvolume roots",
/// the proof is the real one,
/// and the destroy deletes the directory.
/// Each hook runs once,
/// at the named step,
/// so a control can swap an object exactly where a concurrent process would.
struct Stand {
    /// The directories the stand-in calls subvolume roots.
    subvolumes: Vec<PathBuf>,
    /// Runs after the proof of cleanliness succeeded.
    after_proof: Hook,
    /// Runs inside the destroy,
    /// before the directory is deleted.
    during_destroy: Hook,
}

impl Stand {
    /// A stand-in with no hook.
    fn new(subvolumes: Vec<PathBuf>) -> Stand {
        return Stand {
            subvolumes,
            after_proof: RefCell::new(None),
            during_destroy: RefCell::new(None),
        };
    }

    /// Run the hook once.
    fn fire(hook: &Hook) {
        if let Some(action) = hook.borrow_mut().take() {
            action();
        }
    }
}

/// The real cleanliness proof,
/// the hooks,
/// and a deletion in place of the kernel call.
impl RemoveOperations for Stand {
    fn is_subvolume_root(
        &self,
        path: &Path,
    ) -> bool {
        return self.subvolumes.iter().any(|known: &PathBuf| {
            return known == path;
        });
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
        // What: the proof the removal itself makes, which asks first whether the registration holds a `modules` folder.
        // Why:  a stand-in that asked another face (the conversion's, which judges a file by its stat data alone) answered
        //  a state the release never answers: with the submodule's index entry gone, that face refuses a fresh worktree by
        //  its stale change time, and the same face passes it once the index wrote that time, so the route's answer turned
        //  on which of the two happened (measured 2026-11-30: the whole library answered `left: Refused(...)` where this
        //  control asserts `LeftToGit`).
        // The proof is made against the repository the worktree's own pointers name, so that a worktree of another
        // repository passes it, and only the scope of the registration can stop it.
        let own_common_dir: &Path = admin.parent().and_then(Path::parent).ok_or_else(|| {
            return String::from("no common directory");
        })?;
        check_clean_for_a_removal(
            request.context,
            &TheWorktreeToProve {
                root: request.plan.target.as_path(),
                git_dir: admin,
                common_dir: own_common_dir,
            },
        )
        .map_err(|refusal| {
            return refusal.reason;
        })?;
        Stand::fire(&self.after_proof);
        return Ok(());
    }

    fn destroy(
        &self,
        held: &Held,
    ) -> Result<(), String> {
        Stand::fire(&self.during_destroy);
        // Below the held parent, as the kernel call is: a path swapped since cannot redirect it.
        return std::fs::remove_dir_all(handle_path(&held.parent).join(held.name.as_os_str()))
            .map_err(|error: std::io::Error| {
                return error.to_string();
            });
    }
}

/// A repository with one tracked file.
fn repository_with_file(
    root: &Path,
    name: &str,
) -> PathBuf {
    let repo: PathBuf = repository(root, name);
    std::fs::write(repo.join("tracked.txt"), b"tracked\n").expect("tracked");
    git(repo.as_path(), &["add", "tracked.txt"]);
    git(repo.as_path(), &["commit", "--quiet", "--message=tracked"]);
    return repo;
}

/// A linked worktree at `directory`,
/// provably clean,
/// and its real path.
fn clean_worktree(
    repo: &Path,
    directory: &Path,
    branch: &str,
) -> PathBuf {
    git(
        repo,
        &[
            "worktree",
            "add",
            "--quiet",
            "-b",
            branch,
            directory.to_str().expect("UTF-8"),
        ],
    );
    let canonical: PathBuf = std::fs::canonicalize(directory).expect("canonical");
    age(canonical.join("tracked.txt").as_path());
    git(canonical.as_path(), &["update-index", "--refresh"]);
    return canonical;
}

/// A plan that names `target` by `operand`.
fn plan_named(
    target: &Path,
    operand: &str,
) -> RemovePlan {
    return RemovePlan {
        target: target.to_path_buf(),
        operand: OsString::from(operand),
        force: false,
    };
}

/// The same,
/// with the force the person passes as `-f`/`--force`.
fn forced_plan_named(
    target: &Path,
    operand: &str,
) -> RemovePlan {
    return RemovePlan {
        target: target.to_path_buf(),
        operand: OsString::from(operand),
        force: true,
    };
}

/// Run the removal of `plan` in the repository `repo` on the stand-in.
fn run(
    stand: &Stand,
    repo: &Path,
    plan: &RemovePlan,
) -> RemoveOutcome {
    let common_dir: PathBuf = std::fs::canonicalize(repo.join(".git")).expect("common directory");
    return remove_with(
        stand,
        &RemoveRequest {
            context: &git_context(),
            plan,
            common_dir: common_dir.as_path(),
            last_look: None,
            remote_fetch_is_no_reason: false,
        },
    );
}

/// The administrative directory of the worktree registered at `worktree` in `repo`.
fn admin_of(
    repo: &Path,
    name: &str,
) -> PathBuf {
    return std::fs::canonicalize(repo.join(".git/worktrees").join(name))
        .expect("administrative directory");
}

/// What:
///  A repository whose ignore rule hides one folder,
///  a worktree of it whose proof of cleanliness holds,
///  and the common Git directory where a removal writes its record.
/// Why:
///  The controls of the record below differ in what stands inside the ignored folder,
///  and the state they all start from is the same:
///  a worktree whose proof holds,
///  so the removal is served by this program and writes the record,
///  rather than handed to Git,
///  which writes none.
///  A checkout writes the rule in the index's own second,
///  and Git's racy rule then says its stat fields prove nothing,
///  so the fixture ages the rule as `clean_worktree` ages the tracked file,
///  and refreshes the index.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function worktreeIgnoringAFolder(root: string, rule: string): [string, string, string]
/// ```
fn worktree_ignoring_a_folder(
    root: &Path,
    rule: &str,
) -> (PathBuf, PathBuf, PathBuf) {
    let repo: PathBuf = repository_with_file(root, "repo");
    std::fs::write(repo.join(".gitignore"), rule.as_bytes()).expect("the ignore rule");
    age(repo.join(".gitignore").as_path());
    git(repo.as_path(), &["add", ".gitignore"]);
    git(
        repo.as_path(),
        &["commit", "--quiet", "--message=the ignore rule"],
    );
    let worktree: PathBuf = clean_worktree(repo.as_path(), root.join("wt").as_path(), "topic");
    age(worktree.join(".gitignore").as_path());
    git(worktree.as_path(), &["update-index", "--refresh"]);
    let common_dir: PathBuf = std::fs::canonicalize(repo.join(".git")).expect("common directory");
    return (repo, worktree, common_dir);
}

/// What:
///  The whole record one removal wrote into the common Git directory.
/// Why:
///  Every control of the record reads that file,
///  and its absence is a failure of the record itself rather than of the removal the control is about.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function theRecordOfWhatARemovalTook(commonDir: string): string
/// ```
fn the_record_of_what_a_removal_took(common_dir: &Path) -> String {
    let log: PathBuf = common_dir.join("monochromatic-git-policy-cli-worktree-deletions.jsonl");
    return std::fs::read_to_string(log.as_path()).expect("the record names what the removal took");
}

/// What:
///  A worktree that holds a change is destroyed when the person forced the removal,
///  and left to Git when they did not.
/// Why:
///   Git deletes a worktree that holds changes only with `-f`/`--force` (`remove_worktree` in `builtin/worktree.c` calls `check_clean_worktree` only when `force` is zero),
///  so before this the forced removal,
/// which the wrapper's own reports tell a person to run,
/// was the one removal that always unlinked every entry of the tree.
#[test]
fn a_forced_removal_of_a_changed_worktree_is_served_and_an_unforced_one_is_not() {
    let root: PathBuf = fixture("remove-guard-forced");
    let repo: PathBuf = repository_with_file(root.as_path(), "repo");
    let worktree: PathBuf = clean_worktree(repo.as_path(), root.join("wt").as_path(), "topic");
    std::fs::write(worktree.join("tracked.txt"), b"unsaved work\n").expect("a change");
    let stand: Stand = Stand::new(vec![worktree.clone()]);
    // Without the force the proof refuses the change, and Git words that refusal itself.
    assert_eq!(
        run(
            &stand,
            repo.as_path(),
            &plan_named(worktree.as_path(), "../wt")
        ),
        RemoveOutcome::LeftToGit
    );
    assert_eq!(
        std::fs::read(worktree.join("tracked.txt")).expect("the change is still there"),
        b"unsaved work\n"
    );
    // With it the removal answers for the worktree, as Git's own `--force` does.
    assert!(
        removed_here(&run(
            &stand,
            repo.as_path(),
            &forced_plan_named(worktree.as_path(), "../wt")
        )),
        "the forced removal took the worktree away"
    );
    assert!(!worktree.exists(), "the forced removal destroyed it");
    remove(root.as_path());
}

/// What:
///  A forced removal of a locked worktree is still Git's,
///  and nothing is destroyed.
/// Why:
///   Git requires the force twice for a locked worktree
/// (`if (force < 2) reason = worktree_lock_reason(wt)`),
/// and the wrapper reads one force only,
/// so an entry left in the registration,
/// or a lock taken meanwhile,
/// has to stop the destroy.
#[test]
fn a_forced_removal_of_a_locked_worktree_is_left_to_git() {
    let root: PathBuf = fixture("remove-guard-forced-locked");
    let repo: PathBuf = repository_with_file(root.as_path(), "repo");
    let worktree: PathBuf = clean_worktree(repo.as_path(), root.join("wt").as_path(), "topic");
    let admin: PathBuf = admin_of(repo.as_path(), "wt");
    std::fs::write(admin.join("locked"), b"keep this one\n").expect("lock");
    let stand: Stand = Stand::new(vec![worktree.clone()]);
    assert_eq!(
        run(
            &stand,
            repo.as_path(),
            &forced_plan_named(worktree.as_path(), "../wt")
        ),
        RemoveOutcome::LeftToGit
    );
    assert!(
        worktree.join("tracked.txt").is_file(),
        "the locked worktree is untouched"
    );
    assert!(admin.join("locked").is_file(), "and so is its lock");
    remove(root.as_path());
}

/// A worktree that another repository registered is not this repository's to remove:
/// Git answers "is not a working tree".
#[test]
fn a_worktree_of_another_repository_is_left_to_git() {
    let root: PathBuf = fixture("remove-guard-other-repository");
    let repo_a: PathBuf = repository_with_file(root.as_path(), "a");
    let repo_b: PathBuf = repository_with_file(root.as_path(), "b");
    let foreign: PathBuf = clean_worktree(repo_b.as_path(), root.join("wb").as_path(), "tb");
    let stand: Stand = Stand::new(vec![foreign.clone()]);
    assert_eq!(
        run(
            &stand,
            repo_a.as_path(),
            &plan_named(foreign.as_path(), "../wb")
        ),
        RemoveOutcome::LeftToGit
    );
    assert!(
        foreign.join("tracked.txt").is_file(),
        "the foreign worktree is untouched"
    );
    assert!(
        repo_b.join(".git/worktrees/wb").is_dir(),
        "its registration too"
    );
    // The same worktree asked of the repository that owns it is served.
    assert!(
        removed_here(&run(
            &stand,
            repo_b.as_path(),
            &plan_named(foreign.as_path(), "../wb")
        )),
        "the worktree of another repository is removed when Git picks it here"
    );
    remove(root.as_path());
}

/// Git matches the operand against the last components of every registered path before it resolves it as a path,
/// so a
///  directory that exists under the operand's name is not what Git removes when another worktree ends in that name.
#[test]
fn a_name_that_git_resolves_by_its_last_components_is_left_to_git() {
    let root: PathBuf = fixture("remove-guard-suffix");
    let repo: PathBuf = repository_with_file(root.as_path(), "repo");
    let other: PathBuf = clean_worktree(repo.as_path(), root.join("x/other").as_path(), "to");
    let topic: PathBuf = clean_worktree(repo.as_path(), root.join("y/topic").as_path(), "tt");
    std::os::unix::fs::symlink("../x/other", repo.join("topic")).expect("link");
    let stand: Stand = Stand::new(vec![other.clone(), topic.clone()]);
    assert_eq!(
        run(
            &stand,
            repo.as_path(),
            &plan_named(other.as_path(), "topic")
        ),
        RemoveOutcome::LeftToGit
    );
    assert!(
        other.join("tracked.txt").is_file() && topic.join("tracked.txt").is_file(),
        "both worktrees are untouched"
    );
    // A name whose only match is the target itself, and a path that matches no registered name, are served.
    assert!(
        removed_here(&run(
            &stand,
            repo.as_path(),
            &plan_named(other.as_path(), "other")
        )),
        "the worktree named by its last component was removed"
    );
    assert!(!other.exists());
    assert!(
        removed_here(&run(
            &stand,
            repo.as_path(),
            &plan_named(topic.as_path(), "../y/topic")
        )),
        "the worktree named by its path was removed"
    );
    assert!(!topic.exists());
    remove(root.as_path());
}

/// A lock entry that cannot be looked up is not an absent one.
#[test]
fn a_lock_entry_that_cannot_be_looked_up_is_not_an_absent_lock() {
    let root: PathBuf = fixture("remove-guard-lock-lookup");
    std::fs::write(root.join("not-a-directory"), b"x").expect("file");
    std::fs::create_dir(root.join("admin")).expect("admin");
    assert!(
        lock_state(root.join("not-a-directory").as_path()).is_err(),
        "the lookup fails with ENOTDIR"
    );
    assert_eq!(lock_state(root.join("admin").as_path()), Ok(false));
    std::fs::write(root.join("admin/locked"), b"reason\n").expect("locked");
    assert_eq!(lock_state(root.join("admin").as_path()), Ok(true));
    remove(root.as_path());
}

/// `git worktree lock` after the proof of cleanliness stops the removal.
#[test]
fn a_lock_taken_after_the_proof_stops_the_removal() {
    let root: PathBuf = fixture("remove-guard-late-lock");
    let repo: PathBuf = repository_with_file(root.as_path(), "repo");
    let worktree: PathBuf = clean_worktree(repo.as_path(), root.join("wt").as_path(), "topic");
    let stand: Stand = Stand::new(vec![worktree.clone()]);
    let admin: PathBuf = admin_of(repo.as_path(), "wt");
    *stand.after_proof.borrow_mut() = Some(Box::new(move || {
        std::fs::write(admin.join("locked"), b"late\n").expect("lock");
    }));
    assert_eq!(
        run(
            &stand,
            repo.as_path(),
            &plan_named(worktree.as_path(), "../wt")
        ),
        RemoveOutcome::LeftToGit
    );
    assert!(
        worktree.join("tracked.txt").is_file(),
        "the locked worktree is untouched"
    );
    remove(root.as_path());
}

/// A different directory put at the path after the proof is not destroyed in place of the one that was proven.
#[test]
fn a_directory_swapped_in_after_the_proof_is_not_destroyed() {
    let root: PathBuf = fixture("remove-guard-swapped-target");
    let repo: PathBuf = repository_with_file(root.as_path(), "repo");
    let worktree: PathBuf = clean_worktree(repo.as_path(), root.join("wt").as_path(), "topic");
    let stand: Stand = Stand::new(vec![worktree.clone()]);
    let (moved, at) = (root.join("wt.moved"), worktree.clone());
    *stand.after_proof.borrow_mut() = Some(Box::new(move || {
        std::fs::rename(at.as_path(), moved.as_path()).expect("move the proven directory away");
        std::fs::create_dir(at.as_path()).expect("replacement");
        std::fs::write(at.join("precious.txt"), b"unsaved work\n").expect("replacement file");
    }));
    assert_eq!(
        run(
            &stand,
            repo.as_path(),
            &plan_named(worktree.as_path(), "../wt")
        ),
        RemoveOutcome::LeftToGit
    );
    assert_eq!(
        std::fs::read(worktree.join("precious.txt")).expect("the replacement is kept"),
        b"unsaved work\n"
    );
    assert!(
        root.join("wt.moved/tracked.txt").is_file(),
        "the proven directory is untouched"
    );
    remove(root.as_path());
}

/// An ancestor replaced by a link after the proof does not send the destroy to the directory behind the link.
#[test]
fn an_ancestor_replaced_by_a_link_after_the_proof_does_not_redirect_the_destroy() {
    let root: PathBuf = fixture("remove-guard-swapped-ancestor");
    let repo: PathBuf = repository_with_file(root.as_path(), "repo");
    let worktree: PathBuf = clean_worktree(repo.as_path(), root.join("sub/wt").as_path(), "topic");
    let stand: Stand = Stand::new(vec![worktree.clone()]);
    let (sub, moved, elsewhere) = (
        root.join("sub"),
        root.join("sub.moved"),
        root.join("elsewhere"),
    );
    *stand.after_proof.borrow_mut() = Some(Box::new(move || {
        std::fs::rename(sub.as_path(), moved.as_path()).expect("move the ancestor away");
        std::fs::create_dir_all(elsewhere.join("wt")).expect("replacement");
        std::fs::write(elsewhere.join("wt/precious.txt"), b"unsaved work\n")
            .expect("replacement file");
        std::os::unix::fs::symlink(elsewhere.as_path(), sub.as_path()).expect("link");
    }));
    assert_eq!(
        run(
            &stand,
            repo.as_path(),
            &plan_named(worktree.as_path(), "../sub/wt")
        ),
        RemoveOutcome::LeftToGit
    );
    assert_eq!(
        std::fs::read(root.join("elsewhere/wt/precious.txt"))
            .expect("the directory behind the link is kept"),
        b"unsaved work\n"
    );
    assert!(
        root.join("sub.moved/wt/tracked.txt").is_file(),
        "the proven directory is untouched too"
    );
    remove(root.as_path());
}

/// An ancestor replaced by another real directory after the proof is not the directory that held the worktree:
/// the held parent still leads to the proven worktree,
/// but the path the person typed no longer does.
#[test]
fn an_ancestor_replaced_by_a_directory_after_the_proof_stops_the_removal() {
    let root: PathBuf = fixture("remove-guard-replaced-ancestor");
    let repo: PathBuf = repository_with_file(root.as_path(), "repo");
    let worktree: PathBuf = clean_worktree(repo.as_path(), root.join("sub/wt").as_path(), "topic");
    let stand: Stand = Stand::new(vec![worktree.clone()]);
    let (sub, moved) = (root.join("sub"), root.join("sub.moved"));
    *stand.after_proof.borrow_mut() = Some(Box::new(move || {
        std::fs::rename(sub.as_path(), moved.as_path()).expect("move the ancestor away");
        std::fs::create_dir(sub.as_path()).expect("another directory at the same path");
    }));
    assert_eq!(
        run(
            &stand,
            repo.as_path(),
            &plan_named(worktree.as_path(), "../sub/wt")
        ),
        RemoveOutcome::LeftToGit
    );
    assert!(
        root.join("sub.moved/wt/tracked.txt").is_file(),
        "the proven directory is untouched"
    );
    remove(root.as_path());
}

/// Git refuses a worktree with a populated submodule ("working trees containing submodules cannot be moved or removed"),
///  so the fast path must too.
#[test]
fn a_worktree_with_a_populated_submodule_is_left_to_git() {
    let root: PathBuf = fixture("remove-guard-submodule");
    let repo: PathBuf = repository_with_file(root.as_path(), "repo");
    let library: PathBuf = repository_with_file(root.as_path(), "library");
    let worktree: PathBuf = clean_worktree(repo.as_path(), root.join("wt").as_path(), "topic");
    git(
        worktree.as_path(),
        &[
            "-c",
            "protocol.file.allow=always",
            "submodule",
            "add",
            "--quiet",
            library.to_str().expect("UTF-8"),
            "lib",
        ],
    );
    git(
        worktree.as_path(),
        &["commit", "--quiet", "--message=submodule"],
    );
    for name in ["tracked.txt", ".gitmodules"] {
        age(worktree.join(name).as_path());
    }
    git(worktree.as_path(), &["update-index", "--refresh"]);
    // Which rule refuses it, so that the result is not an accident of file times.
    let common_dir: PathBuf = std::fs::canonicalize(repo.join(".git")).expect("common directory");
    let proof = check_clean(
        &git_context(),
        worktree.as_path(),
        admin_of(repo.as_path(), "wt").as_path(),
        common_dir.as_path(),
    );
    assert_eq!(
        proof.map_err(|refusal| {
            return refusal.reason;
        }),
        Err(String::from("lib is a submodule"))
    );
    let stand: Stand = Stand::new(vec![worktree.clone()]);
    assert_eq!(
        run(
            &stand,
            repo.as_path(),
            &plan_named(worktree.as_path(), "../wt")
        ),
        RemoveOutcome::LeftToGit
    );
    assert!(
        worktree.join("lib/tracked.txt").is_file(),
        "the submodule's files are untouched"
    );
    remove(root.as_path());
}

/// What:
///  A worktree whose registration keeps a submodule's own repository is left to Git without a force,
///  with its files and that repository untouched;
///  Git's own removal refuses the same worktree;
///  and one force removes the worktree and the folder with the registration.
/// Why:
///  Git refuses to move or remove such a worktree before it reads any file
///  (`validate_no_submodules` in `check_clean_worktree`,
///  `builtin/worktree.c` at Git `v2.56.1`),
///  because the folder is where `git submodule update` puts each submodule's own repository,
///  and a commit there can be the only copy that exists.
///  This route answers before Git does,
///  so a removal here would destroy the worktree and then empty the registration with
///  that repository in it.
///  One force is Git's own way past the refusal.
///  The folder then goes with the registration,
///  as Git's own forced removal leaves it.
///  The route's own reason is read first,
///  so the control says why the removal was left to Git and not only that it was:
///  a stand-in whose proof answered another face refused this state by the stat data of a file the reset had
///  rewritten,
///  and the same face passed it once the index had written that time,
///  which is how this control failed in the whole library of 2026-11-30,
///  answering `Refused` with that folder named once its proof had passed.
///  The stand-in now asks the proof the removal itself makes,
///  whose first question is that folder,
///  in `Stand::check_clean`.
#[test]
fn a_registration_holding_a_submodules_repository_is_left_to_git_and_goes_with_one_force() {
    let root: PathBuf = fixture("remove-guard-submodule-repository");
    let repo: PathBuf = repository_with_file(root.as_path(), "repo");
    let library: PathBuf = repository_with_file(root.as_path(), "library");
    let worktree: PathBuf = clean_worktree(repo.as_path(), root.join("wt").as_path(), "topic");
    let admin: PathBuf = admin_of(repo.as_path(), "wt");
    let common_dir: PathBuf = std::fs::canonicalize(repo.join(".git")).expect("common directory");
    git(
        worktree.as_path(),
        &[
            "-c",
            "protocol.file.allow=always",
            "submodule",
            "add",
            "--quiet",
            library.to_str().expect("UTF-8"),
            "sub",
        ],
    );
    git(
        worktree.as_path(),
        &["commit", "--quiet", "--message=submodule"],
    );
    git(
        worktree.as_path(),
        &["reset", "--quiet", "--hard", "HEAD~1"],
    );
    if worktree.join("sub").exists() {
        std::fs::remove_dir_all(worktree.join("sub").as_path()).expect("the leftover folder goes");
    }
    // This control's subject is the folder inside the registration and not the stat data of a fresh worktree, so every
    // file is aged and the index refreshed as the file's other controls do: a racy entry would leave the removal to Git
    // for a reason that is not this one.
    for name in ["tracked.txt", "a.txt"] {
        let file: PathBuf = worktree.join(name);
        if file.is_file() {
            age(file.as_path());
        }
    }
    git(worktree.as_path(), &["update-index", "--refresh"]);
    let submodule: PathBuf = admin.join("modules/sub");
    assert!(
        submodule.join("HEAD").is_file(),
        "the submodule's own repository stands below the registration"
    );
    assert_eq!(
        git_output(
            worktree.as_path(),
            &["status", "--porcelain", "--ignore-submodules=none"]
        )
        .stdout,
        Vec::<u8>::new(),
        "the worktree holds no change of its own"
    );
    // Git's own words for the state, which is what the route leaves the removal to.
    let stock: std::process::Output = git_output(
        repo.as_path(),
        &["worktree", "remove", worktree.to_str().expect("UTF-8")],
    );
    assert_eq!(
        stock.status.code(),
        Some(128),
        "stock Git refuses it: {}",
        String::from_utf8_lossy(stock.stderr.as_slice())
    );
    assert!(
        String::from_utf8_lossy(stock.stderr.as_slice()).contains("submodules"),
        "Git names the submodules it refuses: {}",
        String::from_utf8_lossy(stock.stderr.as_slice())
    );
    let context: crate::waits_logs_names_and_checksums_used_everywhere::the_hooks_off_arguments_and_the_request_and_reply_of_one_git_run::transaction_git_request_and_reply_types::GitContext =
        git_context();
    let plan: RemovePlan = plan_named(worktree.as_path(), "../wt");
    let request: RemoveRequest<'_> = RemoveRequest {
        context: &context,
        plan: &plan,
        common_dir: common_dir.as_path(),
        last_look: None,
        remote_fetch_is_no_reason: false,
    };
    // What: the answer the removal's own proof gives this state, and the answer a control's stand-in gives it.
    // Why:  they are one answer in the release, and a stand-in that asked another face answered a state the release never
    //  answers: the alternative face refuses a file by its stat data, so the route's ending turned on whether the index had
    //  written a change time whose nanoseconds the kernel kept, and the same control answered `LeftToGit` in one run and
    //  `Refused(...)` in the next.
    let product = check_clean_for_a_removal(
        &context,
        &TheWorktreeToProve {
            root: worktree.as_path(),
            git_dir: admin.as_path(),
            common_dir: common_dir.as_path(),
        },
    )
    .expect_err("a registration holding a submodule's repository is never proven clean");
    assert_eq!(
        product.kind,
        CleanRefusalKind::SubmoduleRepository,
        "the proof the removal makes refuses this state by its own subject, the `modules` folder, and by no other: {}",
        product.reason
    );
    let stand: Stand = Stand::new(vec![worktree.clone()]);
    assert_eq!(
        stand.check_clean(&request, admin.as_path(), common_dir.as_path()),
        Err(product.reason.clone()),
        "the stand-in a control runs answers the removal's own proof, so no control's ending turns on the clock"
    );
    assert_eq!(
        run(
            &stand,
            repo.as_path(),
            &plan_named(worktree.as_path(), "../wt")
        ),
        RemoveOutcome::LeftToGit
    );
    assert!(
        worktree.join("tracked.txt").is_file(),
        "the worktree's files are untouched"
    );
    assert!(
        submodule.join("HEAD").is_file(),
        "the submodule's own repository is untouched"
    );
    assert!(
        admin.join("HEAD").is_file(),
        "the registration is untouched"
    );
    // One force is the way past it, and Git's own forced removal takes the folder with the registration.
    let forced: RemoveOutcome = run(
        &Stand::new(vec![worktree.clone()]),
        repo.as_path(),
        &forced_plan_named(worktree.as_path(), "../wt"),
    );
    assert!(
        removed_here(&forced),
        "the forced removal is served: {forced:?}"
    );
    assert!(
        !admin.exists(),
        "the registration and the submodule's own repository went with the worktree"
    );
    remove(root.as_path());
}

/// What:
///  A pass that resumes a removal an earlier command cut short destroys nothing while
///  the registration holds a submodule's own repository and the command carried no force.
/// Why:
///  A pass that resumes its own earlier work makes no cleanliness proof at all,
///  because its first run read the worktree,
///  so the folder's own question is what keeps the worktree from being destroyed for a state Git refuses to touch.
///  The record a cut-short pass leaves and the entries missing from the tree are the state that pass is read from,
///  and the file this control leaves standing is what proves nothing of the tree was deleted.
#[test]
fn a_resumed_pass_destroys_nothing_while_a_submodules_repository_stands() {
    let root: PathBuf = fixture("remove-guard-submodule-repository-resumed");
    let repo: PathBuf = repository_with_file(root.as_path(), "repo");
    std::fs::write(
        repo.join("keep.txt"),
        b"a file this control leaves standing\n",
    )
    .expect("the file writes");
    git(repo.as_path(), &["add", "keep.txt"]);
    git(repo.as_path(), &["commit", "--quiet", "--message=keep"]);
    let library: PathBuf = repository_with_file(root.as_path(), "library");
    let worktree: PathBuf = clean_worktree(repo.as_path(), root.join("wt").as_path(), "topic");
    let common: PathBuf = std::fs::canonicalize(repo.join(".git")).expect("common directory");
    let admin: PathBuf = admin_of(repo.as_path(), "wt");
    git(
        worktree.as_path(),
        &[
            "-c",
            "protocol.file.allow=always",
            "submodule",
            "add",
            "--quiet",
            library.to_str().expect("UTF-8"),
            "sub",
        ],
    );
    git(
        worktree.as_path(),
        &["commit", "--quiet", "--message=submodule"],
    );
    git(
        worktree.as_path(),
        &["reset", "--quiet", "--hard", "HEAD~1"],
    );
    if worktree.join("sub").exists() {
        std::fs::remove_dir_all(worktree.join("sub").as_path()).expect("the leftover folder goes");
    }
    let submodule: PathBuf = admin.join("modules/sub");
    assert!(
        submodule.join("HEAD").is_file(),
        "the submodule's own repository stands below the registration"
    );
    // The record a pass leaves before its first entry goes, and one entry missing from the tree, which is what the next
    // command reads as this program's own work.
    let admin_identity = crate::linux_file_and_disk_calls::file_operations_that_never_follow_a_link::fs_beneath_identity::identity_of(
        &std::fs::File::open(admin.as_path()).expect("the registration opens"),
    )
    .expect("the registration's identity");
    let worktree_identity = crate::linux_file_and_disk_calls::file_operations_that_never_follow_a_link::fs_beneath_identity::identity_of(
        &std::fs::File::open(worktree.as_path()).expect("the worktree opens"),
    )
    .expect("the worktree's identity");
    crate::extra_working_folders_for_one_project::removing_a_linked_worktree::worktree_removal_around_begun::record_around_begun(
        common.as_path(),
        crate::extra_working_folders_for_one_project::removing_a_linked_worktree::worktree_removal_around_begun::WhichRemoval {
            id: std::ffi::OsStr::new("wt"),
            admin: admin_identity,
            worktree: worktree_identity,
            target: worktree.as_path(),
        },
    )
    .expect("the record of a pass that began");
    std::fs::remove_file(worktree.join("tracked.txt").as_path())
        .expect("the deletion a pass leaves");
    let stand: Stand = Stand::new(vec![worktree.clone()]);
    let refused: RemoveOutcome = run(
        &stand,
        repo.as_path(),
        &plan_named(worktree.as_path(), "../wt"),
    );
    match &refused {
        RemoveOutcome::Refused(report) => assert!(
            report.contains("modules") && report.contains("--force"),
            "the refusal names the folder and the force that takes it: {report}"
        ),
        other => panic!("a resumed pass of this state is refused, and it answered {other:?}"),
    }
    assert!(
        worktree.join("keep.txt").is_file(),
        "the pass deleted no file of the worktree"
    );
    assert!(
        submodule.join("HEAD").is_file(),
        "the submodule's own repository is untouched"
    );
    assert!(
        admin.join("HEAD").is_file(),
        "the registration is untouched"
    );
    remove(root.as_path());
}

/// What:
///  A removal whose files are already gone empties the registration only with the force
///  that removal carried,
///  and keeps a `modules` folder with the registration when it carried none.
/// Why:
///  A forced removal that was cut short runs on as an unforced command,
///  and that command is the one that empties the registration,
///  so a folder holding a submodule's own repository would go with it although the
///  command a person ran carried no force.
///  The report names the folder to copy out first and refuses `git worktree prune`,
///  which would delete the same folder.
#[test]
fn a_finished_removal_keeps_a_submodules_repository_when_it_carried_no_force() {
    let root: PathBuf = fixture("remove-finish-submodule-repository");
    let repo: PathBuf = repository_with_file(root.as_path(), "repo");
    let worktree: PathBuf = clean_worktree(repo.as_path(), root.join("wt").as_path(), "topic");
    let common: PathBuf = std::fs::canonicalize(repo.join(".git")).expect("common directory");
    let admin: PathBuf = admin_of(repo.as_path(), "wt");
    let submodule: PathBuf = admin.join("modules/lib");
    std::fs::create_dir_all(submodule.as_path()).expect("the modules folder");
    monochromatic_git_policy_test_fixtures::the_fixtures_a_git_policy_test_starts::git_fixtures_shared_by_the_controls::fixture_git_commands::with_no_account_setting::git(
        submodule.as_path(),
        &["init", "--quiet", "--initial-branch=main"],
    );
    std::fs::write(submodule.join("unpushed.txt"), b"the only copy\n").expect("the file");
    monochromatic_git_policy_test_fixtures::the_fixtures_a_git_policy_test_starts::git_fixtures_shared_by_the_controls::fixture_git_commands::with_no_account_setting::git(
        submodule.as_path(),
        &["add", "unpushed.txt"],
    );
    monochromatic_git_policy_test_fixtures::the_fixtures_a_git_policy_test_starts::git_fixtures_shared_by_the_controls::fixture_git_commands::with_no_account_setting::git(
        submodule.as_path(),
        &["commit", "--quiet", "--message=unpushed work"],
    );
    // The state a forced removal leaves when a command killed it between the destroy and the registration: the destroy
    // recorded, the files gone, and the registration with the folder still standing.
    let identity = crate::linux_file_and_disk_calls::file_operations_that_never_follow_a_link::fs_beneath_identity::identity_of(
        &std::fs::File::open(admin.as_path()).expect("registration"),
    )
    .expect("identity");
    record_destroy_with_owner(
        common.as_path(),
        std::ffi::OsStr::new("wt"),
        &identity,
        worktree.as_path(),
        Some(ENDED_OWNER),
    )
    .expect("record");
    record_destroyed(common.as_path(), std::ffi::OsStr::new("wt"));
    remove(worktree.as_path());
    let problems: Vec<String> = finish_interrupted_destroys(common.as_path());
    assert_eq!(
        problems.len(),
        1,
        "one thing a person still has to do: {problems:?}"
    );
    let report: &String = &problems[0];
    assert!(
        report.contains("modules"),
        "the report names the folder a person copies out: {report}"
    );
    assert!(
        report.contains("Do not run `git worktree prune`"),
        "the report refuses the command that would delete the folder too: {report}"
    );
    assert!(
        submodule.join("unpushed.txt").is_file(),
        "the submodule's own repository stands"
    );
    assert!(
        admin.join("HEAD").is_file(),
        "the registration stands as the destroy left it"
    );
    remove(root.as_path());
}

/// What:
///  The snapshots the wrapper made ahead of an add are gone before the worktree's subvolume is destroyed.
/// Why:
///   The destroy is the irreversible step,
/// and the registration is emptied after it,
/// and that emptying refuses a nested subvolume,
///  so a pool still standing when the destroy ran left a removal that could never finish:
/// the files gone,
///  the registration and the whole pool left to `git worktree prune` (a Sonnet finding,
/// F1).
///  The member planted here is the one shape a pool holds,
/// a copy of the worktree an add takes its ignored state from.
#[test]
fn the_snapshots_ahead_are_gone_before_the_subvolume_is_destroyed() {
    let root: PathBuf = fixture("remove-guard-snapshots-ahead");
    let repo: PathBuf = repository_with_file(root.as_path(), "repo");
    let worktree: PathBuf = clean_worktree(repo.as_path(), root.join("wt").as_path(), "topic");
    let admin: PathBuf = admin_of(repo.as_path(), "wt");
    let member: PathBuf = admin.join("monochromatic-git-policy-cli/ahead/.cli-git-worktree-ahead-0123456789abcdef-000001a1cae683dc-0123456789abcdef0123456789abcdef");
    std::fs::create_dir_all(member.as_path()).expect("a snapshot the wrapper made ahead of an add");
    std::fs::write(member.join("tracked.txt"), b"the worktree's own file\n").expect("its files");
    // The pool's member when the destroy runs, which is what tells whether the pool went first or last.
    let there_at_the_destroy: std::rc::Rc<std::cell::Cell<bool>> =
        std::rc::Rc::new(std::cell::Cell::new(false));
    let watch: std::rc::Rc<std::cell::Cell<bool>> = std::rc::Rc::clone(&there_at_the_destroy);
    let seen: PathBuf = member.clone();
    let mut stand: Stand = Stand::new(vec![worktree.clone()]);
    stand.during_destroy = RefCell::new(Some(Box::new(move || {
        watch.set(seen.exists());
    })));
    assert!(
        removed_here(&run(
            &stand,
            repo.as_path(),
            &plan_named(worktree.as_path(), "../wt")
        )),
        "the removal finished"
    );
    assert!(
        !there_at_the_destroy.get(),
        "the pool of the worktree went before the destroy, not after it"
    );
    assert!(!admin.exists(), "the registration went with it");
    remove(root.as_path());
}

/// What:
///  A removal whose snapshots ahead cannot be cleared refuses before anything irreversible,
///  and names the folder and the ways forward.
/// Why:
///   The pool is the wrapper's own and the removal is the only thing that takes it,
/// and the destroy cannot be undone,
/// so a pool that cannot go first has to stop the removal while the worktree is still there
///  (a Sonnet finding,
/// F1).
#[test]
fn a_removal_whose_snapshots_ahead_cannot_be_cleared_refuses_before_the_subvolume_goes() {
    let root: PathBuf = fixture("remove-guard-snapshots-ahead-blocked");
    let repo: PathBuf = repository_with_file(root.as_path(), "repo");
    let worktree: PathBuf = clean_worktree(repo.as_path(), root.join("wt").as_path(), "topic");
    let admin: PathBuf = admin_of(repo.as_path(), "wt");
    let data: PathBuf = admin.join("monochromatic-git-policy-cli");
    let pool: PathBuf =
        crate::extra_working_folders_for_one_project::removing_a_linked_worktree::worktree_removal_clears_the_ahead_pool::pool_folder(admin.as_path());
    std::fs::create_dir_all(pool.as_path()).expect("the folder of the pool");
    // A folder this account may read and not write is the one shape in which the pool cannot be taken out of its name.
    std::fs::set_permissions(data.as_path(), std::fs::Permissions::from_mode(0o555))
        .expect("a folder that cannot be written");
    let stand: Stand = Stand::new(vec![worktree.clone()]);
    let outcome: RemoveOutcome = run(
        &stand,
        repo.as_path(),
        &plan_named(worktree.as_path(), "../wt"),
    );
    std::fs::set_permissions(data.as_path(), std::fs::Permissions::from_mode(0o755))
        .expect("the folder is writable again");
    let RemoveOutcome::Refused(report) = outcome else {
        panic!("a pool that cannot go stops the removal, but it was {outcome:?}")
    };
    assert!(
        report.contains(pool.to_str().expect("UTF-8")),
        "the report names the folder that stands in the way: {report}"
    );
    assert!(
        report.contains("nothing was removed"),
        "and says nothing changed: {report}"
    );
    assert!(
        worktree.join("tracked.txt").is_file(),
        "the worktree is where it was"
    );
    assert!(admin.is_dir(), "and so is its registration");
    remove(root.as_path());
}

/// A registration that cannot be removed after the destroy is reported as an incomplete removal that names the leftover
///  and the way to finish,
/// never as a success.
#[test]
fn a_registration_that_cannot_be_removed_after_the_destroy_is_an_incomplete_removal() {
    let root: PathBuf = fixture("remove-guard-incomplete");
    let repo: PathBuf = repository_with_file(root.as_path(), "repo");
    let worktree: PathBuf = clean_worktree(repo.as_path(), root.join("wt").as_path(), "topic");
    let stand: Stand = Stand::new(vec![worktree.clone()]);
    let admin: PathBuf = admin_of(repo.as_path(), "wt");
    let worktrees: PathBuf = repo.join(".git/worktrees");
    std::fs::set_permissions(worktrees.as_path(), std::fs::Permissions::from_mode(0o555))
        .expect("read-only registrations");
    let outcome: RemoveOutcome = run(
        &stand,
        repo.as_path(),
        &plan_named(worktree.as_path(), "../wt"),
    );
    std::fs::set_permissions(worktrees.as_path(), std::fs::Permissions::from_mode(0o755))
        .expect("restore");
    let RemoveOutcome::Incomplete(report) = outcome else {
        panic!("a leftover registration is not a success: {outcome:?}")
    };
    assert!(!worktree.exists(), "the files are gone");
    assert!(
        report.contains(admin.to_str().expect("UTF-8")),
        "the report names the leftover: {report}"
    );
    assert!(
        report.contains(worktree.to_str().expect("UTF-8")),
        "and the removed worktree: {report}"
    );
    assert!(
        report.contains(format!("git -C {} worktree prune", repo.display()).as_str()),
        "and the command that finishes: {report}"
    );
    remove(root.as_path());
}

/// What:
///  A removal whose files are gone and whose registration stayed is finished by the next command,
///  so `git worktree add` at that path works again without the person running `prune`,
///  and the records the registration still holds are shown instead of dying with it.
/// Why:
///   The state is what a kill between the destroy and the removal of the registration leaves:
/// the destroy is recorded
///  before the kernel call,
/// and the worktree directory is gone.
#[test]
fn a_removal_whose_files_are_gone_is_finished_by_the_next_command_and_keeps_its_records() {
    let root: PathBuf = fixture("remove-finish-interrupted");
    let repo: PathBuf = repository_with_file(root.as_path(), "repo");
    let worktree: PathBuf = clean_worktree(repo.as_path(), root.join("wt").as_path(), "topic");
    let common: PathBuf = std::fs::canonicalize(repo.join(".git")).expect("common directory");
    let admin: PathBuf = admin_of(repo.as_path(), "wt");
    // A push failure nobody has seen yet lives in that registration and would go with it.
    record_push_failure(
        admin.as_path(),
        "refs/heads/topic",
        "0123456789abcdef0123456789abcdef01234567",
        PushOutcome::Refused,
        "refused by test policy",
    )
    .expect("notice");
    let identity = crate::linux_file_and_disk_calls::file_operations_that_never_follow_a_link::fs_beneath_identity::identity_of(
        &std::fs::File::open(admin.as_path()).expect("registration"),
    )
    .expect("identity");
    record_destroy_with_owner(
        common.as_path(),
        std::ffi::OsStr::new("wt"),
        &identity,
        worktree.as_path(),
        Some(ENDED_OWNER),
    )
    .expect("record");
    record_destroyed(common.as_path(), std::ffi::OsStr::new("wt"));
    remove(worktree.as_path());
    let refused = git_output(
        repo.as_path(),
        &[
            "worktree",
            "add",
            "--quiet",
            "--detach",
            worktree.to_str().expect("UTF-8"),
        ],
    );
    assert!(
        !refused.status.success(),
        "a stale registration stops the add, which is the state to repair"
    );
    let problems: Vec<String> = finish_interrupted_destroys(common.as_path());
    assert!(problems.is_empty(), "{problems:?}");
    assert!(!admin.exists(), "the registration the destroy left is gone");
    let shown: Vec<String> = crate::the_real_git_and_the_stand_ins_a_control_starts::git_fixtures_shared_by_the_controls::shown_notices(orphaned_push_failures(
        common.as_path(),
        &|commit: &str| {
            return commit.to_string();
        },
        &crate::pushing_after_a_commit_and_pushing_by_hand::pushing_what_the_commit_service_saved::held_push_commit_on_the_remote::NothingAsked,
    ));
    assert!(
        shown.iter().any(|text: &String| {
            return text.contains("refused by test policy");
        }),
        "the notice the registration held is shown: {shown:?}"
    );
    // Git accepts the path again, which is what the person asked for.
    git(
        repo.as_path(),
        &[
            "worktree",
            "add",
            "--quiet",
            "--detach",
            worktree.to_str().expect("UTF-8"),
        ],
    );
    assert!(
        worktree.join("tracked.txt").is_file(),
        "the add at the reused path made the worktree"
    );
    remove(root.as_path());
}

/// The one registration id under `common/worktrees`.
fn only_registration_id(common: &Path) -> std::ffi::OsString {
    let mut names: Vec<std::ffi::OsString> = std::fs::read_dir(common.join("worktrees"))
        .expect("registrations")
        .flatten()
        .map(|entry: std::fs::DirEntry| {
            return entry.file_name();
        })
        .collect();
    names.sort();
    assert_eq!(names.len(), 1, "one registration: {names:?}");
    return names.remove(0);
}

/// What:
///  A worktree whose pathname ends with the bytes of the finished mark is not read as one whose destroy finished:
///  the mark is the record's first line,
///  so no byte of a path can be taken for it,
///  and the registration and the worktree are kept.
/// Why:
///   The mark was stripped from the end of the record,
/// so a path ending in those bytes made recovery believe the files
///  were gone and delete the registration of a worktree that still exists.
#[test]
fn a_pathname_that_ends_with_the_finished_mark_is_not_proof_of_destruction() {
    let root: PathBuf = fixture("remove-record-mark-name");
    let repo: PathBuf = repository_with_file(root.as_path(), "repo");
    let name: &str = "wtdestroyed=1
";
    let worktree: PathBuf = clean_worktree(repo.as_path(), root.join(name).as_path(), "topic");
    let common: PathBuf = std::fs::canonicalize(repo.join(".git")).expect("common directory");
    let id: std::ffi::OsString = only_registration_id(common.as_path());
    let admin: PathBuf = common.join("worktrees").join(&id);
    let identity = crate::linux_file_and_disk_calls::file_operations_that_never_follow_a_link::fs_beneath_identity::identity_of(
        &std::fs::File::open(admin.as_path()).expect("registration"),
    )
    .expect("identity");
    record_destroy_with_owner(
        common.as_path(),
        id.as_os_str(),
        &identity,
        worktree.as_path(),
        Some(ENDED_OWNER),
    )
    .expect("record");
    let problems: Vec<String> = finish_interrupted_destroys(common.as_path());
    // The worktree is where the record names it, so nothing was destroyed and the record is dropped without a word, as for
    // every removal that did not happen.
    assert!(problems.is_empty(), "{problems:?}");
    assert!(
        admin.join("gitdir").is_file(),
        "the registration of a worktree that still exists is kept"
    );
    assert!(
        worktree.join("tracked.txt").is_file(),
        "and so is the worktree"
    );
    remove(root.as_path());
}

/// What:
///  A symbolic link planted at the mark writer's temporary name is not written through:
///  the person's file keeps its bytes and the record is marked all the same.
/// Why:
///   The temporary name was the record's own name plus the process number,
/// so another program could guess it,
/// replace it with a link to a file of the person's own,
/// and have the writer truncate that file before the rename.
#[test]
fn a_link_at_the_mark_writers_temporary_name_is_not_written_through() {
    let root: PathBuf = fixture("remove-record-mark-link");
    let repo: PathBuf = repository_with_file(root.as_path(), "repo");
    let worktree: PathBuf = clean_worktree(repo.as_path(), root.join("wt").as_path(), "topic");
    let common: PathBuf = std::fs::canonicalize(repo.join(".git")).expect("common directory");
    let admin: PathBuf = admin_of(repo.as_path(), "wt");
    let identity = crate::linux_file_and_disk_calls::file_operations_that_never_follow_a_link::fs_beneath_identity::identity_of(
        &std::fs::File::open(admin.as_path()).expect("registration"),
    )
    .expect("identity");
    record_destroy_with_owner(
        common.as_path(),
        std::ffi::OsStr::new("wt"),
        &identity,
        worktree.as_path(),
        Some(ENDED_OWNER),
    )
    .expect("record");
    let record: PathBuf = common
        .join(crate::extra_working_folders_for_one_project::removing_a_linked_worktree::worktree_removal_interrupted_destroy::RECORD_FOLDER)
        .join("wt");
    let notes: PathBuf = root.join("notes.txt");
    std::fs::write(notes.as_path(), b"a person's notes\n").expect("their file");
    let planted: PathBuf = record.with_extension(format!("recorded.{}", std::process::id()));
    std::os::unix::fs::symlink(notes.as_path(), planted.as_path())
        .expect("a link at the temporary name");
    record_destroyed(common.as_path(), std::ffi::OsStr::new("wt"));
    assert_eq!(
        std::fs::read(notes.as_path()).expect("their file"),
        b"a person's notes\n",
        "nothing is written through the link"
    );
    // The mark is there, so the removal this record names is finished and the registration goes.
    remove(worktree.as_path());
    assert!(finish_interrupted_destroys(common.as_path()).is_empty());
    assert!(
        !admin.exists(),
        "the marked record still finished the removal"
    );
    remove(root.as_path());
}

/// A record's owner that no process has:
/// a process number whose birth identity is not the one written.
const ENDED_OWNER: &str = "1:ended:0";

/// A named pipe at `path`,
/// created with the platform's own call.
fn named_pipe(path: &Path) {
    let name = std::ffi::CString::new(path.as_os_str().as_encoded_bytes()).expect("path text");
    // SAFETY: `name` is NUL-terminated and outlives the call; mode 0600 is this test's own.
    let made: libc::c_int = unsafe { libc::mkfifo(name.as_ptr(), 0o600) };
    assert_eq!(made, 0, "the named pipe {}", path.display());
}

/// What:
///  A named pipe among the destroy records does not hold the command that recovers them:
///  it is skipped,
///  and the record beside it is still finished.
/// Why:
///   Every wrapped command reads that directory,
/// so an entry that is not a plain file would make a commit wait for a writer that never comes,
/// before anything checks whether the entry names a registration.
#[test]
fn a_named_pipe_among_the_destroy_records_does_not_hold_the_command() {
    let root: PathBuf = fixture("remove-destroy-record-pipe");
    let repo: PathBuf = repository_with_file(root.as_path(), "repo");
    let worktree: PathBuf = clean_worktree(repo.as_path(), root.join("wt").as_path(), "topic");
    let common: PathBuf = std::fs::canonicalize(repo.join(".git")).expect("common directory");
    let admin: PathBuf = admin_of(repo.as_path(), "wt");
    let identity = crate::linux_file_and_disk_calls::file_operations_that_never_follow_a_link::fs_beneath_identity::identity_of(
        &std::fs::File::open(admin.as_path()).expect("registration"),
    )
    .expect("identity");
    record_destroy_with_owner(
        common.as_path(),
        std::ffi::OsStr::new("wt"),
        &identity,
        worktree.as_path(),
        Some(ENDED_OWNER),
    )
    .expect("record");
    record_destroyed(common.as_path(), std::ffi::OsStr::new("wt"));
    remove(worktree.as_path());
    let folder: PathBuf =
        common.join(crate::extra_working_folders_for_one_project::removing_a_linked_worktree::worktree_removal_interrupted_destroy::RECORD_FOLDER);
    named_pipe(folder.join("pipe-not-a-record").as_path());
    let (sender, receiver) = std::sync::mpsc::channel();
    let scanned: PathBuf = common.clone();
    let runner = std::thread::spawn(move || {
        let _said = sender.send(finish_interrupted_destroys(scanned.as_path()));
    });
    let problems: Vec<String> = match receiver.recv_timeout(std::time::Duration::from_secs(20)) {
        Ok(said) => said,
        Err(_still_waiting) => panic!("the recovery waited on a named pipe instead of skipping it"),
    };
    runner.join().expect("the scan ends");
    assert!(problems.is_empty(), "{problems:?}");
    assert!(
        folder.join("pipe-not-a-record").exists(),
        "the named pipe itself is left alone"
    );
    assert!(!admin.exists(), "the record beside it is still finished");
    remove(root.as_path());
}

/// What:
///  A worktree with a conversion's leftover copy beside it is not removed:
///  the copy would be left behind with nothing naming it.
/// Why:
///   The removal deletes the registration,
/// and the journal that names the copy lives in it,
/// so the person is sent to finish or discard the copy first,
/// which the report says with both commands.
#[test]
fn a_worktree_with_a_leftover_conversion_stage_is_refused() {
    let root: PathBuf = fixture("remove-leftover-stage");
    let repo: PathBuf = repository_with_file(root.as_path(), "repo");
    let worktree: PathBuf = clean_worktree(repo.as_path(), root.join("wt").as_path(), "topic");
    let converting: PathBuf =
        crate::converting_the_main_checkout::worktree_convert_inspection::converting_path(
            worktree.as_path(),
        );
    std::fs::create_dir_all(converting.join("d")).expect("a copy beside the worktree");
    std::fs::write(converting.join("d/copy"), b"a copy\n").expect("its file");
    // A record beside the worktree is what proves the copy is a conversion's; without one the removal is not refused.
    let stage = crate::extra_working_folders_for_one_project::converting_a_linked_worktree::worktree_convert_leftover_stage_record::LeftoverStage {
        original: crate::linux_file_and_disk_calls::file_operations_that_never_follow_a_link::fs_beneath_identity::identity_of(
            &std::fs::File::open(converting.as_path()).expect("the copy"),
        )
        .expect("identity"),
        created: None,
    };
    crate::extra_working_folders_for_one_project::converting_a_linked_worktree::worktree_convert_leftover_stage_record::record_leftover_stage(
        worktree.as_path(),
        &stage,
    );
    let stand: Stand = Stand::new(vec![worktree.clone()]);
    let outcome: RemoveOutcome = run(
        &stand,
        repo.as_path(),
        &plan_named(worktree.as_path(), "../wt"),
    );
    let RemoveOutcome::Refused(report) = outcome else {
        panic!("the removal is refused while the copy is there, but it was {outcome:?}")
    };
    assert!(
        report.contains(converting.to_str().expect("UTF-8")),
        "the report names the copy: {report}"
    );
    assert!(
        report.contains("convert-worktree-to-subvolume"),
        "and the command that finishes or discards it: {report}"
    );
    assert!(
        worktree.join("tracked.txt").is_file(),
        "the worktree is untouched"
    );
    assert!(
        worktree.join("tracked.txt").is_file(),
        "the worktree is untouched"
    );
    assert!(converting.join("d/copy").is_file(), "and so is the copy");
    remove(root.as_path());
}

/// What:
///  A forced removal of a worktree with a conversion's recorded copy beside it is refused,
///  exactly as the option-free one is,
///  and nothing is destroyed.
/// Why:
///   The destroy deletes the registration,
/// and the conversion's journal lives in it,
/// so the copy would be left with nothing naming it;
/// `--force` answers for the worktree it was given and not for a copy that is not in it.
#[test]
fn a_forced_removal_of_a_worktree_with_a_leftover_conversion_stage_is_refused() {
    let root: PathBuf = fixture("remove-forced-leftover-stage");
    let repo: PathBuf = repository_with_file(root.as_path(), "repo");
    let worktree: PathBuf = clean_worktree(repo.as_path(), root.join("wt").as_path(), "topic");
    std::fs::write(worktree.join("tracked.txt"), b"unsaved work\n").expect("a change");
    let converting: PathBuf =
        crate::converting_the_main_checkout::worktree_convert_inspection::converting_path(
            worktree.as_path(),
        );
    std::fs::create_dir_all(converting.join("d")).expect("a copy beside the worktree");
    std::fs::write(converting.join("d/copy"), b"a copy\n").expect("its file");
    let stage = crate::extra_working_folders_for_one_project::converting_a_linked_worktree::worktree_convert_leftover_stage_record::LeftoverStage {
        original: crate::linux_file_and_disk_calls::file_operations_that_never_follow_a_link::fs_beneath_identity::identity_of(
            &std::fs::File::open(converting.as_path()).expect("the copy"),
        )
        .expect("identity"),
        created: None,
    };
    crate::extra_working_folders_for_one_project::converting_a_linked_worktree::worktree_convert_leftover_stage_record::record_leftover_stage(
        worktree.as_path(),
        &stage,
    );
    let stand: Stand = Stand::new(vec![worktree.clone()]);
    let outcome: RemoveOutcome = run(
        &stand,
        repo.as_path(),
        &forced_plan_named(worktree.as_path(), "../wt"),
    );
    let RemoveOutcome::Refused(report) = outcome else {
        panic!("a forced removal with a recorded copy is refused, but it was {outcome:?}")
    };
    assert!(
        report.contains("convert-worktree-to-subvolume"),
        "the report names the command that finishes or discards it: {report}"
    );
    assert!(
        worktree.join("tracked.txt").is_file(),
        "the worktree is untouched"
    );
    assert!(converting.join("d/copy").is_file(), "and so is the copy");
    remove(root.as_path());
}

/// What:
///  A record whose stage is gone does not stop the removal:
///  the record alone says what a conversion may have left,
///  not what is there now,
///  and nothing clears a stale record,
/// so refusing on it would block the removal for good.
/// Why:
///   `--abandon` removes the record after it destroys the stage,
/// so a kill in that instant leaves the record behind;
/// a removal must not be blocked by it.
#[test]
fn a_stale_record_whose_stage_is_gone_does_not_stop_the_removal() {
    let root: PathBuf = fixture("remove-stale-record-no-stage");
    let repo: PathBuf = repository_with_file(root.as_path(), "repo");
    let worktree: PathBuf = clean_worktree(repo.as_path(), root.join("wt").as_path(), "topic");
    let stage = crate::extra_working_folders_for_one_project::converting_a_linked_worktree::worktree_convert_leftover_stage_record::LeftoverStage {
        original: crate::linux_file_and_disk_calls::file_operations_that_never_follow_a_link::fs_beneath_identity::identity_of(
            &std::fs::File::open(worktree.as_path()).expect("the worktree"),
        )
        .expect("identity"),
        created: None,
    };
    crate::extra_working_folders_for_one_project::converting_a_linked_worktree::worktree_convert_leftover_stage_record::record_leftover_stage(
        worktree.as_path(),
        &stage,
    );
    let stand: Stand = Stand::new(vec![worktree.clone()]);
    assert!(
        removed_here(&run(
            &stand,
            repo.as_path(),
            &plan_named(worktree.as_path(), "../wt")
        )),
        "the removal finished"
    );
    assert!(!worktree.exists(), "the removal ran");
    remove(root.as_path());
}

/// What:
///  A record whose stage name holds another object does not stop the removal either:
///  the object is not the one the record names,
/// so it is the person's and the removal leaves it alone.
#[test]
fn a_record_whose_stage_name_holds_another_object_does_not_stop_the_removal() {
    let root: PathBuf = fixture("remove-stale-record-other-object");
    let repo: PathBuf = repository_with_file(root.as_path(), "repo");
    let worktree: PathBuf = clean_worktree(repo.as_path(), root.join("wt").as_path(), "topic");
    let sibling: PathBuf =
        crate::converting_the_main_checkout::worktree_convert_inspection::converting_path(
            worktree.as_path(),
        );
    std::fs::create_dir_all(sibling.join("d")).expect("a directory of the person's own");
    std::fs::write(sibling.join("d/theirs"), b"theirs\n").expect("its file");
    let stage = crate::extra_working_folders_for_one_project::converting_a_linked_worktree::worktree_convert_leftover_stage_record::LeftoverStage {
        original: crate::linux_file_and_disk_calls::file_operations_that_never_follow_a_link::fs_beneath_identity::identity_of(
            &std::fs::File::open(worktree.as_path()).expect("the worktree"),
        )
        .expect("identity"),
        created: None,
    };
    crate::extra_working_folders_for_one_project::converting_a_linked_worktree::worktree_convert_leftover_stage_record::record_leftover_stage(
        worktree.as_path(),
        &stage,
    );
    let stand: Stand = Stand::new(vec![worktree.clone()]);
    assert!(
        removed_here(&run(
            &stand,
            repo.as_path(),
            &plan_named(worktree.as_path(), "../wt")
        )),
        "the removal finished"
    );
    assert!(
        sibling.join("d/theirs").is_file(),
        "the object that is not the recorded one is left alone"
    );
    remove(root.as_path());
}

/// What:
///  A directory beside a worktree that no conversion recorded does not stop its removal:
///  the suffix proves nothing,
///  and refusing on it would block a legitimate removal with neither advertised command able to clear it.
/// Why:
///   A conversion writes a record beside the worktree before its swap;
/// a directory without one is the person's own,
///  and the removal leaves it where it is.
#[test]
fn a_directory_beside_a_worktree_that_no_conversion_recorded_does_not_stop_its_removal() {
    let root: PathBuf = fixture("remove-unrecorded-sibling");
    let repo: PathBuf = repository_with_file(root.as_path(), "repo");
    let worktree: PathBuf = clean_worktree(repo.as_path(), root.join("wt").as_path(), "topic");
    let sibling: PathBuf =
        crate::converting_the_main_checkout::worktree_convert_inspection::converting_path(
            worktree.as_path(),
        );
    std::fs::create_dir_all(sibling.join("d"))
        .expect("a directory of the person's own beside the worktree");
    std::fs::write(sibling.join("d/theirs"), b"theirs\n").expect("its file");
    let stand: Stand = Stand::new(vec![worktree.clone()]);
    assert!(
        removed_here(&run(
            &stand,
            repo.as_path(),
            &plan_named(worktree.as_path(), "../wt")
        )),
        "the removal finished"
    );
    assert!(
        sibling.join("d/theirs").is_file(),
        "the directory that no conversion recorded is left alone"
    );
    remove(root.as_path());
}

/// What:
///  A removal that destroyed the files but could not remove the registration records its destroy,
///  so a later command finishes what it could not,
///  and a removal that finished records nothing.
#[test]
fn a_removal_records_a_destroy_it_could_not_finish_and_no_other() {
    let root: PathBuf = fixture("remove-finish-records");
    let repo: PathBuf = repository_with_file(root.as_path(), "repo");
    let worktree: PathBuf = clean_worktree(repo.as_path(), root.join("wt").as_path(), "topic");
    let common: PathBuf = std::fs::canonicalize(repo.join(".git")).expect("common directory");
    let admin: PathBuf = admin_of(repo.as_path(), "wt");
    let stand: Stand = Stand::new(vec![worktree.clone()]);
    let worktrees: PathBuf = repo.join(".git/worktrees");
    std::fs::set_permissions(worktrees.as_path(), std::fs::Permissions::from_mode(0o555))
        .expect("read-only registrations");
    let outcome: RemoveOutcome = run(
        &stand,
        repo.as_path(),
        &plan_named(worktree.as_path(), "../wt"),
    );
    std::fs::set_permissions(worktrees.as_path(), std::fs::Permissions::from_mode(0o755))
        .expect("restore");
    assert!(
        matches!(outcome, RemoveOutcome::Incomplete(_)),
        "the registration cannot be removed: {outcome:?}"
    );
    assert!(
        !worktree.exists() && admin.is_dir(),
        "the destroy happened and the registration stayed"
    );
    let record: PathBuf = common
        .join(crate::extra_working_folders_for_one_project::removing_a_linked_worktree::worktree_removal_interrupted_destroy::RECORD_FOLDER)
        .join("wt");
    assert!(
        record.is_file(),
        "the destroy this removal made is recorded for the next command"
    );
    let problems: Vec<String> = finish_interrupted_destroys(common.as_path());
    assert!(problems.is_empty(), "{problems:?}");
    assert!(
        !admin.exists() && !record.exists(),
        "the next command finished it and dropped the record"
    );
    // A removal that finished leaves nothing behind for a later command to do.
    let other: PathBuf = clean_worktree(repo.as_path(), root.join("wt2").as_path(), "other");
    let second: Stand = Stand::new(vec![other.clone()]);
    assert!(
        removed_here(&run(
            &second,
            repo.as_path(),
            &plan_named(other.as_path(), "../wt2")
        )),
        "the second removal finished"
    );
    assert!(finish_interrupted_destroys(common.as_path()).is_empty());
    assert!(
        !record.parent().expect("record folder").exists(),
        "a finished removal records nothing"
    );
    remove(root.as_path());
}

/// What:
///  The refusal for a conversion that stopped past its exchange names the remedy that works there,
///  and not `--abandon`,
///  which refuses every conversion at or past the exchange.
/// Why:
///   The remedy is what the person acts on:
/// a report that names a command which answers "past the swap:
/// run the command again" leaves the removal blocked with no way forward.
#[test]
fn the_refusal_for_a_post_swap_stage_names_the_finishing_command() {
    let root: PathBuf = fixture("remove-leftover-stage-past-swap");
    let repo: PathBuf = repository_with_file(root.as_path(), "repo");
    let worktree: PathBuf = clean_worktree(repo.as_path(), root.join("wt").as_path(), "topic");
    let platform: crate::converting_the_main_checkout::subvolume_test_support_plain_platform::PlainPlatform =
        crate::converting_the_main_checkout::subvolume_test_support_plain_platform::PlainPlatform::new();
    let options = crate::extra_working_folders_for_one_project::converting_a_linked_worktree::worktree_convert_verdict_and_options::ConvertOptions {
        dry_run: false,
        abandon: false,
        command_line_attributes: false,
    };
    // A conversion stopped right after its exchange: the original tree waits at the converting name, and the journal says
    // `Exchanged`, which is the state `--abandon` refuses.
    let killed = crate::extra_working_folders_for_one_project::converting_a_linked_worktree::worktree_convert::convert_worktree(
        &platform,
        worktree.as_path(),
        options,
        &crate::converting_the_main_checkout::subvolume_error::Interrupt::at("exchanged", 0),
        &mut |_text: &str| {},
    );
    assert!(killed.is_err(), "the conversion is stopped at its exchange");
    let converting: PathBuf =
        crate::converting_the_main_checkout::worktree_convert_inspection::converting_path(
            worktree.as_path(),
        );
    assert!(
        std::fs::symlink_metadata(converting.as_path()).is_ok(),
        "the original tree is at the converting name"
    );
    let stand: Stand = Stand::new(vec![worktree.clone()]);
    let outcome: RemoveOutcome = run(
        &stand,
        repo.as_path(),
        &plan_named(worktree.as_path(), "../wt"),
    );
    let RemoveOutcome::Refused(report) = outcome else {
        panic!("the removal is refused while the copy is there, but it was {outcome:?}")
    };
    assert!(
        report.contains("which completes it in place"),
        "the report names the command that finishes a post-swap conversion: {report}"
    );
    assert!(
        !report.contains("or discard"),
        "and not the remedy for a copy that is still there: {report}"
    );
    assert!(
        worktree.join("tracked.txt").is_file(),
        "the worktree is untouched"
    );
    remove(root.as_path());
}

/// What:
///  Recovery leaves the record of a removal whose owner may still be running,
///  so that owner can still mark its success,
///  and drops the record of one whose owner has ended.
/// Why:
///   A removal writes its record,
/// destroys the tree and marks it;
/// a second command that read the record in that time
///  and forgot it took away the only place the first could mark its success,
/// so a kill after the destroy left nothing for the next command to finish.
#[test]
fn another_commands_recovery_leaves_the_record_of_a_running_removal() {
    let root: PathBuf = fixture("remove-record-running-owner");
    let repo: PathBuf = repository_with_file(root.as_path(), "repo");
    let worktree: PathBuf = clean_worktree(repo.as_path(), root.join("wt").as_path(), "topic");
    let common: PathBuf = std::fs::canonicalize(repo.join(".git")).expect("common directory");
    let admin: PathBuf = admin_of(repo.as_path(), "wt");
    let identity = crate::linux_file_and_disk_calls::file_operations_that_never_follow_a_link::fs_beneath_identity::identity_of(
        &std::fs::File::open(admin.as_path()).expect("registration"),
    )
    .expect("identity");
    let record: PathBuf = common
        .join(crate::extra_working_folders_for_one_project::removing_a_linked_worktree::worktree_removal_interrupted_destroy::RECORD_FOLDER)
        .join("wt");
    // A removal that is running: the record is this process's, and the worktree is still there until its kernel call.
    crate::extra_working_folders_for_one_project::removing_a_linked_worktree::worktree_removal_interrupted_destroy::record_destroy(
        common.as_path(),
        std::ffi::OsStr::new("wt"),
        &identity,
        worktree.as_path(),
    )
    .expect("record");
    assert!(
        finish_interrupted_destroys(common.as_path()).is_empty(),
        "a removal that is running is not a problem to report"
    );
    assert!(
        record.is_file(),
        "the record of a running removal stays, so its owner can mark it"
    );
    // The same record with an owner that has ended is dropped, as before.
    std::fs::remove_file(record.as_path()).expect("drop the running record this control wrote");
    record_destroy_with_owner(
        common.as_path(),
        std::ffi::OsStr::new("wt"),
        &identity,
        worktree.as_path(),
        Some(ENDED_OWNER),
    )
    .expect("record");
    assert!(finish_interrupted_destroys(common.as_path()).is_empty());
    assert!(
        !record.exists(),
        "a record whose owner has ended is dropped"
    );
    remove(root.as_path());
}

/// What:
///  A registration a repair has pointed at a restored checkout is kept,
///  even though the destroy record names a path that is gone.
/// Why:
///   The record says which path the destroy was aimed at,
/// not that no checkout claims the registration now:
/// a repaired worktree keeps its index,
/// its reflog and its per-worktree refs in that registration,
/// and emptying it leaves the restored worktree's `.git` pointing at nothing.
#[test]
fn a_registration_a_repair_pointed_at_a_restored_checkout_is_kept() {
    let root: PathBuf = fixture("remove-record-then-repaired");
    let repo: PathBuf = repository_with_file(root.as_path(), "repo");
    let worktree: PathBuf = clean_worktree(repo.as_path(), root.join("wt").as_path(), "topic");
    let common: PathBuf = std::fs::canonicalize(repo.join(".git")).expect("common directory");
    let admin: PathBuf = admin_of(repo.as_path(), "wt");
    let identity = crate::linux_file_and_disk_calls::file_operations_that_never_follow_a_link::fs_beneath_identity::identity_of(
        &std::fs::File::open(admin.as_path()).expect("registration"),
    )
    .expect("identity");
    record_destroy_with_owner(
        common.as_path(),
        std::ffi::OsStr::new("wt"),
        &identity,
        worktree.as_path(),
        Some(ENDED_OWNER),
    )
    .expect("record");
    record_destroyed(common.as_path(), std::ffi::OsStr::new("wt"));
    // The checkout is destroyed, and a backup of it is restored at another path, which real Git then repairs the
    // registration to name.
    let restored: PathBuf = root.join("restored");
    std::fs::rename(worktree.as_path(), restored.as_path())
        .expect("the checkout is restored at another path");
    git(
        repo.as_path(),
        &["worktree", "repair", restored.to_str().expect("UTF-8")],
    );
    let pointer: String =
        std::fs::read_to_string(admin.join("gitdir")).expect("the registration's gitdir");
    assert!(
        pointer.contains("restored"),
        "the repair pointed the registration at the restored checkout: {pointer}"
    );
    let problems: Vec<String> = finish_interrupted_destroys(common.as_path());
    assert!(
        problems.iter().any(|text: &String| {
            return text.contains("restored");
        }),
        "the person is told what the registration names now: {problems:?}"
    );
    assert!(
        admin.join("gitdir").is_file(),
        "the registration of a restored checkout is kept"
    );
    assert!(
        restored.join("tracked.txt").is_file(),
        "the restored checkout is untouched"
    );
    remove(root.as_path());
}

/// What:
///  A registration whose `gitdir` cannot be read is kept and named,
///  instead of being emptied as though it named the destroyed worktree.
/// Why:
///   The record says which path the destroy was aimed at,
/// not which checkout uses the registration now,
/// and an answer that could not be read proves nothing about that:
/// the registration holds a live checkout's index,
/// its reflog and its per-worktree refs,
/// and emptying it leaves that checkout's `.git` pointing at nothing.
/// The registration's own directory is writable,
/// so its unreadable file can still be unlinked.
#[test]
fn a_registration_whose_gitdir_cannot_be_read_is_kept_and_named() {
    // A user who is root reads a file whatever its mode, so this control has nothing to check there.
    // SAFETY: `geteuid` takes no arguments and cannot fail.
    if unsafe { libc::geteuid() } == 0 {
        return;
    }
    let root: PathBuf = fixture("remove-record-unreadable-gitdir");
    let repo: PathBuf = repository_with_file(root.as_path(), "repo");
    let worktree: PathBuf = clean_worktree(repo.as_path(), root.join("wt").as_path(), "topic");
    let common: PathBuf = std::fs::canonicalize(repo.join(".git")).expect("common directory");
    let admin: PathBuf = admin_of(repo.as_path(), "wt");
    let identity = crate::linux_file_and_disk_calls::file_operations_that_never_follow_a_link::fs_beneath_identity::identity_of(
        &std::fs::File::open(admin.as_path()).expect("registration"),
    )
    .expect("identity");
    record_destroy_with_owner(
        common.as_path(),
        std::ffi::OsStr::new("wt"),
        &identity,
        worktree.as_path(),
        Some(ENDED_OWNER),
    )
    .expect("record");
    record_destroyed(common.as_path(), std::ffi::OsStr::new("wt"));
    // A backup of the checkout is restored at another path, which real Git repairs the registration to name.
    let restored: PathBuf = root.join("restored");
    std::fs::rename(worktree.as_path(), restored.as_path())
        .expect("the checkout is restored at another path");
    git(
        repo.as_path(),
        &["worktree", "repair", restored.to_str().expect("UTF-8")],
    );
    let index: PathBuf = admin.join("index");
    assert!(
        index.is_file(),
        "the registration holds the restored checkout's index"
    );
    // What a mode a person cannot read does: the answer is there and this user cannot have it.
    std::fs::set_permissions(
        admin.join("gitdir").as_path(),
        std::fs::Permissions::from_mode(0o000),
    )
    .expect("unreadable gitdir");
    let problems: Vec<String> = finish_interrupted_destroys(common.as_path());
    assert!(
        problems.iter().any(|text: &String| {
            return text.contains(admin.to_str().expect("UTF-8"));
        }),
        "the person is told which registration is kept: {problems:?}"
    );
    assert!(admin.join("gitdir").is_file(), "the registration is kept");
    assert!(index.is_file(), "and so is the restored checkout's index");
    assert!(
        restored.join("tracked.txt").is_file(),
        "the restored checkout is untouched"
    );
    std::fs::set_permissions(
        admin.join("gitdir").as_path(),
        std::fs::Permissions::from_mode(0o644),
    )
    .expect("readable again");
    remove(root.as_path());
}

/// What:
///  A worktree moved away after the destroy was recorded is not a destroyed one:
///  its registration is kept,
///  because the moved worktree's `.git` file still names it and its index and logs live there.
/// Why:
///   The record is written before the kernel call,
/// so an absent pathname proves only that nothing is at that name,
/// not that the subvolume was destroyed;
/// emptying the registration of a worktree that still exists breaks it,
/// and `git worktree repair` can only mend a worktree whose registration is still there.
#[test]
fn a_worktree_moved_away_after_the_record_keeps_its_registration() {
    let root: PathBuf = fixture("remove-record-then-moved");
    let repo: PathBuf = repository_with_file(root.as_path(), "repo");
    let worktree: PathBuf = clean_worktree(repo.as_path(), root.join("wt").as_path(), "topic");
    let common: PathBuf = std::fs::canonicalize(repo.join(".git")).expect("common directory");
    let admin: PathBuf = admin_of(repo.as_path(), "wt");
    let identity = crate::linux_file_and_disk_calls::file_operations_that_never_follow_a_link::fs_beneath_identity::identity_of(
        &std::fs::File::open(admin.as_path()).expect("registration"),
    )
    .expect("identity");
    record_destroy_with_owner(
        common.as_path(),
        std::ffi::OsStr::new("wt"),
        &identity,
        worktree.as_path(),
        Some(ENDED_OWNER),
    )
    .expect("record");
    let moved: PathBuf = root.join("wt.moved");
    std::fs::rename(worktree.as_path(), moved.as_path())
        .expect("the worktree is moved, not destroyed");
    let problems: Vec<String> = finish_interrupted_destroys(common.as_path());
    assert!(
        !problems.is_empty(),
        "the person is told the removal did not finish"
    );
    assert!(
        admin.join("gitdir").is_file(),
        "the registration a moved worktree still names is kept"
    );
    let pointer: String =
        std::fs::read_to_string(moved.join(".git")).expect("the moved worktree's .git file");
    assert!(
        pointer.contains(admin.to_str().expect("UTF-8")),
        "and it still names a registration that is there: {pointer}"
    );
    assert!(
        moved.join("tracked.txt").is_file(),
        "the worktree's files are untouched"
    );
    remove(root.as_path());
}

/// What:
///  A destroy that was recorded and then never happened leaves the registration alone and drops the record.
/// Why:
///   The record is written before the kernel call,
/// so a kill in that step leaves a worktree whose directory is still there:
///  nothing was destroyed,
/// and emptying its registration would discard the worktree of a person who asked for nothing.
#[test]
fn a_recorded_destroy_whose_worktree_is_still_there_changes_nothing() {
    let root: PathBuf = fixture("remove-finish-not-destroyed");
    let repo: PathBuf = repository_with_file(root.as_path(), "repo");
    let worktree: PathBuf = clean_worktree(repo.as_path(), root.join("wt").as_path(), "topic");
    let common: PathBuf = std::fs::canonicalize(repo.join(".git")).expect("common directory");
    let admin: PathBuf = admin_of(repo.as_path(), "wt");
    let identity = crate::linux_file_and_disk_calls::file_operations_that_never_follow_a_link::fs_beneath_identity::identity_of(
        &std::fs::File::open(admin.as_path()).expect("registration"),
    )
    .expect("identity");
    record_destroy_with_owner(
        common.as_path(),
        std::ffi::OsStr::new("wt"),
        &identity,
        worktree.as_path(),
        Some(ENDED_OWNER),
    )
    .expect("record");
    assert!(finish_interrupted_destroys(common.as_path()).is_empty());
    assert!(
        admin.join("gitdir").is_file() && worktree.join("tracked.txt").is_file(),
        "nothing was removed"
    );
    assert!(
        finish_interrupted_destroys(common.as_path()).is_empty(),
        "the record is gone, so the next command looks at nothing"
    );
    remove(root.as_path());
}

/// An administrative directory replaced after the proof is not the registration of this worktree and is kept whole.
#[test]
fn an_administrative_directory_replaced_after_the_proof_is_kept() {
    let root: PathBuf = fixture("remove-guard-swapped-admin");
    let repo: PathBuf = repository_with_file(root.as_path(), "repo");
    let worktree: PathBuf = clean_worktree(repo.as_path(), root.join("wt").as_path(), "topic");
    let stand: Stand = Stand::new(vec![worktree.clone()]);
    let admin: PathBuf = admin_of(repo.as_path(), "wt");
    let moved: PathBuf = repo.join(".git/worktrees/wt.moved");
    let at: PathBuf = admin.clone();
    *stand.after_proof.borrow_mut() = Some(Box::new(move || {
        std::fs::rename(at.as_path(), moved.as_path()).expect("move the registration away");
        std::fs::create_dir(at.as_path()).expect("replacement registration");
        std::fs::write(at.join("gitdir"), b"/elsewhere/.git\n").expect("replacement gitdir");
    }));
    assert_eq!(
        run(
            &stand,
            repo.as_path(),
            &plan_named(worktree.as_path(), "../wt")
        ),
        RemoveOutcome::LeftToGit
    );
    assert_eq!(
        std::fs::read(admin.join("gitdir")).expect("the replacement registration is kept"),
        b"/elsewhere/.git\n"
    );
    assert!(
        worktree.join("tracked.txt").is_file(),
        "nothing was destroyed"
    );
    remove(root.as_path());
}

/// A `gitdir` file rewritten after the proof means the registration is no longer the one that was proven.
#[test]
fn a_registration_rewritten_after_the_proof_stops_the_removal() {
    let root: PathBuf = fixture("remove-guard-rewritten-gitdir");
    let repo: PathBuf = repository_with_file(root.as_path(), "repo");
    let worktree: PathBuf = clean_worktree(repo.as_path(), root.join("wt").as_path(), "topic");
    let stand: Stand = Stand::new(vec![worktree.clone()]);
    let admin: PathBuf = admin_of(repo.as_path(), "wt");
    let pointer: Vec<u8> = format!("{}\n", worktree.join(".git").display()).into_bytes();
    // Same bytes plus trailing spaces: still a record of this worktree for Git, but not the proven text.
    *stand.after_proof.borrow_mut() = Some(Box::new(move || {
        std::fs::write(admin.join("gitdir"), [pointer.as_slice(), b"  \n"].concat())
            .expect("rewrite");
    }));
    assert_eq!(
        run(
            &stand,
            repo.as_path(),
            &plan_named(worktree.as_path(), "../wt")
        ),
        RemoveOutcome::LeftToGit
    );
    assert!(
        worktree.join("tracked.txt").is_file(),
        "nothing was destroyed"
    );
    remove(root.as_path());
}

/// The same replacement during the destroy leaves the new registration whole and reports the removal as incomplete.
#[test]
fn an_administrative_directory_replaced_during_the_destroy_is_kept_and_reported() {
    let root: PathBuf = fixture("remove-guard-swapped-admin-late");
    let repo: PathBuf = repository_with_file(root.as_path(), "repo");
    let worktree: PathBuf = clean_worktree(repo.as_path(), root.join("wt").as_path(), "topic");
    let stand: Stand = Stand::new(vec![worktree.clone()]);
    let admin: PathBuf = admin_of(repo.as_path(), "wt");
    let moved: PathBuf = repo.join(".git/worktrees/wt.moved");
    let at: PathBuf = admin.clone();
    *stand.during_destroy.borrow_mut() = Some(Box::new(move || {
        std::fs::rename(at.as_path(), moved.as_path()).expect("move the registration away");
        std::fs::create_dir(at.as_path()).expect("replacement registration");
        std::fs::write(at.join("gitdir"), b"/elsewhere/.git\n").expect("replacement gitdir");
    }));
    let outcome: RemoveOutcome = run(
        &stand,
        repo.as_path(),
        &plan_named(worktree.as_path(), "../wt"),
    );
    let RemoveOutcome::Incomplete(report) = outcome else {
        panic!("a registration that was not removed is not a success: {outcome:?}")
    };
    assert!(report.contains(admin.to_str().expect("UTF-8")), "{report}");
    assert_eq!(
        std::fs::read(admin.join("gitdir")).expect("the replacement registration is kept"),
        b"/elsewhere/.git\n"
    );
    assert!(
        repo.join(".git/worktrees/wt.moved/gitdir").is_file(),
        "the registration that was moved away is not emptied under its new name"
    );
    remove(root.as_path());
}

/// What:
///  The record of a removal is marked as the files leaving the path before the kernel destroy is called,
///  so a command killed inside that call leaves a state the next command finishes.
/// Why:
///   Nothing writes the mark after the call if the process dies in it,
/// and an unmarked record with nothing at
///  the worktree's path was reported once and left the registration for the person to prune (a review finding,
/// F4).
/// The mark is safe to write first:
/// a worktree path that is still there when the next command reads the record is dropped with nothing changed.
#[test]
fn a_removal_marks_its_record_before_it_calls_the_destroy() {
    let root: PathBuf = fixture("remove-guard-marked-before-the-destroy");
    let repo: PathBuf = repository_with_file(root.as_path(), "repo");
    let worktree: PathBuf = clean_worktree(repo.as_path(), root.join("wt").as_path(), "topic");
    let common_dir: PathBuf = std::fs::canonicalize(repo.join(".git")).expect("common directory");
    let record: PathBuf = common_dir
        .join(crate::extra_working_folders_for_one_project::removing_a_linked_worktree::worktree_removal_interrupted_destroy::RECORD_FOLDER)
        .join("wt");
    let marked: std::rc::Rc<std::cell::Cell<bool>> = std::rc::Rc::new(std::cell::Cell::new(false));
    let stand: Stand = Stand::new(vec![worktree.clone()]);
    let seen: std::rc::Rc<std::cell::Cell<bool>> = std::rc::Rc::clone(&marked);
    let read_at: PathBuf = record.clone();
    // The destroy of this stand-in runs the hook once, at the one moment the kernel call holds the removal.
    *stand.during_destroy.borrow_mut() = Some(Box::new(move || {
        seen.set(
            std::fs::read_to_string(read_at.as_path())
                .is_ok_and(|text| return text.starts_with("destroyed=1\n")),
        );
    }));
    let outcome: RemoveOutcome = run(
        &stand,
        repo.as_path(),
        &plan_named(worktree.as_path(), "../wt"),
    );
    assert!(
        marked.get(),
        "the record says the files leave the path before the call starts, but it did not: {outcome:?}"
    );
    remove(root.as_path());
}

/// What:
///  A commit made while the removal proves the worktree clean keeps it.
/// Why:
///  The proof of cleanliness starts Git and walks every tracked file,
///  so a commit made on a detached `HEAD` in that window is Git work the destroy would leave named by nothing.
///  The person needs no force for it:
///  the sweep and the service remove a landed worktree whenever its branch landed.
///  The question is asked again where the removal already asks its caller's last look,
///  which is the moment before the destroy,
///  so this control plants the commit exactly there.
#[test]
fn a_commit_made_while_the_proof_runs_keeps_the_worktree() {
    let root: PathBuf = fixture("remove-guard-commit-while-proving");
    let repo: PathBuf = repository_with_file(root.as_path(), "repo");
    let worktree: PathBuf = clean_worktree(repo.as_path(), root.join("wt").as_path(), "topic");
    let stand: Stand = Stand::new(vec![worktree.clone()]);
    let planted: PathBuf = worktree.clone();
    *stand.after_proof.borrow_mut() = Some(Box::new(move || {
        git(planted.as_path(), &["checkout", "--quiet", "--detach"]);
        std::fs::write(
            planted.join("tracked.txt"),
            b"a commit made while the proof ran\n",
        )
        .expect("an edit to a tracked file");
        git(
            planted.as_path(),
            &[
                "commit",
                "--quiet",
                "--all",
                "--message=made while the proof ran",
            ],
        );
    }));
    let outcome: RemoveOutcome = run(
        &stand,
        repo.as_path(),
        &plan_named(worktree.as_path(), "../wt"),
    );
    assert!(
        matches!(outcome, RemoveOutcome::Refused(_)),
        "the worktree whose commit nothing else names is kept: {outcome:?}"
    );
    assert!(
        worktree.join("tracked.txt").is_file(),
        "the worktree and the commit made in it are still there"
    );
    remove(root.as_path());
}

/// What:
///  An edit written behind a mark while the removal proves the worktree clean keeps it.
/// Why:
///  The same window holds a file written after the proof read it,
///  and a mark hides it from every later command of Git,
///  so the destroy would delete bytes nothing has seen.
#[test]
fn a_hidden_edit_written_while_the_proof_runs_keeps_the_worktree() {
    let root: PathBuf = fixture("remove-guard-hidden-edit-while-proving");
    let repo: PathBuf = repository_with_file(root.as_path(), "repo");
    let worktree: PathBuf = clean_worktree(repo.as_path(), root.join("wt").as_path(), "topic");
    let stand: Stand = Stand::new(vec![worktree.clone()]);
    let planted: PathBuf = worktree.clone();
    *stand.after_proof.borrow_mut() = Some(Box::new(move || {
        git(
            planted.as_path(),
            &["update-index", "--assume-unchanged", "--", "tracked.txt"],
        );
        std::fs::write(
            planted.join("tracked.txt"),
            b"written while the proof ran\n",
        )
        .expect("an edit to a tracked file");
    }));
    let outcome: RemoveOutcome = run(
        &stand,
        repo.as_path(),
        &plan_named(worktree.as_path(), "../wt"),
    );
    assert!(
        matches!(outcome, RemoveOutcome::Refused(_)),
        "the worktree whose edit no command of Git sees is kept: {outcome:?}"
    );
    assert_eq!(
        std::fs::read(worktree.join("tracked.txt")).expect("the bytes written in the window"),
        b"written while the proof ran\n"
    );
    remove(root.as_path());
}

/// What:
///  A typed unforced `git worktree remove` of a worktree holding Git work is refused,
///  and the words name real Git's own forced command,
///  while the forced removal is Git's as it always was.
/// Why:
///  The two landed routes ask what Git work a destroy would leave named by nothing;
///  the person's own command reached Git with no question at all,
///  so a commit only the worktree's `HEAD` names went with it.
///  The decision says the same rule holds for both
///  (`doc/decision/cli-git-wrapper-owner-answers-2026-11-12.md`,
///  "Same rule for both"),
///  and real Git's `--force` is the instruction that deletes what Git would keep,
///  so nothing here does more than Git does without it.
#[test]
fn a_typed_unforced_removal_of_git_work_is_refused_and_the_forced_one_is_gits() {
    let root: PathBuf = fixture("remove-guard-typed-git-work");
    let repo: PathBuf = repository_with_file(root.as_path(), "repo");
    let worktree: PathBuf = clean_worktree(repo.as_path(), root.join("wt").as_path(), "topic");
    git(worktree.as_path(), &["checkout", "--quiet", "--detach"]);
    std::fs::write(
        worktree.join("tracked.txt"),
        b"a commit of this worktree's own\n",
    )
    .expect("an edit to a tracked file");
    git(
        worktree.as_path(),
        &["commit", "--quiet", "--all", "--message=its own commit"],
    );
    let shown: Vec<u8> = git(worktree.as_path(), &["rev-parse", "HEAD"]).stdout;
    let commit: String = String::from_utf8(shown)
        .expect("a printed object name")
        .trim()
        .to_owned();
    let stand: Stand = Stand::new(Vec::new());
    let outcome: RemoveOutcome = run(
        &stand,
        repo.as_path(),
        &plan_named(worktree.as_path(), "../wt"),
    );
    let RemoveOutcome::Refused(report) = outcome else {
        panic!("an unforced removal of Git work is refused, and this one answered {outcome:?}");
    };
    assert!(
        report.contains(&commit[..12]),
        "the report names the commit: {report}"
    );
    assert!(
        report.contains("--force"),
        "the report names real Git's own forced command: {report}"
    );
    assert!(
        worktree.join("tracked.txt").is_file(),
        "the worktree and its commit are still there"
    );
    // The forced removal is real Git's own instruction, and this program stands down for it.
    assert_eq!(
        run(
            &stand,
            repo.as_path(),
            &forced_plan_named(worktree.as_path(), "../wt")
        ),
        RemoveOutcome::LeftToGit,
        "a forced removal is handed to Git, which deletes what Git would keep"
    );
    remove(root.as_path());
}

/// What:
///  A typed unforced `git worktree remove` of a worktree that holds another worktree this repository registers is
///  refused,
///  the words name the worktree inside,
///  and the bytes of its tracked edit are still there.
/// Why:
///  The destroy takes a nested worktree's checkout and its own Git directory with the outer one,
///  and the record that names that worktree goes too,
///  so `git worktree prune` then takes the rest of it.
///  The edit below carries no mark and is no commit,
///  so the Git-work question this route already asks answers nothing about it,
///  and the person's own unforced removal reached Git with no question at all.
///  The nested worktree stands under an ignored name,
///  which is where this repository's agents add one.
#[test]
fn a_typed_unforced_removal_of_a_nested_worktree_is_refused_and_the_forced_one_is_gits() {
    let root: PathBuf = fixture("remove-guard-a-nested-worktree-inside");
    let repo: PathBuf = repository_with_file(root.as_path(), "repo");
    std::fs::write(repo.join(".gitignore"), b".claude/\n").expect("the ignore rule");
    git(repo.as_path(), &["add", "--", ".gitignore"]);
    git(
        repo.as_path(),
        &["commit", "--quiet", "--message=an ignore rule"],
    );
    let worktree: PathBuf = clean_worktree(repo.as_path(), root.join("wt").as_path(), "topic");
    let inside: PathBuf = worktree.join(".claude/worktrees/nested");
    git(
        worktree.as_path(),
        &[
            "worktree",
            "add",
            "--quiet",
            "--detach",
            inside.to_str().expect("a UTF-8 fixture path"),
        ],
    );
    let nested: PathBuf =
        std::fs::canonicalize(inside.as_path()).expect("the nested worktree's real path");
    std::fs::write(
        nested.join("tracked.txt"),
        b"an edit of the nested worktree\n",
    )
    .expect("an edit to a tracked file");
    let stand: Stand = Stand::new(Vec::new());
    let outcome: RemoveOutcome = run(
        &stand,
        repo.as_path(),
        &plan_named(worktree.as_path(), "../wt"),
    );
    let RemoveOutcome::Refused(report) = outcome else {
        panic!(
            "an unforced removal of a worktree with another one inside it is refused, and this one answered {outcome:?}"
        );
    };
    assert!(
        report.contains(nested.display().to_string().as_str()),
        "the report names the worktree inside: {report}"
    );
    assert!(
        report.contains("--force"),
        "the report names real Git's own forced command: {report}"
    );
    assert_eq!(
        std::fs::read(nested.join("tracked.txt"))
            .expect("the bytes written in the nested worktree"),
        b"an edit of the nested worktree\n",
        "the nested worktree and its edit are still there"
    );
    assert!(
        worktree.join("tracked.txt").is_file(),
        "the outer worktree is still there"
    );
    // The forced removal is real Git's own instruction, and this program stands down for it.
    assert_eq!(
        run(
            &stand,
            repo.as_path(),
            &forced_plan_named(worktree.as_path(), "../wt")
        ),
        RemoveOutcome::LeftToGit,
        "a forced removal is handed to Git, which deletes what Git would keep"
    );
    assert!(
        nested.join("tracked.txt").is_file(),
        "the command this program now hands to Git has still deleted nothing"
    );
    remove(root.as_path());
}

/// What:
///  A typed unforced removal of a worktree nothing is registered inside still removes it.
/// Why:
///  This is every ordinary removal,
///  and an answer that kept them would stop the command this program serves.
///  The worktree is a subvolume to this stand-in,
///  so the destroy is the route a real removal takes on this host,
///  and a green run here is what says the new question lets the ordinary removal through.
#[test]
fn a_typed_unforced_removal_of_a_worktree_nothing_is_registered_inside_still_goes() {
    let root: PathBuf = fixture("remove-guard-nothing-inside");
    let repo: PathBuf = repository_with_file(root.as_path(), "repo");
    let worktree: PathBuf = clean_worktree(repo.as_path(), root.join("wt").as_path(), "topic");
    let stand: Stand = Stand::new(vec![worktree.clone()]);
    let outcome: RemoveOutcome = run(
        &stand,
        repo.as_path(),
        &plan_named(worktree.as_path(), "../wt"),
    );
    assert!(
        removed_here(&outcome),
        "a worktree nothing is registered inside is removed as before: {outcome:?}"
    );
    assert!(
        !worktree.exists(),
        "the worktree this command removed is gone: {outcome:?}"
    );
    remove(root.as_path());
}

/// What:
///  A worktree a command registers inside this one while the removal proves it clean keeps it.
/// Why:
///  The registrations were read before the proof started Git and walked every tracked file,
///  and a worktree a command adds in that window goes with the destroy exactly as one that stood there when the
///  person's command began.
///  The sweep asks its own last look again for that reason,
///  and this control plants the nested worktree exactly where that window opens.
#[test]
fn a_worktree_added_inside_while_the_proof_runs_keeps_the_outer_one() {
    let root: PathBuf = fixture("remove-guard-worktree-inside-while-proving");
    let repo: PathBuf = repository_with_file(root.as_path(), "repo");
    let worktree: PathBuf = clean_worktree(repo.as_path(), root.join("wt").as_path(), "topic");
    let stand: Stand = Stand::new(vec![worktree.clone()]);
    let planted: PathBuf = worktree.clone();
    let inside: PathBuf = worktree.join(".claude/worktrees/nested");
    *stand.after_proof.borrow_mut() = Some(Box::new(move || {
        git(
            planted.as_path(),
            &[
                "worktree",
                "add",
                "--quiet",
                "--detach",
                inside.to_str().expect("a UTF-8 fixture path"),
            ],
        );
    }));
    let outcome: RemoveOutcome = run(
        &stand,
        repo.as_path(),
        &plan_named(worktree.as_path(), "../wt"),
    );
    assert!(
        matches!(outcome, RemoveOutcome::Refused(_)),
        "the worktree a command added one inside while the proof ran is kept: {outcome:?}"
    );
    assert!(
        worktree
            .join(".claude/worktrees/nested/tracked.txt")
            .is_file(),
        "the worktree added in the window is still there"
    );
    remove(root.as_path());
}

/// What:
///  A worktree a process is working in is refused by the removal a person typed,
///  and the words name that process.
/// Why:
///  A program that stood in the worktree keeps running with a folder that is gone,
/// and the program fails the moment it opens a file,
/// so the removal asks the table before it deletes anything
///  (`worktree_process_inside.rs`).
///  The helper is a `sleep` the control owns and ends,
///  so the answer is one process of this control's own and no program of this machine's.
///  Its end is waited for under `WAIT_FOR_A_HELPER_TO_END`,
///  far beyond the moment a killed `sleep` takes.
/// The longest this file waits for a helper it has killed to end,
/// far beyond the moment a `SIGKILL`ed `sleep` takes,
/// and short enough that a helper the kernel holds is a failure rather than a hang.
const WAIT_FOR_A_HELPER_TO_END: std::time::Duration = std::time::Duration::from_secs(30);

#[test]
fn a_process_working_in_the_worktree_is_refused_by_its_number() {
    let root: PathBuf = fixture("remove-guard-a-process-is-working-in-it");
    let repo: PathBuf = repository_with_file(root.as_path(), "repo");
    let worktree: PathBuf = clean_worktree(repo.as_path(), root.join("wt").as_path(), "topic");
    let stand: Stand = Stand::new(vec![worktree.clone()]);
    let mut helper: std::process::Command = std::process::Command::new("sleep");
    helper.arg("60").current_dir(worktree.as_path());
    let mut child: std::process::Child =
        spawn_owned_quiet(&mut helper).expect("a helper standing in the worktree");
    let outcome: RemoveOutcome = run(
        &stand,
        repo.as_path(),
        &plan_named(worktree.as_path(), "../wt"),
    );
    let RemoveOutcome::Refused(said) = outcome else {
        panic!("a removal a process is working in is refused, and this one answered {outcome:?}");
    };
    assert!(
        said.contains(format!("process {} is working in it", child.id()).as_str()),
        "the refusal names the process working in the worktree: {said}"
    );
    assert!(
        said.contains("Nothing was removed"),
        "the refusal says nothing was removed: {said}"
    );
    assert!(
        worktree.join("tracked.txt").is_file(),
        "the worktree stands with its files: {said}"
    );
    // The helper stood in the worktree for as long as the removal looked, and it ends here: a child this control started is
    //  reaped by the control and by nothing else, under a ceiling of its own.
    let _ended = child.kill();
    let _reaped = monochromatic_starting_and_watching_programs::holding_a_child_waiting_for_it_and_reading_an_open_file_through_it::child_waited_for_within_a_ceiling::wait_within(
        child,
        WAIT_FOR_A_HELPER_TO_END,
    );
    remove(root.as_path());
}

/// What:
///  A removal names each ignored entry it is about to take,
///  and a whole ignored directory is one entry and not one line per file.
/// Why:
///  The owner's answer of 2026-11-12T13:04:14 is that everything a person put into the worktree
///  goes with it "and is logged",
///  ignored files and whole ignored directories among them,
///  and afterwards nothing else names them:
///  the files are gone and no command can say what stood there.
///  One entry per line is what makes the record readable,
///  and one name for a whole directory is what keeps a `node_modules` from burying the one file a
///  person wrote beside it.
#[test]
fn a_removal_names_each_ignored_entry_it_takes() {
    let root: PathBuf = fixture("remove-guard-ignored-entries-named");
    let (repo, worktree, common_dir): (PathBuf, PathBuf, PathBuf) =
        worktree_ignoring_a_folder(root.as_path(), "build/\n");
    std::fs::create_dir(worktree.join("build").as_path()).expect("the ignored directory");
    std::fs::write(
        worktree.join("build/output.bin"),
        b"a file of the person's\n",
    )
    .expect("the file inside it");
    // The fixture is what a merge's sweep meets: a worktree whose proof of cleanliness holds, so the removal is served and
    //  not handed to Git. The refusal's own words say which state the fixture is in when it does not.
    let proof: Result<(), crate::running_the_real_git_program::deciding_whether_one_worktree_is_clean_enough_to_copy_from::worktree_clean_stat_verdicts::CleanRefusal> =
        check_clean_for_a_removal(
            &git_context(),
            &TheWorktreeToProve {
                root: worktree.as_path(),
                git_dir: admin_of(repo.as_path(), "wt").as_path(),
                common_dir: common_dir.as_path(),
            },
        );
    assert!(proof.is_ok(), "the fixture's worktree is clean: {proof:?}");
    let stand: Stand = Stand::new(vec![worktree.clone()]);
    let outcome: RemoveOutcome = run(
        &stand,
        repo.as_path(),
        &plan_named(worktree.as_path(), "../wt"),
    );
    assert!(removed_here(&outcome), "the worktree went: {outcome:?}");
    let log: PathBuf = common_dir.join("monochromatic-git-policy-cli-worktree-deletions.jsonl");
    let written: String =
        std::fs::read_to_string(log.as_path()).expect("the record names what the removal took");
    assert!(
        written.contains("\"takes\":\"build/\""),
        "the record names the ignored directory it took: {written}"
    );
    assert!(
        !written.contains("output.bin"),
        "a whole ignored directory is one entry: {written}"
    );
    for line in written.lines() {
        let entry: serde_json::Value = serde_json::from_str(line).expect("one JSON value per line");
        assert!(
            entry["at"]
                .as_str()
                .is_some_and(|at| return at.ends_with('Z'))
        );
        assert_eq!(entry["worktree"].as_str(), worktree.to_str());
    }
    remove(root.as_path());
}

/// What:
///  A removal that takes a nested repository names the tips of its branches,
///  with the object each one names,
///  before anything is deleted.
/// Why:
///  The owner's answer of 2026-11-12 is that a nested repository goes with the worktree and is logged with its path
///  and the tips of its branches (`doc/decision/cli-git-wrapper-owner-answers-2026-11-12.md`),
///  and the tips are the one part of such a repository no later command can find again.
///  The commit here is on a branch of the nested repository alone,
///  and no other repository holds its object,
///  which the control proves before the removal runs.
#[test]
fn a_removal_names_the_tips_of_a_nested_repository_it_takes() {
    let root: PathBuf = fixture("remove-guard-nested-repository-tips");
    let (repo, worktree, common_dir): (PathBuf, PathBuf, PathBuf) =
        worktree_ignoring_a_folder(root.as_path(), "nested/\n");
    let nested: PathBuf = worktree.join("nested");
    std::fs::create_dir(nested.as_path()).expect("the nested repository's directory");
    git(
        nested.as_path(),
        &["init", "--quiet", "--initial-branch=nested-only"],
    );
    std::fs::write(
        nested.join("only-here.txt"),
        b"a commit no other repository holds\n",
    )
    .expect("the file of the nested repository");
    git(nested.as_path(), &["add", "only-here.txt"]);
    git(
        nested.as_path(),
        &[
            "commit",
            "--quiet",
            "--message=a commit only this repository holds",
        ],
    );
    let tip: String =
        String::from_utf8(git_output(nested.as_path(), &["rev-parse", "HEAD"]).stdout)
            .expect("the object the nested branch names")
            .trim()
            .to_string();
    assert!(
        !git_output(repo.as_path(), &["cat-file", "-e", tip.as_str()])
            .status
            .success(),
        "the commit of the nested repository exists in no other repository, so nothing but the record names it after the removal"
    );
    let stand: Stand = Stand::new(vec![worktree.clone()]);
    let outcome: RemoveOutcome = run(
        &stand,
        repo.as_path(),
        &plan_named(worktree.as_path(), "../wt"),
    );
    assert!(removed_here(&outcome), "the worktree went: {outcome:?}");
    assert!(
        !nested.exists(),
        "the nested repository went with the worktree"
    );
    let written: String = the_record_of_what_a_removal_took(common_dir.as_path());
    let lines: Vec<&str> = written.lines().collect();
    let entry_at: usize = lines
        .iter()
        .position(|line: &&str| return line.ends_with(",\"takes\":\"nested/\"}"))
        .expect("the record names the directory entry it took");
    let tip_line: String =
        format!("\"takes\":\"nested/\",\"ref\":\"refs/heads/nested-only\",\"object\":\"{tip}\"");
    let tip_at: usize = lines
        .iter()
        .position(|line: &&str| return line.contains(tip_line.as_str()))
        .unwrap_or_else(|| {
            panic!("the record names the branch tip and the object it names: {written}")
        });
    assert!(
        entry_at < tip_at,
        "the entry is named before the tips of its branches, so a kill between them still names the directory: {written}"
    );
    for line in lines {
        let entry: serde_json::Value = serde_json::from_str(line).expect("JSON with nested refs");
        assert!(entry["at"].is_string());
    }
    remove(root.as_path());
}

/// What:
///  A nested repository whose refs cannot be read is named with that fact,
///  and the removal goes on.
/// Why:
///  A record that stops a removal would be worse than the silence it ends,
///  so a nested repository Git will not answer
///  for is named rather than passed over (`worktree_removal_deletions.rs`).
///  The fixture's nested repository points at a Git directory that has gone,
///  which is the state a working copy is left in by deleting the repository it was made from.
#[test]
fn a_removal_says_the_refs_of_a_nested_repository_cannot_be_read_and_goes_on() {
    let root: PathBuf = fixture("remove-guard-nested-repository-refs-unreadable");
    let (repo, worktree, common_dir): (PathBuf, PathBuf, PathBuf) =
        worktree_ignoring_a_folder(root.as_path(), "nested/\n");
    let nested: PathBuf = worktree.join("nested");
    std::fs::create_dir(nested.as_path()).expect("the nested repository's directory");
    std::fs::write(nested.join(".git"), b"gitdir: ../gone/.git\n")
        .expect("the pointer of a nested working copy whose Git directory has gone");
    // A working copy holds files beside its pointer, and it has to: the listing this record is made from leaves out a
    //  directory that holds nothing but a `.git` (`--no-empty-directory`, measured on 2026-12-04 with Git 2.56.1).
    std::fs::write(
        nested.join("tracked.txt"),
        b"a file of the nested working copy\n",
    )
    .expect("a file beside the pointer");
    let stand: Stand = Stand::new(vec![worktree.clone()]);
    let outcome: RemoveOutcome = run(
        &stand,
        repo.as_path(),
        &plan_named(worktree.as_path(), "../wt"),
    );
    assert!(
        removed_here(&outcome),
        "the removal went on and took the worktree: {outcome:?}"
    );
    assert!(
        !worktree.exists(),
        "the worktree and the nested repository with it went"
    );
    let written: String = the_record_of_what_a_removal_took(common_dir.as_path());
    let Some(stated): Option<&str> = written
        .lines()
        .find(|line: &&str| return line.contains("\"refs\":\"cannot be read\""))
    else {
        panic!("the record says the refs of the nested repository could not be read: {written}");
    };
    assert!(
        stated.contains("\"takes\":\"nested/\""),
        "the line names the entry it is about: {stated}"
    );
    assert!(
        stated.contains("\"why\":\""),
        "the line carries Git's own reason: {stated}"
    );
    remove(root.as_path());
}

/// What:
///  A worktree that holds no nested repository writes the one line this record wrote before a removal read any refs:
///  the time,
///  the worktree and the entry,
///  and nothing else.
/// Why:
///  Every line of this record is read by a person and by later commands,
///  and a removal of an ordinary worktree must keep writing exactly what it wrote,
///  so that the record of one removal can be compared with the record of another.
#[test]
fn a_removal_of_a_worktree_with_no_nested_repository_writes_the_one_line_it_writes_today() {
    let root: PathBuf = fixture("remove-guard-deletion-line-today");
    let (repo, worktree, common_dir): (PathBuf, PathBuf, PathBuf) =
        worktree_ignoring_a_folder(root.as_path(), "build/\n");
    std::fs::create_dir(worktree.join("build").as_path()).expect("the ignored directory");
    std::fs::write(
        worktree.join("build/output.bin"),
        b"a file of the person's\n",
    )
    .expect("the file inside it");
    let stand: Stand = Stand::new(vec![worktree.clone()]);
    let outcome: RemoveOutcome = run(
        &stand,
        repo.as_path(),
        &plan_named(worktree.as_path(), "../wt"),
    );
    assert!(removed_here(&outcome), "the worktree went: {outcome:?}");
    let written: String = the_record_of_what_a_removal_took(common_dir.as_path());
    let lines: Vec<&str> = written.lines().collect();
    assert_eq!(
        lines.len(),
        1,
        "an ordinary removal writes one line and no more: {written}"
    );
    let line: &str = lines[0];
    // The time is written without quotes today, and this control holds that shape: the lines this record already writes
    //  for other entries are not this round's to change.
    let opening: &str = "{\"at\":";
    assert!(
        line.starts_with(opening),
        "the line begins with the time the removal ran: {line}"
    );
    let Some((at, rest)): Option<(&str, &str)> = line[opening.len()..].split_once(",\"worktree\":")
    else {
        panic!("the line names the worktree after the time: {line}");
    };
    assert!(!at.is_empty(), "the line carries a time: {line}");
    let expected: String = format!(
        "{},\"takes\":\"build/\"}}",
        crate::waits_logs_names_and_checksums_used_everywhere::text_time_and_records_written_like_javascript::compact_json_records::quote(worktree.to_string_lossy().as_ref())
    );
    assert_eq!(
        rest, expected,
        "the line holds the three fields this record wrote before any ref was read: {line}"
    );
    remove(root.as_path());
}

/// What:
///  An unforced removal whose process table cannot be read refuses,
///  and says that `--force` takes the folder anyway.
/// Why:
///  Where no process table is mounted,
///  running the command again never succeeds.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// expect(noProcessWorks(request, worktree, registration, notATable).report).toContain('--force');
/// ```
#[test]
fn an_unreadable_process_table_refuses_and_names_the_force() {
    let root: PathBuf = fixture("remove-unreadable-process-table");
    let repo: PathBuf = repository_with_file(root.as_path(), "repo");
    let worktree: PathBuf = clean_worktree(repo.as_path(), root.join("linked").as_path(), "topic");
    let common_dir: PathBuf = std::fs::canonicalize(repo.join(".git")).expect("common directory");
    let registration = crate::extra_working_folders_for_one_project::removing_a_linked_worktree::worktree_remove_registry::registered_worktree(
        common_dir.as_path(),
        worktree.as_path(),
    )
    .expect("the registration");
    let not_a_table: PathBuf = root.join("not-a-process-table");
    std::fs::write(not_a_table.as_path(), b"not a directory")
        .expect("a file where the table belongs");
    let plan: RemovePlan = plan_named(worktree.as_path(), "linked");
    let context = git_context();
    let outcome = crate::extra_working_folders_for_one_project::removing_a_linked_worktree::worktree_remove_the_conditions_before_the_destroy::no_process_of_the_table_works_in_the_worktree(
        &RemoveRequest {
            context: &context,
            plan: &plan,
            common_dir: common_dir.as_path(),
            last_look: None,
            remote_fetch_is_no_reason: false,
        },
        worktree.as_path(),
        &registration,
        not_a_table.as_path(),
    );
    let Some(RemoveOutcome::Refused(report)) = outcome else {
        panic!("an unreadable table refuses: {outcome:?}");
    };
    assert!(
        report.contains("Nothing was removed") && report.contains("`--force`"),
        "the refusal says what takes the folder anyway: {report}"
    );
    remove(root.as_path());
}

/// Give `path` a modification time two minutes ahead,
/// so it shares no second with the index and the content proof must read it.
/// Why:
///  A file and index in one second can have exact nanosecond fields that skip the content read;
///  a second ahead keeps the entry racy without the exact-field shortcut.
fn set_ahead_of_the_index(path: &Path) {
    let ahead: std::time::SystemTime =
        std::time::SystemTime::now() + std::time::Duration::from_secs(120);
    std::fs::OpenOptions::new()
        .write(true)
        .open(path)
        .expect("the tracked file opens")
        .set_times(
            std::fs::FileTimes::new()
                .set_modified(ahead)
                .set_accessed(ahead),
        )
        .expect("the file's time is set ahead");
}

/// A plain linked worktree `wt` of a fresh repository with one tracked file,
/// whose entry is as new as the index.
/// Why:
///  A worktree added inside one second has every file as new as its index;
/// the older index time and the file's time ahead write that racy state without the control racing the clock.
fn racy_plain_worktree(name: &str) -> (PathBuf, PathBuf, PathBuf) {
    let root: PathBuf = fixture(name);
    let repo: PathBuf = repository_with_file(root.as_path(), "repo");
    let worktree: PathBuf = root.join("wt");
    git(
        repo.as_path(),
        &[
            "worktree",
            "add",
            "--quiet",
            "-b",
            "topic",
            worktree.to_str().expect("a UTF-8 fixture path"),
        ],
    );
    let canonical: PathBuf = std::fs::canonicalize(worktree.as_path()).expect("canonical");
    age(repo.join(".git/worktrees/wt/index").as_path());
    set_ahead_of_the_index(canonical.join("tracked.txt").as_path());
    return (root, repo, canonical);
}

/// What:
///  The real content proof of a removal whose plain hand-over is recorded instead of woken.
/// Why:
///  The quick route is the hand-over after the content proof,
///  and a control records that the removal reached it without starting a commit service.
struct ProvingAndHanding {
    /// Whether the quick hand-over was asked for.
    handed_aside: RefCell<bool>,
}

impl RemoveOperations for ProvingAndHanding {
    fn is_subvolume_root(
        &self,
        _path: &Path,
    ) -> bool {
        return false;
    }

    fn removal_allowed(
        &self,
        _path: &Path,
    ) -> bool {
        return false;
    }

    fn check_clean(
        &self,
        request: &RemoveRequest<'_>,
        admin: &Path,
        common_dir: &Path,
    ) -> Result<(), String> {
        return check_clean_for_a_removal(
            request.context,
            &TheWorktreeToProve {
                root: request.plan.target.as_path(),
                git_dir: admin,
                common_dir,
            },
        )
        .map_err(|refusal| return refusal.reason);
    }

    fn check_clean_by_content(
        &self,
        request: &RemoveRequest<'_>,
        admin: &Path,
        common_dir: &Path,
        read_limit: Option<u64>,
    ) -> Result<u64, String> {
        return check_clean_for_a_removal_by_content_counting(
            request.context,
            &TheWorktreeToProve {
                root: request.plan.target.as_path(),
                git_dir: admin,
                common_dir,
            },
            read_limit,
        )
        .map_err(|refusal| return refusal.reason);
    }

    fn plain_removal_allowed(
        &self,
        _path: &Path,
    ) -> bool {
        return true;
    }

    fn hand_over_plain(
        &self,
        _context: &crate::waits_logs_names_and_checksums_used_everywhere::the_hooks_off_arguments_and_the_request_and_reply_of_one_git_run::transaction_git_request_and_reply_types::GitContext,
        _common_dir: &Path,
        _held: &Held,
        target: &Path,
        _registration: &OsStr,
    ) -> Result<(), String> {
        self.handed_aside.replace(true);
        return std::fs::rename(target, target.with_file_name("handed-aside"))
            .map_err(|error| return error.to_string());
    }

    fn destroy(
        &self,
        _held: &Held,
    ) -> Result<(), String> {
        return Err(String::from("this stand-in destroys nothing"));
    }
}

/// What:
///  A clean worktree whose files are as new as its index is proven by content,
///  and the removal takes the quick hand-over.
/// Why:
///  Before this the stat proof's racy refusal sent every fresh worktree to Git,
///  which deletes every file inside the command instead of letting the service delete the renamed folder.
#[test]
fn a_clean_worktree_as_new_as_its_index_is_proven_by_content_and_handed_aside() {
    run_the_body_with_an_environment_of_its_own(
        module_path!(),
        "a_clean_worktree_as_new_as_its_index_is_proven_by_content_and_handed_aside",
        &[("MONOCHROMATIC_VERBOSE", OsStr::new("true"))],
        &[],
        || {
            let (root, repo, worktree) = racy_plain_worktree("remove-content-quick-way");
            let common: PathBuf =
                std::fs::canonicalize(repo.join(".git")).expect("common directory");
            let plan: RemovePlan = plan_named(worktree.as_path(), "../wt");
            let stand: ProvingAndHanding = ProvingAndHanding {
                handed_aside: RefCell::new(false),
            };
            let _ = crate::waits_logs_names_and_checksums_used_everywhere::lines_printed_for_the_person::the_words_of_a_diagnostic_line_and_the_lines_this_thread_wrote::take_lines_written();
            let outcome: RemoveOutcome = remove_with(
                &stand,
                &RemoveRequest {
                    context: &git_context(),
                    plan: &plan,
                    common_dir: common.as_path(),
                    last_look: None,
                    remote_fetch_is_no_reason: false,
                },
            );
            let written: String = crate::waits_logs_names_and_checksums_used_everywhere::lines_printed_for_the_person::the_words_of_a_diagnostic_line_and_the_lines_this_thread_wrote::take_lines_written().join("\n");
            assert!(
                !matches!(
                    outcome,
                    RemoveOutcome::LeftToGit
                        | RemoveOutcome::Refused(_)
                        | RemoveOutcome::Incomplete(_)
                ),
                "the removal was proven clean and handed over: {outcome:?}: {written}"
            );
            assert!(
                *stand.handed_aside.borrow(),
                "the quick hand-over was taken: {written}"
            );
            assert!(
                !worktree.exists(),
                "the person's path is gone after the rename aside"
            );
            assert!(
                root.join("handed-aside").is_dir(),
                "the folder stands under the hand-over's name"
            );
            assert!(
                written.contains("the content of 1 file was read"),
                "the verbose line says content was read and of how many files: {written}"
            );
            assert!(
                written.contains("proof holds by content"),
                "the verbose line says the proof holds by content: {written}"
            );
            remove(root.as_path());
        },
    );
}

/// What:
///  A same-size edit written in the index's second is compared by content,
///  kept,
///  and Git refuses the removal as today.
/// Why:
///  The stat fields of a racy entry match the edit,
///  so only reading the bytes finds it;
///  a proof that trusted the fields or the write's size would delete the edit.
#[test]
fn a_same_size_edit_in_the_indexes_second_is_kept_and_git_refuses_as_today() {
    run_the_body_with_an_environment_of_its_own(
        module_path!(),
        "a_same_size_edit_in_the_indexes_second_is_kept_and_git_refuses_as_today",
        &[("MONOCHROMATIC_VERBOSE", OsStr::new("true"))],
        &[],
        || {
            let (root, repo, worktree) = racy_plain_worktree("remove-content-same-size-edit");
            let file: PathBuf = worktree.join("tracked.txt");
            let before: std::fs::Metadata =
                std::fs::metadata(file.as_path()).expect("the tracked file");
            let mtime: std::time::SystemTime = before.modified().expect("its mtime");
            let atime: std::time::SystemTime = before.accessed().expect("its atime");
            std::fs::write(file.as_path(), b"changed\n").expect("a same-size edit");
            std::fs::OpenOptions::new()
                .write(true)
                .open(file.as_path())
                .expect("the edited file opens")
                .set_times(
                    std::fs::FileTimes::new()
                        .set_modified(mtime)
                        .set_accessed(atime),
                )
                .expect("the edit keeps the recorded modification time");
            let common: PathBuf =
                std::fs::canonicalize(repo.join(".git")).expect("common directory");
            let plan: RemovePlan = plan_named(worktree.as_path(), "../wt");
            let _ = crate::waits_logs_names_and_checksums_used_everywhere::lines_printed_for_the_person::the_words_of_a_diagnostic_line_and_the_lines_this_thread_wrote::take_lines_written();
            let outcome: RemoveOutcome = remove_with(
                &LinuxOperations,
                &RemoveRequest {
                    context: &git_context(),
                    plan: &plan,
                    common_dir: common.as_path(),
                    last_look: None,
                    remote_fetch_is_no_reason: false,
                },
            );
            let written: String = crate::waits_logs_names_and_checksums_used_everywhere::lines_printed_for_the_person::the_words_of_a_diagnostic_line_and_the_lines_this_thread_wrote::take_lines_written().join("\n");
            assert_eq!(
                outcome,
                RemoveOutcome::LeftToGit,
                "the changed file leaves the removal to Git: {written}"
            );
            assert!(
                written.contains("differs from the committed content"),
                "the content comparison found the edit: {written}"
            );
            assert_eq!(
                std::fs::read(file.as_path()).expect("the edit is still there"),
                b"changed\n",
                "the edit was never deleted"
            );
            let refused: std::process::Output = git_output(
                repo.as_path(),
                &[
                    "worktree",
                    "remove",
                    worktree.to_str().expect("a UTF-8 path"),
                ],
            );
            assert_eq!(
                refused.status.code(),
                Some(128),
                "Git's own removal refuses the changed worktree: {}",
                String::from_utf8_lossy(refused.stderr.as_slice())
            );
            assert_eq!(
                std::fs::read(file.as_path()).expect("the edit is still there"),
                b"changed\n",
                "Git's refusal keeps the edit"
            );
            remove(root.as_path());
        },
    );
}

/// What:
///  Files as new as the index that together pass the bound of an ordinary removal's reading
///  are still read and proven where a worktree stands in a slot of its own.
/// Why:
///  An ordinary removal past the bound goes to Git,
///  which reads the files itself;
///  the removal of a slot answers before Git runs,
///  so a bound there would refuse a clean worktree with nobody left to prove it.
#[test]
fn a_slots_proof_reads_past_the_bound_of_an_ordinary_removal() {
    let root: PathBuf = fixture("remove-content-slot-past-the-bound");
    let repo: PathBuf = repository(root.as_path(), "repo");
    let names: [&str; 2] = ["one.bin", "two.bin"];
    for name in names {
        std::fs::File::create(repo.join(name))
            .expect("a file")
            .set_len(CONTENT_LIMIT / 2 + 1)
            .expect("more than half of the bound");
        git(repo.as_path(), &["add", "--", name]);
    }
    git(
        repo.as_path(),
        &["commit", "--quiet", "--message=two files"],
    );
    let worktree: PathBuf = root.join("wt");
    git(
        repo.as_path(),
        &[
            "worktree",
            "add",
            "--quiet",
            "-b",
            "topic",
            worktree.to_str().expect("a UTF-8 fixture path"),
        ],
    );
    let slot: PathBuf = std::fs::canonicalize(worktree.as_path()).expect("canonical");
    let registration: PathBuf = repo.join(".git/worktrees/wt");
    age(registration.join("index").as_path());
    for name in names {
        set_ahead_of_the_index(slot.join(name).as_path());
    }
    let common_dir: PathBuf = repo.join(".git");
    let proved: Result<(), CleanRefusal> = TheLiveCleanliness {
        context: &git_context(),
    }
    .the_slot_is_clean(&TheSlotToCheck {
        slot: slot.as_path(),
        registration: registration.as_path(),
        common_dir: common_dir.as_path(),
    });
    assert!(
        proved.is_ok(),
        "the clean slot is proven: {}",
        proved.map_or_else(|refusal| return refusal.reason, |()| return String::new())
    );
    remove(root.as_path());
}

/// What:
///  A tracked file larger than a removal's content proof reads is left to Git;
///  nothing of the worktree is removed here.
/// Why:
///  The content proof is bounded in the bytes it reads,
///  and a set past that bound is Git's own removal's work.
#[test]
fn a_file_past_the_content_proofs_bound_leaves_the_removal_to_git() {
    run_the_body_with_an_environment_of_its_own(
        module_path!(),
        "a_file_past_the_content_proofs_bound_leaves_the_removal_to_git",
        &[("MONOCHROMATIC_VERBOSE", OsStr::new("true"))],
        &[],
        || {
            let root: PathBuf = fixture("remove-content-bound");
            let repo: PathBuf = repository(root.as_path(), "repo");
            let large: PathBuf = repo.join("large.bin");
            let file: std::fs::File =
                std::fs::File::create(large.as_path()).expect("the large file");
            file.set_len(CONTENT_LIMIT + 1)
                .expect("a file past the bound");
            drop(file);
            git(repo.as_path(), &["add", "--", "large.bin"]);
            git(repo.as_path(), &["commit", "--quiet", "--message=large"]);
            let worktree: PathBuf = root.join("wt");
            git(
                repo.as_path(),
                &[
                    "worktree",
                    "add",
                    "--quiet",
                    "-b",
                    "topic",
                    worktree.to_str().expect("a UTF-8 fixture path"),
                ],
            );
            let canonical: PathBuf = std::fs::canonicalize(worktree.as_path()).expect("canonical");
            age(repo.join(".git/worktrees/wt/index").as_path());
            set_ahead_of_the_index(canonical.join("large.bin").as_path());
            let common: PathBuf =
                std::fs::canonicalize(repo.join(".git")).expect("common directory");
            let plan: RemovePlan = plan_named(canonical.as_path(), "../wt");
            let _ = crate::waits_logs_names_and_checksums_used_everywhere::lines_printed_for_the_person::the_words_of_a_diagnostic_line_and_the_lines_this_thread_wrote::take_lines_written();
            let outcome: RemoveOutcome = remove_with(
                &LinuxOperations,
                &RemoveRequest {
                    context: &git_context(),
                    plan: &plan,
                    common_dir: common.as_path(),
                    last_look: None,
                    remote_fetch_is_no_reason: false,
                },
            );
            let written: String = crate::waits_logs_names_and_checksums_used_everywhere::lines_printed_for_the_person::the_words_of_a_diagnostic_line_and_the_lines_this_thread_wrote::take_lines_written().join("\n");
            assert_eq!(
                outcome,
                RemoveOutcome::LeftToGit,
                "a file past the bound leaves the removal to Git: {written}"
            );
            assert!(
                written.contains("limit of a removal's content proof"),
                "the verbose line names the bound the proof stopped at: {written}"
            );
            assert!(
                written.contains("Git decides"),
                "the verbose line leaves the removal to Git: {written}"
            );
            assert!(
                canonical.join("large.bin").is_file(),
                "nothing in the worktree was removed"
            );
            remove(root.as_path());
        },
    );
}

/// What:
///  A `filter=lfs` file whose stale stat data hides content its pointer names is proven by content,
///  and the ordinary removal takes the quick hand-over.
/// Why:
///  The stat proof leaves the file open,
///  and only the pointer's size and digest settle it.
#[test]
fn a_filtered_large_file_named_by_its_pointer_is_proven_and_handed_aside() {
    run_the_body_with_an_environment_of_its_own(
        module_path!(),
        "a_filtered_large_file_named_by_its_pointer_is_proven_and_handed_aside",
        &[("MONOCHROMATIC_VERBOSE", OsStr::new("true"))],
        &[],
        || {
            let root: PathBuf = fixture("remove-content-lfs-pointer");
            let repo: PathBuf = repository(root.as_path(), "repo");
            let content: &[u8] = b"the image bytes\n";
            let pointer: String = format!(
                "version https://git-lfs.github.com/spec/v1\noid sha256:{}\nsize {}\n",
                hexadecimal_of_bytes(sha256(content).as_slice()),
                content.len()
            );
            std::fs::write(
                repo.join(".gitattributes"),
                "*.png filter=lfs diff=lfs merge=lfs -text\n",
            )
            .expect("attributes");
            std::fs::write(repo.join("picture.png"), pointer.as_bytes()).expect("the pointer blob");
            git(repo.as_path(), &["add", ".gitattributes", "picture.png"]);
            git(repo.as_path(), &["commit", "--quiet", "--message=pointer"]);
            let worktree: PathBuf = root.join("wt");
            git(
                repo.as_path(),
                &[
                    "worktree",
                    "add",
                    "--quiet",
                    "-b",
                    "topic",
                    worktree.to_str().expect("a UTF-8 fixture path"),
                ],
            );
            let canonical: PathBuf = std::fs::canonicalize(worktree.as_path()).expect("canonical");
            std::fs::write(canonical.join("picture.png"), content)
                .expect("the downloaded content writes");
            set_ahead_of_the_index(canonical.join("picture.png").as_path());
            let common: PathBuf =
                std::fs::canonicalize(repo.join(".git")).expect("common directory");
            let plan: RemovePlan = plan_named(canonical.as_path(), "../wt");
            let stand: ProvingAndHanding = ProvingAndHanding {
                handed_aside: RefCell::new(false),
            };
            let _ = crate::waits_logs_names_and_checksums_used_everywhere::lines_printed_for_the_person::the_words_of_a_diagnostic_line_and_the_lines_this_thread_wrote::take_lines_written();
            let outcome: RemoveOutcome = remove_with(
                &stand,
                &RemoveRequest {
                    context: &git_context(),
                    plan: &plan,
                    common_dir: common.as_path(),
                    last_look: None,
                    remote_fetch_is_no_reason: false,
                },
            );
            let written: String = crate::waits_logs_names_and_checksums_used_everywhere::lines_printed_for_the_person::the_words_of_a_diagnostic_line_and_the_lines_this_thread_wrote::take_lines_written().join("\n");
            assert!(
                !matches!(
                    outcome,
                    RemoveOutcome::LeftToGit
                        | RemoveOutcome::Refused(_)
                        | RemoveOutcome::Incomplete(_)
                ),
                "the removal was proven clean and handed over: {outcome:?}: {written}"
            );
            assert!(
                *stand.handed_aside.borrow(),
                "the quick hand-over was taken: {written}"
            );
            assert!(
                !canonical.exists(),
                "the person's path is gone after the rename aside"
            );
            assert!(
                root.join("handed-aside").is_dir(),
                "the folder stands under the hand-over's name"
            );
            assert!(
                written.contains("the content of 1 file was read"),
                "the verbose line says content was read and of how many files: {written}"
            );
            remove(root.as_path());
        },
    );
}
