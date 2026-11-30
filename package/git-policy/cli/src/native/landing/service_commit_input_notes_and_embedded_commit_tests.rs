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
///  A session that names a runtime directory and a program,
///  where nothing listened and no manager answered,
///  is answered with the program and the limit,
///  and never with the account's manager.
/// Why:
///   The state is the one a program that cannot load under the limit on open files it is given leaves,
///  so the platform's own sentence sends that person after a manager they have (measured 2026-11-30).
///
/// In TS you'd write (pseudocode):
/// ```ts
/// expect(refusalWithoutRoute({ kind: 'no-service-and-no-manager', program }, gitDir)).toContain('/usr/local/bin/git')
/// ```
#[test]
fn a_session_that_names_a_program_says_which_program_and_which_limit() {
    let root: PathBuf = fixture("route-refusal-no-service");
    let git_dir: PathBuf = root.join("repo/.git");
    std::fs::create_dir_all(git_dir.as_path()).expect("git directory");
    let program: PathBuf = PathBuf::from("/usr/local/bin/monochromatic-git-policy-cli");
    let TransactionStop::Client(failure) = refusal_without_route(
        NoRoute::NoServiceAndNoManager {
            program: program.clone(),
        },
        git_dir.as_path(),
    ) else {
        panic!("a failure expected")
    };
    let words: String = crate::service_messages::render(&failure);
    assert!(
        words.contains(program.to_string_lossy().as_ref()),
        "the program a manager would start is named: {words}"
    );
    assert!(
        words.contains(crate::service_messages::DEFAULT_OPEN_FILES_COMMAND),
        "the command that reads the service's limit is named: {words}"
    );
    assert!(
        words.contains(crate::service_messages::LINGER_COMMAND),
        "the account's own way to a manager is still offered: {words}"
    );
    assert!(
        !words.contains("This account has no user service manager"),
        "the account's manager is not called absent, because this command did not establish that: {words}"
    );
    remove(root.as_path());
}
