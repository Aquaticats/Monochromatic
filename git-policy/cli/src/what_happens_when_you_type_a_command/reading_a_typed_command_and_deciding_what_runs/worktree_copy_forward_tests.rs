//! Forwarding-run checks against real Git:
//! which invocations the copy applies to,
//! and how a settled run ends.

use monochromatic_git_policy_test_fixtures::the_fixtures_a_git_policy_test_starts::git_fixtures_shared_by_the_controls::control_home;
use super::*;
use crate::running_the_real_git_program::what_a_finished_command_hands_back_and_what_a_forward_carries::a_finished_command::ForwardedRun;
/// The wait that runs one command of a control under a ceiling of the crate's own,
/// so a shell that never answers fails this control instead of holding the run.
use monochromatic_starting_and_watching_programs::starting_programs_catching_signals_and_keeping_their_output::captured_child_run_to_its_end::output_of_within_bound;
/// The ceiling one child of a test is given,
/// which is the crate's own bound for a `bash` this control starts.
use monochromatic_disposable_test_folders::folders_child_processes_and_sinks_a_test_throws_away::child_test_process::CHILD_TEST_DEADLINE;
use monochromatic_git_policy_test_fixtures::the_fixtures_a_git_policy_test_starts::git_fixtures_shared_by_the_controls::fixture;
use monochromatic_disposable_test_folders::folders_child_processes_and_sinks_a_test_throws_away::disposable_test_folders::{
    remove,
    spawn_owned_quiet,
};
use monochromatic_git_policy_test_fixtures::the_fixtures_a_git_policy_test_starts::fixture_environment_naming_a_cache_place::isolated_overlay;
use monochromatic_git_policy_test_fixtures::the_fixtures_a_git_policy_test_starts::git_fixtures_shared_by_the_controls::REAL_GIT;
use monochromatic_git_policy_test_fixtures::the_fixtures_a_git_policy_test_starts::git_fixtures_shared_by_the_controls::fixture_git_commands::with_no_account_setting::git;
use monochromatic_git_policy_test_fixtures::the_fixtures_a_git_policy_test_starts::git_fixtures_shared_by_the_controls::fixture_repository_makers::repository;
use crate::running_the_real_git_program::the_repository_locations_and_worktree_command_plans_of_one_command::worktree_command_facts::{
    AddPlan,
    RemovePlan,
};
/// The two plans a settled run's facts may carry.
use crate::removing_a_worktree_clone_and_settling_what_it_leaves::proving_a_zfs_clone_may_be_removed::removal_command_path::REMOVED_EXIT_CODE;
/// The words a failed step is named with,
/// written in the file that reports every run's ending.
use crate::what_happens_when_you_type_a_command::reading_a_typed_command_and_deciding_what_runs::worktree_copy_forward_outcome::words_of;
use crate::extra_working_folders_for_one_project::copying_ignored_files_around_one_git_command::worktree_removal_of_a_bound_clone_types::{
    BoundSlotRemovalAnswer,
    TheSlotRemoval,
};
use std::path::{
    Path,
    PathBuf,
};

/// How long a control waits for a helper it killed to end.
const WAIT_FOR_A_HELPER_TO_END: std::time::Duration = std::time::Duration::from_secs(30);

/// A repository with an ignored rules file,
/// returned with its canonical root and common directory.
fn source(root: &Path) -> (PathBuf, PathBuf) {
    let main: PathBuf = repository(root, "main");
    std::fs::write(main.join(".gitignore"), b".cache/\n").expect("gitignore");
    std::fs::create_dir_all(main.join(".cache")).expect("cache");
    std::fs::write(main.join(".cache/rules.txt"), b"rules").expect("rules");
    let common: PathBuf = std::fs::canonicalize(main.join(".git")).expect("common");
    return (std::fs::canonicalize(main).expect("canonical main"), common);
}

/// The identity of the main worktree of a source.
fn main_identity(
    main: &Path,
    common: &Path,
) -> WorktreeIdentity {
    return WorktreeIdentity::MainWorktree {
        common_dir: common.to_path_buf(),
        git_dir: common.to_path_buf(),
        worktree_root: main.to_path_buf(),
    };
}

/// Text arguments as owned operating-system arguments.
fn arguments(values: &[&str]) -> Vec<OsString> {
    return values.iter().map(OsString::from).collect();
}

/// The copy applies to linked and bare repositories always,
/// to the main checkout only for a creation,
/// and never outside a repository.
#[test]
fn the_copy_applies_by_repository_shape() {
    let main: WorktreeIdentity = main_identity(Path::new("/r"), Path::new("/r/.git"));
    let linked: WorktreeIdentity = WorktreeIdentity::LinkedWorktree {
        common_dir: PathBuf::from("/r/.git"),
        git_dir: PathBuf::from("/r/.git/worktrees/w"),
        worktree_root: PathBuf::from("/w"),
    };
    let bare: WorktreeIdentity = WorktreeIdentity::BareRepository {
        common_dir: PathBuf::from("/b.git"),
        git_dir: PathBuf::from("/b.git"),
    };
    for creates in [true, false] {
        assert!(copy_applies(&linked, creates), "linked {creates}");
        assert!(copy_applies(&bare, creates), "bare {creates}");
        assert!(!copy_applies(&WorktreeIdentity::OutsideWorktree, creates));
    }
    assert!(copy_applies(&main, true));
    assert!(
        !copy_applies(&main, false),
        "a main checkout command that creates nothing"
    );
}

/// A plain add from a linked worktree says what it copies,
/// that builds are included,
/// and that caches,
/// run records and other checkouts are left out.
/// Why:
///  The copy from a linked worktree applies the same leave-out rule as the main checkout's copy,
///  so a sentence that says the new worktree is given everything its source ignores is false.
#[cfg(unix)]
#[test]
fn a_plain_add_from_a_linked_worktree_says_what_is_copied_and_what_is_left_out() {
    let root: PathBuf = fixture("forward-plain-linked-sentence");
    let (main, common) = source(root.as_path());
    let linked: PathBuf = root.join("linked");
    git(
        main.as_path(),
        &[
            "worktree",
            "add",
            "--quiet",
            "-b",
            "linked",
            linked.to_str().expect("utf8"),
        ],
    );
    let canonical_linked: PathBuf = std::fs::canonicalize(linked).expect("canonical linked");
    std::fs::write(
        canonical_linked.join(".gitignore"),
        b"build/\nnode_modules/\n.gradle/\nother/\n",
    )
    .expect("gitignore");
    for (path, bytes) in [
        ("build/program", b"binary".as_slice()),
        ("node_modules/pkg/index.js", b"module".as_slice()),
        (".gradle/cache", b"cache".as_slice()),
        ("other/.git", b"gitdir: elsewhere\n".as_slice()),
    ] {
        let at: PathBuf = canonical_linked.join(path);
        std::fs::create_dir_all(at.parent().expect("a folder")).expect("folders");
        std::fs::write(at, bytes).expect("an ignored entry");
    }
    use crate::running_the_real_git_program::what_one_ignored_file_copy_is_handed_and_answers::worktree_copy::Invocation;
    use crate::the_real_git_and_the_stand_ins_a_control_starts::git_fixtures_shared_by_the_controls::git_context;
    let destination: PathBuf = root.join("next");
    let invocation: Invocation = Invocation {
        identity: WorktreeIdentity::LinkedWorktree {
            common_dir: common.clone(),
            git_dir: common.join("worktrees/linked"),
            worktree_root: canonical_linked.clone(),
        },
        effective_cwd: canonical_linked.clone(),
        creates: true,
        destination: Some(destination.clone()),
        opted_out: false,
        short_circuit: false,
        context: git_context(),
        add_plan: None,
        quiet: false,
        #[cfg(target_os = "linux")]
        repair: monochromatic_fix_packages_after_copying_a_folder::repairing_installed_packages::package_repair_request::RepairSwitch::default(),
    };
    let args: Vec<OsString> = arguments(&[
        "-C",
        canonical_linked.to_str().expect("utf8"),
        "worktree",
        "add",
        "--no-checkout",
        "-b",
        "next",
        destination.to_str().expect("utf8"),
    ]);
    let mut stderr: Vec<u8> = Vec::new();
    crate::what_happens_when_you_type_a_command::reading_a_typed_command_and_deciding_what_runs::worktree_copy_forward_settled_run::say_what_a_plain_add_copies(
        &invocation,
        args.as_slice(),
        &mut stderr,
    );
    let said: String = String::from_utf8(stderr).expect("utf8");
    assert!(
        said.contains("builds included; caches, run records and other checkouts are left out"),
        "the line names what is copied and what is left out: {said}"
    );
    assert!(
        !said.contains("because a new worktree is given what its source ignores"),
        "a new worktree is not given everything its source ignores: {said}"
    );
    remove(root.as_path());
}

/// Without a copy the run is plain Git:
/// its exit status passes through,
/// and an unstartable Git is an engine failure.
#[test]
fn a_plain_run_reports_git_status_or_the_start_failure() {
    let root: PathBuf = fixture("forward-plain");
    let (main, _common) = source(root.as_path());
    assert_eq!(
        run_forwarded_git(
            Path::new(REAL_GIT),
            arguments(&["-C", main.to_str().expect("utf8"), "rev-parse", "--git-dir"]).as_slice(),
            isolated_overlay().as_slice(),
            None,
            &crate::removing_a_worktree_clone_and_settling_what_it_leaves::removing_a_clone_the_kernel_will_not_release::an_arm_that_ends_nothing::TheArmThatEndsNothing,
        ),
        ForwardedRun::Ran(0)
    );
    assert_eq!(
        run_forwarded_git(
            Path::new(REAL_GIT),
            arguments(&["no-such-subcommand"]).as_slice(),
            isolated_overlay().as_slice(),
            None,
            &crate::removing_a_worktree_clone_and_settling_what_it_leaves::removing_a_clone_the_kernel_will_not_release::an_arm_that_ends_nothing::TheArmThatEndsNothing,
        ),
        ForwardedRun::Ran(1)
    );
    match run_forwarded_git(
        Path::new("/nonexistent/git"),
        arguments(&["status"]).as_slice(),
        &[],
        None,
        &crate::removing_a_worktree_clone_and_settling_what_it_leaves::removing_a_clone_the_kernel_will_not_release::an_arm_that_ends_nothing::TheArmThatEndsNothing,
    ) {
        ForwardedRun::Failed {
            stderr,
            code,
        } => {
            assert_eq!(code, 2);
            assert!(
                stderr.starts_with("monochromatic-git-policy-cli: cannot start /nonexistent/git: "),
                "{stderr}"
            );
        }
        other => panic!("expected a start failure, got {other:?}"),
    }
    remove(root.as_path());
}

/// A settled creation from the main checkout runs Git,
/// copies its ignored state,
/// and keeps Git's status.
/// That is the ladder an add takes when the ZFS clone route declines it,
/// which this machine's checkout does
/// (`add_route_run_tests.rs`,
/// `this_machine_s_own_filesystem_keeps_the_ordinary_add`).
#[cfg(unix)]
#[test]
fn a_settled_creation_from_the_main_checkout_copies_its_ignored_state() {
    let root: PathBuf = fixture("forward-settled");
    let (main, common) = source(root.as_path());
    let topic: PathBuf = root.join("topic");
    let facts: CopyFacts = CopyFacts {
        identity: main_identity(main.as_path(), common.as_path()),
        common_dir: Some(common.clone()),
        creates: true,
        destination: Some(topic.clone()),
        add_plan: None,
        remove_plan: None,
        removal_target: None,
        removal_force: 0,
        removal_settings: Vec::new(),
        quiet: false,
    };
    let created: ForwardedRun = run_forwarded_git(
        Path::new(REAL_GIT),
        arguments(&[
            "-C",
            main.to_str().expect("utf8"),
            "worktree",
            "add",
            "--quiet",
            "-b",
            "topic",
            topic.to_str().expect("utf8"),
        ])
        .as_slice(),
        isolated_overlay().as_slice(),
        Some(&facts),
        &crate::removing_a_worktree_clone_and_settling_what_it_leaves::removing_a_clone_the_kernel_will_not_release::an_arm_that_ends_nothing::TheArmThatEndsNothing,
    );
    assert_eq!(created, ForwardedRun::Ran(0));
    assert_eq!(
        std::fs::read(topic.join(".cache/rules.txt")).expect("copied"),
        b"rules"
    );
    // Git's own failure keeps its status and copies nothing.
    let failed: ForwardedRun = run_forwarded_git(
        Path::new(REAL_GIT),
        arguments(&[
            "-C",
            main.to_str().expect("utf8"),
            "worktree",
            "add",
            "--quiet",
            "-b",
            "topic",
            root.join("again").to_str().expect("utf8"),
        ])
        .as_slice(),
        isolated_overlay().as_slice(),
        Some(&facts),
        &crate::removing_a_worktree_clone_and_settling_what_it_leaves::removing_a_clone_the_kernel_will_not_release::an_arm_that_ends_nothing::TheArmThatEndsNothing,
    );
    assert_eq!(failed, ForwardedRun::Ran(255));
    assert!(!root.join("again").exists());
    remove(root.as_path());
}

/// What:
///  The file's code alone,
///  its comment lines left out,
///  joined into one text with no whitespace at all.
/// Why:
///  A control over where a call stands must not read the words a doc comment spends on it,
///  and `rustfmt` breaks one call over other lines in this crate,
///  which a comparison of positions would otherwise count as another call.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const codeOnly = (text) => text.split('\n').filter((line) => !line.trimStart().startsWith('//')).join('\n').split(/\s+/).join('')
/// ```
fn the_code_of_a_file(text: &str) -> String {
    let mut code: Vec<&str> = Vec::new();
    for line in text.lines() {
        if line.trim_start().starts_with("//") {
            continue;
        }
        code.push(line);
    }
    let joined: String = code.join("\n");
    let words: Vec<&str> = joined.split_whitespace().collect();
    return words.join("");
}

/// What:
///  A route that answers a creating add ends the run,
///  so the settled run,
///  which builds the ladder and performs the separate ignored-file copy,
///  is reached only by an add the route declines.
/// Why:
///  A clone-filled worktree already carries the checkout's ignored files in its own tree,
///  and a second pass over them would copy what is there already.
///  The skip a successful clone fill owes the person is this order and nothing else.
///  The file is read rather than run because a served add needs a pool,
///  a mount and root,
///  which no host control can give it,
///  and because the claim is about where the calls stand.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const code = theCodeOfAFile(read('worktree_copy_forward.rs'));
/// const asked = code.indexOf('run_a_zfs_add(');
/// const answered = code.indexOf('returnServedAnswer::with_the_name_open(finished)');
/// const settled = code.indexOf('run_settled(');
/// expect(asked).toBeLessThan(answered);
/// expect(answered).toBeLessThan(settled);
/// expect(code.split('run_settled(').length - 1).toBe(1);
/// ```
#[test]
fn a_route_that_answers_ends_the_add_before_the_ladder_and_its_ignored_file_copy() {
    let code: String = the_code_of_a_file(include_str!("worktree_copy_forward.rs"));
    let asked: usize = code
        .find("run_a_zfs_add(")
        .expect("the served run asks the ZFS clone route first");
    let answered: usize = code
        .find("returnServedAnswer::with_the_name_open(finished)")
        .expect("an answered route is the whole answer of the run");
    let settled: usize = code
        .find("run_settled(")
        .expect("the settled run serves the add the route declines");
    assert!(
        asked < answered,
        "the route is asked before its answer is returned, so the answer is the route's own"
    );
    assert!(
        answered < settled,
        "the answered route returns before the settled run, so the ladder's separate ignored-file copy never runs for a clone fill"
    );
    assert_eq!(
        code.matches("run_settled(").count(),
        1,
        "the settled run starts in one place, which every add the route declines reaches and a clone fill never does"
    );
}

/// A settled run whose repository cannot be asked about again ends as an engine failure with the reason.
#[cfg(unix)]
#[test]
fn a_settled_run_that_cannot_ask_git_fails_with_the_reason() {
    let root: PathBuf = fixture("forward-unstartable");
    let (main, common) = source(root.as_path());
    git(main.as_path(), &["config", "user.name", "t"]);
    let facts: CopyFacts = CopyFacts {
        identity: main_identity(main.as_path(), common.as_path()),
        common_dir: Some(common.clone()),
        creates: true,
        destination: None,
        add_plan: None,
        remove_plan: None,
        removal_target: None,
        removal_force: 0,
        removal_settings: Vec::new(),
        quiet: false,
    };
    match run_forwarded_git(
        Path::new("/nonexistent/git"),
        arguments(&["worktree", "list"]).as_slice(),
        &[],
        Some(&facts),
        &crate::removing_a_worktree_clone_and_settling_what_it_leaves::removing_a_clone_the_kernel_will_not_release::an_arm_that_ends_nothing::TheArmThatEndsNothing,
    ) {
        ForwardedRun::Failed {
            stderr,
            code,
        } => {
            assert_eq!(code, 2);
            assert!(stderr.ends_with('\n'), "{stderr}");
            assert!(stderr.contains("/nonexistent/git"), "{stderr}");
        }
        other => panic!("expected a failure, got {other:?}"),
    }
    remove(root.as_path());
}

/// A forwarded removal stops the units of the worktree it removed:
/// the instance is the one the registration the removal deletes names,
/// and it is asked for only after the removal ended well.
#[cfg(unix)]
#[test]
fn a_forwarded_removal_asks_for_the_removed_worktrees_units_to_be_stopped() {
    let root: PathBuf = fixture("forward-removal-units");
    let (main, common) = source(root.as_path());
    git(
        main.as_path(),
        &["worktree", "add", "--quiet", "-b", "topic", "../wt"],
    );
    let worktree: PathBuf = std::fs::canonicalize(root.join("wt")).expect("canonical worktree");
    let registered: PathBuf =
        std::fs::canonicalize(common.join("worktrees/wt")).expect("registration");
    let facts: CopyFacts = CopyFacts {
        identity: main_identity(main.as_path(), common.as_path()),
        common_dir: Some(common.clone()),
        creates: false,
        destination: None,
        add_plan: None,
        remove_plan: Some(RemovePlan {
            target: worktree.clone(),
            operand: worktree.clone().into_os_string(),
            force: false,
        }),
        removal_target: Some(worktree.clone()),
        removal_force: 0,
        removal_settings: Vec::new(),
        quiet: false,
    };
    let asked: std::cell::RefCell<Vec<WorktreeAboutToGo>> = std::cell::RefCell::new(Vec::new());
    let finished: ForwardedRun = run_forwarded_git_with_its_own_steps(
        Path::new(REAL_GIT),
        arguments(&[
            "-C",
            main.to_str().expect("utf8"),
            "worktree",
            "remove",
            "--force",
            worktree.to_str().expect("utf8"),
        ])
        .as_slice(),
        isolated_overlay().as_slice(),
        Some(&facts),
        TheRunsOwnSteps {
            the_bound_slots_removal:
                &crate::extra_working_folders_for_one_project::copying_ignored_files_around_one_git_command::worktree_removal_of_a_bound_clone::the_removal_of_a_bound_clone,
            stop_units: &|about: &WorktreeAboutToGo| asked.borrow_mut().push(about.clone()),
        },
        &crate::removing_a_worktree_clone_and_settling_what_it_leaves::removing_a_clone_the_kernel_will_not_release::an_arm_that_ends_nothing::TheArmThatEndsNothing,
    );
    assert_eq!(
        finished,
        ForwardedRun::Ran(0),
        "the removal itself must end well"
    );
    assert!(!worktree.exists(), "the removal took the worktree");
    let stops: Vec<WorktreeAboutToGo> = asked.into_inner();
    assert_eq!(stops.len(), 1, "one removal, one stop");
    assert_eq!(stops[0].git_dir, registered);
    assert_eq!(
        stops[0].instance,
        crate::the_programs_a_machine_start_runs_and_the_dataset_it_reads::naming_the_commit_service_of_each_worktree_from_its_git_folder::the_name_a_worktrees_service_instance_answers_to::instance_of(
            registered.as_path()
        )
    );
    remove(root.as_path());
}

/// What:
///  A bound slot's removal that finished is a removal that ended well,
///  so the removed worktree's units are stopped and its shadow pool goes.
/// Why:
///  The alpha.53 read's L3:
///  the bound slot's removal answers `ForwardedRun::Failed` with `REMOVED_EXIT_CODE` even when it finished,
///  and the two steps after a removal were keyed to `Ran(0)` alone,
///  so a finished ZFS removal left its units running and its pool standing.
///  The removal here is the stand-in the step answers with,
///  and what it does to the worktree is Git's own removal,
///  so the registration the stop's instance names is gone exactly as a finished removal leaves it.
#[cfg(unix)]
#[test]
fn a_finished_bound_slots_removal_stops_its_units_and_takes_its_shadow_pool() {
    let root: PathBuf = fixture("forward-bound-removal-finished");
    let (main, common) = source(root.as_path());
    git(
        main.as_path(),
        &["worktree", "add", "--quiet", "-b", "topic", "../wt"],
    );
    let worktree: PathBuf = std::fs::canonicalize(root.join("wt")).expect("canonical worktree");
    let registered: PathBuf =
        std::fs::canonicalize(common.join("worktrees/wt")).expect("registration");
    let pool: PathBuf =
        crate::a_hidden_copy_of_git_data_for_preparing_commits::the_hidden_second_git_folder::shadow_pool::pool_root_for(common.as_path(), registered.as_path());
    let member: PathBuf = pool.join("member-left-by-the-fill");
    std::fs::create_dir_all(member.as_path()).expect("a finished member of the pool");
    let facts: CopyFacts = CopyFacts {
        identity: main_identity(main.as_path(), common.as_path()),
        common_dir: Some(common.clone()),
        creates: false,
        destination: None,
        add_plan: None,
        remove_plan: Some(RemovePlan {
            target: worktree.clone(),
            operand: worktree.clone().into_os_string(),
            force: false,
        }),
        removal_target: Some(worktree.clone()),
        removal_force: 0,
        removal_settings: Vec::new(),
        quiet: false,
    };
    let asked: std::cell::RefCell<Vec<WorktreeAboutToGo>> = std::cell::RefCell::new(Vec::new());
    // The removal a bound slot answers with: it takes the worktree and reports the status a finished one ends in.
    let the_finished_removal = |_request: &TheSlotRemoval<'_>| -> Option<BoundSlotRemovalAnswer> {
        git(
            main.as_path(),
            &[
                "worktree",
                "remove",
                "--force",
                worktree.to_str().expect("utf8"),
            ],
        );
        return Some(BoundSlotRemovalAnswer {
            stderr: String::from("the clone, its snapshots and its records are destroyed\n"),
            code: REMOVED_EXIT_CODE,
        });
    };
    let finished: ForwardedRun = run_forwarded_git_with_its_own_steps(
        Path::new(REAL_GIT),
        arguments(&[
            "-C",
            main.to_str().expect("utf8"),
            "worktree",
            "remove",
            worktree.to_str().expect("utf8"),
        ])
        .as_slice(),
        isolated_overlay().as_slice(),
        Some(&facts),
        TheRunsOwnSteps {
            the_bound_slots_removal: &the_finished_removal,
            stop_units: &|about: &WorktreeAboutToGo| asked.borrow_mut().push(about.clone()),
        },
        &crate::removing_a_worktree_clone_and_settling_what_it_leaves::removing_a_clone_the_kernel_will_not_release::an_arm_that_ends_nothing::TheArmThatEndsNothing,
    );
    match &finished {
        ForwardedRun::Failed {
            code,
            ..
        } => assert_eq!(
            *code, REMOVED_EXIT_CODE,
            "the removal reported that it finished"
        ),
        other => panic!("a finished removal's answer travels, not {other:?}"),
    }
    assert!(!worktree.exists(), "the removal took the worktree");
    let stops: Vec<WorktreeAboutToGo> = asked.into_inner();
    assert_eq!(stops.len(), 1, "one removal, one stop");
    assert_eq!(stops[0].git_dir, registered);
    assert!(
        !pool.exists(),
        "the pool of the worktree a finished removal took goes with it"
    );
    remove(root.as_path());
}

/// A forwarded removal takes the removed worktree's shadow pool with it:
/// the pool's name is the administrative directory the removal deletes,
/// so nothing can ever claim a member of it again,
/// and no other command of the repository looks at it.
/// Why:
///   A pool left behind holds up to `POOL_LIMIT` finished trees and the links of each,
/// and a repository that makes and removes worktrees accumulates them without bound.
#[cfg(unix)]
#[test]
fn a_forwarded_removal_takes_the_removed_worktrees_shadow_pool_with_it() {
    let root: PathBuf = fixture("forward-removal-pool");
    let (main, common) = source(root.as_path());
    git(
        main.as_path(),
        &["worktree", "add", "--quiet", "-b", "topic", "../wt"],
    );
    let worktree: PathBuf = std::fs::canonicalize(root.join("wt")).expect("canonical worktree");
    let registered: PathBuf =
        std::fs::canonicalize(common.join("worktrees/wt")).expect("registration");
    let pool: PathBuf =
        crate::a_hidden_copy_of_git_data_for_preparing_commits::the_hidden_second_git_folder::shadow_pool::pool_root_for(common.as_path(), registered.as_path());
    let member: PathBuf = pool.join("member-left-by-the-fill");
    std::fs::create_dir_all(member.as_path()).expect("a finished member of the pool");
    let facts: CopyFacts = CopyFacts {
        identity: main_identity(main.as_path(), common.as_path()),
        common_dir: Some(common.clone()),
        creates: false,
        destination: None,
        add_plan: None,
        remove_plan: Some(RemovePlan {
            target: worktree.clone(),
            operand: worktree.clone().into_os_string(),
            force: false,
        }),
        removal_target: Some(worktree.clone()),
        removal_force: 0,
        removal_settings: Vec::new(),
        quiet: false,
    };
    let finished: ForwardedRun = run_forwarded_git_with_its_own_steps(
        Path::new(REAL_GIT),
        arguments(&[
            "-C",
            main.to_str().expect("utf8"),
            "worktree",
            "remove",
            "--force",
            worktree.to_str().expect("utf8"),
        ])
        .as_slice(),
        isolated_overlay().as_slice(),
        Some(&facts),
        TheRunsOwnSteps {
            the_bound_slots_removal:
                &crate::extra_working_folders_for_one_project::copying_ignored_files_around_one_git_command::worktree_removal_of_a_bound_clone::the_removal_of_a_bound_clone,
            stop_units: &|_about: &WorktreeAboutToGo| {},
        },
        &crate::removing_a_worktree_clone_and_settling_what_it_leaves::removing_a_clone_the_kernel_will_not_release::an_arm_that_ends_nothing::TheArmThatEndsNothing,
    );
    assert_eq!(
        finished,
        ForwardedRun::Ran(0),
        "the removal itself must end well"
    );
    assert!(
        !member.exists(),
        "the pool of the removed worktree goes with it"
    );
    assert!(!pool.exists(), "and its folder too");
    remove(root.as_path());
}

/// What:
///  A ladder step that waits on the checkout's conversion filter is ended at its ceiling,
/// so the add returns instead of waiting for the filter.
/// Why:
///   The wiring is what this proves:
/// the `read-tree` of a rung and the fallback `git reset --hard` are started by the forwarded runner,
/// and a smudge filter that never answers must not hold the add (owner:
/// "nothing should ever wait forever or indefinitely").
/// The attribute selects a filter whose driver is not the standard LFS definition,
/// so `prepare_target` refuses the rung and the fallback checkout is the step that would run the filter,
/// and the `git-lfs` on the overlay's `PATH` waits longer than the ceiling.
/// The filter leaves evidence of entry and completion.
/// A permission error before it starts must fail the control.
/// The source is a subvolume root,
/// because no rung serves a source that is not one,
/// and the ceiling is shortened for this thread,
/// so the control ends in a moment.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// shortenCeiling(500); runForwardedGit(...); expect(smudgeStarted()).toBe(true); expect(smudgeFinished()).toBe(false);
/// ```
#[cfg(target_os = "linux")]
#[test]
fn btrfs_a_ladder_step_that_waits_on_a_filter_ends_at_its_ceiling() {
    use crate::linux_file_and_disk_calls::fast_copies_and_swaps_on_linux::btrfs_folder_copy_calls::subvolume_create_at;
    use crate::removing_a_worktree_clone_and_settling_what_it_leaves::proving_a_zfs_clone_may_be_removed::the_btrfs_fixture_root_a_run_states::btrfs_fixture;
    use crate::extra_working_folders_for_one_project::making_a_worktree_quickly::ladder_step_ceilings::CEILING_FOR_THIS_THREAD;
    use crate::extra_working_folders_for_one_project::making_a_worktree_quickly::worktree_ladder_test_support::{
        commit_all,
        tracked,
    };
    use std::time::Duration;
    let Some(root) = btrfs_fixture("forward-ladder-ceiling") else {
        return;
    };
    let source_root: PathBuf = root.join("main");
    subvolume_create_at(source_root.as_path()).expect("the source is a subvolume root");
    git(
        source_root.as_path(),
        &["init", "--quiet", "--initial-branch=main"],
    );
    tracked(source_root.as_path(), ".gitignore", b".cache/\n");
    tracked(
        source_root.as_path(),
        ".gitattributes",
        b"stored.txt filter=lfs\n",
    );
    tracked(source_root.as_path(), "stored.txt", b"one\n");
    commit_all(source_root.as_path(), "first");
    git(
        source_root.as_path(),
        &["checkout", "--quiet", "-b", "other"],
    );
    // A different length, so the aged file cannot pass for the committed one by size and time alone.
    tracked(source_root.as_path(), "stored.txt", b"two, longer\n");
    commit_all(source_root.as_path(), "second");
    git(source_root.as_path(), &["checkout", "--quiet", "main"]);
    let main: PathBuf = std::fs::canonicalize(source_root.as_path()).expect("canonical main");
    let common: PathBuf = main.join(".git");
    // A smudge filter that never answers, on the overlay's PATH, and a definition `prepare_target` refuses: the rung ends
    // and the fallback checkout runs it. The separate clean command uses cat.
    let filters: PathBuf = root.join("filters");
    std::fs::create_dir_all(filters.as_path()).expect("filter directory");
    monochromatic_disposable_test_folders::folders_child_processes_and_sinks_a_test_throws_away::fixture_executable::executable(
        filters.join("git-lfs").as_path(),
        b"#!/bin/sh\nprintf '%s' \"$1\" > \"$0.started\" || exit 1\nsleep 5\nprintf done > \"$0.finished\"\n",
    );
    git(main.as_path(), &["config", "filter.lfs.clean", "cat"]);
    git(
        main.as_path(),
        &["config", "filter.lfs.smudge", "git-lfs smudge -- %f"],
    );
    git(main.as_path(), &["config", "filter.lfs.required", "true"]);
    let topic: PathBuf = root.join("topic");
    let facts: CopyFacts = CopyFacts {
        identity: main_identity(main.as_path(), common.as_path()),
        common_dir: Some(common.clone()),
        creates: true,
        destination: Some(topic.clone()),
        add_plan: Some(AddPlan {
            destination: topic.clone(),
            insert_at: 4,
            quiet: true,
            target: None,
            checks_out_a_branch: false,
        }),
        remove_plan: None,
        removal_target: None,
        removal_force: 0,
        removal_settings: Vec::new(),
        quiet: false,
    };
    let mut overlay: Vec<(OsString, OsString)> = isolated_overlay();
    overlay.push((
        OsString::from("PATH"),
        OsString::from(format!("{}:/usr/bin:/bin", filters.display())),
    ));
    CEILING_FOR_THIS_THREAD.with(|slot: &std::cell::Cell<Option<Duration>>| {
        slot.set(Some(Duration::from_millis(500)))
    });
    let run: ForwardedRun = run_forwarded_git(
        Path::new(REAL_GIT),
        arguments(&[
            "-C",
            main.to_str().expect("utf8"),
            "worktree",
            "add",
            "--quiet",
            "-b",
            "topic",
            topic.to_str().expect("utf8"),
        ])
        .as_slice(),
        overlay.as_slice(),
        Some(&facts),
        &crate::removing_a_worktree_clone_and_settling_what_it_leaves::removing_a_clone_the_kernel_will_not_release::an_arm_that_ends_nothing::TheArmThatEndsNothing,
    );
    CEILING_FOR_THIS_THREAD.with(|slot: &std::cell::Cell<Option<Duration>>| slot.set(None));
    // A refused exec also leaves the checkout incomplete. Prove the filter
    // entered smudge and the ceiling stopped it before the end of its wait.
    assert_eq!(
        std::fs::read(filters.join("git-lfs.started")).expect("Git started the smudge filter"),
        b"smudge"
    );
    assert!(
        !filters.join("git-lfs.finished").exists(),
        "the filter returned before the step ended"
    );
    // Ended at its ceiling, the step cannot complete the add; waiting for the filter would have.
    assert_ne!(
        run,
        ForwardedRun::Ran(0),
        "a step ended at its ceiling cannot complete the add"
    );
    // A step ended at its ceiling leaves the registration Git made, without a checkout.
    assert!(
        !topic.join("stored.txt").exists(),
        "the add was not completed"
    );
    remove(root.as_path());
}

/// What:
///  The person's own `git read-tree --reset -u` is forwarded without a ceiling,
/// even though a ladder's `read-tree` has one.
/// Why:
///   The ceiling is for the steps the wrapper starts itself,
/// and native Git gives the person's own command no bound:
/// a conversion filter that takes minutes is the person's own work,
/// and ending their Git would leave a partial checkout and an `index.lock` behind.
/// The ceiling for this thread is zero,
/// so a step that consulted it would end at once,
/// and the person's command must still complete.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// shortenCeiling(0); const run = runForwardedGit({ args: ['-C', linked, 'read-tree', '--reset', '-u', 'HEAD'], facts }); expect(run).toEqual({ exitCode: 0 })
/// ```
#[test]
fn a_persons_own_read_tree_is_not_ended_at_the_ladder_ceiling() {
    use crate::extra_working_folders_for_one_project::making_a_worktree_quickly::ladder_step_ceilings::CEILING_FOR_THIS_THREAD;
    use std::time::Duration;
    let root: PathBuf = fixture("forward-person-read-tree");
    let (main, common) = source(root.as_path());
    std::fs::write(main.join("kept.txt"), b"kept\n").expect("a tracked file");
    git(main.as_path(), &["add", "--all"]);
    git(main.as_path(), &["commit", "--quiet", "--message=first"]);
    let made: PathBuf = root.join("linked");
    git(
        main.as_path(),
        &[
            "worktree",
            "add",
            "--quiet",
            "-b",
            "linked",
            made.to_str().expect("utf8"),
        ],
    );
    let linked: PathBuf = std::fs::canonicalize(made.as_path()).expect("canonical linked");
    let facts: CopyFacts = CopyFacts {
        identity: WorktreeIdentity::LinkedWorktree {
            common_dir: common.clone(),
            git_dir: common.join("worktrees/linked"),
            worktree_root: linked.clone(),
        },
        common_dir: Some(common.clone()),
        creates: false,
        destination: None,
        add_plan: None,
        remove_plan: None,
        removal_target: None,
        removal_force: 0,
        removal_settings: Vec::new(),
        quiet: false,
    };
    CEILING_FOR_THIS_THREAD
        .with(|slot: &std::cell::Cell<Option<Duration>>| slot.set(Some(Duration::ZERO)));
    let run: ForwardedRun = run_forwarded_git(
        Path::new(REAL_GIT),
        arguments(&[
            "-C",
            linked.to_str().expect("utf8"),
            "read-tree",
            "--reset",
            "-u",
            "HEAD",
        ])
        .as_slice(),
        isolated_overlay().as_slice(),
        Some(&facts),
        &crate::removing_a_worktree_clone_and_settling_what_it_leaves::removing_a_clone_the_kernel_will_not_release::an_arm_that_ends_nothing::TheArmThatEndsNothing,
    );
    CEILING_FOR_THIS_THREAD.with(|slot: &std::cell::Cell<Option<Duration>>| slot.set(None));
    assert_eq!(
        run,
        ForwardedRun::Ran(0),
        "the person's own read-tree runs to its end"
    );
    assert!(
        linked.join("kept.txt").is_file(),
        "its checkout wrote the file"
    );
    remove(root.as_path());
}

/// What:
///  The step a stopped run names reaches a shell as the words it ran,
/// whatever the person's path holds.
/// Why:
///   The line says the step did not finish and names it so a person can run it again;
/// a path holding a space,
/// a `$` or a backquote has to arrive as one word and with nothing expanded.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// expect(wordsOf(['-C', '/work/$bucket/a b', 'read-tree'])).toBe("-C '/work/$bucket/a b' read-tree")
/// ```
#[test]
fn a_stopped_step_is_named_as_the_shell_reads_it() {
    let words: Vec<OsString> = vec![
        OsString::from("-C"),
        OsString::from("/work/$bucket/a b"),
        OsString::from("read-tree"),
    ];
    let printed: String = words_of(words.as_slice());
    // What: `Command::new` builds the shell that prints the words back, which is the reader the claim is about.
    // Why:  the words are right when a real shell reads them as three, so only a started `bash` proves it.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const command = commandOf('bash').args(['-c', `printf '%s|' ${printed}`]).stdin('ignore');
    // ```
    let mut command: std::process::Command = std::process::Command::new("bash");
    command
        .arg("-c")
        .arg(format!("printf '%s|' {printed}"))
        .stdin(std::process::Stdio::null());
    // What: `output_of_within_bound` runs the shell and ends it at `CHILD_TEST_DEADLINE`.
    // Why:  the bytes the shell wrote are what the control asserts on, and a shell that never answers must fail here.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const read = outputOfWithinBound(command, CHILD_TEST_DEADLINE);   // throws at the ceiling
    // ```
    let read: std::process::Output =
        output_of_within_bound(&mut command, CHILD_TEST_DEADLINE).expect("start bash");
    assert_eq!(
        String::from_utf8_lossy(&read.stdout),
        "-C|/work/$bucket/a b|read-tree|",
        "the shell reads the three words, unexpanded: {printed}"
    );
}

/// What:
///  Nothing the leave-out set aside survives in the new worktree of a snapshot,
/// even when the target commit stops ignoring the place the trash lived,
/// so another command's stage container cannot be staged from it.
/// Why:
///   The trash held the directories the leave-out moved out of the snapshot,
/// another command's stage container with its credentials among them,
/// and it sat inside the new worktree.
/// A commit that no longer ignores that path makes it untracked there,
/// so `git add --all` stages another command's state.
/// The source has uncommitted changes,
/// so the dirty restore the review's sequence ran is part of this control.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// await runForwardedGit(['-C', main, 'worktree', 'add', '-b', 'topic', topic, 'later'], facts);
/// expect(existsSync(join(topic, '.claude/cli-git-trash'))).toBe(false);
/// await git(topic, ['add', '--all']); expect(staged(topic).filter((p) => p.startsWith('.claude/'))).toEqual([]);
/// ```
#[cfg(target_os = "linux")]
#[test]
fn btrfs_a_snapshot_leaves_nothing_left_out_in_the_new_worktree() {
    use crate::linux_file_and_disk_calls::fast_copies_and_swaps_on_linux::btrfs_folder_copy_calls::subvolume_create_at;
    use crate::removing_a_worktree_clone_and_settling_what_it_leaves::proving_a_zfs_clone_may_be_removed::the_btrfs_fixture_root_a_run_states::btrfs_fixture;
    use crate::waits_logs_names_and_checksums_used_everywhere::the_failure_and_the_item_names_of_ignored_file_copies::worktree_copy_stage_prefix::STAGE_PREFIX;
    let Some(root) = btrfs_fixture("forward-trash-not-carried") else {
        return;
    };
    let source_root: PathBuf = root.join("main");
    subvolume_create_at(source_root.as_path()).expect("the source is a subvolume root");
    git(
        source_root.as_path(),
        &["init", "--quiet", "--initial-branch=main"],
    );
    let ignore_with: &[u8] = b".claude/\nnode_modules/\n";
    let ignore_without: &[u8] = b"node_modules/\n";
    std::fs::write(source_root.join(".gitignore"), ignore_with)
        .expect("the ignore rule that hides the trash");
    std::fs::write(source_root.join("tracked.txt"), b"one\n").expect("a tracked file");
    git(source_root.as_path(), &["add", "."]);
    git(
        source_root.as_path(),
        &["commit", "--quiet", "--message=one"],
    );
    // The target commit stops ignoring `.claude/`, which is the place the trash is made in.
    git(
        source_root.as_path(),
        &["checkout", "--quiet", "-b", "later"],
    );
    std::fs::write(source_root.join(".gitignore"), ignore_without)
        .expect("the ignore rule removed");
    git(source_root.as_path(), &["add", ".gitignore"]);
    git(
        source_root.as_path(),
        &["commit", "--quiet", "--message=two"],
    );
    git(source_root.as_path(), &["checkout", "--quiet", "main"]);
    // A command that works at once needs the ignored state, and another command's stage is filling its own beside it.
    std::fs::create_dir_all(source_root.join("node_modules/pkg")).expect("ignored state");
    std::fs::write(source_root.join("node_modules/pkg/index.js"), b"module\n")
        .expect("ignored state");
    let container: String =
        format!(".claude/worktrees/{STAGE_PREFIX}8f14e45fceea167a5a36dedd4bea2543");
    std::fs::create_dir_all(source_root.join(container.as_str()).join("payload"))
        .expect("the other command's stage");
    std::fs::write(
        source_root
            .join(container.as_str())
            .join("payload/credentials"),
        b"another worktree's token\n",
    )
    .expect("its credentials");
    // An uncommitted change, so the dirty restore runs before the proof.
    std::fs::write(source_root.join("tracked.txt"), b"one, edited\n").expect("an edit");
    let main: PathBuf = std::fs::canonicalize(source_root.as_path()).expect("canonical main");
    let topic: PathBuf = root.join("topic");
    let facts: CopyFacts = CopyFacts {
        identity: main_identity(main.as_path(), main.join(".git").as_path()),
        common_dir: Some(main.join(".git")),
        creates: true,
        destination: Some(topic.clone()),
        add_plan: Some(crate::running_the_real_git_program::the_repository_locations_and_worktree_command_plans_of_one_command::worktree_command_facts::AddPlan {
            destination: topic.clone(),
            insert_at: 4,
            quiet: true,
            target: None,
            checks_out_a_branch: false,
        }),
        remove_plan: None,
        removal_target: None,
        removal_force: 0,
        removal_settings: Vec::new(),
        quiet: false,
    };
    let made: ForwardedRun = run_forwarded_git(
        Path::new(REAL_GIT),
        arguments(&[
            "-C",
            main.to_str().expect("utf8"),
            "worktree",
            "add",
            "--quiet",
            "-b",
            "topic",
            topic.to_str().expect("utf8"),
            "later",
        ])
        .as_slice(),
        isolated_overlay().as_slice(),
        Some(&facts),
        &crate::removing_a_worktree_clone_and_settling_what_it_leaves::removing_a_clone_the_kernel_will_not_release::an_arm_that_ends_nothing::TheArmThatEndsNothing,
    );
    assert_eq!(made, ForwardedRun::Ran(0), "the add ran");
    // The positive control on the rung: the record of the add's steps names the leave-out, which only a snapshot runs.
    let timing: String = std::fs::read_to_string(
        main.join(".git")
            .join(crate::waits_logs_names_and_checksums_used_everywhere::recording_where_worktree_add_spent_its_time::where_worktree_add_spent_its_time::ADD_TIMING_FILE),
    )
    .expect("the add's timing record");
    assert!(
        timing.contains("\"prune\""),
        "the snapshot rung served this add, so a trash was made: {timing}"
    );
    assert!(
        topic.join("node_modules/pkg/index.js").is_file(),
        "the ignored state a new worktree needs is carried"
    );
    assert!(
        !topic.join(container.as_str()).exists(),
        "the other command's stage container is not in the new worktree"
    );
    // The trash may stand in the new worktree until the commit service empties it: what must not happen is that the
    //  person's next `git add --all` stages any of it, which the repository's own exclude line is what prevents here.
    //  The target commit does not ignore `.claude/`, so anything still there would be staged without that line.
    assert!(
        std::fs::symlink_metadata(
            topic.join(crate::linux_file_and_disk_calls::the_names_a_trash_shares_and_the_manifest_it_records::the_names_and_the_manifest_of_the_trash::TRASH_PARENT)
        )
        .is_ok(),
        "the trash stands until the service empties it, so the exclusion below is what keeps it out of the index"
    );
    git(topic.as_path(), &["add", "--all"]);
    let staged: String =
        String::from_utf8(git(topic.as_path(), &["diff", "--cached", "--name-only"]).stdout)
            .expect("utf8");
    assert!(
        !staged.lines().any(|path: &str| {
            return path.starts_with(".claude/");
        }),
        "nothing of another command's state is staged: {staged}"
    );
    assert!(
        !topic.join("tracked.txt").is_file()
            || std::fs::read(topic.join("tracked.txt")).expect("tracked") != b"one, edited\n",
        "the person's uncommitted edit stays in the source"
    );
    remove(root.as_path());
}

/// What:
///  A removal Git performed whose worktree a program of this wrapper fills again after the walk ends
///  with the folder gone,
///  and says nothing new.
/// Why:
///  The promise of issue 6298 is one sentence and it holds on every route:
///  a removal that reports success reports a folder that is gone.
///  The folder that comes back is made by the step the run takes after a removal ended well,
///  which is where a writer of this wrapper lands when it is still writing,
///  so the writer stands there at every run of this control and never twice in eight.
#[cfg(unix)]
#[test]
fn a_folder_a_writer_fills_after_gits_own_removal_is_taken_again_and_the_command_finishes() {
    let root: PathBuf = fixture("forward-removal-folder-back");
    let (main, common) = source(root.as_path());
    git(
        main.as_path(),
        &["worktree", "add", "--quiet", "-b", "topic", "../wt"],
    );
    let worktree: PathBuf = std::fs::canonicalize(root.join("wt")).expect("canonical worktree");
    let facts: CopyFacts = CopyFacts {
        identity: main_identity(main.as_path(), common.as_path()),
        common_dir: Some(common.clone()),
        creates: false,
        destination: None,
        add_plan: None,
        remove_plan: Some(RemovePlan {
            target: worktree.clone(),
            operand: worktree.clone().into_os_string(),
            force: true,
        }),
        removal_target: Some(worktree.clone()),
        removal_force: 1,
        removal_settings: Vec::new(),
        quiet: false,
    };
    // What: the journal the copy leaves before its first entry, naming `node_modules` as a root it
    //       copies there.
    // Why:  the folder the writer fills is this program's own leftovers only when a record of this
    //       program says so, and the journal is that record.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // await aCopyLeavesItsJournal({ commonDir: common, destinationRoot: worktree, selectedRoots: ['node_modules'] });
    // ```
    crate::extra_working_folders_for_one_project::copying_ignored_files_into_a_stage::a_copy_journal_a_control_writes::a_copy_leaves_its_journal(
        common.as_path(),
        worktree.as_path(),
        &[b"node_modules"],
    );
    let written: PathBuf = worktree.clone();
    let finished: ForwardedRun = run_forwarded_git_with_its_own_steps(
        Path::new(REAL_GIT),
        arguments(&[
            "-C",
            main.to_str().expect("utf8"),
            "worktree",
            "remove",
            "--force",
            worktree.to_str().expect("utf8"),
        ])
        .as_slice(),
        isolated_overlay().as_slice(),
        Some(&facts),
        TheRunsOwnSteps {
            the_bound_slots_removal:
                &crate::extra_working_folders_for_one_project::copying_ignored_files_around_one_git_command::worktree_removal_of_a_bound_clone::the_removal_of_a_bound_clone,
            // The writer of this wrapper lands here: the step after a removal ended well is where a command
            // that is still filling the worktree writes, and it stands here at every run.
            stop_units: &|_about: &WorktreeAboutToGo| {
                let store: PathBuf = written.join("node_modules/.pnpm-store/v11/files");
                std::fs::create_dir_all(store.as_path()).expect("the directories a writer makes");
                std::fs::write(store.join("blob"), b"the bytes an install was writing\n")
                    .expect("a file the writer left");
            },
        },
        &crate::removing_a_worktree_clone_and_settling_what_it_leaves::removing_a_clone_the_kernel_will_not_release::an_arm_that_ends_nothing::TheArmThatEndsNothing,
    );
    assert_eq!(
        finished,
        ForwardedRun::Ran(0),
        "a removal whose folder was taken again finished"
    );
    assert!(
        !worktree.exists(),
        "the folder the writer made is gone, so the removal reports a folder that is gone"
    );
    remove(root.as_path());
}

/// What:
///  A folder that a writer fills after Git's own removal and that this removal may not take makes the
///  command fail with the one line that names it and the command that ends it.
/// Why:
///  A removal that cannot finish says so;
///  a folder that stands there with the registration gone leaves
///  nothing that could remove it but the person's own command,
///  and a success would send them to a `git worktree add` that answers only that the path exists.
#[cfg(unix)]
#[test]
fn a_folder_this_removal_may_not_take_after_gits_own_removal_fails_the_command_with_its_line() {
    let root: PathBuf = fixture("forward-removal-folder-stays");
    let (main, common) = source(root.as_path());
    git(
        main.as_path(),
        &["worktree", "add", "--quiet", "-b", "topic", "../wt"],
    );
    let worktree: PathBuf = std::fs::canonicalize(root.join("wt")).expect("canonical worktree");
    let facts: CopyFacts = CopyFacts {
        identity: main_identity(main.as_path(), common.as_path()),
        common_dir: Some(common.clone()),
        creates: false,
        destination: None,
        add_plan: None,
        remove_plan: Some(RemovePlan {
            target: worktree.clone(),
            operand: worktree.clone().into_os_string(),
            force: true,
        }),
        removal_target: Some(worktree.clone()),
        removal_force: 1,
        removal_settings: Vec::new(),
        quiet: false,
    };
    let written: PathBuf = worktree.clone();
    let finished: ForwardedRun = run_forwarded_git_with_its_own_steps(
        Path::new(REAL_GIT),
        arguments(&[
            "-C",
            main.to_str().expect("utf8"),
            "worktree",
            "remove",
            "--force",
            worktree.to_str().expect("utf8"),
        ])
        .as_slice(),
        isolated_overlay().as_slice(),
        Some(&facts),
        TheRunsOwnSteps {
            the_bound_slots_removal:
                &crate::extra_working_folders_for_one_project::copying_ignored_files_around_one_git_command::worktree_removal_of_a_bound_clone::the_removal_of_a_bound_clone,
            stop_units: &|_about: &WorktreeAboutToGo| {
                // A link at the name is what this removal's walk refuses, so the folder stays and the words
                // have to say what met the removal there.
                std::os::unix::fs::symlink(written.join("elsewhere"), written.as_path())
                    .expect("a link at the name the removal freed");
            },
        },
        &crate::removing_a_worktree_clone_and_settling_what_it_leaves::removing_a_clone_the_kernel_will_not_release::an_arm_that_ends_nothing::TheArmThatEndsNothing,
    );
    match finished {
        ForwardedRun::Failed {
            stderr,
            code,
        } => {
            assert_ne!(code, 0, "a removal whose folder stands is not a success");
            assert!(
                stderr.contains(worktree.to_str().expect("utf8")),
                "the line names the folder: {stderr}"
            );
            assert!(
                stderr.contains("rm --recursive --"),
                "the line names the command that ends it: {stderr}"
            );
        }
        other => panic!("a folder that stands at the name is not a finished removal: {other:?}"),
    }
    let _removed = std::fs::remove_file(worktree.as_path());
    remove(root.as_path());
}

/// What:
///  The facts a planner builds for a `git worktree remove` the wrapper serves,
///  whose worktree and registration the service's own removal took after that plan was made.
/// Why:
///  The state issue 6648 met is a window inside one command:
///  the plan resolved the worktree while it stood,
///  and the removal the commit service was already making finished before Git was started,
///  so the facts and the disk disagree at the moment the run answers.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const facts: CopyFacts = { ...removePlan: { target, operand, force: false }, removalTarget: target };
/// ```
fn removal_facts(
    main: &Path,
    common: &Path,
    worktree: &Path,
) -> CopyFacts {
    return CopyFacts {
        identity: main_identity(main, common),
        common_dir: Some(common.to_path_buf()),
        creates: false,
        destination: None,
        add_plan: None,
        remove_plan: Some(RemovePlan {
            target: worktree.to_path_buf(),
            operand: worktree.as_os_str().to_os_string(),
            force: false,
        }),
        removal_target: Some(worktree.to_path_buf()),
        removal_force: 0,
        removal_settings: Vec::new(),
        quiet: false,
    };
}

/// What:
///  The record the landed sweep writes when it hands one worktree's removal to the commit service,
///  written by the hand-over's own writer,
///  with the wake it would make answering that no service runs in this fixture.
/// Why:
///  The state issue 6648 met is one the service's own hand-over leaves:
///  a queued record,
///  a worktree and a registration the service's Git then removed,
///  so the control's state comes from the writer and not from a record this test spelled.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const record = handOverWorktreeRemoval({ repository, gitDir, target, registration }); // the record it queued
/// ```
fn a_removal_the_sweep_handed_over(
    common: &Path,
    worktree: &Path,
    registration: &Path,
) -> crate::a_hidden_copy_of_git_data_for_preparing_commits::keeping_the_queue_of_work_a_landed_commit_leaves::work_item_record::WorkItem{
    let context: GitContext = GitContext {
        real_git: PathBuf::from(REAL_GIT),
        overlay: isolated_overlay(),
        global_prefix: Vec::new(),
        common_dir: Some(common.to_path_buf()),
        step_record: CurrentStepRecord::nothing(),
    };
    return crate::extra_working_folders_for_one_project::removing_a_linked_worktree::worktree_remove_hand_over_queue_and_wake_hand_over::hand_over_worktree_removal(
        &context,
        common,
        worktree,
        registration,
        None,
        &|_context: &GitContext, _git_dir: &Path| {
            return Err(String::from("no commit service answers in a fixture"));
        },
    )
    .expect("the removal's own writer records the hand-over");
}

/// What:
///  A stand-in Git that writes the words it was started with into `marker` and answers nothing else.
/// Why:
///  A removal whose worktree is gone already must not start Git at all,
///  and a marker this test reads proves the start never happened,
///  where a status alone could not tell a Git that failed from one that never ran.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const [standIn, marker] = aGitThatRecordsItsStart(root); // `#!/bin/sh` writing `$*` into marker
/// ```
fn a_git_that_records_its_start(root: &Path) -> (PathBuf, PathBuf) {
    let marker: PathBuf = root.join("the-stand-in-git-was-started");
    let stand_in: PathBuf = root.join("stand-in-git");
    let script: String = format!(
        "#!/bin/sh\nprintf '%s\\n' \"$*\" > '{}'\nprintf 'fatal: the stand-in Git was started\\n' >&2\nexit 128\n",
        marker.display()
    );
    monochromatic_disposable_test_folders::folders_child_processes_and_sinks_a_test_throws_away::fixture_executable::executable(
        stand_in.as_path(),
        script.as_bytes(),
    );
    return (stand_in, marker);
}

/// What:
///  A `git worktree remove` whose worktree and registration the commit service took between this command's plan and
///  its answer reports success,
///  and Git is never started for it.
/// Why:
///  Issue 6648:
///  the removal happened,
///  and the command said it had not.
///  A second `git worktree remove`,
///  started by the same person,
///  found no working tree,
///  and failed the command with Git's `fatal: '<path>' is not a working tree`,
///  while the worktree was gone and Git's list no longer named it.
///  Nothing here can unprint a line Git wrote,
///  so the answer has to be made before Git is started:
///  the stand-in proves no Git ran,
///  and the status proves the command ended as a removal that happened.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// expect(runWrapped(['worktree', 'remove', target]).status).toBe(0); // and the stand-in Git never started
/// ```
#[cfg(unix)]
#[test]
fn a_removal_the_service_finished_before_git_ran_reports_success() {
    let root: PathBuf = fixture("forward-removal-finished-by-the-service");
    let (main, common) = source(root.as_path());
    git(
        main.as_path(),
        &["worktree", "add", "--quiet", "-b", "topic", "../wt"],
    );
    let worktree: PathBuf = std::fs::canonicalize(root.join("wt")).expect("canonical worktree");
    let registration: PathBuf =
        std::fs::canonicalize(common.join("worktrees/wt")).expect("registration");
    let facts: CopyFacts = removal_facts(main.as_path(), common.as_path(), worktree.as_path());
    let _record = a_removal_the_sweep_handed_over(
        common.as_path(),
        worktree.as_path(),
        registration.as_path(),
    );
    // The service's own removal: Git deletes every file of the worktree and then its registration.
    std::fs::remove_dir_all(worktree.as_path()).expect("the service took the worktree's files");
    std::fs::remove_dir_all(registration.as_path()).expect("the service took the registration");
    let (stand_in, marker) = a_git_that_records_its_start(root.as_path());
    let finished: ForwardedRun = run_forwarded_git_with_its_own_steps(
        stand_in.as_path(),
        arguments(&[
            "-C",
            main.to_str().expect("utf8"),
            "worktree",
            "remove",
            worktree.to_str().expect("utf8"),
        ])
        .as_slice(),
        isolated_overlay().as_slice(),
        Some(&facts),
        TheRunsOwnSteps {
            the_bound_slots_removal: &|_request: &TheSlotRemoval<'_>| {
                return Option::<BoundSlotRemovalAnswer>::None;
            },
            stop_units: &|_about: &WorktreeAboutToGo| {},
        },
        &crate::removing_a_worktree_clone_and_settling_what_it_leaves::removing_a_clone_the_kernel_will_not_release::an_arm_that_ends_nothing::TheArmThatEndsNothing,
    );
    assert_eq!(
        finished,
        ForwardedRun::Ran(0),
        "a removal whose worktree is gone already ended as the removal it was asked for"
    );
    assert!(
        !marker.exists(),
        "Git is never started for a removal that already happened"
    );
    assert!(!worktree.exists(), "the worktree is gone");
    assert!(!registration.exists(), "the registration is gone");
    remove(root.as_path());
}

/// What:
///  The ordinary case,
///  paired:
///  a removal whose worktree still stands still goes to Git and removes it.
/// Why:
///  The control above must not be able to pass by answering success for every removal:
///  a worktree that stands is removed with Git's own walk,
///  which is the one line that deletes what Git ignores and refuses what Git would keep.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// expect(await runWrapped(['worktree', 'remove', target])).toMatchObject({ status: 0 });
/// expect(existsSync(target)).toBe(false);
/// ```
#[cfg(unix)]
#[test]
fn a_removal_of_a_worktree_that_still_stands_still_goes_to_git() {
    let root: PathBuf = fixture("forward-removal-still-standing");
    let (main, common) = source(root.as_path());
    git(
        main.as_path(),
        &["worktree", "add", "--quiet", "-b", "topic", "../wt"],
    );
    let worktree: PathBuf = std::fs::canonicalize(root.join("wt")).expect("canonical worktree");
    let registration: PathBuf =
        std::fs::canonicalize(common.join("worktrees/wt")).expect("registration");
    let facts: CopyFacts = removal_facts(main.as_path(), common.as_path(), worktree.as_path());
    let finished: ForwardedRun = run_forwarded_git_with_its_own_steps(
        Path::new(REAL_GIT),
        arguments(&[
            "-C",
            main.to_str().expect("utf8"),
            "worktree",
            "remove",
            worktree.to_str().expect("utf8"),
        ])
        .as_slice(),
        isolated_overlay().as_slice(),
        Some(&facts),
        TheRunsOwnSteps {
            the_bound_slots_removal: &|_request: &TheSlotRemoval<'_>| {
                return Option::<BoundSlotRemovalAnswer>::None;
            },
            stop_units: &|_about: &WorktreeAboutToGo| {},
        },
        &crate::removing_a_worktree_clone_and_settling_what_it_leaves::removing_a_clone_the_kernel_will_not_release::an_arm_that_ends_nothing::TheArmThatEndsNothing,
    );
    assert_eq!(finished, ForwardedRun::Ran(0), "Git removed the worktree");
    assert!(!worktree.exists(), "the worktree is gone");
    assert!(!registration.exists(), "the registration is gone");
    remove(root.as_path());
}

/// What:
///  A typed `git worktree remove` that Git performs names the ignored entries it takes in
///  the repository's deletion log before Git starts.
/// Why:
///  The owner's answer of 2026-11-12 is that ignored files deleted by a removal are logged,
///  and an ordinary directory on ZFS is removed by Git rather than by this program's destroy,
///  so the delegated path writes the same record as the wrapper-managed route.
///  The line is written before Git runs,
///  so it names the entry even when Git deletes it.
#[cfg(unix)]
#[test]
fn a_typed_removal_git_performs_records_the_ignored_entries_it_takes() {
    let root: PathBuf = fixture("forward-removal-delegated-deletions");
    let main: PathBuf = repository(root.as_path(), "main");
    std::fs::write(main.join(".gitignore"), b".env\n").expect("the ignore rule");
    std::fs::write(main.join("tracked.txt"), b"tracked\n").expect("a tracked file");
    git(main.as_path(), &["add", "--", ".gitignore", "tracked.txt"]);
    git(main.as_path(), &["commit", "--quiet", "--message=tracked"]);
    git(
        main.as_path(),
        &["worktree", "add", "--quiet", "-b", "topic", "../wt"],
    );
    let worktree: PathBuf = std::fs::canonicalize(root.join("wt")).expect("canonical worktree");
    let common: PathBuf = std::fs::canonicalize(main.join(".git")).expect("common");
    std::fs::write(worktree.join(".env"), b"SECRET=1\n").expect("an ignored file");
    let facts: CopyFacts = removal_facts(main.as_path(), common.as_path(), worktree.as_path());
    let finished: ForwardedRun = run_forwarded_git_with_its_own_steps(
        Path::new(REAL_GIT),
        arguments(&[
            "-C",
            main.to_str().expect("utf8"),
            "worktree",
            "remove",
            worktree.to_str().expect("utf8"),
        ])
        .as_slice(),
        isolated_overlay().as_slice(),
        Some(&facts),
        TheRunsOwnSteps {
            the_bound_slots_removal: &|_request: &TheSlotRemoval<'_>| {
                return Option::<BoundSlotRemovalAnswer>::None;
            },
            stop_units: &|_about: &WorktreeAboutToGo| {},
        },
        &crate::removing_a_worktree_clone_and_settling_what_it_leaves::removing_a_clone_the_kernel_will_not_release::an_arm_that_ends_nothing::TheArmThatEndsNothing,
    );
    assert_eq!(finished, ForwardedRun::Ran(0), "Git removed the worktree");
    assert!(!worktree.exists(), "the worktree is gone");
    let log: PathBuf = common.join(
        crate::extra_working_folders_for_one_project::removing_a_linked_worktree::worktree_removal_deletions::DELETIONS_LOG,
    );
    let written: String = std::fs::read_to_string(log.as_path())
        .expect("the delegated removal names the ignored entries it took");
    assert!(
        written.contains("\"takes\":\".env\""),
        "the record names the ignored file Git deleted: {written}"
    );
    assert_eq!(
        written.lines().count(),
        1,
        "the delegated removal writes one line for the one ignored entry: {written}"
    );
    remove(root.as_path());
}

/// What:
///  A typed `git worktree remove` that Git performs names an ignored directory and the tips
///  of a nested repository's branches before Git deletes them.
/// Why:
///  The owner's nested-repository answer of 2026-11-15 says the nested repository goes with the
///  worktree and its deletion is logged,
///  and the delegated path must write those lines as the wrapper-managed route does.
#[cfg(unix)]
#[test]
fn a_typed_removal_git_performs_records_a_nested_repository_it_takes() {
    let root: PathBuf = fixture("forward-removal-delegated-nested-repository");
    let main: PathBuf = repository(root.as_path(), "main");
    std::fs::write(main.join(".gitignore"), b"nested/\n").expect("the ignore rule");
    std::fs::write(main.join("tracked.txt"), b"tracked\n").expect("a tracked file");
    git(main.as_path(), &["add", "--", ".gitignore", "tracked.txt"]);
    git(main.as_path(), &["commit", "--quiet", "--message=tracked"]);
    git(
        main.as_path(),
        &["worktree", "add", "--quiet", "-b", "topic", "../wt"],
    );
    let worktree: PathBuf = std::fs::canonicalize(root.join("wt")).expect("canonical worktree");
    let common: PathBuf = std::fs::canonicalize(main.join(".git")).expect("common");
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
    let tip: String = String::from_utf8(git(nested.as_path(), &["rev-parse", "HEAD"]).stdout)
        .expect("the object the nested branch names")
        .trim()
        .to_string();
    let facts: CopyFacts = removal_facts(main.as_path(), common.as_path(), worktree.as_path());
    let finished: ForwardedRun = run_forwarded_git_with_its_own_steps(
        Path::new(REAL_GIT),
        arguments(&[
            "-C",
            main.to_str().expect("utf8"),
            "worktree",
            "remove",
            worktree.to_str().expect("utf8"),
        ])
        .as_slice(),
        isolated_overlay().as_slice(),
        Some(&facts),
        TheRunsOwnSteps {
            the_bound_slots_removal: &|_request: &TheSlotRemoval<'_>| {
                return Option::<BoundSlotRemovalAnswer>::None;
            },
            stop_units: &|_about: &WorktreeAboutToGo| {},
        },
        &crate::removing_a_worktree_clone_and_settling_what_it_leaves::removing_a_clone_the_kernel_will_not_release::an_arm_that_ends_nothing::TheArmThatEndsNothing,
    );
    assert_eq!(finished, ForwardedRun::Ran(0), "Git removed the worktree");
    assert!(
        !nested.exists(),
        "the nested repository went with the worktree"
    );
    let log: PathBuf = common.join(
        crate::extra_working_folders_for_one_project::removing_a_linked_worktree::worktree_removal_deletions::DELETIONS_LOG,
    );
    let written: String = std::fs::read_to_string(log.as_path())
        .expect("the delegated removal names the ignored directory and its branches");
    let lines: Vec<&str> = written.lines().collect();
    assert_eq!(
        lines.len(),
        2,
        "the delegated removal writes one entry line and one branch line: {written}"
    );
    let entry_at: usize = lines
        .iter()
        .position(|line: &&str| return line.contains("\"takes\":\"nested/\""))
        .expect("the record names the ignored directory Git deleted");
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
        "the directory entry is named before the tips of its branches: {written}"
    );
    remove(root.as_path());
}

/// What:
///  A typed removal of a dirty worktree stays Git's refusal,
///  keeps the files,
///  and names the ignored entry in the deletion record before Git starts.
/// Why:
///  The record is evidence of intent before deletion,
///  not proof the command succeeded,
///  so a refused attempt leaves it while Git's own sentence and status stay unchanged.
#[cfg(unix)]
#[test]
fn a_typed_removal_git_refuses_writes_the_record_before_git_decides() {
    let root: PathBuf = fixture("forward-removal-delegated-dirty");
    let main: PathBuf = repository(root.as_path(), "main");
    std::fs::write(main.join(".gitignore"), b".env\n").expect("the ignore rule");
    std::fs::write(main.join("tracked.txt"), b"tracked\n").expect("a tracked file");
    git(main.as_path(), &["add", "--", ".gitignore", "tracked.txt"]);
    git(main.as_path(), &["commit", "--quiet", "--message=tracked"]);
    git(
        main.as_path(),
        &["worktree", "add", "--quiet", "-b", "topic", "../wt"],
    );
    let worktree: PathBuf = std::fs::canonicalize(root.join("wt")).expect("canonical worktree");
    let common: PathBuf = std::fs::canonicalize(main.join(".git")).expect("common");
    std::fs::write(worktree.join(".env"), b"SECRET=1\n").expect("an ignored file");
    let notes: PathBuf = worktree.join("notes.txt");
    std::fs::write(notes.as_path(), b"what I was in the middle of\n")
        .expect("an untracked file Git refuses to delete");
    let facts: CopyFacts = removal_facts(main.as_path(), common.as_path(), worktree.as_path());
    let finished: ForwardedRun = run_forwarded_git_with_its_own_steps(
        Path::new(REAL_GIT),
        arguments(&[
            "-C",
            main.to_str().expect("utf8"),
            "worktree",
            "remove",
            worktree.to_str().expect("utf8"),
        ])
        .as_slice(),
        isolated_overlay().as_slice(),
        Some(&facts),
        TheRunsOwnSteps {
            the_bound_slots_removal: &|_request: &TheSlotRemoval<'_>| {
                return Option::<BoundSlotRemovalAnswer>::None;
            },
            stop_units: &|_about: &WorktreeAboutToGo| {},
        },
        &crate::removing_a_worktree_clone_and_settling_what_it_leaves::removing_a_clone_the_kernel_will_not_release::an_arm_that_ends_nothing::TheArmThatEndsNothing,
    );
    assert_eq!(
        finished,
        ForwardedRun::Ran(128),
        "Git's own refusal status is kept"
    );
    assert!(worktree.is_dir(), "the worktree stays");
    assert_eq!(
        std::fs::read(notes.as_path()).expect("the untracked file is still there"),
        b"what I was in the middle of\n"
    );
    let log: PathBuf = common.join(
        crate::extra_working_folders_for_one_project::removing_a_linked_worktree::worktree_removal_deletions::DELETIONS_LOG,
    );
    let written: String =
        std::fs::read_to_string(log.as_path()).expect("the record is written before Git refuses");
    assert!(
        written.contains("\"takes\":\".env\""),
        "the record names the ignored entry the attempt would have deleted: {written}"
    );
    assert_eq!(
        written.lines().count(),
        1,
        "the delegated refusal writes one line for the one ignored entry: {written}"
    );
    remove(root.as_path());
}

/// What:
///  A typed removal of a worktree a process is working in stays refused,
///  names the process,
///  and writes no deletion record because nothing was handed to Git.
/// Why:
///  The busy guard runs before the delegated path,
///  and the record is evidence of intent before a deletion rather than a record of a refusal.
#[cfg(unix)]
#[test]
fn a_typed_removal_of_a_busy_worktree_is_refused_without_a_deletion_record() {
    let root: PathBuf = fixture("forward-removal-delegated-busy");
    let main: PathBuf = repository(root.as_path(), "main");
    std::fs::write(main.join(".gitignore"), b".env\n").expect("the ignore rule");
    std::fs::write(main.join("tracked.txt"), b"tracked\n").expect("a tracked file");
    git(main.as_path(), &["add", "--", ".gitignore", "tracked.txt"]);
    git(main.as_path(), &["commit", "--quiet", "--message=tracked"]);
    git(
        main.as_path(),
        &["worktree", "add", "--quiet", "-b", "topic", "../wt"],
    );
    let worktree: PathBuf = std::fs::canonicalize(root.join("wt")).expect("canonical worktree");
    let common: PathBuf = std::fs::canonicalize(main.join(".git")).expect("common");
    let ignored: PathBuf = worktree.join(".env");
    std::fs::write(ignored.as_path(), b"SECRET=1\n").expect("an ignored file");
    let mut helper: std::process::Command = std::process::Command::new("sleep");
    helper.arg("60").current_dir(worktree.as_path());
    let mut child: std::process::Child =
        spawn_owned_quiet(&mut helper).expect("a helper standing in the worktree");
    let facts: CopyFacts = removal_facts(main.as_path(), common.as_path(), worktree.as_path());
    let finished: ForwardedRun = run_forwarded_git_with_its_own_steps(
        Path::new(REAL_GIT),
        arguments(&[
            "-C",
            main.to_str().expect("utf8"),
            "worktree",
            "remove",
            worktree.to_str().expect("utf8"),
        ])
        .as_slice(),
        isolated_overlay().as_slice(),
        Some(&facts),
        TheRunsOwnSteps {
            the_bound_slots_removal: &|_request: &TheSlotRemoval<'_>| {
                return Option::<BoundSlotRemovalAnswer>::None;
            },
            stop_units: &|_about: &WorktreeAboutToGo| {},
        },
        &crate::removing_a_worktree_clone_and_settling_what_it_leaves::removing_a_clone_the_kernel_will_not_release::an_arm_that_ends_nothing::TheArmThatEndsNothing,
    );
    let ForwardedRun::Failed {
        stderr,
        code,
    } = finished
    else {
        panic!("a busy worktree is refused, and this run answered {finished:?}");
    };
    assert_eq!(
        code,
        crate::converting_the_main_checkout::subvolume_command::REFUSED_EXIT_CODE,
        "the refusal keeps the wrapper's refusal status: {stderr}"
    );
    assert!(
        stderr.contains(format!("process {} is working in it", child.id()).as_str()),
        "the refusal names the process working in the worktree: {stderr}"
    );
    assert!(
        ignored.is_file(),
        "the ignored file stays with the refused worktree"
    );
    let log: PathBuf = common.join(
        crate::extra_working_folders_for_one_project::removing_a_linked_worktree::worktree_removal_deletions::DELETIONS_LOG,
    );
    assert!(
        !log.exists(),
        "a removal refused before delegation writes no deletion record"
    );
    let _ended = child.kill();
    let _reaped = monochromatic_starting_and_watching_programs::holding_a_child_waiting_for_it_and_reading_an_open_file_through_it::child_waited_for_within_a_ceiling::wait_within(
        child,
        WAIT_FOR_A_HELPER_TO_END,
    );
    remove(root.as_path());
}

/// What:
///  A removal whose folder is gone while its registration still stands is still Git's,
///  which removes the registration.
/// Why:
///  Git's own `worktree remove` answers zero for that state and empties the registration,
///  so an answer made before Git would leave a registration naming nothing for ever.
///  This is the pair that keeps the reconciliation from firing on the absence of the folder alone.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// rmSync(target, { recursive: true });
/// expect((await runWrapped(['worktree', 'remove', target])).status).toBe(0);
/// expect(existsSync(registration)).toBe(false);
/// ```
#[cfg(unix)]
#[test]
fn a_registration_left_by_a_folder_that_is_gone_is_still_gits_to_remove() {
    let root: PathBuf = fixture("forward-removal-registration-left");
    let (main, common) = source(root.as_path());
    git(
        main.as_path(),
        &["worktree", "add", "--quiet", "-b", "topic", "../wt"],
    );
    let worktree: PathBuf = std::fs::canonicalize(root.join("wt")).expect("canonical worktree");
    let registration: PathBuf =
        std::fs::canonicalize(common.join("worktrees/wt")).expect("registration");
    let facts: CopyFacts = removal_facts(main.as_path(), common.as_path(), worktree.as_path());
    std::fs::remove_dir_all(worktree.as_path())
        .expect("the folder is gone, the registration stands");
    let finished: ForwardedRun = run_forwarded_git_with_its_own_steps(
        Path::new(REAL_GIT),
        arguments(&[
            "-C",
            main.to_str().expect("utf8"),
            "worktree",
            "remove",
            worktree.to_str().expect("utf8"),
        ])
        .as_slice(),
        isolated_overlay().as_slice(),
        Some(&facts),
        TheRunsOwnSteps {
            the_bound_slots_removal: &|_request: &TheSlotRemoval<'_>| {
                return Option::<BoundSlotRemovalAnswer>::None;
            },
            stop_units: &|_about: &WorktreeAboutToGo| {},
        },
        &crate::removing_a_worktree_clone_and_settling_what_it_leaves::removing_a_clone_the_kernel_will_not_release::an_arm_that_ends_nothing::TheArmThatEndsNothing,
    );
    assert_eq!(
        finished,
        ForwardedRun::Ran(0),
        "Git removed the registration"
    );
    assert!(
        !registration.exists(),
        "an answer made before Git would have left the registration standing"
    );
    remove(root.as_path());
}

/// What:
///  An unforced removal of a folder whose registration is gone is refused,
///  and the folder stays.
/// Why:
///  The folder may hold somebody's files,
///  and a folder that no registration names must not be read as a finished removal.
///  The refusal is this program's,
///  because it can name the command that goes on.
///  This is the control for the reconciliation's own conditions,
///  read one by one.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// expect((await runWrapped(['worktree', 'remove', folder])).stderr).toContain('git worktree remove --force');
/// ```
#[cfg(unix)]
#[test]
fn an_unforced_removal_of_a_folder_whose_registration_is_gone_is_refused() {
    let root: PathBuf = fixture("forward-removal-folder-without-registration");
    let (main, common) = source(root.as_path());
    git(
        main.as_path(),
        &["worktree", "add", "--quiet", "-b", "topic", "../wt"],
    );
    let worktree: PathBuf = std::fs::canonicalize(root.join("wt")).expect("canonical worktree");
    let registration: PathBuf =
        std::fs::canonicalize(common.join("worktrees/wt")).expect("registration");
    let facts: CopyFacts = removal_facts(main.as_path(), common.as_path(), worktree.as_path());
    // The registration goes, the folder stays.
    std::fs::remove_dir_all(registration.as_path()).expect("the registration is gone");
    let finished: ForwardedRun = run_forwarded_git_with_its_own_steps(
        Path::new(REAL_GIT),
        arguments(&[
            "-C",
            main.to_str().expect("utf8"),
            "worktree",
            "remove",
            worktree.to_str().expect("utf8"),
        ])
        .as_slice(),
        isolated_overlay().as_slice(),
        Some(&facts),
        TheRunsOwnSteps {
            the_bound_slots_removal: &|_request: &TheSlotRemoval<'_>| {
                return Option::<BoundSlotRemovalAnswer>::None;
            },
            stop_units: &|_about: &WorktreeAboutToGo| {},
        },
        &crate::removing_a_worktree_clone_and_settling_what_it_leaves::removing_a_clone_the_kernel_will_not_release::an_arm_that_ends_nothing::TheArmThatEndsNothing,
    );
    match finished {
        ForwardedRun::Failed {
            stderr,
            code,
        } => {
            assert_ne!(code, 0, "a folder no registration names is refused");
            assert!(
                stderr.contains("git worktree remove --force"),
                "the refusal names the command that goes on: {stderr}"
            );
        }
        other => panic!("the refusal is this program's, not {other:?}"),
    }
    assert!(worktree.exists(), "nothing removed the folder");
    remove(root.as_path());
}

/// What:
///  A removal spelling the wrapper does not serve is Git's own,
///  even when the path holds nothing.
/// Why:
///  `removal_target` is read for the bound-slot refusal in every spelling Git accepts,
///  and a directory that merely stands at the typed name is no worktree of this repository:
///  an answer made on that reading alone would call a typo a finished removal.
///  So Git is started,
///  and its own line is the answer.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const facts = { ...removePlan: undefined, removalTarget: elsewhere }; // `-f -f`, a form the route leaves to Git
/// expect(run(...)).not.toEqual({ kind: 'ran', code: 0 });
/// ```
#[cfg(unix)]
#[test]
fn a_removal_spelling_the_wrapper_does_not_serve_is_still_gits() {
    let root: PathBuf = fixture("forward-removal-unserved-spelling");
    let (main, common) = source(root.as_path());
    let elsewhere: PathBuf = root.join("a-folder-that-never-held-a-worktree");
    std::fs::create_dir_all(elsewhere.as_path()).expect("a folder");
    let facts: CopyFacts = CopyFacts {
        identity: main_identity(main.as_path(), common.as_path()),
        common_dir: Some(common.clone()),
        creates: false,
        destination: None,
        add_plan: None,
        remove_plan: None,
        removal_target: Some(elsewhere.clone()),
        removal_force: 2,
        removal_settings: Vec::new(),
        quiet: false,
    };
    // The folder goes between the plan and the answer, and nothing about it was ever a worktree.
    std::fs::remove_dir_all(elsewhere.as_path()).expect("the folder is gone");
    let (stand_in, marker) = a_git_that_records_its_start(root.as_path());
    let finished: ForwardedRun = run_forwarded_git_with_its_own_steps(
        stand_in.as_path(),
        arguments(&[
            "-C",
            main.to_str().expect("utf8"),
            "worktree",
            "remove",
            "-f",
            "-f",
            elsewhere.to_str().expect("utf8"),
        ])
        .as_slice(),
        isolated_overlay().as_slice(),
        Some(&facts),
        TheRunsOwnSteps {
            the_bound_slots_removal: &|_request: &TheSlotRemoval<'_>| {
                return Option::<BoundSlotRemovalAnswer>::None;
            },
            stop_units: &|_about: &WorktreeAboutToGo| {},
        },
        &crate::removing_a_worktree_clone_and_settling_what_it_leaves::removing_a_clone_the_kernel_will_not_release::an_arm_that_ends_nothing::TheArmThatEndsNothing,
    );
    assert!(
        marker.exists(),
        "Git decides a spelling the wrapper does not serve"
    );
    assert_ne!(
        finished,
        ForwardedRun::Ran(0),
        "a path that never held a worktree is no finished removal"
    );
    remove(root.as_path());
}

/// What:
///  The one line a removal that had already happened answers with names the worktree that is gone,
///  and says that this command removed nothing,
///  and what takes a landed worktree's removal.
/// Why:
///  The command answers success where the person asked for a removal,
///  so the line is the only thing that tells them this command's own walk of the worktree never ran.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const line = nothingLeftToRemoveNotice(target); // one line naming target
/// ```
#[cfg(unix)]
#[test]
fn a_removal_that_had_already_happened_says_so_in_one_line() {
    let target: &Path = Path::new(control_home("person", "repository/.claude/worktrees/topic"));
    let line: String =
        crate::what_happens_when_you_type_a_command::reading_a_typed_command_and_deciding_what_runs::worktree_removal_already_the_state::nothing_left_to_remove_notice(
            target,
        );
    assert_eq!(
        line.lines().count(),
        1,
        "one line, and it holds no newline of its own: {line}"
    );
    assert!(
        line.starts_with("monochromatic-git-policy-cli: nothing was removed here: "),
        "the line says this command removed nothing: {line}"
    );
    assert!(
        line.contains(target.to_str().expect("utf8")),
        "the line names the worktree that is gone: {line}"
    );
    assert!(
        line.contains(
            "the commit service of this repository removes a landed worktree in its own round"
        ),
        "the line says what takes a landed worktree's removal: {line}"
    );
}

/// What:
///  Let another Git finish a removal after the indicated read of the worktree and before that read returns.
/// Why:
///  The read succeeds on the worktree the command saw.
///  Only the next read finds it gone.
///  The stand-in takes the location from its own path,
///  so no fixture path is shell source.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const answer = runGit(args);
/// if (atTheRead(args) && registered()) removeWithAnotherGit();
/// return answer;
/// ```
#[cfg(target_os = "linux")]
fn git_that_finishes_the_removal_at_a_read(
    root: &Path,
    read: &str,
) -> PathBuf {
    let stand_in: PathBuf = root.join("git-finishing-a-removal");
    let program: String = format!(
        r#"#!/bin/sh
here=${{0%/*}}
"{REAL_GIT}" "$@"
answer=$?
case " $* " in
    *" {read} "*)
        if test -d "$here/main/.git/worktrees/wt" && test "$answer" = 0
        then
            "{REAL_GIT}" -C "$here/main" worktree remove -- ../wt || exit $?
        fi
        ;;
esac
exit "$answer"
"#
    );
    monochromatic_disposable_test_folders::folders_child_processes_and_sinks_a_test_throws_away::fixture_executable::executable(
        stand_in.as_path(),
        program.as_bytes(),
    );
    return stand_in;
}

/// What:
///  The service takes a worktree between the audit's reads and the decision about what Git should remove.
/// Why:
///  Starting the removal plan from a fresh lookup alone loses the registration the command already saw.
///  A fresh command after the same removal still has to reach Git.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// expect(planWhileAnotherGitFinishes()).toEqual(success);
/// expect(planAgain()).toForward();
/// ```
#[cfg(target_os = "linux")]
#[test]
fn a_removal_the_service_finished_during_the_audit_reports_success_only_once() {
    use crate::what_happens_when_you_type_a_command::reading_a_typed_command_and_deciding_what_runs::deciding_what_one_git_command_does_a_forwarded_command_is_planned::plan_with_real_git;
    use crate::what_happens_when_you_type_a_command::reading_a_typed_command_and_deciding_what_runs::the_decision_one_command_ends_in::Action;
    use crate::understanding_the_git_command_you_typed::the_control_words_policy_names_and_process_start_directory::start_directory::StartDirectory;
    use crate::extra_working_folders_for_one_project::reading_the_wrapper_words_out_of_one_invocation::wrapper_invocation::strip_wrapper_controls;
    let root: PathBuf = fixture("forward-removal-finished-during-audit");
    let (main, common) = source(root.as_path());
    git(
        main.as_path(),
        &["worktree", "add", "--quiet", "-b", "topic", "../wt"],
    );
    let worktree: PathBuf = std::fs::canonicalize(root.join("wt")).expect("canonical worktree");
    let registration: PathBuf = common.join("worktrees/wt");
    let stand_in: PathBuf = git_that_finishes_the_removal_at_a_read(root.as_path(), "status");
    let words: Vec<OsString> = arguments(&[
        "-C",
        main.to_str().expect("utf8"),
        "worktree",
        "remove",
        "--",
        "wt",
    ]);
    let plan = || {
        return plan_with_real_git(
            words.as_slice(),
            isolated_overlay().as_slice(),
            stand_in.clone(),
            words.clone(),
            &strip_wrapper_controls(words.as_slice()).layout,
            &StartDirectory::at(main.as_path()),
        );
    };
    let first: Action = plan();
    assert!(!registration.exists(), "the audit ran the other Git");
    assert!(!worktree.exists(), "the other Git removed the folder");
    let Action::Exit {
        code,
        stdout,
        stderr,
    } = first
    else {
        panic!("the first command saw the worktree and both names are gone: {first:?}");
    };
    assert_eq!(code, 0, "{stderr}");
    assert!(stdout.is_empty(), "{stdout}");
    assert!(stderr.contains("nothing was removed here"), "{stderr}");
    assert!(
        stderr.contains(worktree.to_str().expect("utf8")),
        "{stderr}"
    );
    let again: Action = plan();
    assert!(
        matches!(
            again,
            Action::Forward { .. } | Action::ForwardSettled { .. }
        ),
        "a fresh command never saw that worktree: {again:?}"
    );
    remove(root.as_path());
}

/// What:
///  The service finishes while the wrapper checks the objects a removal could strand.
/// Why:
///  A missing index after that check is no reason to advise force when both worktree and registration have gone.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// expect(runWhileAnotherGitFinishesAtTheObjectRead()).toExitWith(0);
/// ```
#[cfg(target_os = "linux")]
#[test]
fn a_removal_the_service_finished_during_the_proof_reports_success() {
    let root: PathBuf = fixture("forward-removal-finished-during-proof");
    let (main, common) = source(root.as_path());
    git(
        main.as_path(),
        &["worktree", "add", "--quiet", "-b", "topic", "../wt"],
    );
    let worktree: PathBuf = std::fs::canonicalize(root.join("wt")).expect("canonical worktree");
    let registration: PathBuf = common.join("worktrees/wt");
    let facts: CopyFacts = removal_facts(main.as_path(), common.as_path(), worktree.as_path());
    let stand_in: PathBuf =
        git_that_finishes_the_removal_at_a_read(root.as_path(), "rev-list --objects");
    let finished: ForwardedRun = run_forwarded_git_with_its_own_steps(
        stand_in.as_path(),
        arguments(&[
            "-C",
            main.to_str().expect("utf8"),
            "worktree",
            "remove",
            worktree.to_str().expect("utf8"),
        ])
        .as_slice(),
        isolated_overlay().as_slice(),
        Some(&facts),
        TheRunsOwnSteps {
            the_bound_slots_removal: &|_request: &TheSlotRemoval<'_>| {
                return Option::<BoundSlotRemovalAnswer>::None;
            },
            stop_units: &|_about: &WorktreeAboutToGo| {},
        },
        &crate::removing_a_worktree_clone_and_settling_what_it_leaves::removing_a_clone_the_kernel_will_not_release::an_arm_that_ends_nothing::TheArmThatEndsNothing,
    );
    assert!(!registration.exists(), "the proof ran the other Git");
    assert!(!worktree.exists(), "the other Git removed the folder");
    assert_eq!(finished, ForwardedRun::Ran(0));
    remove(root.as_path());
}
