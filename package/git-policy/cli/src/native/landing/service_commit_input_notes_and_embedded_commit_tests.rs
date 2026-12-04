//! Controls for the stop of a worktree that has no route to the commit service:
//! an unreachable Git directory says so,
//! a session that names no runtime directory or no program keeps the platform message,
//! and a session that names both and still started nothing names the program and the limit.

use super::*;
use crate::test_support::{
    fixture,
    remove,
};

/// A Git directory that cannot be resolved is named with its cause,
/// and the message does not say the machine has no way to start a service.
#[test]
fn an_unreachable_git_directory_is_named_as_the_cause() {
    let root: PathBuf = fixture("route-refusal-unreachable");
    let git_dir: PathBuf = root.join("absent/.git");
    let TransactionStop::Message(text) =
        refusal_without_route(NoRoute::GitDirectoryUnresolvable, git_dir.as_path())
    else {
        panic!("a message expected")
    };
    assert!(text.contains(git_dir.to_string_lossy().as_ref()), "{text}");
    assert!(text.contains("cannot be resolved"), "{text}");
    assert_ne!(
        text,
        crate::service_messages::render(&ClientFailure::NoActivation(platform_without_manager())),
        "the platform message is the wrong cause"
    );
    remove(root.as_path());
}

/// A session that names no runtime directory,
/// or no program of this command's own to name in a unit,
/// keeps the platform message,
/// because a service cannot be started there whatever the program does.
#[test]
fn a_session_that_names_no_place_or_no_program_keeps_the_platform_message() {
    let root: PathBuf = fixture("route-refusal-no-place");
    let git_dir: PathBuf = root.join("repo/.git");
    std::fs::create_dir_all(git_dir.as_path()).expect("git directory");
    let platform: ClientFailure = ClientFailure::NoActivation(platform_without_manager());
    for reason in [NoRoute::NoRuntimeDirectory, NoRoute::ProgramIsNoFile] {
        let TransactionStop::Client(failure) = refusal_without_route(reason, git_dir.as_path())
        else {
            panic!("the platform failure expected")
        };
        assert_eq!(
            failure, platform,
            "a session with no place to start a service, or with no program to name, is an account without user \
             services to this command"
        );
    }
    remove(root.as_path());
}

/// What:
///  A session that names neither a runtime directory nor a home has the platform's sentence,
///  and that is the only absence left:
///  a session with a runtime directory and a program has a route,
///  because the wrapper starts the server itself.
/// Why:
///  The round ended the state that named a program a manager would start,
///  so the words a person reads must not promise one:
///  a place to listen in is the one thing a session can lack,
///  and this command says so.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// expect(render(stopOf(refusalWithoutRoute({ kind: 'no-runtime-directory' }, gitDir)))).toContain(LINGER_COMMAND)
/// ```
#[test]
fn the_only_absence_left_is_a_session_with_no_place_of_its_own() {
    let root: PathBuf = fixture("route-refusal-no-place");
    let git_dir: PathBuf = root.join("repo/.git");
    std::fs::create_dir_all(git_dir.as_path()).expect("git directory");
    for reason in [NoRoute::NoRuntimeDirectory, NoRoute::ProgramIsNoFile] {
        let TransactionStop::Client(failure) = refusal_without_route(reason, git_dir.as_path())
        else {
            panic!("a failure expected")
        };
        let words: String = crate::service_messages::render(&failure);
        assert!(
            words.contains(crate::service_messages::LINGER_COMMAND),
            "the account's own way to a manager is named: {words}"
        );
        assert!(words.contains("this commit was not made"), "{words}");
        assert!(
            !words.contains("ulimit -n"),
            "no program and no limit is named, because no program was offered: {words}"
        );
    }
    remove(root.as_path());
}
