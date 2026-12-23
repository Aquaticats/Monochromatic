//! Controls for `wfwc rules`,
//! changing or deleting rules and `wfwc setup`.

use wfwc_rule_core::screen::{
    RuleChoice,
    SetupStep,
};
use wfwc_rule_core::{
    Action,
    Expiry,
    Limit,
    Networks,
    PortLimit,
    PortProtocol,
    Rule,
    Target,
    WindowsPath,
};
use wfwc_service_messages::{
    AnswerView,
    AnswersView,
    Remaining,
};

use crate::environment::{
    ChangeAnswer,
    ProgramDescription,
    ReadAnswer,
    SetupOutcome,
};
use crate::fake_environment_tests::{
    FakeEnvironment,
    run_words,
};

fn answers(views: Vec<AnswerView>) -> AnswersView {
    return AnswersView {
        now_unix_seconds: 1_000_000,
        current_boot_id: 7,
        answers: views,
    };
}

fn cargo_rule() -> Rule {
    return Rule::new(
        "id1",
        Action::Allow,
        Target::Program {
            path: WindowsPath::new(r"C:\Games\cargo.exe"),
            signer: None,
            limit: None,
        },
        Expiry::Forever,
    );
}

fn adobe_folder_rule() -> Rule {
    return Rule::new(
        "id2",
        Action::Block,
        Target::Folder {
            path: WindowsPath::new(r"C:\Program Files\Adobe"),
        },
        Expiry::Forever,
    );
}

fn port_rule() -> Rule {
    return Rule::new(
        "id3",
        Action::Allow,
        Target::Port {
            port: 25565,
            protocol: PortProtocol::Tcp,
        },
        Expiry::Forever,
    );
}

#[test]
fn rules_list_shows_own_answers_and_hint_after_enter() {
    let mut env = FakeEnvironment::new().with_input("");
    env.descriptions.insert(
        r"C:\Games\cargo.exe".to_string(),
        ProgramDescription {
            product_name: Some("Cargo".to_string()),
            signer: None,
        },
    );
    env.service_answers_answer = ReadAnswer::Value(answers(vec![
        AnswerView {
            rule: adobe_folder_rule(),
            remaining: Remaining::Forever,
            folder_program_count: Some(267),
        },
        AnswerView {
            rule: cargo_rule(),
            remaining: Remaining::Forever,
            folder_program_count: None,
        },
        AnswerView {
            rule: port_rule(),
            remaining: Remaining::Forever,
            folder_program_count: None,
        },
    ]));
    env.listening = Some(FakeEnvironment::program(
        r"C:\Program Files\Java\bin\java.exe",
        None,
        None,
        0,
    ));
    let (code, output) = run_words(&mut env, &["rules"]);
    assert_eq!(code, 0);
    assert!(output.contains("What you decided:"));
    assert!(output.contains("267 programs"));
    assert!(output.contains("Cargo"));
    assert!(output.contains("visitors  port 25565"));
    assert!(output.contains("wfwc rules file sharing"));
    assert_eq!(
        env.rules_list
            .as_ref()
            .map(|list| return list.own_rules.len()),
        Some(3)
    );
}

#[test]
fn rules_list_empty_and_service_failures() {
    let mut empty = FakeEnvironment::new();
    let (code, output) = run_words(&mut empty, &["rules"]);
    assert_eq!(code, 0);
    assert!(output.contains("You have not decided anything yet."));

    let mut silent = FakeEnvironment::new();
    silent.service_state_answer = ReadAnswer::NoAnswer;
    let (code2, output2) = run_words(&mut silent, &["rules"]);
    assert_eq!(code2, 1);
    assert!(output2.contains("not running"));

    let mut answers_silent = FakeEnvironment::new();
    answers_silent.service_answers_answer = ReadAnswer::NoAnswer;
    let (code3, output3) = run_words(&mut answers_silent, &["rules"]);
    assert_eq!(code3, 1);
    assert!(output3.contains("did not answer"));

    let mut refused = FakeEnvironment::new();
    refused.service_answers_answer = ReadAnswer::Refused("answers failed".to_string());
    let (code4, output4) = run_words(&mut refused, &["rules"]);
    assert_eq!(code4, 1);
    assert!(output4.contains("answers failed"));
}

#[test]
fn delete_own_program_folder_and_port_answers_confirm_and_change() {
    let cases: Vec<(Rule, &str, &str, Option<u32>)> = vec![
        (
            cargo_rule(),
            "d",
            "This forgets your answer for cargo.exe.",
            None,
        ),
        (
            adobe_folder_rule(),
            "d",
            "This forgets your answer for C:\\Program Files\\Adobe",
            Some(267),
        ),
        (port_rule(), "d", "This closes port 25565 again.", None),
    ];
    for (rule, action, expected, folder_count) in cases {
        let mut env = FakeEnvironment::new()
            .with_inputs(&["1", action, "y"])
            .with_change(ChangeAnswer::Changed {
                undo_remaining_seconds: 60,
            });
        env.service_answers_answer = ReadAnswer::Value(answers(vec![AnswerView {
            rule,
            remaining: Remaining::Forever,
            folder_program_count: folder_count,
        }]));
        let (code, output) = run_words(&mut env, &["rules"]);
        assert_eq!(code, 0);
        assert!(output.contains(expected), "expected {expected} in {output}");
        assert!(output.contains("Windows asks for your permission"));
    }
}

#[test]
fn change_own_rule_action_and_duration_confirm_and_change() {
    let rule = adobe_folder_rule();
    let mut action_env = FakeEnvironment::new()
        .with_inputs(&["1", "c", "1", "y"])
        .with_change(ChangeAnswer::Changed {
            undo_remaining_seconds: 60,
        });
    action_env.service_answers_answer = ReadAnswer::Value(answers(vec![AnswerView {
        rule: rule.clone(),
        remaining: Remaining::Forever,
        folder_program_count: Some(267),
    }]));
    let (code, output) = run_words(&mut action_env, &["rules"]);
    assert_eq!(code, 0);
    assert!(output.contains("Blocked: C:\\Program Files\\Adobe, until you change it"));
    assert!(output.contains("\"C:\\Program Files\\Adobe\" will let"));
    assert!(output.contains("Done."));

    let mut duration_env = FakeEnvironment::new()
        .with_inputs(&["1", "c", "2", "2", "y"])
        .with_change(ChangeAnswer::Changed {
            undo_remaining_seconds: 60,
        });
    duration_env.service_answers_answer = ReadAnswer::Value(answers(vec![AnswerView {
        rule: rule.clone(),
        remaining: Remaining::Forever,
        folder_program_count: Some(267),
    }]));
    let (code2, output2) = run_words(&mut duration_env, &["rules"]);
    assert_eq!(code2, 0);
    assert!(output2.contains("1  5 minutes"));
    assert!(output2.contains("will now last 1 hour."));
    assert!(output2.contains("Until now it lasted until you change it."));
}

#[test]
fn change_own_rule_duration_choices_cover_every_expiry() {
    for index in 1..=5usize {
        let mut env = FakeEnvironment::new()
            .with_inputs(&["1", "c", "2", index.to_string().as_str(), "y"])
            .with_change(ChangeAnswer::Changed {
                undo_remaining_seconds: 60,
            });
        env.service_answers_answer = ReadAnswer::Value(answers(vec![AnswerView {
            rule: cargo_rule(),
            remaining: Remaining::Forever,
            folder_program_count: None,
        }]));
        let (code, output) = run_words(&mut env, &["rules"]);
        assert_eq!(code, 0, "choice {index}");
        assert!(
            output.contains("cargo.exe will now last"),
            "output: {output}"
        );
    }
}

#[test]
fn rules_question_answers_leave_without_change() {
    let mut env = FakeEnvironment::new().with_input("");
    env.service_answers_answer = ReadAnswer::Value(answers(vec![AnswerView {
        rule: cargo_rule(),
        remaining: Remaining::Forever,
        folder_program_count: None,
    }]));
    let (code, output) = run_words(&mut env, &["rules"]);
    assert_eq!(code, 0);
    assert!(output.contains("To find any other rule on this PC"));

    let mut leave_action = FakeEnvironment::new().with_inputs(&["1", ""]);
    leave_action.service_answers_answer = ReadAnswer::Value(answers(vec![AnswerView {
        rule: cargo_rule(),
        remaining: Remaining::Forever,
        folder_program_count: None,
    }]));
    let (code2, output2) = run_words(&mut leave_action, &["rules"]);
    assert_eq!(code2, 1);
    assert!(output2.contains("Nothing was changed."));
}

#[test]
fn search_other_rules_finds_two_same_named_rules_and_deletes_one() {
    let mut public = FakeEnvironment::other_rule("File sharing", Action::Allow, "445");
    public.networks = Networks {
        domain: false,
        private: false,
        public: true,
    };
    let mut home = FakeEnvironment::other_rule("File sharing", Action::Allow, "445");
    home.networks = Networks::HOME;
    home.remote_addresses = "LocalSubnet".to_string();
    let mut env = FakeEnvironment::new()
        .with_inputs(&["2", "d", "y"])
        .with_change(ChangeAnswer::Changed {
            undo_remaining_seconds: 60,
        });
    env.all_other_rules = Ok(vec![home.clone(), public.clone()]);
    let (code, output) = run_words(&mut env, &["rules", "file", "sharing"]);
    assert_eq!(code, 0);
    assert!(output.contains("Two rules are named \"File sharing\". Both came with Windows."));
    assert!(output.contains("lets in your home network"));
    assert!(output.contains("lets in any public network"));
    assert!(output.contains("Home still can."));
    assert!(output.contains("This rule came with Windows."));
    assert_eq!(
        env.rules_list
            .as_ref()
            .map(|list| return list.other_rules.len()),
        Some(2)
    );
}

#[test]
fn search_other_rules_changes_action_port_and_audience() {
    let mut rule = FakeEnvironment::other_rule("File sharing", Action::Allow, "445");
    rule.networks = Networks {
        domain: false,
        private: false,
        public: true,
    };
    let cases: Vec<(Vec<&str>, &str)> = vec![
        (
            vec!["1", "c", "1", "y"],
            "\"File sharing\" will keep out people on any public network on port 445.",
        ),
        (
            vec!["1", "c", "2", "446", "y"],
            "\"File sharing\" will let in people on any public network on port 446.",
        ),
        (
            vec!["1", "c", "3", "1", "y"],
            "\"File sharing\" will let in people on your home network on port 445.",
        ),
    ];
    for (answers_script, expected) in cases {
        let mut env = FakeEnvironment::new()
            .with_inputs(&answers_script)
            .with_change(ChangeAnswer::Changed {
                undo_remaining_seconds: 60,
            });
        env.all_other_rules = Ok(vec![rule.clone()]);
        let (code, output) = run_words(&mut env, &["rules", "file"]);
        assert_eq!(code, 0, "script {answers_script:?}");
        assert!(output.contains(expected), "expected {expected} in {output}");
    }
}

#[test]
fn search_other_rules_reports_empty_leave_and_errors() {
    let mut empty = FakeEnvironment::new();
    let (code, output) = run_words(&mut empty, &["rules", "vpn", "tunnel"]);
    assert_eq!(code, 0);
    assert!(output.contains("No rule on this PC has \"vpn tunnel\" in its name."));

    let mut rule = FakeEnvironment::other_rule("File sharing", Action::Allow, "445");
    rule.networks = Networks {
        domain: false,
        private: false,
        public: true,
    };
    let mut leave = FakeEnvironment::new().with_input("");
    leave.all_other_rules = Ok(vec![rule.clone()]);
    let (code2, output2) = run_words(&mut leave, &["rules", "file"]);
    assert_eq!(code2, 1);
    assert!(output2.contains("Nothing was changed."));

    let mut error = FakeEnvironment::new();
    error.all_other_rules = Err("cannot read the firewall".to_string());
    let (code3, output3) = run_words(&mut error, &["rules", "file"]);
    assert_eq!(code3, 1);
    assert!(output3.contains("cannot read the firewall"));
}

#[test]
fn other_rule_change_asks_with_its_name_and_shows_every_answer() {
    let mut rule = FakeEnvironment::other_rule("File sharing", Action::Allow, "445");
    rule.networks = Networks {
        domain: false,
        private: false,
        public: true,
    };
    let cases: Vec<(ChangeAnswer, i32, &str)> = vec![
        (
            ChangeAnswer::PermissionDenied,
            1,
            "You did not give permission",
        ),
        (ChangeAnswer::NoAnswer, 1, "did not answer"),
        (
            ChangeAnswer::NotAsSeen {
                detail: "rule changed".to_string(),
            },
            1,
            "Something changed since you looked",
        ),
        (
            ChangeAnswer::Refused {
                reason: "policy manages it".to_string(),
            },
            1,
            "That did not work",
        ),
    ];
    for (answer, expected_code, expected_text) in cases {
        let mut env = FakeEnvironment::new()
            .with_inputs(&["1", "d", "y"])
            .with_change(answer);
        env.all_other_rules = Ok(vec![rule.clone()]);
        let (code, output) = run_words(&mut env, &["rules", "file"]);
        assert_eq!(code, expected_code);
        assert!(
            output.contains(expected_text),
            "expected {expected_text} in {output}"
        );
    }
}

#[test]
fn setup_recognizes_an_older_version_and_changes_nothing() {
    let mut env = FakeEnvironment::new();
    env.setup_state = Ok(crate::setup_plan::SetupState {
        older_version: true,
        ..crate::setup_plan::SetupState::default()
    });
    let (code, output) = run_words(&mut env, &["setup"]);
    assert_eq!(code, 1);
    assert!(output.contains("An older version of wfwc is installed on this PC."));
    assert!(output.contains("changes nothing"));
    assert!(env.setup_steps_seen.is_empty());
}

#[test]
fn setup_with_nothing_wrong_says_everything_holds() {
    let mut env = FakeEnvironment::new();
    let (code, output) = run_words(&mut env, &["setup"]);
    assert_eq!(code, 0);
    assert!(output.contains("Everything is already set up."));
    assert!(env.setup_steps_seen.is_empty());
}

#[test]
fn setup_plans_asks_once_and_reports_what_holds() {
    let mut env = FakeEnvironment::new().with_input("y");
    env.setup_state = Ok(crate::setup_plan::SetupState {
        older_version: false,
        programs_present: false,
        service_installed: false,
        service_running: false,
        recording: false,
        on_path: false,
        firewall_off: false,
        firewall_kept_off_by_policy: false,
    });
    let (code, output) = run_words(&mut env, &["setup"]);
    assert_eq!(code, 0);
    assert!(output.contains("wfwc setup will:"));
    assert!(output.contains("1  put the programs in C:\\Program Files\\wfwc"));
    assert!(output.contains("2  install the background service"));
    assert!(output.contains("3  start the background service"));
    assert!(output.contains("4  switch on recording of refused connections"));
    assert!(output.contains("5  put C:\\Program Files\\wfwc on the PATH"));
    assert!(output.contains("Type y to do it"));
    assert!(output.contains("wfwc is set up."));
    assert_eq!(env.setup_steps_seen.len(), 1);
    assert_eq!(env.setup_steps_seen[0].len(), 5);
}

#[test]
fn setup_enter_or_non_terminal_without_yes_changes_nothing_and_partial_holds_exit_one() {
    let mut enter_env = FakeEnvironment::new().with_input("");
    enter_env.setup_state = Ok(crate::setup_plan::SetupState {
        older_version: false,
        programs_present: false,
        service_installed: true,
        service_running: true,
        recording: true,
        on_path: true,
        firewall_off: false,
        firewall_kept_off_by_policy: false,
    });
    let (code, output) = run_words(&mut enter_env, &["setup"]);
    assert_eq!(code, 1);
    assert!(output.contains("Nothing was changed."));
    assert!(enter_env.setup_steps_seen.is_empty());

    let mut pipe = FakeEnvironment::new();
    pipe.terminal = false;
    pipe.setup_state = enter_env.setup_state.clone();
    let (code2, output2) = run_words(&mut pipe, &["setup"]);
    assert_eq!(code2, 1);
    assert!(output2.contains("add  --yes  to the command"));

    let mut partial = FakeEnvironment::new().with_input("y");
    partial.setup_state = enter_env.setup_state.clone();
    partial.setup_outcome = SetupOutcome::Done(wfwc_rule_core::screen::SetupHolds {
        folder: WindowsPath::new(r"C:\Program Files\wfwc"),
        programs_present: true,
        service_installed: true,
        service_running: true,
        recording: false,
        on_path: true,
        firewall_on: true,
        firewall_kept_off_by_policy: false,
    });
    let (code3, output3) = run_words(&mut partial, &["setup"]);
    assert_eq!(code3, 1);
    assert!(output3.contains("not everything holds"));
    assert!(output3.contains("Refused connections are not recorded."));
}

#[test]
fn setup_permission_denied_and_failed_have_their_screens() {
    let mut denied = FakeEnvironment::new().with_input("y");
    denied.setup_state = Ok(crate::setup_plan::SetupState {
        older_version: false,
        programs_present: true,
        service_installed: true,
        service_running: true,
        recording: false,
        on_path: true,
        firewall_off: false,
        firewall_kept_off_by_policy: false,
    });
    denied.setup_outcome = SetupOutcome::PermissionDenied;
    let (code, output) = run_words(&mut denied, &["setup"]);
    assert_eq!(code, 1);
    assert!(output.contains("You did not give permission"));

    let mut failed = FakeEnvironment::new().with_input("y");
    failed.setup_state = denied.setup_state.clone();
    failed.setup_outcome = SetupOutcome::Failed("cannot copy files".to_string());
    let (code2, output2) = run_words(&mut failed, &["setup"]);
    assert_eq!(code2, 1);
    assert!(output2.contains("cannot copy files"));

    let mut inspect_error = FakeEnvironment::new();
    inspect_error.setup_state = Err("cannot read PATH".to_string());
    let (code3, output3) = run_words(&mut inspect_error, &["setup"]);
    assert_eq!(code3, 1);
    assert!(output3.contains("cannot read PATH"));
}

#[test]
fn setup_plan_only_contains_wrong_items_and_every_fix_order() {
    let folder = WindowsPath::new(r"C:\Program Files\wfwc");
    let none_wrong = crate::setup_plan::SetupState {
        older_version: false,
        programs_present: true,
        service_installed: true,
        service_running: true,
        recording: true,
        on_path: true,
        firewall_off: false,
        firewall_kept_off_by_policy: false,
    };
    assert!(
        crate::setup_plan::plan_setup(&none_wrong, &folder)
            .steps
            .is_empty()
    );
    let only_recording = crate::setup_plan::SetupState {
        recording: false,
        ..none_wrong.clone()
    };
    let plan = crate::setup_plan::plan_setup(&only_recording, &folder);
    assert_eq!(plan.steps, vec![SetupStep::SwitchOnRecording]);
    let older = crate::setup_plan::SetupState {
        older_version: true,
        ..none_wrong
    };
    assert!(crate::setup_plan::older_version_installed(&older));
}

#[test]
fn rule_choice_from_rule_and_other_cover_limited_and_folder_and_port() {
    let limited = Rule::new(
        "id4",
        Action::Allow,
        Target::Program {
            path: WindowsPath::new(r"C:\Games\a.exe"),
            signer: None,
            limit: Some(Limit::Port {
                port: PortLimit {
                    port: 443,
                    protocol: PortProtocol::Tcp,
                },
            }),
        },
        Expiry::At {
            unix_seconds: 2_000_000,
        },
    );
    let choice: RuleChoice = crate::rule_shapes::rule_choice_from_rule(&limited);
    assert_eq!(choice.remote_port, Some(443));
    assert_eq!(choice.direction, wfwc_rule_core::Direction::Outgoing);
    let folder_choice = crate::rule_shapes::rule_choice_from_rule(&adobe_folder_rule());
    assert_eq!(
        folder_choice.program_path,
        Some(WindowsPath::new(r"C:\Program Files\Adobe"))
    );
    let port_choice = crate::rule_shapes::rule_choice_from_rule(&port_rule());
    assert_eq!(port_choice.local_port, Some(25565));
    let mut other = FakeEnvironment::other_rule("Print", Action::Allow, "631");
    other.application_name = r"C:\Windows\System32\spoolsv.exe".to_string();
    let other_choice = crate::rule_shapes::rule_choice_from_other(&other);
    assert_eq!(other_choice.local_port, Some(631));
    assert!(other_choice.came_with_windows);
    let with_port = crate::rule_shapes::other_rule_with_port(&other, 632);
    assert_eq!(with_port.local_ports, "632");
    let with_action = crate::rule_shapes::other_rule_with_action(&other, Action::Block);
    assert_eq!(with_action.action, Action::Block);
    let with_networks = crate::rule_shapes::other_rule_with_networks(&other, Networks::ALL);
    assert_eq!(with_networks.networks, Networks::ALL);
}

#[test]
fn a_second_setup_keeps_all_answers() {
    let mut env = FakeEnvironment::new();
    env.service_answers_answer = ReadAnswer::Value(answers(vec![AnswerView {
        rule: cargo_rule(),
        remaining: Remaining::Forever,
        folder_program_count: None,
    }]));
    let (code, output) = run_words(&mut env, &["setup"]);
    assert_eq!(code, 0);
    assert!(output.contains("Everything is already set up."));
    let kept = env.service_answers_answer.clone();
    match kept {
        ReadAnswer::Value(view) => assert_eq!(view.answers.len(), 1),
        _ => panic!("the answer stays"),
    }
    let (code_again, output_again) = run_words(&mut env, &["rules"]);
    assert_eq!(code_again, 0);
    assert!(output_again.contains("cargo.exe"), "output: {output_again}");
}
