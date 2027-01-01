//! What:
//!  Plans of invocations whose real Git comes from the commit service's record because `PATH` offers none.
//! Why:
//!  The coordinator picked this fallback under the owner's delegation,
//! open to the owner's veto
//!  (`doc/planning/cli-git-no-self-invocation.md`).
//! Its notice must lead the standard error of every plan that starts Git,
//! once per command,
//! and a stop must stay a stop when the record is unusable.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // const plan = planInvocation(['--version'], env, { ...inputs, path: '', serviceUnit });
//! // expect(plan.stderr.startsWith('monochromatic-git-policy-cli: no real Git follows this wrapper on PATH')).toBe(true);
//! ```
#![cfg(unix)]

/// The decision under test,
///  the fixtures shared with the other plan controls,
///  and the notice helper.
use super::plan_invocation;
use super::tests::{
    inputs,
    stopped,
    text,
};
use crate::what_happens_when_you_type_a_command::reading_a_typed_command_and_deciding_what_runs::the_decision_one_command_ends_in::{
    Action,
    with_leading_notice,
};
use crate::asking_the_commit_service_to_save_a_commit::choosing_which_git_each_start_runs::real_git::ResolutionInputs;
use crate::pushing_after_a_commit_and_pushing_by_hand::working_out_what_a_typed_push_would_send::typed_push_that_lost_a_race::STACKED_PUSH_MARKER;
use monochromatic_git_policy_test_fixtures::the_fixtures_a_git_policy_test_starts::git_fixtures_shared_by_the_controls::fixture;
use monochromatic_disposable_test_folders::folders_child_processes_and_sinks_a_test_throws_away::disposable_test_folders::{
    remove,
};
use monochromatic_git_policy_test_fixtures::the_fixtures_a_git_policy_test_starts::git_fixtures_shared_by_the_controls::REAL_GIT;
use std::ffi::OsString;
use std::path::{
    Path,
    PathBuf,
};

/// The words every notice of this fallback starts with.
const NOTICE_LEAD: &str = "monochromatic-git-policy-cli: no real Git follows this wrapper on PATH";

/// What:
///  Inputs whose `PATH` holds no Git and whose worktree's commit service recorded `git`
///  in the instance's own file beside its socket.
/// Why:
///  The image's real Git is outside `PATH`,
/// as in the reported case,
/// and only the record leads to it.
///  The record is the file the service writes when it starts
///  (`real_git_record.rs`,
///  `written_beside`),
///  named after the instance this worktree's Git directory gives,
///  so the fixture writes that file and not a text of this build's own.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const withRecord = (root, git) => ({ ...inputs(root), path: 'empty-directory', recordFolder: theRecordOf(root, git) });
/// ```
fn with_record(
    root: &Path,
    git: &Path,
) -> ResolutionInputs {
    let mut resolution: ResolutionInputs = inputs(root);
    resolution.path = OsString::from("empty-directory");
    // What: the worktree the command runs in, marked by the `.git` directory a record is found above.
    // Why:  the resolver reads the instance from that directory, because the one thing a fallback has not got is a real
    //       Git to ask which worktree this is.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // mkdirSync(join(root, '.git'), { recursive: true });
    // ```
    std::fs::create_dir_all(root.join(".git")).expect("a worktree's Git directory");
    let instance: String =
        crate::the_programs_a_machine_start_runs_and_the_dataset_it_reads::naming_the_commit_service_of_each_worktree_from_its_git_folder::the_name_a_worktrees_service_instance_answers_to::instance_of(
            root.join(".git").as_path(),
        );
    let folder: PathBuf = root.join(crate::what_the_wrapper_and_the_commit_helper_say_to_each_other::the_socket_paths_and_unit_names_of_one_service_instance::service_instance::SOCKET_DIRECTORY);
    std::fs::create_dir_all(folder.as_path())
        .expect("the folder this worktree's service files sit in");
    let record: PathBuf =
        crate::asking_the_commit_service_to_save_a_commit::choosing_which_git_each_start_runs::real_git_record::record_file(folder.as_path(), instance.as_str());
    crate::asking_the_commit_service_to_save_a_commit::choosing_which_git_each_start_runs::real_git_record::write_recorded_git(record.as_path(), git)
        .expect("the record");
    resolution.record_folder = Some(folder);
    return resolution;
}

/// The standard-error text of a plan that carries one.
fn stderr_of(action: &Action) -> &str {
    return match action {
        Action::Forward {
            stderr,
            ..
        }
        | Action::ForwardAnnounced {
            stderr,
            ..
        }
        | Action::ForwardCoordinated {
            stderr,
            ..
        }
        | Action::ForwardSettled {
            stderr,
            ..
        }
        | Action::ForwardPush {
            stderr,
            ..
        }
        | Action::ForwardRemoval {
            stderr,
            ..
        }
        | Action::Exit {
            stderr,
            ..
        } => stderr.as_str(),
        // The explanation is bytes, and every plan this control asks for spells text, so it is read back as text.
        Action::ExitBytes {
            stderr,
            ..
        } => std::str::from_utf8(stderr).expect("an explanation of text paths"),
    };
}

/// A version query,
/// a plain forward and an announced help each start the recorded Git and lead with the notice.
#[test]
fn a_recorded_real_git_is_planned_with_the_notice_leading_standard_error() {
    let root: PathBuf = fixture("entry-fallback");
    let resolution: ResolutionInputs = with_record(root.as_path(), Path::new(REAL_GIT));
    for arguments in [vec!["--version"], vec!["--exec-path"], vec!["--help"]] {
        let plan: Action = plan_invocation(text(&arguments).as_slice(), &[], &resolution);
        match &plan {
            Action::Forward {
                real_git,
                ..
            }
            | Action::ForwardAnnounced {
                real_git,
                ..
            } => {
                assert_eq!(real_git, Path::new(REAL_GIT), "{arguments:?}");
            }
            other => panic!("{arguments:?} plans a start of the recorded Git, not {other:?}"),
        }
        let said: &str = stderr_of(&plan);
        assert!(said.starts_with(NOTICE_LEAD), "{arguments:?}: {said}");
        assert_eq!(
            said.matches(NOTICE_LEAD).count(),
            1,
            "{arguments:?}: once: {said}"
        );
    }
    remove(root.as_path());
}

/// A plan made for the merge push of an integrated race,
///  which carries the stacking marker,
///  gives no second notice:
///  the plan of the push it came from has given it.
#[test]
fn the_planned_merge_push_of_a_stacked_push_does_not_repeat_the_notice() {
    let root: PathBuf = fixture("entry-fallback-stacked");
    let resolution: ResolutionInputs = with_record(root.as_path(), Path::new(REAL_GIT));
    let environment: Vec<(OsString, OsString)> =
        vec![(OsString::from(STACKED_PUSH_MARKER), OsString::from("1"))];
    let plan: Action = plan_invocation(
        text(&["--version"]).as_slice(),
        environment.as_slice(),
        &resolution,
    );
    assert!(
        !stderr_of(&plan).contains(NOTICE_LEAD),
        "{}",
        stderr_of(&plan)
    );
    remove(root.as_path());
}

/// A management command that needs Git gives the same notice,
///  and one that needs none gives none.
#[test]
fn management_commands_give_the_notice_only_when_they_resolve_git() {
    let root: PathBuf = fixture("entry-fallback-management");
    let resolution: ResolutionInputs = with_record(root.as_path(), Path::new(REAL_GIT));
    let in_root: Vec<&str> = vec!["-C", root.to_str().expect("a text path")];
    let mut status: Vec<&str> = in_root.clone();
    status.extend(["monochromatic-git-policy-cli", "service", "status"]);
    let status_plan: Action = plan_invocation(text(&status).as_slice(), &[], &resolution);
    assert!(
        stderr_of(&status_plan).starts_with(NOTICE_LEAD),
        "{}",
        stderr_of(&status_plan)
    );
    let help_plan: Action = plan_invocation(
        text(&["monochromatic-git-policy-cli", "--help"]).as_slice(),
        &[],
        &resolution,
    );
    assert!(
        !stderr_of(&help_plan).contains(NOTICE_LEAD),
        "{}",
        stderr_of(&help_plan)
    );
    remove(root.as_path());
}

/// A record naming a file that is not there leaves the stop,
///  with the record named and no notice.
#[test]
fn an_unusable_record_leaves_the_stop() {
    let root: PathBuf = fixture("entry-fallback-refused");
    let resolution: ResolutionInputs = with_record(root.as_path(), root.join("gone/git").as_path());
    let plan: Action = plan_invocation(text(&["--version"]).as_slice(), &[], &resolution);
    let said: String = stopped(plan);
    assert!(said.contains("recorded in"), "{said}");
    assert!(!said.contains(NOTICE_LEAD), "{said}");
    remove(root.as_path());
}

/// The notice goes in front of what an action already says,
///  and no notice leaves the action as it was.
#[test]
fn a_leading_notice_precedes_the_action_text_and_none_changes_nothing() {
    let exit: Action = Action::Exit {
        code: 3,
        stdout: String::from("out\n"),
        stderr: String::from("err\n"),
    };
    let unchanged: Action = with_leading_notice(exit, None);
    assert_eq!(stderr_of(&unchanged), "err\n");
    let noticed: Action = with_leading_notice(unchanged, Some("notice\n"));
    assert_eq!(stderr_of(&noticed), "notice\nerr\n");
    match noticed {
        Action::Exit {
            code,
            stdout,
            ..
        } => {
            assert_eq!(code, 3);
            assert_eq!(stdout, "out\n");
        }
        other => panic!("an exit stays an exit: {other:?}"),
    }
}
