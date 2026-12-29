//! What:
//!  What a typed `git worktree remove` this copy run hands to real Git does when a worktree this
//!  repository registers stands inside the one it names:
//!  the unforced spelling refuses in the words the planned route prints,
//!  the refusal is made without starting Git,
//!  and both the spelling with a force and the ordinary spelling do what they did before.
//! Why:
//!  The seam is the fallback for a typed unforced removal whose facts carry no plan,
//!  and it must refuse a worktree registered inside the one named before any Git runs,
//!  so a spelling the planner does not read cannot reach real Git,
//!  whose own removal takes the nested worktree's tracked edit and its own record with the outer one
//!  (`doc/decision/cli-git-wrapper-owner-answers-2026-11-12.md`,
//!  "How far the protection of a worktree being removed reaches",
//!  and the owner's amendment of 2026-12-07).
//!  `--no-force` itself is planned as the plain spelling is now,
//!  so it reaches the planned route and not this seam.
//!  Every arm reads the disk after the run,
//!  so a removal that happened fails here.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! const finished = runServed({ args: ['worktree', 'remove', '--no-force', outer], facts });
//! expect(finished).toEqual({ kind: 'failed', code: REFUSED_EXIT_CODE });
//! expect(exists(`${nested}/tracked.txt`)).toBe(true);
//! ```

use super::{
    a_typed_removal_of_git_work_refused,
    a_typed_removal_of_git_work_refused_with_mounts,
};
use crate::running_the_real_git_program::what_a_finished_command_hands_back_and_what_a_forward_carries::a_finished_command::ForwardedRun;
use crate::the_real_git_and_the_stand_ins_a_control_starts::git_fixtures_shared_by_the_controls::fixture;
use monochromatic_disposable_test_folders::folders_child_processes_and_sinks_a_test_throws_away::disposable_test_folders::{
    remove,
};
use crate::the_real_git_and_the_stand_ins_a_control_starts::fixture_environment_naming_a_cache_place::isolated_overlay;
use crate::the_real_git_and_the_stand_ins_a_control_starts::git_fixtures_shared_by_the_controls::REAL_GIT;
use crate::the_real_git_and_the_stand_ins_a_control_starts::git_fixtures_shared_by_the_controls::fixture_git_commands::with_no_account_setting::{
    git,
    git_output,
};
use crate::the_real_git_and_the_stand_ins_a_control_starts::git_fixtures_shared_by_the_controls::fixture_repository_makers::repository;
use crate::running_the_real_git_program::the_repository_locations_and_worktree_command_plans_of_one_command::worktree_command_facts::{
    CopyFacts,
    RemovePlan,
};
use crate::running_the_real_git_program::the_repository_locations_and_worktree_command_plans_of_one_command::worktree_identity::WorktreeIdentity;
use crate::the_background_commit_helper::ending_the_service_of_a_worktree_a_removal_took_away::worktree_removal_stops_units::WorktreeAboutToGo;
use crate::what_happens_when_you_type_a_command::reading_a_typed_command_and_deciding_what_runs::worktree_copy_forward::{
    TheRunsOwnSteps,
    run_forwarded_git_with_its_own_steps,
};
use crate::extra_working_folders_for_one_project::copying_ignored_files_around_one_git_command::worktree_removal_of_a_bound_clone_types::{
    BoundSlotRemovalAnswer,
    TheSlotRemoval,
};
use crate::removing_a_worktree_clone_and_settling_what_it_leaves::proving_a_zfs_clone_may_be_removed::removal_command_path::REMOVED_EXIT_CODE;
use crate::making_and_mounting_a_worktree_clone::reading_the_datasets_zfs_mounts::mounted_dataset_table::{
    ScriptedMountTable,
    row,
};
use crate::making_and_mounting_a_worktree_clone::the_record_and_the_lock_the_zfs_clone_route_keeps::binding_words::Phase;
use crate::making_and_mounting_a_worktree_clone::the_record_and_the_lock_the_zfs_clone_route_keeps::fixture_zfs_binding_record::{
    CLONE_DATASET,
    publish_under,
    record_naming,
};
use crate::removing_a_worktree_clone_and_settling_what_it_leaves::proving_a_zfs_clone_may_be_removed::plan_words::HeadWord;
use crate::removing_a_worktree_clone_and_settling_what_it_leaves::proving_a_zfs_clone_may_be_removed::removal_fixtures::{
    CLONE,
    RemovalFixture,
};
use std::ffi::OsString;
use std::path::{
    Path,
    PathBuf,
};

/// The edit the nested worktree's tracked file holds,
/// and the bytes it leaves there.
/// Why:
///  The tracked edit is the Git work this state is about,
///  so every arm reads that file and compares its bytes with this text,
///  and a removal that took the worktree leaves nothing to read.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const NESTED_EDIT = 'a nested edit the removal does not destroy\n';
/// ```
const NESTED_EDIT: &str = "a nested edit the removal does not destroy\n";

/// What:
///  A repository and the two worktrees of it this state needs:
///  an outer one,
///  and one this repository registers inside it.
///  The inner worktree's only work is a plain edit of a tracked file.
/// Why:
///  The edit is a tracked file's own bytes,
///  and no mark hides it,
///  so the Git-work readings answer nothing for it,
///  and the only question left between the outer worktree and its removal is the worktree this
///  repository registers inside it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const made = anOuterWorktreeHoldingARegisteredOne('removal-keeps-a-worktree-inside');
/// ```
struct AnOuterHoldingARegisteredOne {
    /// The fixture folder the control removes when it ends.
    root: PathBuf,
    /// The repository the command is run in,
    /// which is its main checkout.
    repo: PathBuf,
    /// The repository's common Git directory,
    /// where its registrations live.
    common: PathBuf,
    /// The worktree the command names.
    outer: PathBuf,
    /// The worktree this repository registers inside `outer`.
    nested: PathBuf,
}

/// What:
///  The fixture every arm here works on.
/// Why:
///  Each arm changes what is left on the disk,
///  so every arm takes a fixture of its own,
///  and they all take the shape of the one real run that met the loss:
///  an ignored `.claude/worktrees` folder inside the outer worktree,
///  so real Git's own cleanliness proof reads the outer worktree as clean,
///  which is what let its removal take the nested one without a word.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const made = anOuterWorktreeHoldingARegisteredOne('removal-keeps-a-worktree-inside');
/// ```
fn an_outer_worktree_holding_a_registered_one(name: &str) -> AnOuterHoldingARegisteredOne {
    let root: PathBuf = fixture(name);
    let repo: PathBuf = repository(root.as_path(), "main");
    std::fs::write(repo.join("tracked.txt"), b"one\n").expect("a tracked file");
    std::fs::write(repo.join(".gitignore"), b"/.claude/\n").expect("the ignore rule of .claude");
    git(repo.as_path(), &["add", "--", ".gitignore", "tracked.txt"]);
    git(repo.as_path(), &["commit", "--quiet", "--message=tracked"]);
    let common: PathBuf = std::fs::canonicalize(repo.join(".git")).expect("common directory");
    git(
        repo.as_path(),
        &["worktree", "add", "--quiet", "--detach", "../outer"],
    );
    let outer: PathBuf = std::fs::canonicalize(root.join("outer")).expect("the outer worktree");
    std::fs::create_dir_all(outer.join(".claude/worktrees")).expect("the ignored folder");
    // The nested worktree stands inside the outer one at the path this repository ignores; the
    // absolute path is the operand because the repository's own checkout is where the command runs.
    let nested_typed: PathBuf = outer.join(".claude/worktrees/nested");
    git(
        repo.as_path(),
        &[
            "worktree",
            "add",
            "--quiet",
            "--detach",
            nested_typed.to_str().expect("utf8"),
        ],
    );
    let nested: PathBuf =
        std::fs::canonicalize(nested_typed.as_path()).expect("the nested worktree");
    let mut tracked: String = String::from("one\n");
    tracked.push_str(NESTED_EDIT);
    std::fs::write(nested.join("tracked.txt"), tracked.as_bytes())
        .expect("an edit of the nested worktree's tracked file");
    return AnOuterHoldingARegisteredOne {
        root,
        repo,
        common,
        outer,
        nested,
    };
}

/// What:
///  The facts one typed `git worktree remove` of the outer worktree is served from.
/// Why:
///  The copy run reads the worktree the command names,
///  and the force it carries,
///  from these facts,
///  and a removal the plan does not read carries no plan at all,
///  so `remove_plan` is each arm's own parameter.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const facts = { identity: mainWorktree(repo, common), commonDir: common, creates: false };
/// ```
fn the_facts_of_a_removal(
    made: &AnOuterHoldingARegisteredOne,
    remove_plan: Option<RemovePlan>,
    removal_force: usize,
) -> CopyFacts {
    return CopyFacts {
        identity: WorktreeIdentity::MainWorktree {
            common_dir: made.common.clone(),
            git_dir: made.common.clone(),
            worktree_root: made.repo.clone(),
        },
        common_dir: Some(made.common.clone()),
        creates: false,
        destination: None,
        add_plan: None,
        remove_plan,
        removal_target: Some(made.outer.clone()),
        removal_force,
        removal_settings: Vec::new(),
        quiet: false,
    };
}

/// What:
///  The words one typed removal of the outer worktree is run with.
/// Why:
///  The seam is handed the arguments the person typed,
///  so an arm that passed something else would prove nothing about the command it is about.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const args = ['-C', repo, 'worktree', 'remove', ...words, outer];
/// ```
fn the_words_of_a_removal(
    made: &AnOuterHoldingARegisteredOne,
    words: &[&str],
) -> Vec<OsString> {
    let mut arguments: Vec<OsString> = vec![
        OsString::from("-C"),
        made.repo.clone().into_os_string(),
        OsString::from("worktree"),
        OsString::from("remove"),
    ];
    for word in words {
        arguments.push(OsString::from(word));
    }
    arguments.push(made.outer.clone().into_os_string());
    return arguments;
}

/// What:
///  The ending of one copy run that serves a removal,
///  with the steps around Git that the release path takes left out.
/// Why:
///  The bound slot's removal reads the machine's pool,
///  and the stop reaches the session manager,
///  and neither belongs to the question here,
///  so the control hands the run its own two steps.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const finished = runServed({ realGit, args, overlay, facts: theFacts });
/// ```
fn the_run_a_removal_ends_with(
    real_git: &Path,
    made: &AnOuterHoldingARegisteredOne,
    words: &[&str],
    facts: &CopyFacts,
) -> ForwardedRun {
    // A removal of a bound slot answers nothing: no clone of this fixture is bound to the worktree.
    let no_bound_slots_removal = |_request: &TheSlotRemoval<'_>| -> Option<BoundSlotRemovalAnswer> {
        return None;
    };
    // The stop of a removed worktree's units reaches the session manager, and this removal takes none.
    let no_unit_is_stopped = |_about: &WorktreeAboutToGo| {};
    return run_forwarded_git_with_its_own_steps(
        real_git,
        the_words_of_a_removal(made, words).as_slice(),
        isolated_overlay().as_slice(),
        Some(facts),
        TheRunsOwnSteps {
            the_bound_slots_removal: &no_bound_slots_removal,
            stop_units: &no_unit_is_stopped,
        },
        &crate::removing_a_worktree_clone_and_settling_what_it_leaves::removing_a_clone_the_kernel_will_not_release::an_arm_that_ends_nothing::TheArmThatEndsNothing,
    );
}

/// What:
///  The words of a refusal and its status,
///  or a failure for a run that did not refuse.
/// Why:
///  An arm that expects a refusal reads both facts from one place,
///  and a run that ended otherwise fails with what it answered.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const said = theWordsOfARefusal(finished); // throws when the run did not refuse
/// ```
fn the_words_of_a_refusal(finished: ForwardedRun) -> String {
    // The `match` takes the ending apart: a failed run carries the words and the status, and every
    // other ending is no refusal at all.
    let said: String = match finished {
        ForwardedRun::Failed {
            stderr,
            code,
        } => {
            assert_eq!(
                code,
                crate::converting_the_main_checkout::subvolume_command::REFUSED_EXIT_CODE,
                "a refusal ends in the refusal's own status: {stderr}"
            );
            stderr
        }
        other => panic!("the removal was refused, and it answered {other:?}"),
    };
    return said;
}

/// What:
///  Both worktrees are still listed,
///  and the nested worktree's tracked file still holds its bytes.
/// Why:
///  The loss this round is about is the nested worktree's tracked edit and the record that names it,
///  so every refusal arm reads both after the run.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// expect(git(repo, ['worktree', 'list']).stdout).toContain(nested);
/// expect(readFileSync(`${nested}/tracked.txt`, 'utf8')).toBe(`one\n${NESTED_EDIT}`);
/// ```
fn both_worktrees_and_the_nested_edit_still_stand(made: &AnOuterHoldingARegisteredOne) {
    let listed: String = String::from_utf8(git(made.repo.as_path(), &["worktree", "list"]).stdout)
        .expect("the listing Git prints");
    assert!(
        listed.contains(made.outer.to_str().expect("utf8")),
        "the worktree the command names is still listed: {listed}"
    );
    assert!(
        listed.contains(made.nested.to_str().expect("utf8")),
        "the worktree this repository registers inside it is still listed: {listed}"
    );
    let kept: Vec<u8> = std::fs::read(made.nested.join("tracked.txt")).expect("the tracked edit");
    assert_eq!(
        String::from_utf8(kept).expect("the bytes of the tracked edit"),
        format!("one\n{NESTED_EDIT}"),
        "the nested worktree's tracked edit still holds its bytes"
    );
}

/// What:
///  The sentence the planned route prints for a worktree this repository registers inside the one named,
///  which every refusal arm reads.
/// Why:
///  The sentence is written once,
///  in `typed_refusal` and the reading it takes its reason from,
///  so a control that spelled it out again would agree with itself and not with the program.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// return typedRefusal(outer, aWorktreeInsideKeepsTheOuterOne(common, outer));
/// ```
fn the_sentence_of_a_worktree_inside(made: &AnOuterHoldingARegisteredOne) -> String {
    // The reason the reading answers for this fixture: the worktree inside, and nothing else.
    let reason: String = crate::extra_working_folders_for_one_project::removing_a_linked_worktree::worktree_removal_a_worktree_inside_keeps_the_outer_one::a_worktree_inside_keeps_the_outer_one(
        made.common.as_path(),
        made.outer.as_path(),
    )
    .expect("the fixture registers a worktree inside the one the command names");
    return crate::extra_working_folders_for_one_project::removing_a_linked_worktree::worktree_removal_git_work_it_would_destroy::typed_refusal(
        made.outer.as_path(),
        reason.as_str(),
    );
}

/// What:
///  An unplanned unforced removal of an outer worktree holding a registered one is refused at the seam,
///  in the words the planned route prints,
///  and both worktrees and the nested tracked edit stay.
/// Why:
///  The facts here carry no plan,
///  which is the state of a spelling the planner does not read;
///  the seam is what keeps such a command from reaching real Git,
///  whose own removal took the nested worktree with the outer one
///  (measured,
///  2026-12-07:
///  exit 0,
///  the nested tracked file gone,
///  its registration `prunable`).
///  The `--no-force` words here still name a reset of the force count,
///  and the real entry for that spelling is the planned route's own no-force arm.
#[test]
fn a_no_force_removal_of_an_outer_worktree_holding_a_registered_one_is_refused() {
    let made: AnOuterHoldingARegisteredOne =
        an_outer_worktree_holding_a_registered_one("removal-inside-no-force-refused");
    let facts: CopyFacts = the_facts_of_a_removal(&made, None, 0);
    let finished: ForwardedRun =
        the_run_a_removal_ends_with(Path::new(REAL_GIT), &made, &["--no-force"], &facts);
    let said: String = the_words_of_a_refusal(finished);
    assert_eq!(
        said,
        format!("{}\n", the_sentence_of_a_worktree_inside(&made)),
        "the refusal is the sentence the planned route prints"
    );
    both_worktrees_and_the_nested_edit_still_stand(&made);
    remove(made.root.as_path());
}

/// What:
///  The ask costs no Git start:
///  the same refusal stands when the program this run would start does not exist.
/// Why:
///  The question is read from the repository's registrations,
///  and from no Git answer,
///  so a removal of this state is refused on a machine whose Git cannot start at all,
///  and a reading that started Git would answer with the words of that failed start instead.
#[test]
fn the_ask_costs_no_git_start() {
    let made: AnOuterHoldingARegisteredOne =
        an_outer_worktree_holding_a_registered_one("removal-inside-no-git-start");
    let facts: CopyFacts = the_facts_of_a_removal(&made, None, 0);
    // A program that is nowhere: a Git start from the ask would fail on it, and that failure's
    // words would be the refusal a person reads.
    let nowhere: PathBuf = made.root.join("no-git-program-at-this-path");
    let finished: ForwardedRun =
        the_run_a_removal_ends_with(nowhere.as_path(), &made, &["--no-force"], &facts);
    let said: String = the_words_of_a_refusal(finished);
    assert_eq!(
        said,
        format!("{}\n", the_sentence_of_a_worktree_inside(&made)),
        "the words are the worktree inside, and no failed Git start"
    );
    assert!(
        !said.contains("nothing proves no commit"),
        "no reading of the Git work was asked: {said}"
    );
    both_worktrees_and_the_nested_edit_still_stand(&made);
    remove(made.root.as_path());
}

/// What:
///  A removal that carries a force still goes to real Git and takes the worktree,
///  as real Git runs it.
/// Why:
///  `--force` is the person's own instruction,
///  and the owner's amendment says it goes through,
///  so a wrapper that refused it would do more than real Git and leave the person no way at all.
#[test]
fn a_removal_that_carries_a_force_is_real_gits() {
    let made: AnOuterHoldingARegisteredOne =
        an_outer_worktree_holding_a_registered_one("removal-inside-forced");
    let facts: CopyFacts = the_facts_of_a_removal(&made, None, 1);
    let finished: ForwardedRun =
        the_run_a_removal_ends_with(Path::new(REAL_GIT), &made, &["--force"], &facts);
    assert_eq!(
        finished,
        ForwardedRun::Ran(0),
        "real Git's own forced removal ends well"
    );
    assert!(
        !made.outer.exists(),
        "the forced removal took the worktree, as real Git does"
    );
    remove(made.root.as_path());
}

/// What:
///  The ordinary spelling `git worktree remove <outer>` answers as it did before:
///  the planned route refuses it in the same words,
///  and both worktrees stay.
/// Why:
///  The planned form already asked the question,
///  so the words it prints must not move while the other spellings are brought to it.
#[test]
fn the_ordinary_spelling_answers_as_it_did() {
    let made: AnOuterHoldingARegisteredOne =
        an_outer_worktree_holding_a_registered_one("removal-inside-ordinary-spelling");
    let facts: CopyFacts = the_facts_of_a_removal(
        &made,
        Some(RemovePlan {
            target: made.outer.clone(),
            operand: made.outer.clone().into_os_string(),
            force: false,
        }),
        0,
    );
    let finished: ForwardedRun =
        the_run_a_removal_ends_with(Path::new(REAL_GIT), &made, &[], &facts);
    let said: String = the_words_of_a_refusal(finished);
    assert_eq!(
        said,
        format!("{}\n", the_sentence_of_a_worktree_inside(&made)),
        "the planned route's refusal is unchanged"
    );
    both_worktrees_and_the_nested_edit_still_stand(&made);
    remove(made.root.as_path());
}

/// What:
///  The seam itself refuses,
///  which is what the run above reaches.
/// Why:
///  The arms above run the whole served copy,
///  and this one names the answer where it is made,
///  so a change that stopped the run from asking the seam fails here,
///  rather than only in the words a run printed.
#[test]
fn the_seam_answers_the_refusal_of_a_worktree_inside() {
    let made: AnOuterHoldingARegisteredOne =
        an_outer_worktree_holding_a_registered_one("removal-inside-at-the-seam");
    let facts: CopyFacts = the_facts_of_a_removal(&made, None, 0);
    let answered: Option<
        crate::what_happens_when_you_type_a_command::reading_a_typed_command_and_deciding_what_runs::worktree_copy_forward_the_name_a_removal_freed::ServedAnswer,
    > = a_typed_removal_of_git_work_refused(
        Path::new(REAL_GIT),
        isolated_overlay().as_slice(),
        &facts,
    );
    let Some(served) = answered else {
        panic!("a removal of a worktree holding another is refused at the seam");
    };
    assert_eq!(
        the_words_of_a_refusal(served.run),
        format!("{}\n", the_sentence_of_a_worktree_inside(&made)),
        "the seam answers the sentence the planned route prints"
    );
    both_worktrees_and_the_nested_edit_still_stand(&made);
    remove(made.root.as_path());
}

/// What:
///  A repository and one linked worktree of it,
///  whose Git state each bound-copy removal control shapes.
/// Why:
///  The bound-copy route takes the worktree through the steps the route receives,
///  so each arm needs one real registration and one real worktree,
///  and the state it changes is the worktree's own detached commit,
///  stopped rebase or hidden edit.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const made = a_worktree_for_a_bound_copy_removal('bound-copy-seen');
/// ```
struct AWorktreeForABoundCopyRemoval {
    /// The fixture root the control removes when it ends.
    root: PathBuf,
    /// The repository the command runs in.
    repo: PathBuf,
    /// The repository's common Git directory.
    common: PathBuf,
    /// The linked worktree the removal names.
    worktree: PathBuf,
}

/// What:
///  The fixture every bound-copy removal control works on:
///  one repository with two tracked files,
///  and one linked worktree,
///  on a branch when the arm asks for one and detached otherwise.
/// Why:
///  The worktree's own Git state is what the question reads,
///  and a branch that holds a commit is the positive control beside the detached one.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const made = a_worktree_for_a_bound_copy_removal('bound-copy-branch', true);
/// ```
fn a_worktree_for_a_bound_copy_removal(
    name: &str,
    on_a_branch: bool,
) -> AWorktreeForABoundCopyRemoval {
    let root: PathBuf = fixture(name);
    let repo: PathBuf = repository(root.as_path(), "repo");
    std::fs::write(repo.join("tracked.txt"), b"one\n").expect("a tracked file");
    std::fs::write(repo.join("other.txt"), b"other\n").expect("a second tracked file");
    git(repo.as_path(), &["add", "--", "tracked.txt", "other.txt"]);
    git(repo.as_path(), &["commit", "--quiet", "--message=tracked"]);
    let worktree_path: PathBuf = root.join("topic");
    if on_a_branch {
        git(
            repo.as_path(),
            &["worktree", "add", "--quiet", "-b", "topic", "../topic"],
        );
    } else {
        git(
            repo.as_path(),
            &["worktree", "add", "--quiet", "--detach", "../topic"],
        );
    }
    let common: PathBuf = std::fs::canonicalize(repo.join(".git")).expect("common directory");
    let worktree: PathBuf = std::fs::canonicalize(worktree_path).expect("the worktree's path");
    return AWorktreeForABoundCopyRemoval {
        root,
        repo,
        common,
        worktree,
    };
}

/// What:
///  The facts of one bound-copy removal,
///  and a stand-in for the bound route that takes the worktree when it is reached.
/// Why:
///  The seam under control is the order the copy run chooses between the Git-work question
///  and the bound slot's own removal,
///  so the stand-in takes the worktree exactly as the bound route would,
///  and the arm fails if the question was not asked before it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const finished = runTheBoundCopyRemoval(made, force);
/// ```
fn run_the_bound_copy_removal(
    made: &AWorktreeForABoundCopyRemoval,
    force: usize,
) -> ForwardedRun {
    let repo: PathBuf = made.repo.clone();
    let worktree: PathBuf = made.worktree.clone();
    // What: the bound route's own removal, which takes the worktree with real Git.
    // Why:  the route's step is what the copy run calls before any Git-work question today,
    //       so a control that expects the worktree kept fails while the stand-in runs.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const theBoundRemoval = () => gitWorktreeRemoveForce(repo, worktree);
    // ```
    let the_bound_removal = move |_request: &TheSlotRemoval<'_>| -> Option<BoundSlotRemovalAnswer> {
        git(
            repo.as_path(),
            &[
                "worktree",
                "remove",
                "--force",
                worktree.to_str().expect("utf8"),
            ],
        );
        return Some(BoundSlotRemovalAnswer {
            stderr: String::from("the bound copy was removed\n"),
            code: REMOVED_EXIT_CODE,
        });
    };
    let facts: CopyFacts = CopyFacts {
        identity: WorktreeIdentity::MainWorktree {
            common_dir: made.common.clone(),
            git_dir: made.common.clone(),
            worktree_root: made.repo.clone(),
        },
        common_dir: Some(made.common.clone()),
        creates: false,
        destination: None,
        add_plan: None,
        remove_plan: None,
        removal_target: Some(made.worktree.clone()),
        removal_force: force,
        removal_settings: Vec::new(),
        quiet: false,
    };
    let mut words: Vec<&str> = vec![
        "-C",
        made.repo.to_str().expect("utf8"),
        "worktree",
        "remove",
    ];
    if force > 0 {
        words.push("--force");
    }
    words.push(made.worktree.to_str().expect("utf8"));
    let arguments: Vec<OsString> = words.iter().map(OsString::from).collect();
    // The stop of a removed worktree's units reaches the session manager, and this removal starts none.
    let no_unit_is_stopped = |_about: &WorktreeAboutToGo| {};
    return run_forwarded_git_with_its_own_steps(
        Path::new(REAL_GIT),
        arguments.as_slice(),
        isolated_overlay().as_slice(),
        Some(&facts),
        TheRunsOwnSteps {
            the_bound_slots_removal: &the_bound_removal,
            stop_units: &no_unit_is_stopped,
        },
        &crate::removing_a_worktree_clone_and_settling_what_it_leaves::removing_a_clone_the_kernel_will_not_release::an_arm_that_ends_nothing::TheArmThatEndsNothing,
    );
}

/// What:
///  The words a refused typed removal prints,
///  with its own status checked.
/// Why:
///  The controls read the refusal's words,
///  and a run that removed the worktree instead carries another ending.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const said = refusalWordsOf(finished); // throws unless it refused
/// ```
fn refusal_words_of(finished: ForwardedRun) -> String {
    let ForwardedRun::Failed {
        stderr,
        code,
    } = finished
    else {
        panic!("the removal refused Git work, and it answered {finished:?}");
    };
    assert_eq!(
        code,
        crate::converting_the_main_checkout::subvolume_command::REFUSED_EXIT_CODE,
        "a refusal ends in the refusal's own status: {stderr}"
    );
    return stderr;
}

/// What:
///  A commit that only the bound copy's detached `HEAD` names keeps the copy,
///  in the same words the other unforced removals print.
/// Why:
///  This is the state the installed release destroyed:
///  a detached commit no branch holds,
///  removed by the bound route before the Git-work question was asked.
#[test]
fn a_bound_copy_with_a_commit_only_its_detached_head_names_is_refused() {
    let made: AWorktreeForABoundCopyRemoval =
        a_worktree_for_a_bound_copy_removal("bound-copy-detached-commit", false);
    std::fs::write(
        made.worktree.join("tracked.txt"),
        b"a commit the worktree alone names\n",
    )
    .expect("an edit to a tracked file");
    git(made.worktree.as_path(), &["add", "--", "tracked.txt"]);
    git(
        made.worktree.as_path(),
        &["commit", "--quiet", "--message=its own commit"],
    );
    let commit: String =
        String::from_utf8(git(made.worktree.as_path(), &["rev-parse", "HEAD"]).stdout)
            .expect("the commit's object name")
            .trim()
            .to_owned();
    let finished: ForwardedRun = run_the_bound_copy_removal(&made, 0);
    let said: String = refusal_words_of(finished);
    assert!(
        said.contains("keeps Git work that a removal would destroy"),
        "the refusal is the typed removal's own: {said}"
    );
    assert!(
        said.contains(&commit[..12]),
        "the refusal names the commit: {said}"
    );
    assert!(
        made.worktree.join("tracked.txt").is_file(),
        "the worktree and its commit are still there"
    );
    remove(made.root.as_path());
}

/// What:
///  A stopped rebase in the bound copy keeps it,
///  and the question is asked before the bound route takes the worktree.
/// Why:
///  A rebase replays a commit onto a detached `HEAD` that no branch holds yet,
///  and the rebase's own records die with the worktree,
///  so removing it unforced destroys work only that state names.
#[test]
fn a_bound_copy_with_a_stopped_rebase_is_refused() {
    let made: AWorktreeForABoundCopyRemoval =
        a_worktree_for_a_bound_copy_removal("bound-copy-stopped-rebase", true);
    git(
        made.worktree.as_path(),
        &["switch", "--quiet", "--create", "side"],
    );
    std::fs::write(made.worktree.join("tracked.txt"), b"side base\n").expect("side's edit");
    git(made.worktree.as_path(), &["add", "--", "tracked.txt"]);
    git(
        made.worktree.as_path(),
        &["commit", "--quiet", "--message=side base"],
    );
    git(made.worktree.as_path(), &["switch", "--quiet", "topic"]);
    std::fs::write(made.worktree.join("other.txt"), b"topic first\n")
        .expect("the first replayed commit's edit");
    git(made.worktree.as_path(), &["add", "--", "other.txt"]);
    git(
        made.worktree.as_path(),
        &["commit", "--quiet", "--message=first replayed commit"],
    );
    std::fs::write(made.worktree.join("tracked.txt"), b"topic second\n")
        .expect("the conflicting edit");
    git(made.worktree.as_path(), &["add", "--", "tracked.txt"]);
    git(
        made.worktree.as_path(),
        &["commit", "--quiet", "--message=the conflicting commit"],
    );
    let rebase: std::process::Output = git_output(made.worktree.as_path(), &["rebase", "side"]);
    assert!(
        !rebase.status.success(),
        "the rebase stops on the conflicting commit"
    );
    assert!(
        made.common.join("worktrees/topic/rebase-merge").is_dir()
            || made.common.join("worktrees/topic/rebase-apply").is_dir(),
        "the worktree holds the rebase's stopped state"
    );
    let finished: ForwardedRun = run_the_bound_copy_removal(&made, 0);
    let said: String = refusal_words_of(finished);
    assert!(
        said.contains("keeps Git work that a removal would destroy"),
        "the refusal is the typed removal's own: {said}"
    );
    assert!(
        made.worktree.join("tracked.txt").is_file(),
        "the worktree with its stopped rebase is still there"
    );
    remove(made.root.as_path());
}

/// What:
///  An edit a `skip-worktree` mark hides keeps the bound copy,
///  in the typed removal's words rather than the cleanliness sentence alone.
/// Why:
///  Git's cleanliness proof treats the mark itself as the state to refuse,
///  while the Git-work question names the file's changed bytes;
///  both refuse the removal,
///  the removal asks that question before the bound route,
///  so the person reads those words.
#[test]
fn a_bound_copy_with_an_edit_under_skip_worktree_is_refused() {
    let made: AWorktreeForABoundCopyRemoval =
        a_worktree_for_a_bound_copy_removal("bound-copy-skip-worktree", true);
    git(
        made.worktree.as_path(),
        &["update-index", "--skip-worktree", "--", "tracked.txt"],
    );
    std::fs::write(
        made.worktree.join("tracked.txt"),
        b"edited behind the mark\n",
    )
    .expect("an edit to a tracked file");
    let finished: ForwardedRun = run_the_bound_copy_removal(&made, 0);
    let said: String = refusal_words_of(finished);
    assert!(
        said.contains("keeps Git work that a removal would destroy"),
        "the refusal is the typed removal's own: {said}"
    );
    assert!(
        said.contains("skip-worktree") && said.contains("tracked.txt"),
        "the refusal names the mark and the file: {said}"
    );
    assert_eq!(
        std::fs::read(made.worktree.join("tracked.txt")).expect("the hidden edit's bytes"),
        b"edited behind the mark\n",
        "the hidden edit is still there"
    );
    remove(made.root.as_path());
}

/// What:
///  A commit a branch holds lets the bound copy go,
///  and the bound route's own answer travels.
/// Why:
///  The Git-work question keeps only work that no surviving name reaches,
///  so the ordinary removal of a copy on a branch still removes it.
#[test]
fn a_bound_copy_whose_branch_holds_its_commit_is_removed() {
    let made: AWorktreeForABoundCopyRemoval =
        a_worktree_for_a_bound_copy_removal("bound-copy-branch-holds", true);
    std::fs::write(made.worktree.join("tracked.txt"), b"on the branch\n")
        .expect("an edit to a tracked file");
    git(made.worktree.as_path(), &["add", "--", "tracked.txt"]);
    git(
        made.worktree.as_path(),
        &["commit", "--quiet", "--message=held by the branch"],
    );
    let finished: ForwardedRun = run_the_bound_copy_removal(&made, 0);
    let ForwardedRun::Failed {
        code,
        ..
    } = finished
    else {
        panic!("the bound route's answer travels, and it answered {finished:?}");
    };
    assert_eq!(code, REMOVED_EXIT_CODE, "the bound route removed the copy");
    assert!(!made.worktree.exists(), "the worktree is gone");
    remove(made.root.as_path());
}

/// What:
///  A forced removal of a bound copy with a detached commit asks nothing and removes it.
/// Why:
///  `--force` is the person's own instruction,
///  as it is for every other removal,
///  and the bound route's answer is the one the command ends with.
#[test]
fn a_forced_bound_copy_removal_asks_nothing_and_removes_the_copy() {
    let made: AWorktreeForABoundCopyRemoval =
        a_worktree_for_a_bound_copy_removal("bound-copy-forced", false);
    std::fs::write(made.worktree.join("tracked.txt"), b"forced away\n")
        .expect("an edit to a tracked file");
    git(made.worktree.as_path(), &["add", "--", "tracked.txt"]);
    git(
        made.worktree.as_path(),
        &["commit", "--quiet", "--message=forced away"],
    );
    let finished: ForwardedRun = run_the_bound_copy_removal(&made, 1);
    let ForwardedRun::Failed {
        code,
        ..
    } = finished
    else {
        panic!("the bound route's answer travels, and it answered {finished:?}");
    };
    assert_eq!(code, REMOVED_EXIT_CODE, "the bound route removed the copy");
    assert!(!made.worktree.exists(), "the worktree is gone");
    remove(made.root.as_path());
}

/// What:
///  The facts of one bound-copy removal with a removal plan of its own,
///  naming the worktree and the force a control asks with.
/// Why:
///  A plain removal carries a plan,
///  and the mounted bound copy is the form the route answers before that plan's own questions,
///  so the control states the facts the planner builds for that spelling.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const facts = withARemovalPlan(made, 0);
/// ```
fn with_a_removal_plan(
    made: &AWorktreeForABoundCopyRemoval,
    force: usize,
) -> CopyFacts {
    return CopyFacts {
        identity: WorktreeIdentity::MainWorktree {
            common_dir: made.common.clone(),
            git_dir: made.common.clone(),
            worktree_root: made.repo.clone(),
        },
        common_dir: Some(made.common.clone()),
        creates: false,
        destination: None,
        add_plan: None,
        remove_plan: Some(RemovePlan {
            target: made.worktree.clone(),
            operand: made.worktree.clone().into_os_string(),
            force: force > 0,
        }),
        removal_target: Some(made.worktree.clone()),
        removal_force: force,
        removal_settings: Vec::new(),
        quiet: false,
    };
}

/// What:
///  Publish the binding record of the fixture worktree as a filled bound slot.
/// Why:
///  The seam reads the slot's binding record to tell a mounted bound copy from an ordinary worktree,
///  and the record writer writes the same bytes the add writes.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// publishABindingRecord(made);
/// ```
fn publish_a_binding_record(made: &AWorktreeForABoundCopyRemoval) {
    let registration: PathBuf = made.common.join("worktrees").join("topic");
    let pointer: Vec<u8> =
        std::fs::read(made.worktree.join(".git")).expect("the worktree's pointer reads");
    publish_under(
        made.common.as_path(),
        &record_naming(
            Phase::Filled,
            made.worktree.as_path(),
            registration.as_path(),
            Some(pointer),
        ),
        "topic",
    );
}

/// What:
///  A scripted mount table with the clone mounted at the fixture worktree's slot.
/// Why:
///  A control reads no mount of this machine,
///  and the table shows the clone dataset at the slot path the record names.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const mounts = aTableWithTheCloneAt(made.worktree);
/// ```
fn a_table_with_the_clone_at(worktree: &Path) -> ScriptedMountTable {
    return ScriptedMountTable::holding(&[
        row(1, 0, "/", "/", "zfs", "tank/ROOT"),
        row(
            40,
            1,
            "/",
            worktree.to_str().expect("a text path"),
            "zfs",
            CLONE_DATASET,
        ),
    ]);
}

/// What:
///  A scripted mount table with nothing mounted at the fixture worktree's slot.
/// Why:
///  An unmounted copy is the state whose bound route refusal this seam must preserve.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const mounts = aTableWithNothingAtTheSlot();
/// ```
fn a_table_with_nothing_at_the_slot() -> ScriptedMountTable {
    return ScriptedMountTable::holding(&[row(1, 0, "/", "/", "zfs", "tank/ROOT")]);
}

/// What:
///  A worktree with one unreferenced detached commit,
///  whose object name the control reads.
/// Why:
///  The Git-work question refuses it,
///  so a mounted bound copy asks and an unmounted or resumed one keeps its own route's answer.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const commit = aDetachedCommitTheWorktreeAloneNames(made);
/// ```
fn a_detached_commit_the_worktree_alone_names(made: &AWorktreeForABoundCopyRemoval) -> String {
    std::fs::write(
        made.worktree.join("tracked.txt"),
        b"a commit the worktree alone names\n",
    )
    .expect("an edit to a tracked file");
    git(made.worktree.as_path(), &["add", "--", "tracked.txt"]);
    git(
        made.worktree.as_path(),
        &["commit", "--quiet", "--message=its own commit"],
    );
    return String::from_utf8(git(made.worktree.as_path(), &["rev-parse", "HEAD"]).stdout)
        .expect("the commit's object name")
        .trim()
        .to_owned();
}

/// What:
///  A plain typed removal of a mounted bound copy asks the Git-work question
///  before the bound route takes the worktree,
///  naming the commit only its detached `HEAD` holds.
/// Why:
///  The plain spelling carries a removal plan,
///  and the mounted bound route answers before that plan's own questions,
///  so this is the state the installed release destroyed.
#[test]
fn a_mounted_bound_copy_with_a_removal_plan_asks_the_git_work_question() {
    let made: AWorktreeForABoundCopyRemoval =
        a_worktree_for_a_bound_copy_removal("bound-copy-mounted-plan", false);
    let commit: String = a_detached_commit_the_worktree_alone_names(&made);
    publish_a_binding_record(&made);
    let mounts: ScriptedMountTable = a_table_with_the_clone_at(made.worktree.as_path());
    let facts: CopyFacts = with_a_removal_plan(&made, 0);
    let answered: Option<
        crate::what_happens_when_you_type_a_command::reading_a_typed_command_and_deciding_what_runs::worktree_copy_forward_the_name_a_removal_freed::ServedAnswer,
    > = a_typed_removal_of_git_work_refused_with_mounts(
        Path::new(REAL_GIT),
        isolated_overlay().as_slice(),
        &facts,
        &mounts,
    );
    let Some(served) = answered else {
        panic!("a mounted bound copy with a detached commit is refused at the seam");
    };
    let said: String = refusal_words_of(served.run);
    assert!(
        said.contains("keeps Git work that a removal would destroy"),
        "the refusal is the typed removal's own: {said}"
    );
    assert!(
        said.contains(&commit[..12]),
        "the refusal names the commit: {said}"
    );
    remove(made.root.as_path());
}

/// What:
///  An unmounted bound copy with the same detached commit keeps the bound route's answer,
///  so the seam returns none and the route's own sentence stands.
/// Why:
///  An unmounted copy answers as it did before this question was moved to the seam.
#[test]
fn an_unmounted_bound_copy_keeps_the_bound_routes_answer() {
    let made: AWorktreeForABoundCopyRemoval =
        a_worktree_for_a_bound_copy_removal("bound-copy-unmounted-keeps", false);
    let _commit: String = a_detached_commit_the_worktree_alone_names(&made);
    publish_a_binding_record(&made);
    let mounts: ScriptedMountTable = a_table_with_nothing_at_the_slot();
    let facts: CopyFacts = with_a_removal_plan(&made, 0);
    let answered: Option<
        crate::what_happens_when_you_type_a_command::reading_a_typed_command_and_deciding_what_runs::worktree_copy_forward_the_name_a_removal_freed::ServedAnswer,
    > = a_typed_removal_of_git_work_refused_with_mounts(
        Path::new(REAL_GIT),
        isolated_overlay().as_slice(),
        &facts,
        &mounts,
    );
    assert!(
        answered.is_none(),
        "an unmounted bound copy keeps the bound route's own refusal"
    );
    remove(made.root.as_path());
}

/// What:
///  A bound copy whose removal resumes a standing plan keeps the bound route's answer,
///  even when the clone is mounted and the worktree would otherwise be refused.
/// Why:
///  A removal that resumes what it already destroyed answers as it did before this question was added.
#[test]
fn a_resumed_bound_copy_keeps_the_bound_routes_answer() {
    let fixture: RemovalFixture = RemovalFixture::healthy("bound-copy-resumed-keeps");
    let _plan = fixture.plant_a_plan(HeadWord::Present, Vec::new());
    let mounts: ScriptedMountTable = ScriptedMountTable::holding(&[
        row(1, 0, "/", "/", "zfs", "tank/ROOT"),
        row(
            40,
            1,
            "/",
            fixture.slot_path.to_str().expect("a text path"),
            "zfs",
            CLONE,
        ),
    ]);
    let facts: CopyFacts = CopyFacts {
        identity: WorktreeIdentity::MainWorktree {
            common_dir: fixture.common_dir.clone(),
            git_dir: fixture.common_dir.clone(),
            worktree_root: fixture.common_dir.clone(),
        },
        common_dir: Some(fixture.common_dir.clone()),
        creates: false,
        destination: None,
        add_plan: None,
        remove_plan: Some(RemovePlan {
            target: fixture.slot_path.clone(),
            operand: fixture.slot_path.clone().into_os_string(),
            force: false,
        }),
        removal_target: Some(fixture.slot_path.clone()),
        removal_force: 0,
        removal_settings: Vec::new(),
        quiet: false,
    };
    let answered: Option<
        crate::what_happens_when_you_type_a_command::reading_a_typed_command_and_deciding_what_runs::worktree_copy_forward_the_name_a_removal_freed::ServedAnswer,
    > = a_typed_removal_of_git_work_refused_with_mounts(
        Path::new(REAL_GIT),
        isolated_overlay().as_slice(),
        &facts,
        &mounts,
    );
    assert!(
        answered.is_none(),
        "a resumed bound copy keeps the bound route's own answer"
    );
    remove(fixture.common_dir.parent().expect("the fixture root"));
}

/// What:
///  The ordinary bound copy on a branch,
///  measured for the Git processes and reads the question adds.
/// Why:
///  Temporary measurement control for the report.
#[test]
fn a_bound_copy_on_a_branch_measure() {
    let made: AWorktreeForABoundCopyRemoval =
        a_worktree_for_a_bound_copy_removal("bound-copy-measure", true);
    publish_a_binding_record(&made);
    let mounts: ScriptedMountTable = a_table_with_the_clone_at(made.worktree.as_path());
    let marker: PathBuf = made.root.join("git-starts");
    let stand_in: PathBuf = made.root.join("counting-git");
    let script: String = format!(
        "#!/bin/sh\nprintf '%s\\n' \"$*\" >> '{}'\nexec {REAL_GIT} \"$@\"\n",
        marker.display()
    );
    monochromatic_disposable_test_folders::folders_child_processes_and_sinks_a_test_throws_away::fixture_executable::executable(
        stand_in.as_path(),
        script.as_bytes(),
    );
    let facts: CopyFacts = with_a_removal_plan(&made, 0);
    let syscr = |text: &str| -> u64 {
        return text
            .lines()
            .find_map(|line| {
                return line
                    .strip_prefix("syscr: ")
                    .and_then(|value| return value.trim().parse().ok());
            })
            .unwrap_or(0);
    };
    let start: String = std::fs::read_to_string("/proc/self/io").expect("this process's io counts");
    let calibration: String =
        std::fs::read_to_string("/proc/self/io").expect("this process's io counts");
    let _ = a_typed_removal_of_git_work_refused_with_mounts(
        stand_in.as_path(),
        isolated_overlay().as_slice(),
        &facts,
        &mounts,
    );
    let done: String = std::fs::read_to_string("/proc/self/io").expect("this process's io counts");
    let overhead: u64 = syscr(calibration.as_str()).saturating_sub(syscr(start.as_str()));
    let reads: u64 = syscr(done.as_str())
        .saturating_sub(syscr(calibration.as_str()))
        .saturating_sub(overhead);
    let git_starts: usize = std::fs::read_to_string(marker.as_path())
        .map(|lines: String| lines.lines().count())
        .unwrap_or(0);
    panic!("MEASURE ordinary-branch-bound-copy git_starts={git_starts} read_syscalls={reads}");
}
