//! What:
//!  Grammar controls for `git monochromatic-git-policy-cli` arguments.
//! Why:
//!  A malformed invocation must be refused with the right remedy,
//!  a pathspec must never be mistaken for an option or the reverse,
//!  and retired commands must still parse.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // expect(parseManagementArgs(['check', '--all'])).toEqual({ command: 'check', all: true, ... });
//! ```

/// Import the grammar under test,
/// the command word it starts from,
/// and the words it answers with.
use super::parse_management_arguments;
use crate::extra_working_folders_for_one_project::reading_the_wrapper_words_out_of_one_invocation::management_arguments::{
    MANAGEMENT_HELP,
    MANAGEMENT_USAGE,
    ManagementAction,
    ManagementRefusal,
    RetiredCommand,
};
use crate::removing_a_worktree_clone_and_settling_what_it_leaves::settling_the_records_of_a_zfs_clone::settling_refusal::SettlingStop;
use crate::removing_a_worktree_clone_and_settling_what_it_leaves::settling_the_records_of_a_zfs_clone::settling_request::SettlingRequest;
use crate::removing_a_worktree_clone_and_settling_what_it_leaves::cancelling_a_zfs_clone_removal::cancel_arguments::{
    CancelInvocation,
    CancelMistake,
    CancelRequest,
};
use std::ffi::OsString;

/// Parse text arguments.
fn parse(values: &[&str]) -> Result<ManagementAction, ManagementRefusal> {
    let mut arguments: Vec<OsString> = Vec::<OsString>::new();
    for value in values {
        arguments.push(OsString::from(value));
    }
    return parse_management_arguments(arguments.as_slice());
}

/// Build the expected direct action from text parts.
fn direct(
    fix: bool,
    all: bool,
    policies: &[&str],
    pathspecs: &[&str],
) -> ManagementAction {
    let mut owned_policies: Vec<String> = Vec::<String>::new();
    for policy in policies {
        owned_policies.push(String::from(*policy));
    }
    let mut owned_pathspecs: Vec<OsString> = Vec::<OsString>::new();
    for pathspec in pathspecs {
        owned_pathspecs.push(OsString::from(pathspec));
    }
    return ManagementAction::Direct {
        fix,
        all,
        policies: owned_policies,
        pathspecs: owned_pathspecs,
    };
}

/// Help is `--help` or `-h` alone.
#[test]
fn help_takes_no_further_arguments() {
    assert_eq!(parse(&["--help"]), Ok(ManagementAction::Help));
    assert_eq!(parse(&["-h"]), Ok(ManagementAction::Help));
    for arguments in [
        vec!["--help", "check"],
        vec!["-h", "--all"],
        vec!["--help", "--help"],
        vec!["help"],
        vec!["--HELP"],
    ] {
        assert_eq!(
            parse(arguments.as_slice()),
            Err(ManagementRefusal::Usage),
            "{arguments:?}"
        );
    }
    assert!(
        MANAGEMENT_HELP
            .starts_with("Usage: git monochromatic-git-policy-cli <command> [options]\n")
    );
    assert!(MANAGEMENT_HELP.contains("The trust, untrust and status commands are retired"));
    assert!(MANAGEMENT_HELP.ends_with("so there is nothing to approve.\n"));
    assert!(
        MANAGEMENT_USAGE.starts_with(
            "Usage: git monochromatic-git-policy-cli check (--all | -- <pathspec>...)"
        )
    );
    assert!(MANAGEMENT_USAGE.ends_with("git monochromatic-git-policy-cli --help\n"));
}

/// Retired commands accept exactly the forms they had.
#[test]
fn retired_commands_accept_their_former_forms() {
    for (arguments, command, help) in [
        (vec!["trust"], RetiredCommand::Trust, false),
        (vec!["trust", "--yes"], RetiredCommand::Trust, false),
        (
            vec!["trust", "--yes", "--yes"],
            RetiredCommand::Trust,
            false,
        ),
        (vec!["trust", "--"], RetiredCommand::Trust, false),
        (vec!["trust", "--help"], RetiredCommand::Trust, true),
        (vec!["trust", "-h"], RetiredCommand::Trust, true),
        (
            vec!["trust", "--yes", "--help"],
            RetiredCommand::Trust,
            true,
        ),
        (
            vec!["trust", "--help", "--yes"],
            RetiredCommand::Trust,
            true,
        ),
        (vec!["untrust"], RetiredCommand::Untrust, false),
        (vec!["untrust", "--"], RetiredCommand::Untrust, false),
        (vec!["status"], RetiredCommand::Status, false),
        (vec!["status", "--"], RetiredCommand::Status, false),
    ] {
        assert_eq!(
            parse(arguments.as_slice()),
            Ok(ManagementAction::Retired {
                command,
                help
            }),
            "{arguments:?}"
        );
    }
}

/// Unknown commands,
///  options and stray arguments are usage refusals.
#[test]
fn unknown_forms_are_usage_refusals() {
    for arguments in [
        vec![],
        vec![""],
        vec!["Check"],
        vec!["checks"],
        vec!["trust", "now"],
        vec!["trust", "--yes=1"],
        vec!["trust", "--no"],
        vec!["trust", "-"],
        vec!["trust", "--", "--yes"],
        vec!["trust", "--", "--"],
        vec!["untrust", "--yes"],
        vec!["untrust", "--help"],
        vec!["untrust", "x"],
        vec!["status", "--yes"],
        vec!["status", "-h"],
        vec!["status", "--", "x"],
        vec!["check", "--al"],
        vec!["check", "--all=1"],
        vec!["check", "-a"],
        vec!["check", "--policy"],
        vec!["check", "--all", "--policy"],
        vec!["check", "--policies", "x", "--all"],
        vec!["check", "--policyx=y", "--all"],
        vec!["check", "--help"],
        vec!["fix", "--yes", "--all"],
        // An unknown option wins over a misplaced pathspec.
        vec!["fix", "a.txt", "--unknown"],
        vec!["--version"],
        vec!["--", "check", "--all"],
    ] {
        assert_eq!(
            parse(arguments.as_slice()),
            Err(ManagementRefusal::Usage),
            "{arguments:?}"
        );
    }
}

/// `check` and `fix` take exactly one scope,
///  with `--policy` values in first-occurrence order.
#[test]
fn direct_commands_parse_scope_and_policies() {
    assert_eq!(
        parse(&["check", "--all"]),
        Ok(direct(false, true, &[], &[]))
    );
    assert_eq!(parse(&["fix", "--all"]), Ok(direct(true, true, &[], &[])));
    assert_eq!(
        parse(&["check", "--all", "--all"]),
        Ok(direct(false, true, &[], &[]))
    );
    assert_eq!(
        parse(&["check", "--all", "--"]),
        Ok(direct(false, true, &[], &[]))
    );
    assert_eq!(
        parse(&["check", "--", "a.txt", "dir/"]),
        Ok(direct(false, false, &[], &["a.txt", "dir/"]))
    );
    assert_eq!(
        parse(&["fix", "--policy", "final-newline", "--", "a.txt"]),
        Ok(direct(true, false, &["final-newline"], &["a.txt"]))
    );
    assert_eq!(
        parse(&[
            "check",
            "--policy=b",
            "--policy",
            "a",
            "--all",
            "--policy",
            "b",
            "--policy=a",
            "--policy=",
        ]),
        Ok(direct(false, true, &["b", "a", ""], &[]))
    );
    // A dash-led value, including the separator spelling, is the option's value.
    assert_eq!(
        parse(&["check", "--policy", "--all", "--all"]),
        Ok(direct(false, true, &["--all"], &[]))
    );
    assert_eq!(
        parse(&["check", "--policy", "--", "--all"]),
        Ok(direct(false, true, &["--"], &[]))
    );
    // Everything after the separator is a pathspec, whatever it looks like.
    assert_eq!(
        parse(&["check", "--", "--all", "--policy", "-", "--", ""]),
        Ok(direct(
            false,
            false,
            &[],
            &["--all", "--policy", "-", "--", ""]
        ))
    );
}

/// A pathspec before `--` and a missing or doubled scope each have their own refusal.
#[test]
fn scope_mistakes_have_specific_refusals() {
    for (arguments, fix) in [
        (vec!["check", "a.txt"], false),
        (vec!["check", "a.txt", "--", "b.txt"], false),
        (vec!["check", "--all", "a.txt"], false),
        (vec!["fix", "-", "--all"], true),
        (vec!["fix", "--policy", "x", "y", "--all"], true),
    ] {
        assert_eq!(
            parse(arguments.as_slice()),
            Err(ManagementRefusal::PathspecsBeforeSeparator {
                fix
            }),
            "{arguments:?}"
        );
    }
    for (arguments, fix) in [
        (vec!["check"], false),
        (vec!["check", "--"], false),
        (vec!["check", "--policy", "x"], false),
        (vec!["check", "--all", "--", "a.txt"], false),
        (vec!["fix"], true),
        (vec!["fix", "--all", "--", ""], true),
    ] {
        assert_eq!(
            parse(arguments.as_slice()),
            Err(ManagementRefusal::ScopeRequired {
                fix
            }),
            "{arguments:?}"
        );
    }
}

/// Pathspecs keep their exact bytes;
///  a policy ID that is not UTF-8 is refused.
#[cfg(unix)]
#[test]
fn native_bytes_are_kept_for_pathspecs_and_refused_for_policy_ids() {
    use std::os::unix::ffi::OsStringExt;
    let raw: OsString = OsString::from_vec(b"dir/\xff\xfe.txt".to_vec());
    assert_eq!(
        parse_management_arguments(&[OsString::from("check"), OsString::from("--"), raw.clone(),]),
        Ok(ManagementAction::Direct {
            fix: false,
            all: false,
            policies: Vec::<String>::new(),
            pathspecs: vec![raw.clone()],
        })
    );
    for policy_form in [
        vec![
            OsString::from("check"),
            OsString::from("--policy"),
            raw.clone(),
        ],
        vec![
            OsString::from("check"),
            OsString::from_vec(b"--policy=\xff".to_vec()),
        ],
    ] {
        assert_eq!(
            parse_management_arguments(policy_form.as_slice()),
            Err(ManagementRefusal::Usage)
        );
    }
}

/// `doctor` takes `--every-line` or nothing,
/// and the usage and help name both.
#[test]
fn doctor_takes_one_word_or_none_and_is_documented() {
    assert_eq!(
        parse(&["doctor"]),
        Ok(ManagementAction::Doctor {
            every_line: false
        })
    );
    assert_eq!(
        parse(&["doctor", "--every-line"]),
        Ok(ManagementAction::Doctor {
            every_line: true
        })
    );
    for arguments in [
        vec!["doctor", "--all"],
        vec!["doctor", "--help"],
        vec!["doctor", "--", "a.txt"],
        vec!["doctor", "x"],
        vec!["doctor", "--every-line", "--every-line"],
    ] {
        assert_eq!(
            parse(arguments.as_slice()),
            Err(ManagementRefusal::Usage),
            "{arguments:?}"
        );
    }
    assert!(
        MANAGEMENT_USAGE.contains("git monochromatic-git-policy-cli doctor [--every-line]"),
        "{MANAGEMENT_USAGE}"
    );
    assert!(MANAGEMENT_HELP.contains("doctor"), "{MANAGEMENT_HELP}");
}

/// The help describes the `doctor` exit statuses the way `SPEC.md` ("Doctor") defines them:
///  0 for no hooks or only git-lfs shims,
/// 1 for any other hook (even beside shims),
/// 2 outside a repository.
#[test]
fn doctor_help_states_the_exit_statuses() {
    let sentence: &str = concat!(
        "  doctor   List traditional hooks (unsupported). Exit 0 when none or only git-lfs shims are found,\n",
        "           1 when any other hook is found, 2 outside a repository.\n",
    );
    assert!(MANAGEMENT_HELP.contains(sentence), "{MANAGEMENT_HELP}");
    assert!(
        !MANAGEMENT_HELP.contains("exit 1 when any are found"),
        "{MANAGEMENT_HELP}"
    );
}

/// `service stop-units-of-removed-worktrees` takes no argument and is named in the usage and the help.
#[test]
fn the_service_command_takes_stop_units_of_removed_worktrees_alone() {
    assert_eq!(
        parse(&["service", "stop-units-of-removed-worktrees"]),
        Ok(ManagementAction::StopUnitsOfRemovedWorktrees)
    );
    for bad in [
        vec!["service", "stop-units-of-removed-worktrees", "--now"],
        vec!["service", "stop-units"],
    ] {
        assert_eq!(parse(&bad), Err(ManagementRefusal::Usage), "{bad:?}");
    }
    for text in [MANAGEMENT_USAGE, MANAGEMENT_HELP] {
        assert!(text.contains("stop-units-of-removed-worktrees"), "{text}");
    }
}

/// `service` takes exactly its four words:
/// `status`,
/// `settle-earlier-batches`,
/// `stop` and `stop-units-of-removed-worktrees`.
/// Anything else is a usage error,
/// the retired `install` and `uninstall` included,
/// and so is a fifth word after any of the four.
#[test]
fn the_service_command_takes_only_its_four_words() {
    assert_eq!(
        parse(&["service", "settle-earlier-batches"]),
        Ok(ManagementAction::SettleEarlierBatches)
    );
    // What: the word this round adds, asked of the parser without naming the action it will carry.
    // Why:  before the round the parser refuses it, so this arm fails and the control is red on `main`;
    //       after the round the action is named, which the separate assertion below holds.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // expect(parse(['service', 'stop'])).toBeOk();
    // ```
    assert!(
        parse(&["service", "stop"]).is_ok(),
        "stop is the fourth word of the service namespace"
    );
    for bad in [
        vec!["service", "settle-earlier-batches", "--now"],
        vec!["service", "settle-earlier-batches", "status"],
        vec!["service", "settle"],
        // What: a fifth word after `stop`, and a word that only begins like it.
        // Why:  the namespace names four words and nothing of its words takes an argument.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // for (const bad of [['service','stop','now'], ['service','stopped']]) expect(parse(bad)).toEqual(Err('usage'));
        // ```
        vec!["service", "stop", "now"],
        vec!["service", "stop", "status"],
        vec!["service", "stopped"],
    ] {
        assert_eq!(parse(&bad), Err(ManagementRefusal::Usage), "{bad:?}");
    }
    for text in [MANAGEMENT_USAGE, MANAGEMENT_HELP] {
        assert!(text.contains("settle-earlier-batches"), "{text}");
    }
    // What: the usage line lists `stop` between `status` and `settle-earlier-batches`,
    //       and the help gives `stop` its own sentence.
    // Why:  a word the grammar takes and the help never explains is a word a person cannot find.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // expect(MANAGEMENT_USAGE).toContain('service (status | stop |');
    // expect(MANAGEMENT_HELP).toContain('\n           stop: ');
    // ```
    assert!(
        MANAGEMENT_USAGE.contains("service (status | stop |"),
        "the usage names stop: {MANAGEMENT_USAGE}"
    );
    assert!(
        MANAGEMENT_HELP.contains("\n           stop: "),
        "the help gives stop its own sentence: {MANAGEMENT_HELP}"
    );
    assert!(
        MANAGEMENT_HELP.contains("no wrapper of the earlier release"),
        "the help states the condition: {MANAGEMENT_HELP}"
    );
    assert_eq!(
        parse_management_arguments(&[OsString::from("service"), OsString::from("status")]),
        Ok(ManagementAction::ServiceStatus)
    );
    for bad in [
        vec!["service"],
        vec!["service", "install"],
        vec!["service", "uninstall"],
        vec!["service", "status", "--now"],
    ] {
        let arguments: Vec<OsString> = bad.iter().map(OsString::from).collect();
        assert_eq!(
            parse_management_arguments(&arguments),
            Err(ManagementRefusal::Usage),
            "{bad:?}"
        );
    }
}

/// What:
///  That the two ZFS route words are the namespace's own grammar,
///  so a word inside them answers the command's sentence rather than the namespace's usage text.
/// Why:
///  This is the change the round makes:
///  before it,
///  both words were an unknown command,
///  and the binary printed `MANAGEMENT_USAGE` and exited `2` for each of them.
///  A control that only read the parsed action could pass on a grammar that still
///  fell through to the usage refusal after it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// expect(parse(['cancel-worktree-removal', 'one'])).not.toEqual(Err('usage'));
/// expect(parse(['settle-worktree-clone-record', 'one'])).not.toEqual(Err('usage'));
/// ```
#[test]
fn the_two_zfs_route_words_are_the_namespaces_own_grammar() {
    assert_eq!(
        parse(&["cancel-worktree-removal", "one"]),
        Ok(ManagementAction::CancelWorktreeRemoval(Ok(
            CancelInvocation::Cancel(CancelRequest {
                slot: String::from("one"),
            })
        ))),
        "the cancel word carries the slot the grammar read"
    );
    assert_eq!(
        parse(&[
            "settle-worktree-clone-record",
            "one",
            "--confirm-removal-of",
            "one",
            "--confirm-clone-guid",
            "3102",
        ]),
        Ok(ManagementAction::SettleWorktreeCloneRecord(Ok(
            SettlingRequest {
                slot: String::from("one"),
                confirmed_slot: String::from("one"),
                digits: String::from("3102"),
            }
        ))),
        "the settling word carries the three values the person typed"
    );
}

/// What:
///  That a word inside each of the two commands is answered by that command,
///  never by the namespace's usage refusal.
/// Why:
///  The namespace's usage refusal exits `2` and prints fourteen lines a person did not ask about;
///  the command's own sentence names the mistake they made.
///  Both statuses are `2` here,
///  so the assertion is about the answer's own kind and not only its status.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// expect(parse(['cancel-worktree-removal'])) .toEqual(Ok({ command: 'cancel-worktree-removal', mistake: 'no-argument' }));
/// ```
#[test]
fn a_word_inside_each_command_is_that_commands_own_answer() {
    assert_eq!(
        parse(&["cancel-worktree-removal"]),
        Ok(ManagementAction::CancelWorktreeRemoval(Err(
            CancelMistake::NoArgument
        ))),
        "the cancel word's own grammar answers a missing slot"
    );
    assert!(matches!(
        parse(&["settle-worktree-clone-record", "one"]),
        Ok(ManagementAction::SettleWorktreeCloneRecord(Err(
            SettlingStop::Usage { .. }
        )))
    ));
    assert_eq!(
        parse(&["settle-worktree-clone-record", "--help"]),
        Ok(ManagementAction::SettleWorktreeCloneRecord(Err(
            SettlingStop::Usage {
                said: String::from("`--help` is no option of this command"),
            }
        ))),
        "the settling command has no help of its own, and says so in its own words"
    );
    assert_eq!(
        parse(&["cancel-worktree-removal", "--help"]),
        Ok(ManagementAction::CancelWorktreeRemoval(Ok(
            CancelInvocation::Help
        ))),
        "the cancel command's usage is its own"
    );
}

/// What:
///  That both words are named in the namespace's usage and help.
/// Why:
///  A person who mistypes a word reads where the words are,
///  and a word the grammar admits but neither text names is a command nobody finds.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// expect(MANAGEMENT_USAGE).toContain('cancel-worktree-removal <slot>');
/// expect(MANAGEMENT_HELP).toContain('settle-worktree-clone-record');
/// ```
#[test]
fn the_namespace_names_the_two_words_it_admits() {
    assert!(
        MANAGEMENT_USAGE
            .contains("git monochromatic-git-policy-cli cancel-worktree-removal <slot>"),
        "{MANAGEMENT_USAGE}"
    );
    assert!(
        MANAGEMENT_USAGE
            .contains("git monochromatic-git-policy-cli settle-worktree-clone-record <slot>"),
        "{MANAGEMENT_USAGE}"
    );
    assert!(
        MANAGEMENT_HELP.contains("cancel-worktree-removal"),
        "the help names the cancel word"
    );
    assert!(
        MANAGEMENT_HELP.contains("settle-worktree-clone-record"),
        "the help names the settling word"
    );
}

/// What:
///  `parked-merges` takes no argument for a listing,
///  and `--take-back` takes exactly one selector.
/// Why:
///  The one command that lists parked merges and takes one back has one grammar,
///  and a malformed form is refused as usage.
#[test]
fn parked_merges_parses_a_listing_and_a_take_back() {
    assert_eq!(
        parse(&["parked-merges"]),
        Ok(ManagementAction::ParkedMerges {
            take_back: None,
        })
    );
    assert_eq!(
        parse(&["parked-merges", "--take-back", "feature"]),
        Ok(ManagementAction::ParkedMerges {
            take_back: Some(String::from("feature")),
        })
    );
    for arguments in [
        vec!["parked-merges", "--take-back"],
        vec!["parked-merges", "--take-back", ""],
        vec!["parked-merges", "feature"],
        vec!["parked-merges", "--take-back", "a", "b"],
        vec!["parked-merges", "--prune"],
    ] {
        assert_eq!(
            parse(arguments.as_slice()),
            Err(ManagementRefusal::Usage),
            "{arguments:?}"
        );
    }
    assert!(
        MANAGEMENT_USAGE.contains("parked-merges [--take-back"),
        "{MANAGEMENT_USAGE}"
    );
    assert!(
        MANAGEMENT_HELP.contains("parked-merges"),
        "{MANAGEMENT_HELP}"
    );
    assert!(
        MANAGEMENT_HELP.contains("--take-back <side reference or typed branch>"),
        "{MANAGEMENT_HELP}"
    );
}
