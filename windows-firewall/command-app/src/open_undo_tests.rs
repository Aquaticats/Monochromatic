//! Controls for `wfwc open` and `wfwc undo`,
//! their questions and every service reply.

/// What:
///     `wfwc_rule_core::screen::{ RuleChoice, UndoAfter, UndoneChange }` are one rule's description,
///     what a last change was and what holds after it is undone.
/// Why:
///     The undo controls build own-answer deletions and their after state for the service state.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { RuleChoice, UndoAfter, UndoneChange } from 'wfwc_rule_core';
/// ```
use wfwc_rule_core::screen::{
    RuleChoice,
    UndoAfter,
    UndoneChange,
};
/// What:
///     `wfwc_rule_core::{ Action, Expiry, Networks, WindowsPath }` are an allow or block action,
///     a time limit,
///     network profiles and Windows path text.
/// Why:
///     The after-state helpers name an earlier action and expiry and a rule choice's networks.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { Action, Expiry, Networks, WindowsPath } from 'wfwc_rule_core';
/// ```
use wfwc_rule_core::{
    Action,
    Expiry,
    Networks,
    WindowsPath,
};
/// What:
///     `wfwc_service_messages::{ LastChangeView, ServiceStateView }` are the last change the service
///     remembers and the service's whole state view.
/// Why:
///     The controls script the service state with and without an undoable last change.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { LastChangeView, ServiceStateView } from 'wfwc_service_messages';
/// ```
use wfwc_service_messages::{
    LastChangeView,
    ServiceStateView,
};

/// What:
///     `crate::environment::{ ChangeAnswer, ConfirmedChange, ReadAnswer }` are a change outcome,
///     the confirmed request and the service's three-way read reply.
/// Why:
///     The controls script the service replies and confirm the changed or undone outcome.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { ChangeAnswer, ConfirmedChange, ReadAnswer } from './environment.ts';
/// ```
use crate::environment::{
    ChangeAnswer,
    ConfirmedChange,
    ReadAnswer,
};
/// What:
///     `crate::fake_environment_tests::{ FakeEnvironment, run_words }` are the scripted host and
///     the helper that runs one word list through the real command line.
/// Why:
///     These controls run `wfwc open` and `wfwc undo` end to end on Linux.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { FakeEnvironment, runWords } from './fake_environment_tests.ts';
/// ```
use crate::fake_environment_tests::{
    FakeEnvironment,
    run_words,
};

/// Normalizes output line wraps so one sentence can be matched as words.
fn flat_text(text: &str) -> String {
    return text.split_whitespace().collect::<Vec<&str>>().join(" ");
}

/// Builds a service state carrying one undoable last change.
fn state_with_last_change(
    change: UndoneChange,
    after: UndoAfter,
    made_at: i64,
    can_undo: bool,
    now: i64,
) -> ServiceStateView {
    let mut state: ServiceStateView = FakeEnvironment::state(true, now);
    state.last_change = Some(LastChangeView {
        made_at_unix_seconds: made_at,
        can_undo,
        change,
        after,
    });
    return state;
}

/// Builds the state for a program allowed one minute ago.
fn last_allow_state(
    path: &str,
    now: i64,
) -> ServiceStateView {
    return state_with_last_change(
        UndoneChange::ProgramAllowed {
            path: WindowsPath::new(path),
            restored_rule_names: Vec::new(),
        },
        UndoAfter::EarlierDecision {
            action: Action::Block,
            expiry: Some(Expiry::Forever),
        },
        1_000_000,
        now.saturating_sub(1_000_000) <= 60,
        now,
    );
}

#[test]
fn open_port_names_waiting_program_and_blocking_rule_then_done() {
    let mut env = FakeEnvironment::new()
        .with_input("y")
        .with_change(ChangeAnswer::Changed {
            undo_remaining_seconds: 60,
            conflicts: Vec::new(),
        });
    env.listening = ReadAnswer::Value(wfwc_rule_core::screen::WaitingProgram::Named {
        program: FakeEnvironment::program(r"C:\Program Files\Java\bin\java.exe", None, None, 0),
        services: Vec::new(),
    });
    let mut blocking = FakeEnvironment::other_rule("Java", Action::Block, "25565");
    blocking.local_ports = "25565".to_string();
    env.all_other_rules = Ok(vec![blocking]);
    let (code, output) = run_words(&mut env, &["open", "25565"]);
    assert_eq!(code, 0);
    assert!(output.contains("java.exe is waiting for visitors on port 25565."));
    assert!(output.contains("A rule named \"Java\" turns them away."));
    assert!(output.contains("This deletes that rule"));
    assert!(output.contains("Done. The firewall lets your home network in."));
    assert!(output.contains("A friend somewhere else also needs your router"));
    assert!(output.contains("Windows asks for your permission in its own window."));
    assert_eq!(env.change_requests.len(), 1);
    let change: &ConfirmedChange = env.change_requests.first().expect("one change");
    match change {
        ConfirmedChange::OpenPort {
            blocking_rule,
            ..
        } => {
            assert!(
                blocking_rule.is_some(),
                "blocking rule travels in the change"
            );
        }
        other => panic!("unexpected change {other:?}"),
    }
}

/// An unnamed waiting program is never called nothing waiting.
#[test]
fn open_port_unnamed_waiting_program_is_named_as_unnamed_not_nothing() {
    let mut env = FakeEnvironment::new()
        .with_input("")
        .with_change(ChangeAnswer::Changed {
            undo_remaining_seconds: 60,
            conflicts: Vec::new(),
        });
    env.listening = ReadAnswer::Value(wfwc_rule_core::screen::WaitingProgram::Unnamed);
    let (code, output) = run_words(&mut env, &["open", "18080"]);
    assert_eq!(code, 1);
    assert!(
        output.contains("A program is waiting for visitors on port 18080")
            && output.contains("Windows does not tell its"),
        "output: {output}"
    );
    assert!(
        !output.contains("Nothing on this PC is waiting"),
        "an unnamed listener is not nothing: {output}"
    );
}

/// A waiting svchost.exe reads as the Windows service Windows names.
#[test]
fn open_port_svchost_names_the_windows_service() {
    let mut env = FakeEnvironment::new().with_input("");
    env.listening = ReadAnswer::Value(wfwc_rule_core::screen::WaitingProgram::Named {
        program: FakeEnvironment::program(r"C:\Windows\System32\svchost.exe", None, None, 0),
        services: vec!["RPC Endpoint Mapper".to_string()],
    });
    let (code, output) = run_words(&mut env, &["open", "135"]);
    assert_eq!(code, 1);
    let words: String = output.split_whitespace().collect::<Vec<&str>>().join(" ");
    assert!(
        words.contains(
            "svchost.exe (Windows service: RPC Endpoint Mapper) is waiting for visitors on port 135."
        ),
        "output: {output}"
    );
    assert!(
        output.contains(r"C:\Windows\System32\svchost.exe"),
        "the full path is shown: {output}"
    );
}

/// A service reply that is refused or missing says so and never claims nothing waits.
#[test]
fn open_port_service_errors_never_say_nothing_waits() {
    for answer in [
        ReadAnswer::NoAnswer,
        ReadAnswer::Refused("cannot read the listening ports".to_string()),
    ] {
        let mut env = FakeEnvironment::new();
        env.listening = answer;
        let (code, output) = run_words(&mut env, &["open", "18080"]);
        assert_eq!(code, 1);
        assert!(
            output.contains("The background part of wfwc did not answer."),
            "output: {output}"
        );
        assert!(
            !output.contains("Nothing on this PC is waiting"),
            "a failed read is not nothing: {output}"
        );
    }
}

#[test]
fn open_port_nothing_waits_and_not_a_port_and_enter_leaves() {
    let mut none_waiting =
        FakeEnvironment::new()
            .with_input("y")
            .with_change(ChangeAnswer::Changed {
                undo_remaining_seconds: 60,
                conflicts: Vec::new(),
            });
    let (code, output) = run_words(&mut none_waiting, &["open", "25565"]);
    assert_eq!(code, 0);
    assert!(output.contains("Nothing on this PC is waiting for visitors on port 25565 right now."));

    let mut enter_env = FakeEnvironment::new().with_input("");
    let (code2, output2) = run_words(&mut enter_env, &["open", "80"]);
    assert_eq!(code2, 1);
    assert!(output2.contains("Nothing was changed."));

    for bad in ["70000", "0", "abc"] {
        let mut bad_env = FakeEnvironment::new();
        let (code3, output3) = run_words(&mut bad_env, &["open", bad]);
        assert_eq!(code3, 2, "bad port {bad}");
        assert!(output3.contains("is not a port"));
    }
}

#[test]
fn open_port_reports_missing_service_and_rule_read_error() {
    let mut missing = FakeEnvironment::new();
    missing.service_state_answer = ReadAnswer::NoAnswer;
    let (code, output) = run_words(&mut missing, &["open", "25565"]);
    assert_eq!(code, 1);
    assert!(output.contains("The background part of wfwc is not running."));

    let mut rules_error = FakeEnvironment::new();
    rules_error.all_other_rules = Err("cannot read rules".to_string());
    let (code2, output2) = run_words(&mut rules_error, &["open", "25565"]);
    assert_eq!(code2, 1);
    assert!(output2.contains("not running"));

    let mut refused = FakeEnvironment::new();
    refused.service_state_answer = ReadAnswer::Refused("state failed".to_string());
    let (code3, output3) = run_words(&mut refused, &["open", "25565"]);
    assert_eq!(code3, 1);
    assert!(output3.contains("not running"));
}

#[test]
fn open_port_shows_every_change_answer() {
    let cases: Vec<(ChangeAnswer, i32, &str)> = vec![
        (
            ChangeAnswer::PermissionDenied,
            1,
            "You did not give permission",
        ),
        (
            ChangeAnswer::NoAnswer,
            1,
            "The background part of wfwc did not answer.",
        ),
        (
            ChangeAnswer::NotAsSeen {
                detail: "port changed".to_string(),
            },
            1,
            "Something changed since you looked",
        ),
        (
            ChangeAnswer::Refused {
                reason: "firewall refused".to_string(),
            },
            1,
            "That did not work",
        ),
    ];
    for (answer, expected_code, expected_text) in cases {
        let mut env = FakeEnvironment::new().with_input("y").with_change(answer);
        let (code, output) = run_words(&mut env, &["open", "25565"]);
        assert_eq!(code, expected_code);
        assert!(
            output.contains(expected_text),
            "expected {expected_text} in {output}"
        );
    }
}

#[test]
fn undo_with_nothing_saved_says_so() {
    let mut env = FakeEnvironment::new();
    let (code, output) = run_words(&mut env, &["undo"]);
    assert_eq!(code, 1);
    assert!(output.contains("There is nothing to undo."));
    assert_eq!(env.change_calls, 0);
}

#[test]
fn undo_too_late_says_so_and_points_to_rules() {
    let mut env = FakeEnvironment::new();
    env.now = 1_000_061;
    env.service_state_answer =
        ReadAnswer::Value(last_allow_state(r"C:\Games\cargo.exe", 1_000_061));
    let (code, output) = run_words(&mut env, &["undo"]);
    assert_eq!(code, 1);
    assert!(output.contains("Your last change is more than a minute old"));
    assert!(output.contains("wfwc rules"));
    assert_eq!(
        env.change_calls, 0,
        "a late undo asks nothing and opens no window"
    );
}

#[test]
fn undo_within_a_minute_confirms_and_sends_the_moment_it_was_typed() {
    let path = r"C:\Program Files\Adobe\Acrobat DC\Acrobat\Acrobat.exe";
    let mut env = FakeEnvironment::new()
        .with_input("y")
        .with_change(ChangeAnswer::Undone);
    env.now = 1_000_020;
    env.service_state_answer = ReadAnswer::Value(last_allow_state(path, 1_000_020));
    let (code, output) = run_words(&mut env, &["undo"]);
    assert_eq!(code, 0);
    assert!(
        flat_text(&output)
            .contains("20 seconds ago you allowed Acrobat.exe. It will be blocked again.")
    );
    assert!(output.contains(path));
    assert!(output.contains("Type y to do it"));
    assert!(output.contains("Windows asks for your permission in its own window."));
    assert!(output.contains("Done."));
    assert_eq!(env.change_requests.len(), 1);
    assert_eq!(
        env.change_requests[0],
        ConfirmedChange::Undo {
            asked_at_unix_seconds: 1_000_020,
            seen_made_at_unix_seconds: 1_000_000,
        }
    );
}

/// Undo of a blocked program with nobody having decided says what Windows does on this PC.
#[test]
fn undo_of_nobody_decided_program_says_windows_blocks() {
    let path = r"C:\Apps\app5.exe";
    let mut env = FakeEnvironment::new().with_input("n");
    env.now = 1_000_036;
    env.service_state_answer = ReadAnswer::Value(state_with_last_change(
        UndoneChange::ProgramBlocked {
            path: WindowsPath::new(path),
        },
        UndoAfter::NobodyDecided {
            windows_allows: false,
        },
        1_000_000,
        true,
        1_000_036,
    ));
    let (code, output) = run_words(&mut env, &["undo"]);
    assert_eq!(code, 1);
    assert!(flat_text(&output).contains(
        "36 seconds ago you blocked app5.exe. Nobody has decided about it then, and Windows goes on stopping it."
    ));
    assert!(!output.contains("It will be allowed again."));
}

/// An older last change without the outcome part gives the sentence true in every case.
#[test]
fn undo_of_old_record_says_generic_sentence() {
    let path = r"C:\Apps\app5.exe";
    let mut env = FakeEnvironment::new().with_input("n");
    env.now = 1_000_036;
    env.service_state_answer = ReadAnswer::Value(state_with_last_change(
        UndoneChange::ProgramBlocked {
            path: WindowsPath::new(path),
        },
        UndoAfter::NotRecorded,
        1_000_000,
        true,
        1_000_036,
    ));
    let (code, output) = run_words(&mut env, &["undo"]);
    assert_eq!(code, 1);
    assert!(
        flat_text(&output)
            .contains("36 seconds ago you blocked app5.exe. What you decided is taken back.")
    );
}

#[test]
fn undo_typed_at_59_seconds_keeps_that_moment_after_a_slow_confirmation() {
    let path = r"C:\Games\cargo.exe";
    let mut env = FakeEnvironment::new()
        .with_input("y")
        .with_change(ChangeAnswer::Undone);
    env.now = 1_000_059;
    env.service_state_answer = ReadAnswer::Value(last_allow_state(path, 1_000_059));
    let (code, _output) = run_words(&mut env, &["undo"]);
    assert_eq!(code, 0);
    assert_eq!(
        env.change_requests[0],
        ConfirmedChange::Undo {
            asked_at_unix_seconds: 1_000_059,
            seen_made_at_unix_seconds: 1_000_000,
        }
    );
}

#[test]
fn undo_after_a_missing_answer_asks_again_and_changes_nothing_on_enter() {
    let mut env = FakeEnvironment::new().with_input("");
    env.now = 1_000_020;
    env.service_state_answer =
        ReadAnswer::Value(last_allow_state(r"C:\Games\cargo.exe", 1_000_020));
    let (code, output) = run_words(&mut env, &["undo"]);
    assert_eq!(code, 1);
    assert!(output.contains("Type y to do it"), "output: {output}");
    assert_eq!(env.change_calls, 0, "no change is sent without a fresh yes");
}

#[test]
fn undo_enter_alone_or_non_terminal_without_yes_changes_nothing() {
    let path = r"C:\Games\cargo.exe";
    let mut enter_env = FakeEnvironment::new().with_input("");
    enter_env.service_state_answer = ReadAnswer::Value(last_allow_state(path, 1_000_000));
    let (code, output) = run_words(&mut enter_env, &["undo"]);
    assert_eq!(code, 1);
    assert!(output.contains("Nothing was changed."));
    assert_eq!(enter_env.change_calls, 0);

    let mut pipe = FakeEnvironment::new();
    pipe.terminal = false;
    pipe.service_state_answer = ReadAnswer::Value(last_allow_state(path, 1_000_000));
    let (code2, output2) = run_words(&mut pipe, &["undo"]);
    assert_eq!(code2, 1);
    assert!(output2.contains("add  --yes  to the command"));
}

#[test]
fn undo_shows_every_service_answer() {
    let path = r"C:\Games\cargo.exe";
    let cases: Vec<(ChangeAnswer, i32, &str)> = vec![
        (ChangeAnswer::NothingToUndo, 1, "There is nothing to undo."),
        (
            ChangeAnswer::UndoTooLate,
            1,
            "Your last change is more than a minute old",
        ),
        (
            ChangeAnswer::Refused {
                reason: "the firewall refused".to_string(),
            },
            1,
            "That did not work",
        ),
        (
            ChangeAnswer::NotAsSeen {
                detail: "changed".to_string(),
            },
            1,
            "Something changed since you looked",
        ),
        (
            ChangeAnswer::PermissionDenied,
            1,
            "You did not give permission",
        ),
        (
            ChangeAnswer::NoAnswer,
            1,
            "The background part of wfwc did not answer.",
        ),
        (
            ChangeAnswer::Changed {
                undo_remaining_seconds: 0,
                conflicts: Vec::new(),
            },
            0,
            "Done.",
        ),
    ];
    for (answer, expected_code, expected_text) in cases {
        let mut env = FakeEnvironment::new().with_input("y").with_change(answer);
        env.service_state_answer = ReadAnswer::Value(last_allow_state(path, 1_000_000));
        let (code, output) = run_words(&mut env, &["undo"]);
        assert_eq!(code, expected_code);
        assert!(
            output.contains(expected_text),
            "expected {expected_text} in {output}"
        );
    }
}

#[test]
fn undo_in_an_already_raised_prompt_opens_no_window() {
    let mut env = FakeEnvironment::new()
        .with_input("y")
        .with_change(ChangeAnswer::Undone);
    env.elevated = true;
    env.service_state_answer =
        ReadAnswer::Value(last_allow_state(r"C:\Games\cargo.exe", 1_000_000));
    let (code, output) = run_words(&mut env, &["undo"]);
    assert_eq!(code, 0);
    assert!(!output.contains("Windows asks for your permission"));
}

#[test]
fn undo_port_restores_rule_name_line() {
    let mut env = FakeEnvironment::new()
        .with_input("y")
        .with_change(ChangeAnswer::Undone);
    env.now = 1_000_030;
    env.service_state_answer = ReadAnswer::Value(state_with_last_change(
        UndoneChange::PortOpened {
            port: 25565,
            restored_rule_name: Some("Java".to_string()),
        },
        UndoAfter::NotRecorded,
        1_000_000,
        true,
        1_000_030,
    ));
    let (code, output) = run_words(&mut env, &["undo"]);
    assert_eq!(code, 0);
    assert!(output.contains("30 seconds ago you let in visitors on port 25565."));
    assert!(output.contains("The rule \"Java\" comes back."));
}

#[test]
fn open_port_names_a_block_on_the_waiting_program_and_wfwc_allow() {
    let path = r"C:\Program Files\Java\bin\java.exe";
    let mut env = FakeEnvironment::new().with_input("y");
    env.listening = ReadAnswer::Value(wfwc_rule_core::screen::WaitingProgram::Named {
        program: FakeEnvironment::program(path, None, None, 0),
        services: Vec::new(),
    });
    let block = wfwc_rule_core::Rule::new(
        "blockid",
        Action::Block,
        wfwc_rule_core::Target::Program {
            path: WindowsPath::new(path),
            signer: None,
            limit: None,
        },
        wfwc_rule_core::Expiry::Forever,
    );
    let allow = wfwc_rule_core::Rule::new(
        "allowid",
        Action::Allow,
        wfwc_rule_core::Target::Port {
            port: 25565,
            protocol: wfwc_rule_core::PortProtocol::Tcp,
        },
        wfwc_rule_core::Expiry::Forever,
    );
    env.change_answers.push_back(ChangeAnswer::Changed {
        undo_remaining_seconds: 60,
        conflicts: vec![wfwc_service_messages::RuleConflictNotice {
            program: WindowsPath::new(path),
            block,
            allow,
        }],
    });
    let (code, output) = run_words(&mut env, &["open", "25565"]);
    assert_eq!(code, 1, "output: {output}");
    assert!(
        output.contains("a block wins over an open port"),
        "output: {output}"
    );
    assert!(output.contains("wfwc allow java.exe"), "output: {output}");
}

/// Undo of an opened port says when another rule still lets visitors in.
#[test]
fn undo_port_names_another_rule_that_still_lets_visitors_in() {
    let mut env = FakeEnvironment::new().with_input("n");
    env.now = 1_000_030;
    env.all_other_rules = Ok(vec![FakeEnvironment::other_rule(
        "Java",
        Action::Allow,
        "25565",
    )]);
    env.service_state_answer = ReadAnswer::Value(state_with_last_change(
        UndoneChange::PortOpened {
            port: 25565,
            restored_rule_name: None,
        },
        UndoAfter::NotRecorded,
        1_000_000,
        true,
        1_000_030,
    ));
    let (code, output) = run_words(&mut env, &["undo"]);
    assert_eq!(code, 1);
    assert!(flat_text(&output).contains(
        "30 seconds ago you let in visitors on port 25565. The rule \"Java\" still lets them in."
    ));

    let mut unreadable = FakeEnvironment::new().with_input("n");
    unreadable.now = 1_000_030;
    unreadable.all_other_rules = Err("cannot read rules".to_string());
    unreadable.service_state_answer = ReadAnswer::Value(state_with_last_change(
        UndoneChange::PortOpened {
            port: 25565,
            restored_rule_name: None,
        },
        UndoAfter::NotRecorded,
        1_000_000,
        true,
        1_000_030,
    ));
    let (code2, output2) = run_words(&mut unreadable, &["undo"]);
    assert_eq!(code2, 1);
    assert!(flat_text(&output2).contains(
        "30 seconds ago you let in visitors on port 25565. Other rules could not be read, so what happens to visitors now is unknown."
    ));
}

/// Opening a port lets in people on a home network.
/// When Windows takes this one for another kind,
/// that is said before the change and after it.
#[test]
fn opening_a_port_says_when_this_network_is_not_a_home_network() {
    use wfwc_rule_core::screen::ThisNetwork;
    for (network, before, after) in [
        (ThisNetwork::Home, "", "also needs your router"),
        (
            ThisNetwork::Public,
            "takes the network this PC is on for a public one, so people there stay out",
            "so nobody there gets in yet",
        ),
        (
            ThisNetwork::Work,
            "on a work network now, and people there stay out",
            "so nobody there gets in",
        ),
    ] {
        let mut env = FakeEnvironment::new()
            .with_input("y")
            .with_change(ChangeAnswer::Changed {
                undo_remaining_seconds: 60,
                conflicts: Vec::new(),
            });
        env.firewall.this_network = network;
        let (code, output) = run_words(&mut env, &["open", "25565"]);
        assert_eq!(code, 0, "{output}");
        let words: String = flat_text(&output);
        assert!(words.contains(before), "{network:?}: {words}");
        assert!(words.contains(after), "{network:?}: {words}");
        assert_eq!(
            words.contains("stay out"),
            network != ThisNetwork::Home,
            "{network:?}: {words}"
        );
    }
}

/// A rule of Windows for one port,
/// address,
/// service or account is never said to keep the program off the internet,
/// because every other way stays open.
#[test]
fn a_limited_rule_of_windows_does_not_decide_whether_a_program_gets_out() {
    let mut whole = FakeEnvironment::other_rule("whole", Action::Block, "");
    whole.direction = wfwc_rule_core::Direction::Outgoing;
    whole.application_name = r"C:\Apps\ace.exe".to_string();
    let decides = crate::other_rule_decisions::decides_whether_its_program_gets_out;
    assert!(decides(&whole));
    let limits: [(&str, fn(&mut wfwc_service_messages::OtherRule)); 8] = [
        ("port", |rule| rule.remote_ports = "25".to_string()),
        ("address", |rule| {
            rule.remote_addresses = "192.0.2.1/32".to_string()
        }),
        ("service", |rule| rule.service_name = "Dnscache".to_string()),
        ("adapter", |rule| {
            rule.interfaces = vec!["Wi-Fi".to_string()]
        }),
        ("adapter kind", |rule| {
            rule.interface_types = "Wireless".to_string()
        }),
        ("Store app", |rule| {
            rule.package_id = "S-1-15-2-1".to_string()
        }),
        ("account", |rule| {
            rule.user_authorized = "D:(A;;CC;;;BU)".to_string()
        }),
        ("switched off", |rule| rule.enabled = false),
    ];
    for (name, limit) in limits {
        let mut limited = whole.clone();
        limit(&mut limited);
        assert!(!decides(&limited), "{name}");
    }
}

/// Undoing a program block or allow names a rule of Windows that decides afterwards.
#[test]
fn undo_of_program_allow_or_block_names_rule_of_windows_deciding_afterwards() {
    let path = r"C:\trial-allow\win2.exe";
    let mut blocked = FakeEnvironment::new().with_input("n");
    blocked.now = 1_000_036;
    let mut win_block = FakeEnvironment::other_rule("trial-win-block", Action::Block, "");
    win_block.direction = wfwc_rule_core::Direction::Outgoing;
    win_block.application_name = path.to_string();
    blocked.all_other_rules = Ok(vec![win_block]);
    blocked.service_state_answer = ReadAnswer::Value(state_with_last_change(
        UndoneChange::ProgramBlocked {
            path: WindowsPath::new(path),
        },
        UndoAfter::NobodyDecided {
            windows_allows: false,
        },
        1_000_000,
        true,
        1_000_036,
    ));
    let (code, output) = run_words(&mut blocked, &["undo"]);
    assert_eq!(code, 1);
    assert!(
        flat_text(&output).contains(
            "36 seconds ago you blocked win2.exe. The rule \"trial-win-block\" keeps win2.exe off the internet."
        ),
        "output: {output}"
    );
    assert!(
        !flat_text(&output).contains("Nobody has decided"),
        "output: {output}"
    );

    let mut allowed = FakeEnvironment::new().with_input("n");
    allowed.now = 1_000_036;
    let mut win_allow = FakeEnvironment::other_rule("trial-win-allow", Action::Allow, "");
    win_allow.direction = wfwc_rule_core::Direction::Outgoing;
    win_allow.application_name = path.to_string();
    allowed.all_other_rules = Ok(vec![win_allow]);
    allowed.service_state_answer = ReadAnswer::Value(state_with_last_change(
        UndoneChange::ProgramBlocked {
            path: WindowsPath::new(path),
        },
        UndoAfter::NobodyDecided {
            windows_allows: false,
        },
        1_000_000,
        true,
        1_000_036,
    ));
    let (code2, output2) = run_words(&mut allowed, &["undo"]);
    assert_eq!(code2, 1);
    assert!(
        flat_text(&output2).contains(
            "36 seconds ago you blocked win2.exe. The rule \"trial-win-allow\" lets win2.exe use the internet."
        ),
        "output: {output2}"
    );
}

/// A Windows block still wins over an earlier allowed decision restored by undo.
#[test]
fn undo_of_program_with_earlier_allow_names_windows_block_over_it() {
    let path = r"C:\Apps\win2.exe";
    let mut env = FakeEnvironment::new().with_input("n");
    env.now = 1_000_036;
    let mut win_block = FakeEnvironment::other_rule("trial-win-block", Action::Block, "");
    win_block.direction = wfwc_rule_core::Direction::Outgoing;
    win_block.application_name = path.to_string();
    env.all_other_rules = Ok(vec![win_block]);
    env.service_state_answer = ReadAnswer::Value(state_with_last_change(
        UndoneChange::ProgramBlocked {
            path: WindowsPath::new(path),
        },
        UndoAfter::EarlierDecision {
            action: Action::Allow,
            expiry: Some(Expiry::Forever),
        },
        1_000_000,
        true,
        1_000_036,
    ));
    let (code, output) = run_words(&mut env, &["undo"]);
    assert_eq!(code, 1);
    assert!(
        flat_text(&output).contains(
            "36 seconds ago you blocked win2.exe. The rule \"trial-win-block\" keeps win2.exe off the internet."
        ),
        "output: {output}"
    );
    assert!(
        !flat_text(&output).contains("It will be allowed again"),
        "output: {output}"
    );
}

/// Undoing a deleted own answer names a Windows block over the restored allow.
#[test]
fn undo_of_deleted_own_answer_names_windows_block_over_it() {
    let path = r"C:\trial-own\winprog.exe";
    let deleted: UndoneChange = UndoneChange::RuleDeleted {
        name: None,
        rule: RuleChoice {
            action: Action::Allow,
            direction: wfwc_rule_core::Direction::Outgoing,
            networks: Networks::ALL,
            address: None,
            local_port: None,
            remote_port: None,
            program_path: Some(WindowsPath::new(path)),
            came_with_windows: false,
        },
    };
    let mut blocked = FakeEnvironment::new().with_input("n");
    blocked.now = 1_000_036;
    let mut win_block = FakeEnvironment::other_rule("trial-win-block", Action::Block, "");
    win_block.direction = wfwc_rule_core::Direction::Outgoing;
    win_block.application_name = path.to_string();
    blocked.all_other_rules = Ok(vec![win_block]);
    blocked.service_state_answer = ReadAnswer::Value(state_with_last_change(
        deleted.clone(),
        UndoAfter::NotRecorded,
        1_000_000,
        true,
        1_000_036,
    ));
    let (code, output) = run_words(&mut blocked, &["undo"]);
    assert_eq!(code, 1);
    assert!(
        flat_text(&output).contains(
            "36 seconds ago you deleted a rule that lets winprog.exe use the internet. The rule \"trial-win-block\" keeps winprog.exe off the internet."
        ),
        "output: {output}"
    );
    assert!(
        !flat_text(&output).contains("can use the internet again"),
        "output: {output}"
    );

    let mut open = FakeEnvironment::new().with_input("n");
    open.now = 1_000_036;
    open.all_other_rules = Ok(Vec::new());
    open.service_state_answer = ReadAnswer::Value(state_with_last_change(
        deleted,
        UndoAfter::NotRecorded,
        1_000_000,
        true,
        1_000_036,
    ));
    let (code2, output2) = run_words(&mut open, &["undo"]);
    assert_eq!(code2, 1);
    assert!(
        flat_text(&output2).contains("winprog.exe can use the internet again."),
        "output: {output2}"
    );
}

/// Undoing a folder decision names a rule of Windows that still decides about a program inside it.
#[test]
fn undo_of_folder_names_rule_of_windows_deciding_about_its_program() {
    let mut env = FakeEnvironment::new().with_input("n");
    env.now = 1_000_036;
    let mut win_block = FakeEnvironment::other_rule("trial-win-block", Action::Block, "");
    win_block.direction = wfwc_rule_core::Direction::Outgoing;
    win_block.application_name = r"C:\trial-allow\win2.exe".to_string();
    env.all_other_rules = Ok(vec![win_block]);
    env.service_state_answer = ReadAnswer::Value(state_with_last_change(
        UndoneChange::FolderBlocked {
            path: WindowsPath::new(r"C:\trial-allow"),
        },
        UndoAfter::NobodyDecided {
            windows_allows: true,
        },
        1_000_000,
        true,
        1_000_036,
    ));
    let (code, output) = run_words(&mut env, &["undo"]);
    assert_eq!(code, 1);
    assert!(
        flat_text(&output).contains(
            "36 seconds ago you blocked the folder C:\\trial-allow. The rule \"trial-win-block\" keeps win2.exe off the internet."
        ),
        "output: {output}"
    );
}

/// Opening a port names another rule that also lets visitors in.
#[test]
fn open_port_names_another_rule_that_also_lets_visitors_in() {
    let mut env = FakeEnvironment::new().with_input("n");
    env.all_other_rules = Ok(vec![FakeEnvironment::other_rule(
        "Java allow",
        Action::Allow,
        "25565",
    )]);
    let (code, output) = run_words(&mut env, &["open", "25565"]);
    assert_eq!(code, 1);
    assert!(
        flat_text(&output).contains("The rule \"Java allow\" also lets visitors in on port 25565.")
    );
}

/// Undo of an allow over rules says that the rules come back and what applied before.
#[test]
fn undo_of_allow_over_rules_names_restored_rules_and_earlier_state() {
    let path = r"C:\Program Files\Google\Chrome\Application\chrome.exe";
    let mut env = FakeEnvironment::new().with_input("n");
    env.now = 1_000_020;
    env.service_state_answer = ReadAnswer::Value(state_with_last_change(
        UndoneChange::ProgramAllowed {
            path: WindowsPath::new(path),
            restored_rule_names: vec!["Block One".to_string(), "Block Two".to_string()],
        },
        UndoAfter::NobodyDecided {
            windows_allows: false,
        },
        1_000_000,
        true,
        1_000_020,
    ));
    let (code, output) = run_words(&mut env, &["undo"]);
    assert_eq!(code, 1);
    let flat: String = flat_text(&output);
    assert!(
        flat.contains("20 seconds ago you allowed chrome.exe. Nobody had decided about it before."),
        "output: {output}"
    );
    assert!(
        flat.contains("The rules \"Block One\" and \"Block Two\" come back."),
        "output: {output}"
    );
    assert!(
        !flat.contains("It will be blocked again."),
        "output: {output}"
    );
}
