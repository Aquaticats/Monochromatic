//! Controls for the programs a service push carries:
//! which variables travel,
//! whether the transport was chosen by the command that asked,
//! and that the debug output of a list names no value.

use super::*;
use monochromatic_git_policy_test_fixtures::the_fixtures_a_git_policy_test_starts::git_fixtures_shared_by_the_controls::control_home;
use std::path::PathBuf;

/// An environment of the variables a shell sets.
fn environment(pairs: &[(&str, &str)]) -> Vec<(OsString, OsString)> {
    return pairs
        .iter()
        .map(|(name, value)| {
            return (OsString::from(name), OsString::from(value));
        })
        .collect();
}

/// What:
///  The list a push carries is the shell's `PATH` and the variables that name its programs,
///  and no variable another program of the host could read something else from.
/// Why:
///   The service's push must find the programs the shell that asked for it would,
/// and a variable this list leaves out keeps the service's own value.
#[test]
fn the_carried_list_is_the_shells_own_programs() {
    let ssh_command: String = format!("ssh -i {}", control_home("a", ".ssh/id_work"));
    let shell: Vec<(OsString, OsString)> = environment(&[
        (
            "PATH",
            control_home("a", ".local/share/mise/shims:/usr/bin"),
        ),
        ("GIT_SSH_COMMAND", ssh_command.as_str()),
        ("GIT_EXEC_PATH", "/usr/lib/git-core"),
        ("TERM", "xterm-256color"),
        ("AWS_SECRET_ACCESS_KEY", "not-carried"),
    ]);
    let programs: PushPrograms = of(shell.as_slice());
    assert_eq!(
        programs.variables,
        vec![
            (
                String::from("PATH"),
                String::from(control_home("a", ".local/share/mise/shims:/usr/bin"))
            ),
            (
                String::from("GIT_EXEC_PATH"),
                String::from("/usr/lib/git-core")
            ),
            (
                String::from("GIT_SSH_COMMAND"),
                String::from(ssh_command.as_str())
            ),
        ],
        "the search list and the programs a variable names travel, nothing else"
    );
    assert!(
        programs.transport,
        "the command chose its transport with GIT_SSH_COMMAND"
    );
}

/// What:
///  A name that is set twice travels once,
///  with the value the last one gave.
/// Why:
///   Git reads the last value of a name,
/// so a push that carried the first would run a program the person's own Git would not.
#[test]
fn the_last_value_of_a_name_is_the_one_that_travels() {
    let shell: Vec<(OsString, OsString)> = environment(&[
        ("PATH", "/first/bin:/usr/bin"),
        ("PATH", "/second/bin:/usr/bin"),
    ]);
    assert_eq!(
        of(shell.as_slice()).variables,
        vec![(String::from("PATH"), String::from("/second/bin:/usr/bin"))],
        "the value Git would read is the value that travels"
    );
}

/// What:
///  A value that is not text does not travel,
///  its name is carried so the push can tell it from a name the command cleared,
///  and a transport whose value is not text still marks the push.
/// Why:
///   A protocol line cannot hold bytes that are not text without inventing them,
/// and a transport this release cannot spell is still one the person chose:
/// a push that fell back to another would speak a way they did not ask for.
///  The name has to travel because the service's own value of it is the only list there is for a `PATH`,
/// and a push that removed it searched no folder at all (L1 of the alpha.45 release pass).
#[test]
fn a_value_that_is_not_text_does_not_travel_but_its_name_and_its_transport_do() {
    use std::os::unix::ffi::OsStringExt;
    let mut not_text_value: Vec<u8> =
        format!("ssh -i {}", control_home("a", "not-text-")).into_bytes();
    not_text_value.push(0xff);
    let shell: Vec<(OsString, OsString)> = vec![
        (OsString::from("PATH"), OsString::from("/a/bin:/usr/bin")),
        (
            OsString::from("GIT_SSH_COMMAND"),
            OsString::from_vec(not_text_value),
        ),
    ];
    let programs: PushPrograms = of(shell.as_slice());
    assert_eq!(
        programs.variables,
        vec![(String::from("PATH"), String::from("/a/bin:/usr/bin"))],
        "only the readable value travels"
    );
    assert_eq!(
        programs.not_text,
        vec![String::from("GIT_SSH_COMMAND")],
        "the name of the value that could not travel travels in its place"
    );
    assert!(
        programs.transport,
        "the transport the person set is still marked as one they chose"
    );
}

/// What:
///  A command that left a name unset carries neither a value nor a name for it.
/// Why:
///   The two states are what the push's environment is built from:
/// a name whose value could not travel keeps the service's own value,
/// and a name the command left unset must have none,
/// because the manager's value is not the command's.
#[test]
fn a_name_the_command_left_unset_carries_nothing() {
    let shell: Vec<(OsString, OsString)> = environment(&[("PATH", "/a/bin:/usr/bin")]);
    let programs: PushPrograms = of(shell.as_slice());
    assert_eq!(
        programs.variables,
        vec![(String::from("PATH"), String::from("/a/bin:/usr/bin"))],
        "the readable value travels"
    );
    assert!(
        programs.not_text.is_empty(),
        "no name is carried as one whose value could not travel: {:?}",
        programs.not_text
    );
}

/// What:
///  A command that set no transport variable is not marked as having chosen one,
///  and each of the three variables that name a transport does mark it.
/// Why:
///   The mark is what decides whether a push whose values are gone may search the service's own programs,
/// and a mark that was always set would stop every push a restart has to try again.
#[test]
fn only_the_variables_that_name_a_transport_mark_one() {
    let plain: Vec<(OsString, OsString)> =
        environment(&[("PATH", "/usr/bin"), ("GIT_EXEC_PATH", "/usr/lib/git-core")]);
    assert!(
        !of(plain.as_slice()).transport,
        "a list and an exec path name no transport"
    );
    for name in TRANSPORT {
        let set: Vec<(OsString, OsString)> =
            environment(&[("PATH", "/usr/bin"), (name, "/usr/bin/ssh")]);
        assert!(
            of(set.as_slice()).transport,
            "{name} names the transport a push speaks through"
        );
    }
}

/// What:
///  A pair list is what a child's environment takes,
///  and a name the list holds is the only one that came from the command.
/// Why:
///   The push's overlay is built from this list,
/// and a name the list does not hold must keep the service's own value.
#[test]
fn the_pairs_are_the_list_and_the_list_says_which_names_it_holds() {
    let programs: PushPrograms =
        of(environment(&[("PATH", "/usr/bin"), ("GIT_SSH", "/usr/bin/ssh")]).as_slice());
    assert_eq!(
        programs.as_pairs(),
        vec![
            (OsString::from("PATH"), OsString::from("/usr/bin")),
            (OsString::from("GIT_SSH"), OsString::from("/usr/bin/ssh"))
        ],
        "the list is what the push's children receive"
    );
    assert!(programs.holds("GIT_SSH"), "the command named its ssh");
    assert!(
        !programs.holds("GIT_PROXY_COMMAND"),
        "and named no proxy command"
    );
}

/// What:
///  The debug output of a list,
///  of a commit request that carries one and of the message that carries one names the variables and no value.
/// Why:
///   One value can be a whole command line with a password in it,
/// and a panic,
/// an assertion or a debug print would otherwise write it
///  wherever that output goes (`service_review_key.rs` redacts its credential the same way).
///
/// In TS you'd write (pseudocode):
/// ```ts
/// expect(`${programs} ${request} ${message}`).not.toContain(SECRET); expect(`${request}`).toContain('GIT_SSH_COMMAND');
/// ```
#[test]
fn the_debug_output_of_a_list_names_the_variables_and_never_a_value() {
    const SECRET: &str = "ssh -i /nowhere/A-VALUE-NOBODY-MAY-PRINT";
    let programs: PushPrograms =
        of(environment(&[("PATH", "/usr/bin"), ("GIT_SSH_COMMAND", SECRET)]).as_slice());
    let shown: String = format!("{programs:?}");
    assert!(
        shown.contains("GIT_SSH_COMMAND") && shown.contains("PATH"),
        "the names say which variables travel: {shown}"
    );
    assert!(
        !shown.contains("A-VALUE-NOBODY-MAY-PRINT"),
        "no value reaches debug output: {shown}"
    );
    let message: crate::waits_logs_names_and_checksums_used_everywhere::the_checked_message_values_and_the_commands_a_failure_gives::service_protocol_messages_and_name_checks::ClientMessage =
        crate::waits_logs_names_and_checksums_used_everywhere::the_checked_message_values_and_the_commands_a_failure_gives::service_protocol_messages_and_name_checks::ClientMessage::Work {
            git_dir: PathBuf::from("/srv/repo/.git"),
            review_key: None,
            push_programs: vec![(
                String::from("push-0123456789abcdef0123456789abcdef01234567-f921bd05e68b0374"),
                programs.clone(),
            )],
        };
    let shown_message: String = format!("{message:?}");
    assert!(
        shown_message.contains("pushPrograms") || shown_message.contains("Work"),
        "the message is named: {shown_message}"
    );
    assert!(
        !shown_message.contains("A-VALUE-NOBODY-MAY-PRINT"),
        "no value reaches the message's debug output: {shown_message}"
    );
    let request: crate::waits_logs_names_and_checksums_used_everywhere::the_checked_message_values_and_the_commands_a_failure_gives::service_protocol_messages_and_name_checks::CommitRequest =
        crate::waits_logs_names_and_checksums_used_everywhere::the_checked_message_values_and_the_commands_a_failure_gives::service_protocol_messages_and_name_checks::CommitRequest {
            id: String::from("0a1b2c3d-4e5f"),
            repository: PathBuf::from("/work/repo"),
            common_dir: PathBuf::from("/work/repo/.git"),
            git_dir: PathBuf::from("/work/repo/.git"),
            reference: crate::waits_logs_names_and_checksums_used_everywhere::what_a_commondir_file_says_and_a_ref_name_as_git_printed_it::ref_name::RefName::from_text("refs/heads/main"),
            base: String::from("0123456789abcdef0123456789abcdef01234567"),
            changes: Vec::new(),
            message: String::from("subject\n"),
            author: None,
            committer: String::from("T <t@example.invalid> 1793535889 +0000"),
            amend: false,
            tree: None,
            commit: None,
            cleanup: None,
            index: PathBuf::from("/work/repo/.git/index"),
            scratch: PathBuf::from(
                "/work/repo/.git/monochromatic-git-policy-cli-scratch/monochromatic-git-policy-cli-service-0a1b2c3d-4e5f-0",
            ),
            shadow: None,
            captured: 0,
            holder: String::new(),
            programs: Some(programs),
            staging: None,
            named_paths: Vec::new(),
        };
    let shown_request: String = format!("{request:?}");
    assert!(
        shown_request.contains("GIT_SSH_COMMAND"),
        "the request's debug output names the variables: {shown_request}"
    );
    assert!(
        !shown_request.contains("A-VALUE-NOBODY-MAY-PRINT"),
        "no value reaches the request's debug output: {shown_request}"
    );
}
