#![cfg(unix)]

//! What:
//!  Controls on the two spellings of the management command word.
//! Why:
//!  The owner renamed `git monochromatic-git-policy-cli <command>` to `git monochromatic-git-policy-cli <command>` and decided the earlier
//!  spelling "still works,
//! with a one-line notice":
//! the same behaviour for every command,
//! and exactly one line more on standard error that names the new spelling.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! expect(plan(['cli-git', 'doctor'])).toEqual(withNotice(plan(['monochromatic-git-policy-cli', 'doctor'])));
//! ```

use super::tests::{
    inputs,
    text,
};
/// The planner and the notice under test.
use super::{
    EARLIER_COMMAND_WORD_NOTICE,
    MANAGEMENT_COMMAND,
    plan_invocation,
    plan_invocation_with_sections,
};
use crate::waits_logs_names_and_checksums_used_everywhere::every_name_this_program_answers_to_and_keeps_on_disk::wrapper_names_old_and_new::COMMAND_WORD;
use crate::what_happens_when_you_type_a_command::reading_a_typed_command_and_deciding_what_runs::the_decision_one_command_ends_in::{
    Action,
    with_leading_notice,
};
use crate::extra_working_folders_for_one_project::reading_the_wrapper_words_out_of_one_invocation::management_arguments::MANAGEMENT_HELP;
use crate::asking_the_commit_service_to_save_a_commit::choosing_which_git_each_start_runs::real_git::ResolutionInputs;
/// What:
///  `CheckoutViewpoint` is the repository view a doctor section receives,
///  and `TheDoctorsSections` is the four host-section readings the doctor report appends.
/// Why:
///  The executable reads them from this machine,
///  and the command-word control hands both spellings fixture sections that read one state of the test's own.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { type CheckoutViewpoint, type TheDoctorsSections } from '../extra_working_folders_for_one_project/running_the_doctor_command_and_deciding_its_exit_status/doctor.ts';
/// ```
use crate::extra_working_folders_for_one_project::running_the_doctor_command_and_deciding_its_exit_status::doctor::{
    CheckoutViewpoint,
    TheDoctorsSections,
    no_another_home_service_section,
};
use crate::the_real_git_and_the_stand_ins_a_control_starts::git_fixtures_shared_by_the_controls::fixture;
use monochromatic_disposable_test_folders::folders_child_processes_and_sinks_a_test_throws_away::disposable_test_folders::{
    remove,
};
use crate::the_real_git_and_the_stand_ins_a_control_starts::git_fixtures_shared_by_the_controls::fixture_repository_makers::repository;
use std::ffi::OsString;
use std::path::{
    Path,
    PathBuf,
};

/// Every management command the help lists,
///  with the options that make it harmless in an empty repository.
const MANAGEMENT_COMMANDS: &[&[&str]] = &[
    &["--help"],
    &["-h"],
    &["doctor"],
    &["check", "--all"],
    &["fix", "--all"],
    &["check"],
    &["trust"],
    &["untrust"],
    &["status"],
    &["service", "status"],
    &["migrate-to-subvolume", "--help"],
    &["convert-worktree-to-subvolume", "--help"],
    &["migrate-to-subvolume", "--dry-run", "--no-such-option"],
    &["no-such-command"],
];

/// The arguments of one invocation:
///  the repository directory,
///  the command word,
///  then the command.
fn invocation_with(
    directory: &Path,
    word: &str,
    command: &[&str],
) -> Vec<OsString> {
    let mut arguments: Vec<OsString> = vec![
        OsString::from("-C"),
        directory.as_os_str().to_os_string(),
        OsString::from(word),
    ];
    arguments.extend(text(command));
    return arguments;
}

/// The program's own name for the command is the crate's name,
///  and the earlier word is the one the notice retires.
#[test]
fn the_management_word_is_the_crate_name_and_the_earlier_word_is_named() {
    assert_eq!(MANAGEMENT_COMMAND, "monochromatic-git-policy-cli");
    assert_eq!(COMMAND_WORD.earlier, "cli-git");
}

/// What:
///  The four doctor host-section texts one fixture state fixes for both spellings.
/// Why:
///  Both doctor answers read these texts from the test's own fixture state,
///  never this machine's filesystem,
///  ZFS pool or worktree registrations,
///  so a worktree added or removed on the computer cannot move one answer.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type DoctorFixtureState = { filesystem: string; route: string; owedIndexRecords: string; worktreePlace: string };
/// ```
struct DoctorFixtureState {
    filesystem: String,
    route: String,
    owed_index_records: String,
    worktree_place: String,
}

/// What:
///  Write one fixture state under `root` and read it once into the four section texts.
/// Why:
///  The route section lists a directory's entries,
///  so another process adding or removing entries while the control runs changes no later read of this snapshot.
///  The texts stand in for the doctor's host sections and are not captures;
///  the control compares only the command word's answer around them.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function doctorFixtureState(root: string): DoctorFixtureState {
///   mkdirSync(join(root, 'doctor-host-state/route-entries'), { recursive: true });
///   writeFileSync(join(root, 'doctor-host-state/route-entries/worktree-one'), '');
///   writeFileSync(join(root, 'doctor-host-state/route-entries/worktree-two'), '');
///   return { filesystem: 'fixture filesystem section\n', route: 'fixture zfs route section: worktree-one, worktree-two\n', owedIndexRecords: 'fixture owed index records section\n', worktreePlace: 'fixture worktree-place section\n' };
/// }
/// ```
fn doctor_fixture_state(root: &Path) -> DoctorFixtureState {
    // What: the fixture folder holding the state both doctor answers read.
    // Why:  A folder of this test's own keeps the control's state off this machine's places.
    let state: PathBuf = root.join("doctor-host-state");
    // What: the route state's folder, whose entries the route section names.
    // Why:  Another process can add or remove entries here without moving the snapshot this control took.
    let entries: PathBuf = state.join("route-entries");
    std::fs::create_dir_all(entries.as_path()).expect("the doctor fixture state's folder");
    std::fs::write(entries.join("worktree-one"), b"").expect("one route fixture entry");
    std::fs::write(entries.join("worktree-two"), b"").expect("another route fixture entry");
    // What: the three text files holding the other host sections.
    // Why:  Each section reads one fixture file of its own, so no machine path is opened.
    let filesystem_path: PathBuf = state.join("filesystem.txt");
    let owed_path: PathBuf = state.join("owed-index-records.txt");
    let worktree_place_path: PathBuf = state.join("worktree-place.txt");
    std::fs::write(filesystem_path.as_path(), b"fixture filesystem section\n")
        .expect("the filesystem fixture section");
    std::fs::write(owed_path.as_path(), b"fixture owed index records section\n")
        .expect("the owed index records fixture section");
    std::fs::write(
        worktree_place_path.as_path(),
        b"fixture worktree-place section\n",
    )
    .expect("the worktree-place fixture section");
    // What: the route entries' names, collected once before either spelling answers.
    // Why:  Sorting them makes the text stable, and reading them once makes both answers read one state.
    let mut names: Vec<String> = Vec::new();
    for entry in std::fs::read_dir(entries.as_path()).expect("the route state folder") {
        let named = entry.expect("a route state entry");
        names.push(named.file_name().to_string_lossy().into_owned());
    }
    names.sort();
    // What: the four texts this fixture state fixes for the whole control.
    // Why:  Both doctor answers copy these strings, so a later change to the folder cannot split them.
    return DoctorFixtureState {
        filesystem: std::fs::read_to_string(filesystem_path.as_path())
            .expect("the filesystem fixture section"),
        route: format!("fixture zfs route section: {}\n", names.join(", ")),
        owed_index_records: std::fs::read_to_string(owed_path.as_path())
            .expect("the owed index records fixture section"),
        worktree_place: std::fs::read_to_string(worktree_place_path.as_path())
            .expect("the worktree-place fixture section"),
    };
}

/// The new word answers every command exactly as the earlier word does,
///  and the earlier word adds one notice line before the same output;
///  both doctor answers read the fixture state this control made,
///  once.
#[test]
fn the_earlier_word_does_the_same_as_the_new_word_plus_one_notice_for_every_command() {
    let root: PathBuf = fixture("command-word-every-command");
    let repo: PathBuf = repository(root.as_path(), "repo");
    let resolution: ResolutionInputs = inputs(root.as_path());
    // What: the four fixture section texts, read once before either spelling plans its doctor answer.
    // Why:  One snapshot handed to both spellings is the one state both doctor answers read.
    let state: DoctorFixtureState = doctor_fixture_state(root.as_path());
    // What: the four borrowed section functions the doctor report calls with its checkout viewpoint.
    // Why:  `TheDoctorsSections` holds references to functions, so each closure is bound to a name that outlives the section value.
    let filesystem_section =
        |_: &CheckoutViewpoint<'_>| -> String { return state.filesystem.clone() };
    let route_section = |_: &CheckoutViewpoint<'_>| -> String { return state.route.clone() };
    let failed_work_section = |_: &CheckoutViewpoint<'_>| -> String { return String::new() };
    let owed_index_records_section =
        |_: &CheckoutViewpoint<'_>| -> String { return state.owed_index_records.clone() };
    let worktree_place_section =
        |_: &CheckoutViewpoint<'_>| -> String { return state.worktree_place.clone() };
    // What: the four sections both spellings receive, all from the test's fixture state.
    // Why:  Handing one value to both plans stops the computer's own host facts from reaching either answer.
    let sections: TheDoctorsSections<'_> = TheDoctorsSections {
        filesystem: &filesystem_section,
        route: &route_section,
        owed_index_records: &owed_index_records_section,
        failed_work: &failed_work_section,
        worktree_place: &worktree_place_section,
        another_home_service: &no_another_home_service_section,
    };
    for &command in MANAGEMENT_COMMANDS {
        let current: Action = plan_invocation_with_sections(
            invocation_with(repo.as_path(), COMMAND_WORD.current, command).as_slice(),
            &[],
            &resolution,
            &sections,
        );
        let earlier: Action = plan_invocation_with_sections(
            invocation_with(repo.as_path(), COMMAND_WORD.earlier, command).as_slice(),
            &[],
            &resolution,
            &sections,
        );
        // What: the answer's standard error, whichever of the two exit shapes it is in.
        // Why:  a command that only finishes hands back bytes, which the entry writes as bytes, so the doctor's
        //       answer is `ExitBytes` where the other management commands still say text.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const said = 'stdout' in current ? current.stderr : new TextDecoder().decode(current.stderr);
        // ```
        let said: String = match &current {
            Action::Exit {
                stderr,
                ..
            } => stderr.clone(),
            Action::ExitBytes {
                stderr,
                ..
            } => String::from_utf8_lossy(stderr.as_slice()).into_owned(),
            other => panic!(
                "the management namespace is answered by the wrapper: {command:?}: {other:?}"
            ),
        };
        assert!(
            !said.contains(EARLIER_COMMAND_WORD_NOTICE),
            "the new word gives no notice: {command:?}: {said}"
        );
        assert_eq!(
            earlier,
            with_leading_notice(current, Some(EARLIER_COMMAND_WORD_NOTICE)),
            "{command:?}"
        );
    }
    remove(root.as_path());
}

/// The notice is one line,
///  names the new spelling and the earlier one,
///  and ends with a line feed.
#[test]
fn the_notice_is_one_line_that_names_both_spellings() {
    assert_eq!(
        EARLIER_COMMAND_WORD_NOTICE.matches('\n').count(),
        1,
        "{EARLIER_COMMAND_WORD_NOTICE:?}"
    );
    assert!(EARLIER_COMMAND_WORD_NOTICE.ends_with('\n'));
    assert!(
        EARLIER_COMMAND_WORD_NOTICE.contains(&format!("git {}", COMMAND_WORD.current)),
        "{EARLIER_COMMAND_WORD_NOTICE}"
    );
    assert!(
        EARLIER_COMMAND_WORD_NOTICE.contains(&format!("git {}", COMMAND_WORD.earlier)),
        "{EARLIER_COMMAND_WORD_NOTICE}"
    );
}

/// Help through either word shows the same text,
///  and that text spells the command with the new word only.
#[test]
fn help_names_the_new_word_only() {
    let root: PathBuf = fixture("command-word-help");
    let resolution: ResolutionInputs = inputs(root.as_path());
    for word in [COMMAND_WORD.current, COMMAND_WORD.earlier] {
        match plan_invocation(text(&[word, "--help"]).as_slice(), &[], &resolution) {
            Action::Exit {
                code,
                stdout,
                ..
            } => {
                assert_eq!(code, 0);
                assert_eq!(stdout, MANAGEMENT_HELP);
            }
            other => panic!("help is answered by the wrapper: {other:?}"),
        }
    }
    assert!(MANAGEMENT_HELP.contains(&format!("git {} <command>", COMMAND_WORD.current)));
    assert!(
        !MANAGEMENT_HELP.contains(&format!("git {} ", COMMAND_WORD.earlier)),
        "{MANAGEMENT_HELP}"
    );
    remove(root.as_path());
}

/// Global options before the word and wrapper controls before it do not hide either spelling.
#[test]
fn global_options_do_not_hide_either_word() {
    let root: PathBuf = fixture("command-word-globals");
    let resolution: ResolutionInputs = inputs(root.as_path());
    for word in [COMMAND_WORD.current, COMMAND_WORD.earlier] {
        for before in [
            vec!["--no-pager"],
            vec!["-c", "a.b=c"],
            vec!["--cli-git-keep-going"],
        ] {
            let mut arguments: Vec<&str> = before;
            arguments.push(word);
            arguments.push("--help");
            match plan_invocation(text(arguments.as_slice()).as_slice(), &[], &resolution) {
                Action::Exit {
                    code,
                    stdout,
                    ..
                } => {
                    assert_eq!(
                        (code, stdout.as_str()),
                        (0, MANAGEMENT_HELP),
                        "{arguments:?}"
                    );
                }
                other => panic!("{arguments:?} must be answered by the wrapper: {other:?}"),
            }
        }
    }
    remove(root.as_path());
}

/// A word that merely starts with either spelling is a Git command and is forwarded,
///  not taken for the management word.
#[test]
fn a_longer_word_is_not_the_management_word() {
    let root: PathBuf = fixture("command-word-prefix");
    let resolution: ResolutionInputs = inputs(root.as_path());
    for word in [
        "monochromatic-git-policy-cli-x",
        "cli-git-x",
        "cli-gi",
        "monochromatic-git-policy-cl",
    ] {
        let planned: Action = plan_invocation(
            text(&["-C", ".", word, "--help"]).as_slice(),
            &[],
            &resolution,
        );
        assert!(
            !matches!(&planned, Action::Exit { stdout, .. } if stdout == MANAGEMENT_HELP),
            "{word}: {planned:?}"
        );
    }
    remove(root.as_path());
}
