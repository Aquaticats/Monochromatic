//! Controls for the stop of a worktree that has no route to the commit service:
//! an unreachable Git directory says so,
//! a session that names no place of its own names the place it needs,
//! and a program that is not a file is named as the program it is,
//! with no sentence about a service manager anywhere.

use super::*;
use monochromatic_git_policy_test_fixtures::the_fixtures_a_git_policy_test_starts::git_fixtures_shared_by_the_controls::fixture;
use monochromatic_disposable_test_folders::folders_child_processes_and_sinks_a_test_throws_away::disposable_test_folders::{
    remove,
};
use std::path::PathBuf;

/// A Git directory that cannot be resolved is named with its cause,
/// and the message does not say the machine has no way to start a service.
#[test]
fn an_unreachable_git_directory_is_named_as_the_cause() {
    let root: PathBuf = fixture("route-refusal-unreachable");
    let git_dir: PathBuf = root.join("absent/.git");
    let TransactionStop::Message(text) =
        refusal_without_route(NoRoute::GitDirectoryUnresolvable, git_dir.as_path(), None)
    else {
        panic!("a message expected")
    };
    assert!(text.contains(git_dir.to_string_lossy().as_ref()), "{text}");
    assert!(text.contains("cannot be resolved"), "{text}");
    assert!(
        !text.contains(
            crate::waits_logs_names_and_checksums_used_everywhere::the_checked_message_values_and_the_commands_a_failure_gives::service_messages_what_a_failure_gives_a_person::LINGER_COMMAND
        ),
        "the account's manager is no part of this cause: {text}"
    );
    remove(root.as_path());
}

/// What:
///  A session that names neither a runtime directory nor a home has its own sentence,
///  which names the two places a person can give the command and never a service manager.
/// Why:
///  The round ended the state that named a manager a person had to turn on,
///  because the wrapper starts the server itself:
///  a place to listen in is the one thing such a session lacks,
///  and a sentence about user services would send a person to a switch that changes nothing.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// expect(stopOf(refusalWithoutRoute({ kind: 'no-runtime-directory' }, gitDir))).toContain('XDG_RUNTIME_DIR')
/// ```
#[test]
fn a_session_with_no_place_of_its_own_is_told_which_places_it_needs() {
    let root: PathBuf = fixture("route-refusal-no-place");
    let git_dir: PathBuf = root.join("repo/.git");
    std::fs::create_dir_all(git_dir.as_path()).expect("git directory");
    let TransactionStop::Message(words) =
        refusal_without_route(NoRoute::NoRuntimeDirectory, git_dir.as_path(), None)
    else {
        panic!("a message expected")
    };
    assert!(words.contains("XDG_RUNTIME_DIR"), "{words}");
    assert!(words.contains("home directory"), "{words}");
    assert!(words.contains("this commit was not made"), "{words}");
    assert!(
        !words.contains(
            crate::waits_logs_names_and_checksums_used_everywhere::the_checked_message_values_and_the_commands_a_failure_gives::service_messages_what_a_failure_gives_a_person::LINGER_COMMAND
        ),
        "no service manager is named, because the wrapper needs none: {words}"
    );
    remove(root.as_path());
}

/// What:
///  A program that is not a file that can be started is named as that program,
///  and the sentence says what to do about it.
/// Why:
///  A wrapper that was deleted,
///  replaced or copied to a path that is not a file must not be read as an account without user services:
///  the person has to run the program the install left,
///  and the sentence names it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// expect(stopOf(refusalWithoutRoute({ kind: 'program-is-no-file' }, gitDir, '/gone/wrapper'))).toContain('/gone/wrapper')
/// ```
#[test]
fn a_program_that_is_not_a_file_is_named() {
    let root: PathBuf = fixture("route-refusal-no-program");
    let git_dir: PathBuf = root.join("repo/.git");
    std::fs::create_dir_all(git_dir.as_path()).expect("git directory");
    let absent: &Path = Path::new("/gone/monochromatic-git-policy-cli");
    let TransactionStop::Message(words) =
        refusal_without_route(NoRoute::ProgramIsNoFile, git_dir.as_path(), Some(absent))
    else {
        panic!("a message expected")
    };
    assert!(words.contains(absent.to_string_lossy().as_ref()), "{words}");
    assert!(words.contains("this commit was not made"), "{words}");
    assert!(
        !words.contains(
            crate::waits_logs_names_and_checksums_used_everywhere::the_checked_message_values_and_the_commands_a_failure_gives::service_messages_what_a_failure_gives_a_person::LINGER_COMMAND
        ),
        "no service manager is named, because the wrapper needs none: {words}"
    );
    // A process that remembered no program at all says that instead of naming an empty path.
    let TransactionStop::Message(nameless) =
        refusal_without_route(NoRoute::ProgramIsNoFile, git_dir.as_path(), None)
    else {
        panic!("a message expected")
    };
    assert!(nameless.contains("no program was remembered"), "{nameless}");
    remove(root.as_path());
}
