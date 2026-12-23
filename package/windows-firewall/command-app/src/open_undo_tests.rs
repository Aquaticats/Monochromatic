//! Controls for `wfwc open` and `wfwc undo`,
//! their questions and every service reply.

use wfwc_rule_core::screen::UndoneChange;
use wfwc_rule_core::screen::UndoneChange as ScreenUndoneChange;
use wfwc_rule_core::{
    Action,
    WindowsPath,
};

use crate::environment::{
    ChangeAnswer,
    ReadAnswer,
};
use crate::fake_environment_tests::{
    FakeEnvironment,
    run_words,
};
use crate::saved::SavedLastChange;

fn last_allow_change(path: &str) -> SavedLastChange {
    return SavedLastChange {
        made_at_unix_seconds: 1_000_000,
        undo: ScreenUndoneChange::ProgramAllowed {
            path: WindowsPath::new(path),
        },
    };
}

#[test]
fn open_port_names_waiting_program_and_blocking_rule_then_done() {
    let mut env = FakeEnvironment::new()
        .with_input("y")
        .with_change(ChangeAnswer::Changed {
            undo_remaining_seconds: 60,
            conflicts: Vec::new(),
        });
    env.listening = Some(FakeEnvironment::program(
        r"C:\Program Files\Java\bin\java.exe",
        None,
        None,
        0,
    ));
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
    assert!(env.last_change.is_some());
    let undo = &env.last_change.as_ref().expect("undo saved").undo;
    assert_eq!(
        *undo,
        ScreenUndoneChange::PortOpened {
            port: 25565,
            restored_rule_name: Some("Java".to_string()),
        }
    );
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
}

#[test]
fn undo_too_late_says_so_and_points_to_rules() {
    let mut env = FakeEnvironment::new();
    env.now = 1_000_061;
    env.last_change = Some(last_allow_change(r"C:\Games\cargo.exe"));
    let (code, output) = run_words(&mut env, &["undo"]);
    assert_eq!(code, 1);
    assert!(output.contains("Your last change is more than a minute old"));
    assert!(output.contains("wfwc rules"));
}

#[test]
fn undo_within_a_minute_confirms_then_takes_back() {
    let path = r"C:\Program Files\Adobe\Acrobat DC\Acrobat\Acrobat.exe";
    let mut env = FakeEnvironment::new()
        .with_input("y")
        .with_change(ChangeAnswer::Undone);
    env.now = 1_000_020;
    env.last_change = Some(last_allow_change(path));
    let (code, output) = run_words(&mut env, &["undo"]);
    assert_eq!(code, 0);
    assert!(output.contains("20 seconds ago you allowed Acrobat.exe. It will be blocked again."));
    assert!(output.contains(path));
    assert!(output.contains("Type y to do it"));
    assert!(output.contains("Windows asks for your permission in its own window."));
    assert!(output.contains("Done."));
    assert!(env.last_change.is_none());
}

#[test]
fn undo_after_a_missing_answer_asks_again_and_changes_nothing_on_enter() {
    let mut env = FakeEnvironment::new().with_input("");
    env.now = 1_000_020;
    env.last_change = Some(SavedLastChange {
        made_at_unix_seconds: 1_000_000,
        undo: UndoneChange::ProgramAllowed {
            path: WindowsPath::new(r"C:\Games\cargo.exe"),
        },
    });
    let (code, output) = run_words(&mut env, &["undo"]);
    assert_eq!(code, 1);
    assert!(output.contains("Type y to do it"), "output: {output}");
    assert_eq!(env.change_calls, 0, "no change is sent without a fresh yes");
}

#[test]
fn undo_enter_alone_or_non_terminal_without_yes_changes_nothing() {
    let path = r"C:\Games\cargo.exe";
    let mut enter_env = FakeEnvironment::new().with_input("");
    enter_env.last_change = Some(last_allow_change(path));
    let (code, output) = run_words(&mut enter_env, &["undo"]);
    assert_eq!(code, 1);
    assert!(output.contains("Nothing was changed."));
    assert!(enter_env.last_change.is_some());

    let mut pipe = FakeEnvironment::new();
    pipe.terminal = false;
    pipe.last_change = Some(last_allow_change(path));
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
        env.last_change = Some(last_allow_change(path));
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
    env.last_change = Some(last_allow_change(r"C:\Games\cargo.exe"));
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
    env.last_change = Some(SavedLastChange {
        made_at_unix_seconds: 1_000_000,
        undo: UndoneChange::PortOpened {
            port: 25565,
            restored_rule_name: Some("Java".to_string()),
        },
    });
    let (code, output) = run_words(&mut env, &["undo"]);
    assert_eq!(code, 0);
    assert!(output.contains("30 seconds ago you let in visitors on port 25565."));
    assert!(output.contains("The rule \"Java\" comes back."));
}

#[test]
fn open_port_names_a_block_on_the_waiting_program_and_wfwc_allow() {
    let path = r"C:\Program Files\Java\bin\java.exe";
    let mut env = FakeEnvironment::new().with_input("y");
    env.listening = Some(FakeEnvironment::program(path, None, None, 0));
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
