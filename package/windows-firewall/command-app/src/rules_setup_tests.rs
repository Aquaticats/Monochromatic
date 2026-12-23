//! Controls for `wfwc rules`,
//! changing or deleting rules and `wfwc setup`.

/// What:
///     `wfwc_rule_core::screen::{ RuleChoice, SetupStep }` are a rule's screen description
///     and one confirmed setup step.
/// Why:
///     The controls compare change confirmations with rule choices and script setup steps.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { RuleChoice, SetupStep } from 'wfwc_rule_core';
/// ```
use wfwc_rule_core::screen::{
    RuleChoice,
    SetupStep,
};
/// What:
///     `wfwc_rule_core::{ Action, Expiry, Limit, Networks, PortLimit, PortProtocol, Rule, Target, WindowsPath }`
///     are the rule action,
///     expiry,
///     program limits,
///     networks,
///     port limits,
///     protocols,
///     stored answers,
///     targets and Windows paths.
/// Why:
///     The helpers build every kind of stored rule and folder or port answer these controls show.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { Action, Expiry, Limit, Networks, PortLimit, PortProtocol, Rule, Target, WindowsPath } from 'wfwc_rule_core';
/// ```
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
/// What:
///     `wfwc_service_messages::{ AnswerView, AnswersView, Remaining }` are one stored answer,
///     the whole list and how much time remains.
/// Why:
///     The controls script the list and search replies and the remaining times they show.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { AnswerView, AnswersView, Remaining } from 'wfwc_service_messages';
/// ```
use wfwc_service_messages::{
    AnswerView,
    AnswersView,
    Remaining,
};

/// What:
///     `crate::environment::{ ChangeAnswer, ProgramDescription, ReadAnswer, SetupOutcome }`
///     are the change and setup outcomes,
///     a program description and the service's read reply.
/// Why:
///     The controls script change outcomes,
///     program names,
///     service replies and setup results.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { ChangeAnswer, ProgramDescription, ReadAnswer, SetupOutcome } from './environment.ts';
/// ```
use crate::environment::{
    ChangeAnswer,
    ProgramDescription,
    ReadAnswer,
    SetupOutcome,
};
/// What:
///     `crate::fake_environment_tests::{ FakeEnvironment, run_words }` are the scripted host and
///     the helper that runs one word list through the real command line.
/// Why:
///     These controls run `wfwc rules` and `wfwc setup` end to end on Linux.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { FakeEnvironment, runWords } from './fake_environment_tests.ts';
/// ```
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

/// The rules list names a Windows service for a waiting svchost.exe and says when Windows does not name one.
#[test]
fn rules_list_names_waiting_svchost_service_and_unnamed_program() {
    let mut svchost_env = FakeEnvironment::new().with_input("");
    svchost_env.service_answers_answer = ReadAnswer::Value(answers(vec![AnswerView {
        rule: port_rule(),
        remaining: Remaining::Forever,
        folder_program_count: None,
        folder_new_today: 0,
        decided_by: wfwc_service_messages::DecidedBy::Person,
    }]));
    svchost_env.listening = ReadAnswer::Value(wfwc_rule_core::screen::WaitingProgram::Named {
        program: FakeEnvironment::program(r"C:\Windows\System32\svchost.exe", None, None, 0),
        services: vec!["RPC Endpoint Mapper".to_string()],
    });
    let (code, output) = run_words(&mut svchost_env, &["rules"]);
    assert_eq!(code, 0);
    assert!(
        output.contains("svchost.exe (Windows service: RPC Endpoint Mapper)"),
        "output: {output}"
    );

    let mut unnamed_env = FakeEnvironment::new().with_input("");
    unnamed_env.service_answers_answer = ReadAnswer::Value(answers(vec![AnswerView {
        rule: port_rule(),
        remaining: Remaining::Forever,
        folder_program_count: None,
        folder_new_today: 0,
        decided_by: wfwc_service_messages::DecidedBy::Person,
    }]));
    unnamed_env.listening = ReadAnswer::Value(wfwc_rule_core::screen::WaitingProgram::Unnamed);
    let (code2, output2) = run_words(&mut unnamed_env, &["rules"]);
    assert_eq!(code2, 0);
    assert!(
        output2.contains("a program Windows does not name"),
        "output: {output2}"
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
            folder_new_today: 0,
            decided_by: wfwc_service_messages::DecidedBy::Person,
        },
        AnswerView {
            rule: cargo_rule(),
            remaining: Remaining::Forever,
            folder_program_count: None,
            folder_new_today: 0,
            decided_by: wfwc_service_messages::DecidedBy::Person,
        },
        AnswerView {
            rule: port_rule(),
            remaining: Remaining::Forever,
            folder_program_count: None,
            folder_new_today: 0,
            decided_by: wfwc_service_messages::DecidedBy::Person,
        },
    ]));
    env.listening = ReadAnswer::Value(wfwc_rule_core::screen::WaitingProgram::Named {
        program: FakeEnvironment::program(r"C:\Program Files\Java\bin\java.exe", None, None, 0),
        services: Vec::new(),
    });
    let (code, output) = run_words(&mut env, &["rules"]);
    assert_eq!(code, 0);
    assert!(output.contains("What you decided:"));
    assert!(output.contains("267 programs"));
    assert!(output.contains("cargo.exe"));
    assert!(output.contains("visitors  port 25565"));
    assert!(output.contains("wfwc rules file sharing"));
    assert_eq!(
        env.rules_list
            .as_ref()
            .map(|list| return list.own_rules.len()),
        Some(3)
    );
}

/// A folder's row says how many of its programs follow another decision
/// and how many came today,
/// in the whole list and after a search.
#[test]
fn a_folder_row_tells_programs_with_their_own_decision_and_new_ones() {
    let mut program: Rule = cargo_rule();
    program.target = Target::Program {
        path: WindowsPath::new(r"C:\Program Files\Adobe\Reader\reader.exe"),
        signer: None,
        limit: None,
    };
    let whole_list: &[&str] = &["rules"];
    let search: &[&str] = &["rules", "adobe"];
    for words in [whole_list, search] {
        let mut env = FakeEnvironment::new().with_input("");
        env.service_answers_answer = ReadAnswer::Value(answers(vec![
            AnswerView {
                rule: adobe_folder_rule(),
                remaining: Remaining::Forever,
                folder_program_count: Some(267),
                folder_new_today: 1,
                decided_by: wfwc_service_messages::DecidedBy::Person,
            },
            AnswerView {
                rule: program.clone(),
                remaining: Remaining::Forever,
                folder_program_count: None,
                folder_new_today: 0,
                decided_by: wfwc_service_messages::DecidedBy::Person,
            },
        ]));
        let (_, output) = run_words(&mut env, words);
        assert!(
            flat_text(&output).contains("267 programs, 1 with its own decision, 1 new today"),
            "{words:?}: {output}"
        );
    }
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
            "This forgets what you decided about cargo.exe.",
            None,
        ),
        (
            adobe_folder_rule(),
            "d",
            "This forgets what you decided about C:\\Program Files\\Adobe",
            Some(267),
        ),
        (port_rule(), "d", "This closes port 25565 again.", None),
    ];
    for (rule, action, expected, folder_count) in cases {
        let mut env = FakeEnvironment::new()
            .with_inputs(&["1", action, "y"])
            .with_change(ChangeAnswer::Changed {
                undo_remaining_seconds: 60,
                conflicts: Vec::new(),
            });
        env.service_answers_answer = ReadAnswer::Value(answers(vec![AnswerView {
            rule,
            remaining: Remaining::Forever,
            folder_program_count: folder_count,
            folder_new_today: 0,
            decided_by: wfwc_service_messages::DecidedBy::Person,
        }]));
        let (code, output) = run_words(&mut env, &["rules"]);
        assert_eq!(code, 0);
        assert!(output.contains(expected), "expected {expected} in {output}");
        assert!(output.contains("Windows asks for your permission"));
    }
}

/// After forgetting an allow the screen says that it is done and that undo works,
/// also when a rule of Windows blocks the program.
/// That the allow did not help is no news any more.
#[test]
fn forgetting_an_allow_never_says_that_the_program_is_still_refused() {
    let mut env = FakeEnvironment::new()
        .with_inputs(&["1", "d", "y"])
        .with_change(ChangeAnswer::Changed {
            undo_remaining_seconds: 60,
            conflicts: Vec::new(),
        });
    let allowed: Rule = cargo_rule();
    assert_eq!(allowed.action, Action::Allow);
    let Target::Program {
        path,
        ..
    } = &allowed.target
    else {
        panic!("the rule is about a program");
    };
    let mut blocking = FakeEnvironment::other_rule("File sharing", Action::Block, "*");
    blocking.direction = wfwc_rule_core::Direction::Outgoing;
    blocking.application_name = path.as_str().to_string();
    env.all_other_rules = Ok(vec![blocking]);
    env.service_answers_answer = ReadAnswer::Value(answers(vec![AnswerView {
        rule: allowed.clone(),
        remaining: Remaining::Forever,
        folder_program_count: None,
        folder_new_today: 0,
        decided_by: wfwc_service_messages::DecidedBy::Person,
    }]));
    let (code, output) = run_words(&mut env, &["rules"]);
    assert_eq!(code, 0, "{output}");
    assert!(!output.contains("was allowed, but"), "{output}");
    assert!(output.contains("wfwc undo"), "{output}");
}

#[test]
fn change_own_rule_action_and_duration_confirm_and_change() {
    let rule = adobe_folder_rule();
    let mut action_env = FakeEnvironment::new()
        .with_inputs(&["1", "c", "1", "y"])
        .with_change(ChangeAnswer::Changed {
            undo_remaining_seconds: 60,
            conflicts: Vec::new(),
        });
    action_env.service_answers_answer = ReadAnswer::Value(answers(vec![AnswerView {
        rule: rule.clone(),
        remaining: Remaining::Forever,
        folder_program_count: Some(267),
        folder_new_today: 0,
        decided_by: wfwc_service_messages::DecidedBy::Person,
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
            conflicts: Vec::new(),
        });
    duration_env.service_answers_answer = ReadAnswer::Value(answers(vec![AnswerView {
        rule: rule.clone(),
        remaining: Remaining::Forever,
        folder_program_count: Some(267),
        folder_new_today: 0,
        decided_by: wfwc_service_messages::DecidedBy::Person,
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
                conflicts: Vec::new(),
            });
        env.service_answers_answer = ReadAnswer::Value(answers(vec![AnswerView {
            rule: cargo_rule(),
            remaining: Remaining::Forever,
            folder_program_count: None,
            folder_new_today: 0,
            decided_by: wfwc_service_messages::DecidedBy::Person,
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
        folder_new_today: 0,
        decided_by: wfwc_service_messages::DecidedBy::Person,
    }]));
    let (code, output) = run_words(&mut env, &["rules"]);
    assert_eq!(code, 0);
    assert!(output.contains("To find any other rule on this PC"));

    let mut leave_action = FakeEnvironment::new().with_inputs(&["1", ""]);
    leave_action.service_answers_answer = ReadAnswer::Value(answers(vec![AnswerView {
        rule: cargo_rule(),
        remaining: Remaining::Forever,
        folder_program_count: None,
        folder_new_today: 0,
        decided_by: wfwc_service_messages::DecidedBy::Person,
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
            conflicts: Vec::new(),
        });
    env.all_other_rules = Ok(vec![home.clone(), public.clone()]);
    let (code, output) = run_words(&mut env, &["rules", "file", "sharing"]);
    assert_eq!(code, 0);
    assert!(output.contains("Two rules are named \"File sharing\". Both came with Windows."));
    assert!(output.contains("lets in your home network"));
    assert!(output.contains("lets in any public network"));
    let flat: String = output.split_whitespace().collect::<Vec<&str>>().join(" ");
    assert!(
        flat.contains("People on public networks will no longer reach port 445. Home still can."),
        "output: {output}"
    );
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
                conflicts: Vec::new(),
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
    assert!(output.contains(
        "No rule on this PC has \"vpn tunnel\" in its name or in the program it is about."
    ));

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
fn search_finds_a_windows_rule_by_the_program_it_is_about() {
    let mut rule = FakeEnvironment::other_rule("trial-win-allow", Action::Allow, "");
    rule.direction = wfwc_rule_core::Direction::Outgoing;
    rule.application_name = r"C:\trial-undo\winprog.exe".to_string();
    let mut env = FakeEnvironment::new().with_input("");
    env.all_other_rules = Ok(vec![rule]);
    let (code, output) = run_words(&mut env, &["rules", "winprog"]);
    assert_eq!(code, 1);
    assert!(
        output.contains("winprog.exe may use the internet"),
        "output: {output}"
    );
    assert!(
        output.contains(r"C:\trial-undo\winprog.exe"),
        "output: {output}"
    );
    assert!(!output.contains("No rule on this PC"), "output: {output}");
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
fn first_run_wfwc_offers_setup_and_after_yes_shows_the_list() {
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
        install_entry_present: true,

        marker_taking_over: false,
    });
    env.setup_outcome = SetupOutcome::Done(wfwc_rule_core::screen::SetupHolds {
        folder: WindowsPath::new(r"C:\Program Files\wfwc"),
        programs_present: true,
        service_installed: true,
        service_running: true,
        recording: true,
        on_path: true,
        firewall_on: true,
        firewall_kept_off_by_policy: false,
        adopted_decisions: 0,
        firewall_on_networks: String::new(),
        firewall_kept_off_networks: String::new(),
    });
    let (code, output) = run_words(&mut env, &[]);
    assert_eq!(code, 0);
    assert!(output.contains("The background part of wfwc is not installed yet."));
    assert!(output.contains("1  put the programs in C:\\Program Files\\wfwc"));
    assert!(output.contains("2  install the background service"));
    assert!(output.contains("3  start the background service"));
    assert!(
        output.contains("4  remember what Windows stops, so wfwc can list it and ask about it")
    );
    assert!(output.contains("5  make the word wfwc work in every terminal"));
    assert!(output.contains("Type y to do it"));
    assert!(output.contains("wfwc is set up."));
    assert!(output.contains("No program you did not decide on was stopped today."));
    assert_eq!(env.setup_steps_seen.len(), 1);
}

#[test]
fn first_run_with_a_command_goes_on_after_setup() {
    let path = r"C:\Windows\System32\curl.exe";
    let mut env = FakeEnvironment::new().with_inputs(&["y", "y"]);
    env.setup_state = Ok(crate::setup_plan::SetupState {
        older_version: false,
        programs_present: false,
        service_installed: false,
        service_running: false,
        recording: false,
        on_path: false,
        firewall_off: false,
        firewall_kept_off_by_policy: false,
        install_entry_present: true,

        marker_taking_over: false,
    });
    env.setup_outcome = SetupOutcome::Done(wfwc_rule_core::screen::SetupHolds {
        folder: WindowsPath::new(r"C:\Program Files\wfwc"),
        programs_present: true,
        service_installed: true,
        service_running: true,
        recording: true,
        on_path: true,
        firewall_on: true,
        firewall_kept_off_by_policy: false,
        adopted_decisions: 0,
        firewall_on_networks: String::new(),
        firewall_kept_off_networks: String::new(),
    });
    env.service_resolve_answer = ReadAnswer::Value(wfwc_rule_core::ResolvedWord::Program {
        program: FakeEnvironment::program(path, None, None, 0),
    });
    env.change_answers.push_back(ChangeAnswer::Changed {
        undo_remaining_seconds: 60,
        conflicts: Vec::new(),
    });
    let (code, output) = run_words(&mut env, &["block", "curl.exe"]);
    assert_eq!(code, 0);
    assert!(output.contains("wfwc is set up."));
    assert!(output.contains("curl.exe will not be able to use the internet."));
    assert!(output.contains("Done."));
    assert!(
        output.contains(
            "Windows Firewall is on.

"
        ),
        "blank line before next question: {output}"
    );
}

#[test]
fn first_run_with_a_block_opens_one_permission_window() {
    let path = r"C:\Windows\System32\curl.exe";
    let mut env = FakeEnvironment::new().with_inputs(&["y", "y"]);
    env.setup_state = Ok(crate::setup_plan::SetupState {
        older_version: false,
        programs_present: false,
        service_installed: false,
        service_running: false,
        recording: false,
        on_path: false,
        firewall_off: false,
        firewall_kept_off_by_policy: false,
        install_entry_present: true,

        marker_taking_over: false,
    });
    env.setup_outcome = SetupOutcome::Done(wfwc_rule_core::screen::SetupHolds {
        folder: WindowsPath::new(r"C:\Program Files\wfwc"),
        programs_present: true,
        service_installed: true,
        service_running: true,
        recording: true,
        on_path: true,
        firewall_on: true,
        firewall_kept_off_by_policy: false,
        adopted_decisions: 0,
        firewall_on_networks: String::new(),
        firewall_kept_off_networks: String::new(),
    });
    env.service_resolve_answer = ReadAnswer::Value(wfwc_rule_core::ResolvedWord::Program {
        program: FakeEnvironment::program(path, None, None, 0),
    });
    env.change_answers.push_back(ChangeAnswer::Changed {
        undo_remaining_seconds: 60,
        conflicts: Vec::new(),
    });
    let (code, output) = run_words(&mut env, &["block", "curl.exe"]);
    assert_eq!(code, 0, "output: {output}");
    assert_eq!(
        env.permission_windows, 1,
        "setup and the block share one window: {output}"
    );
    assert!(
        !output.contains("Windows asks for your permission in its own window."),
        "no second window is announced after setup: {output}"
    );
    assert!(
        !env.setup_session_open,
        "the raised part is closed at the end"
    );
}

#[test]
fn first_run_declining_the_block_closes_the_raised_part() {
    let path = r"C:\Windows\System32\curl.exe";
    let mut env = FakeEnvironment::new().with_inputs(&["y", ""]);
    env.setup_state = Ok(crate::setup_plan::SetupState {
        older_version: false,
        programs_present: false,
        service_installed: false,
        service_running: false,
        recording: false,
        on_path: false,
        firewall_off: false,
        firewall_kept_off_by_policy: false,
        install_entry_present: true,

        marker_taking_over: false,
    });
    env.setup_outcome = SetupOutcome::Done(wfwc_rule_core::screen::SetupHolds {
        folder: WindowsPath::new(r"C:\Program Files\wfwc"),
        programs_present: true,
        service_installed: true,
        service_running: true,
        recording: true,
        on_path: true,
        firewall_on: true,
        firewall_kept_off_by_policy: false,
        adopted_decisions: 0,
        firewall_on_networks: String::new(),
        firewall_kept_off_networks: String::new(),
    });
    env.service_resolve_answer = ReadAnswer::Value(wfwc_rule_core::ResolvedWord::Program {
        program: FakeEnvironment::program(path, None, None, 0),
    });
    let (code, _output) = run_words(&mut env, &["block", "curl.exe"]);
    assert_eq!(code, 1);
    assert_eq!(env.permission_windows, 1);
    assert!(!env.setup_session_open);
    assert!(env.change_answers.is_empty());
}

#[test]
fn first_run_declined_says_nothing_changed_and_will_offer_again() {
    let mut env = FakeEnvironment::new().with_input("");
    env.setup_state = Ok(crate::setup_plan::SetupState {
        older_version: false,
        programs_present: false,
        service_installed: false,
        service_running: false,
        recording: false,
        on_path: false,
        firewall_off: false,
        firewall_kept_off_by_policy: false,
        install_entry_present: true,

        marker_taking_over: false,
    });
    let (code, output) = run_words(&mut env, &[]);
    assert_eq!(code, 1);
    assert!(output.contains("Nothing was changed."), "output: {output}");
    assert!(
        output.contains("wfwc will offer this again."),
        "output: {output}"
    );
    assert!(env.setup_steps_seen.is_empty());
}

#[test]
fn first_run_nonterminal_says_yes_sets_it_up() {
    let mut env = FakeEnvironment::new();
    env.terminal = false;
    env.setup_state = Ok(crate::setup_plan::SetupState {
        older_version: false,
        programs_present: false,
        service_installed: false,
        service_running: false,
        recording: false,
        on_path: false,
        firewall_off: false,
        firewall_kept_off_by_policy: false,
        install_entry_present: true,

        marker_taking_over: false,
    });
    let (code, output) = run_words(&mut env, &[]);
    assert_eq!(code, 1);
    assert!(output.contains("Nothing was asked because this is not a terminal."));
    assert!(output.contains("wfwc --yes sets up what is missing."));
    assert!(env.setup_steps_seen.is_empty());
}

#[test]
fn older_version_offers_takeover_and_changes_nothing() {
    let mut env = FakeEnvironment::new().with_input("");
    env.setup_state = Ok(crate::setup_plan::SetupState {
        older_version: true,
        recording: true,
        on_path: true,
        marker_taking_over: false,
        ..crate::setup_plan::SetupState::default()
    });
    env.takeover_plan = Ok(crate::takeover_plan::TakeoverPlan {
        trusted: true,
        older: true,
        folders: 49,
        folder_answers: 46,
        single_programs: 6,
        programs: 1856,
        old_rules: 2009,
        rules_kept: 153,
        ..crate::takeover_plan::TakeoverPlan::default()
    });
    let (code, output) = run_words(&mut env, &[]);
    assert_eq!(code, 1);
    assert!(output.contains("An older version of wfwc is on this PC."));
    assert!(output.contains("46 folders and 6 programs"));
    assert!(output.contains("The older wfwc goes on working."));
    assert!(env.setup_steps_seen.is_empty());
}

#[test]
fn second_start_offers_nothing_when_all_works() {
    let mut env = FakeEnvironment::new();
    let (code, output) = run_words(&mut env, &[]);
    assert_eq!(code, 0);
    assert!(!output.contains("wfwc will:"));
    assert!(!output.contains("The background part of wfwc"));
    assert!(output.contains("No program you did not decide on was stopped today."));
}

#[test]
fn recording_off_says_so_first_and_only_bare_wfwc_offers_after_its_list() {
    let mut rules = FakeEnvironment::new();
    rules.setup_state = Ok(crate::setup_plan::SetupState {
        older_version: false,
        programs_present: true,
        service_installed: true,
        service_running: true,
        recording: false,
        on_path: true,
        firewall_off: false,
        firewall_kept_off_by_policy: false,
        install_entry_present: true,

        marker_taking_over: false,
    });
    let (code, output) = run_words(&mut rules, &["rules"]);
    assert_eq!(code, 0);
    assert!(output.contains("Windows is not recording what it stops"));
    assert!(output.contains("Type wfwc, it offers to repair this."));
    assert!(!output.contains("wfwc will:"));

    let mut bare = FakeEnvironment::new().with_input("y");
    bare.setup_state = rules.setup_state.clone();
    bare.setup_outcome = SetupOutcome::Done(wfwc_rule_core::screen::SetupHolds {
        folder: WindowsPath::new(r"C:\Program Files\wfwc"),
        programs_present: true,
        service_installed: true,
        service_running: true,
        recording: true,
        on_path: true,
        firewall_on: true,
        firewall_kept_off_by_policy: false,
        adopted_decisions: 0,
        firewall_on_networks: String::new(),
        firewall_kept_off_networks: String::new(),
    });
    let (code2, output2) = run_words(&mut bare, &[]);
    assert_eq!(code2, 0);
    assert!(output2.contains("No program you did not decide on was stopped today."));
    assert!(
        !output2.contains("Type wfwc, it offers"),
        "bare wfwc offers below: {output2}"
    );
    assert!(output2.contains("wfwc will:"));
    assert!(
        output2.contains("1  remember what Windows stops, so wfwc can list it and ask about it")
    );
    assert_eq!(bare.setup_steps_seen.len(), 1);
}

#[test]
fn firewall_off_is_a_step_and_can_be_declined_with_the_rest_done() {
    let mut env = FakeEnvironment::new().with_inputs(&["y", ""]);
    env.setup_state = Ok(crate::setup_plan::SetupState {
        older_version: false,
        programs_present: true,
        service_installed: true,
        service_running: true,
        recording: false,
        on_path: true,
        firewall_off: true,
        firewall_kept_off_by_policy: false,
        install_entry_present: true,

        marker_taking_over: false,
    });
    env.setup_outcome = SetupOutcome::Done(wfwc_rule_core::screen::SetupHolds {
        folder: WindowsPath::new(r"C:\Program Files\wfwc"),
        programs_present: true,
        service_installed: true,
        service_running: true,
        recording: true,
        on_path: true,
        firewall_on: false,
        firewall_kept_off_by_policy: false,
        adopted_decisions: 0,
        firewall_on_networks: String::new(),
        firewall_kept_off_networks: String::new(),
    });
    let (code, output) = run_words(&mut env, &[]);
    assert_eq!(code, 1);
    assert!(output.contains("switch on Windows Firewall"));
    assert!(output.contains("Windows Firewall is off"));
    assert!(output.contains("leave it off"), "output: {output}");
    assert!(output.contains("Windows Firewall is off, so nothing decided here has any effect."));
    assert_eq!(env.setup_steps_seen.len(), 1);
    assert_eq!(env.setup_steps_seen[0], vec![SetupStep::SwitchOnRecording]);
}

#[test]
fn firewall_only_as_one_question_switches_it_on_after_yes() {
    let mut env = FakeEnvironment::new().with_input("y");
    env.setup_state = Ok(crate::setup_plan::SetupState {
        older_version: false,
        programs_present: true,
        service_installed: true,
        service_running: true,
        recording: true,
        on_path: true,
        firewall_off: true,
        firewall_kept_off_by_policy: false,
        install_entry_present: true,

        marker_taking_over: false,
    });
    env.setup_outcome = SetupOutcome::Done(wfwc_rule_core::screen::SetupHolds {
        folder: WindowsPath::new(r"C:\Program Files\wfwc"),
        programs_present: true,
        service_installed: true,
        service_running: true,
        recording: true,
        on_path: true,
        firewall_on: true,
        firewall_kept_off_by_policy: false,
        adopted_decisions: 0,
        firewall_on_networks: String::new(),
        firewall_kept_off_networks: String::new(),
    });
    let (code, output) = run_words(&mut env, &[]);
    assert_eq!(code, 0, "output: {output}");
    assert_eq!(
        output.matches("Type y to do it").count(),
        1,
        "one question only: {output}"
    );
    assert_eq!(env.setup_steps_seen.len(), 1);
    assert_eq!(env.setup_steps_seen[0], vec![SetupStep::SwitchOnFirewall]);
}

#[test]
fn firewall_off_by_policy_is_not_offered() {
    let mut env = FakeEnvironment::new();
    env.setup_state = Ok(crate::setup_plan::SetupState {
        older_version: false,
        programs_present: true,
        service_installed: true,
        service_running: true,
        recording: true,
        on_path: true,
        firewall_off: true,
        firewall_kept_off_by_policy: true,
        install_entry_present: true,

        marker_taking_over: false,
    });
    let (code, output) = run_words(&mut env, &[]);
    assert_eq!(code, 0);
    assert!(output.contains("policy"));
    assert!(!output.contains("switch on Windows Firewall"));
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
        install_entry_present: true,

        marker_taking_over: false,
    };
    assert!(
        crate::setup_plan::plan_setup(&none_wrong, &folder)
            .steps
            .is_empty()
    );
    let only_recording = crate::setup_plan::SetupState {
        recording: false,
        marker_taking_over: false,
        ..none_wrong.clone()
    };
    let plan = crate::setup_plan::plan_setup(&only_recording, &folder);
    assert_eq!(plan.steps, vec![SetupStep::SwitchOnRecording]);
    let older = crate::setup_plan::SetupState {
        older_version: true,
        marker_taking_over: false,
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
        folder_new_today: 0,
        decided_by: wfwc_service_messages::DecidedBy::Person,
    }]));
    let (code, output) = run_words(&mut env, &[]);
    assert_eq!(code, 0);
    assert!(!output.contains("wfwc will:"));
    let kept = env.service_answers_answer.clone();
    match kept {
        ReadAnswer::Value(view) => assert_eq!(view.answers.len(), 1),
        _ => panic!("the answer stays"),
    }
    let (code_again, output_again) = run_words(&mut env, &["rules"]);
    assert_eq!(code_again, 0);
    assert!(output_again.contains("cargo.exe"), "output: {output_again}");
}

#[test]
fn setup_yes_never_switches_the_firewall_on_by_itself() {
    let mut env = FakeEnvironment::new();
    env.terminal = false;
    env.setup_state = Ok(crate::setup_plan::SetupState {
        older_version: false,
        programs_present: true,
        service_installed: true,
        service_running: true,
        recording: true,
        on_path: true,
        firewall_off: true,
        firewall_kept_off_by_policy: false,
        install_entry_present: true,

        marker_taking_over: false,
    });
    env.setup_outcome = SetupOutcome::Done(wfwc_rule_core::screen::SetupHolds {
        folder: WindowsPath::new(r"C:\Program Files\wfwc"),
        programs_present: true,
        service_installed: true,
        service_running: true,
        recording: true,
        on_path: true,
        firewall_on: false,
        firewall_kept_off_by_policy: false,
        adopted_decisions: 0,
        firewall_on_networks: String::new(),
        firewall_kept_off_networks: String::new(),
    });
    let (code, output) = run_words(&mut env, &["--yes"]);
    assert_eq!(code, 1);
    assert!(
        output.contains("--yes does not switch Windows Firewall on"),
        "output: {output}"
    );
    assert_eq!(env.setup_steps_seen.len(), 1);
    assert!(env.setup_steps_seen[0].is_empty());
    assert!(
        output.contains("run wfwc in a terminal"),
        "output: {output}"
    );
}

#[test]
fn firewall_step_is_listed_and_performed_after_yes() {
    let mut env = FakeEnvironment::new().with_inputs(&["y", "y"]);
    env.setup_state = Ok(crate::setup_plan::SetupState {
        older_version: false,
        programs_present: true,
        service_installed: true,
        service_running: true,
        recording: true,
        on_path: true,
        firewall_off: true,
        firewall_kept_off_by_policy: false,
        install_entry_present: true,

        marker_taking_over: false,
    });
    env.setup_outcome = SetupOutcome::Done(wfwc_rule_core::screen::SetupHolds {
        folder: WindowsPath::new(r"C:\Program Files\wfwc"),
        programs_present: true,
        service_installed: true,
        service_running: true,
        recording: true,
        on_path: true,
        firewall_on: true,
        firewall_kept_off_by_policy: false,
        adopted_decisions: 0,
        firewall_on_networks: String::new(),
        firewall_kept_off_networks: String::new(),
    });
    let (code, output) = run_words(&mut env, &[]);
    assert_eq!(code, 0, "output: {output}");
    assert!(output.contains("1  switch on Windows Firewall"));
    assert_eq!(env.setup_steps_seen.len(), 1);
    assert!(env.setup_steps_seen[0].contains(&SetupStep::SwitchOnFirewall));
}

#[test]
fn failed_setup_lists_what_is_done_and_next_but_never_says_nothing_changed() {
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
        install_entry_present: true,

        marker_taking_over: false,
    });
    env.setup_outcome = SetupOutcome::Failed(
        "Step 2 (install the background service) did not work: cannot create the service.\nDone: put the programs in C:\\Program Files\\wfwc\nNot done: install the background service; start the background service\nNext: run wfwc again to retry; steps already done are skipped."
            .to_string(),
    );
    let (code, output) = run_words(&mut env, &[]);
    assert_eq!(code, 1);
    assert!(
        output.contains("Setting up did not finish."),
        "output: {output}"
    );
    assert!(
        output.contains("Step 2 (install the background service) did not work"),
        "output: {output}"
    );
    assert!(
        output.contains("Done: put the programs in C:\\Program Files\\wfwc"),
        "output: {output}"
    );
    assert!(output.contains("Next: run wfwc again"), "output: {output}");
    assert!(!output.contains("Windows said"), "output: {output}");
    assert!(!output.contains("nothing was changed"), "output: {output}");
}

#[test]
fn newer_wfwc_plan_replaces_programs_and_keeps_answers() {
    let folder = WindowsPath::new(r"C:\Program Files\wfwc");
    let state = crate::setup_plan::SetupState {
        older_version: false,
        programs_present: false,
        service_installed: true,
        service_running: true,
        recording: true,
        on_path: true,
        firewall_off: false,
        firewall_kept_off_by_policy: false,
        install_entry_present: true,

        marker_taking_over: false,
    };
    let plan = crate::setup_plan::plan_setup(&state, &folder);
    assert_eq!(
        plan.steps.first(),
        Some(&SetupStep::ReplacePrograms {
            folder: folder.clone()
        })
    );
    let text = wfwc_rule_core::screen::render_screen(
        &wfwc_rule_core::screen::setup_plan_screen(&plan),
        wfwc_rule_core::screen::RenderOptions::plain(80),
    );
    assert!(text.contains("replace the programs in C:\\Program Files\\wfwc"));
    assert!(text.contains("Everything you decided"));
    assert!(
        text.contains("\n       stays."),
        "the wrapped step continues under its text: {text}"
    );
}

#[test]
fn rules_words_find_own_answers_by_path_and_keep_number() {
    let mut env = FakeEnvironment::new().with_inputs(&["1", "d", "y"]);
    env.service_answers_answer = ReadAnswer::Value(answers(vec![
        AnswerView {
            rule: adobe_folder_rule(),
            remaining: Remaining::Forever,
            folder_program_count: Some(267),
            folder_new_today: 0,
            decided_by: wfwc_service_messages::DecidedBy::Person,
        },
        AnswerView {
            rule: cargo_rule(),
            remaining: Remaining::Forever,
            folder_program_count: None,
            folder_new_today: 0,
            decided_by: wfwc_service_messages::DecidedBy::Person,
        },
    ]));
    env.change_answers.push_back(ChangeAnswer::Changed {
        undo_remaining_seconds: 60,
        conflicts: Vec::new(),
    });
    let (code, output) = run_words(&mut env, &["rules", "program", "files", "adobe"]);
    assert_eq!(code, 0, "output: {output}");
    assert!(output.contains("What you decided:"), "output: {output}");
    assert!(
        output.contains("C:\\Program Files\\Adobe"),
        "output: {output}"
    );
    assert!(!output.contains("cargo.exe"), "output: {output}");
    assert_eq!(
        env.rules_list
            .as_ref()
            .map(|list| return list.own_rules.len()),
        Some(1)
    );
}

/// Flattens line wraps in command output for one sentence comparison.
fn flat_text(text: &str) -> String {
    return text.split_whitespace().collect::<Vec<&str>>().join(" ");
}

/// Deleting an own program when the firewall report failed says only what is known.
#[test]
fn delete_own_program_unknown_firewall_says_could_not_be_read() {
    let mut env = FakeEnvironment::new().with_inputs(&["1", "d", "n"]);
    env.firewall_error = Some("cannot read firewall".to_string());
    env.service_answers_answer = ReadAnswer::Value(answers(vec![AnswerView {
        rule: cargo_rule(),
        remaining: Remaining::Forever,
        folder_program_count: None,
        folder_new_today: 0,
        decided_by: wfwc_service_messages::DecidedBy::Person,
    }]));
    let (code, output) = run_words(&mut env, &["rules"]);
    assert_eq!(code, 1);
    let flat: String = flat_text(&output);
    assert!(flat.contains(
        "This forgets what you decided about cargo.exe. What Windows does with it then could not be read."
    ));
    assert!(!flat.contains("stopped again"));
}

/// Deleting an own port names another rule that still lets visitors in.
#[test]
fn delete_own_port_names_another_rule_or_unreadable_rules() {
    let mut other = FakeEnvironment::new().with_inputs(&["1", "d", "n"]);
    other.service_answers_answer = ReadAnswer::Value(answers(vec![AnswerView {
        rule: port_rule(),
        remaining: Remaining::Forever,
        folder_program_count: None,
        folder_new_today: 0,
        decided_by: wfwc_service_messages::DecidedBy::Person,
    }]));
    other.all_other_rules = Ok(vec![FakeEnvironment::other_rule(
        "Java",
        Action::Allow,
        "25565",
    )]);
    let (code, output) = run_words(&mut other, &["rules"]);
    assert_eq!(code, 1);
    assert!(flat_text(&output).contains(
        "This forgets what you decided about port 25565. The rule \"Java\" still lets them in."
    ));

    let mut unreadable = FakeEnvironment::new().with_inputs(&["1", "d", "n"]);
    unreadable.service_answers_answer = ReadAnswer::Value(answers(vec![AnswerView {
        rule: port_rule(),
        remaining: Remaining::Forever,
        folder_program_count: None,
        folder_new_today: 0,
        decided_by: wfwc_service_messages::DecidedBy::Person,
    }]));
    unreadable.all_other_rules = Err("cannot read rules".to_string());
    let (code2, output2) = run_words(&mut unreadable, &["rules"]);
    assert_eq!(code2, 1);
    assert!(flat_text(&output2).contains(
        "This forgets what you decided about port 25565. What else lets visitors in could not be read."
    ));
}

/// Deleting an own folder says how many programs keep their own decision.
#[test]
fn delete_own_folder_counts_programs_with_own_decisions() {
    let mut env = FakeEnvironment::new().with_inputs(&["1", "d", "n"]);
    env.firewall.outbound_allows_without_rule = true;
    env.service_answers_answer = ReadAnswer::Value(answers(vec![
        AnswerView {
            rule: adobe_folder_rule(),
            remaining: Remaining::Forever,
            folder_program_count: Some(2),
            folder_new_today: 0,
            decided_by: wfwc_service_messages::DecidedBy::Person,
        },
        AnswerView {
            rule: Rule::new(
                "id4",
                Action::Block,
                Target::Program {
                    path: WindowsPath::new(
                        r"C:\Program Files\Adobe\Acrobat DC\Acrobat\Acrobat.exe",
                    ),
                    signer: None,
                    limit: None,
                },
                Expiry::Forever,
            ),
            remaining: Remaining::Forever,
            folder_program_count: None,
            folder_new_today: 0,
            decided_by: wfwc_service_messages::DecidedBy::Person,
        },
    ]));
    let (code, output) = run_words(&mut env, &["rules"]);
    assert_eq!(code, 1);
    assert!(flat_text(&output).contains(
        "1 program keeps what you decided about it. The other program can use the internet, like any program you did not decide on."
    ));
}

/// Deleting an own program decision names a rule of Windows that decides after it.
#[test]
fn delete_own_program_names_other_rule_that_still_blocks_or_allows_it() {
    let mut blocked = FakeEnvironment::new().with_inputs(&["1", "d", "n"]);
    blocked.firewall.outbound_allows_without_rule = true;
    blocked.service_answers_answer = ReadAnswer::Value(answers(vec![AnswerView {
        rule: cargo_rule(),
        remaining: Remaining::Forever,
        folder_program_count: None,
        folder_new_today: 0,
        decided_by: wfwc_service_messages::DecidedBy::Person,
    }]));
    let mut win_block = FakeEnvironment::other_rule("trial-win-block", Action::Block, "");
    win_block.direction = wfwc_rule_core::Direction::Outgoing;
    win_block.application_name = r"C:\Games\cargo.exe".to_string();
    blocked.all_other_rules = Ok(vec![win_block]);
    let (code, output) = run_words(&mut blocked, &["rules"]);
    assert_eq!(code, 1);
    let flat: String = flat_text(&output);
    assert!(
        flat.contains(
            "This forgets what you decided about cargo.exe. The rule \"trial-win-block\" still keeps it off the internet."
        ),
        "output: {flat}"
    );
    assert!(!flat.contains("can use the internet"), "output: {flat}");

    let mut allowed = FakeEnvironment::new().with_inputs(&["1", "d", "n"]);
    allowed.firewall.outbound_allows_without_rule = false;
    allowed.service_answers_answer = ReadAnswer::Value(answers(vec![AnswerView {
        rule: cargo_rule(),
        remaining: Remaining::Forever,
        folder_program_count: None,
        folder_new_today: 0,
        decided_by: wfwc_service_messages::DecidedBy::Person,
    }]));
    let mut win_allow = FakeEnvironment::other_rule("trial-win-allow", Action::Allow, "");
    win_allow.direction = wfwc_rule_core::Direction::Outgoing;
    win_allow.application_name = r"C:\Games\cargo.exe".to_string();
    allowed.all_other_rules = Ok(vec![win_allow]);
    let (code2, output2) = run_words(&mut allowed, &["rules"]);
    assert_eq!(code2, 1);
    let flat2: String = flat_text(&output2);
    assert!(
        flat2.contains(
            "This forgets what you decided about cargo.exe. The rule \"trial-win-allow\" still lets it use the internet."
        ),
        "output: {flat2}"
    );
}

#[test]
fn delete_own_program_without_other_rule_keeps_the_windows_default_sentence() {
    let mut env = FakeEnvironment::new().with_inputs(&["1", "d", "n"]);
    env.firewall.outbound_allows_without_rule = true;
    env.service_answers_answer = ReadAnswer::Value(answers(vec![AnswerView {
        rule: cargo_rule(),
        remaining: Remaining::Forever,
        folder_program_count: None,
        folder_new_today: 0,
        decided_by: wfwc_service_messages::DecidedBy::Person,
    }]));
    let (code, output) = run_words(&mut env, &["rules"]);
    assert_eq!(code, 1);
    assert!(flat_text(&output).contains(
        "This forgets what you decided about cargo.exe. It can use the internet, like any program you did not decide on."
    ));
}

/// Deleting an own folder decision names a rule of Windows that still decides about a program in it.
#[test]
fn delete_own_folder_names_other_rule_that_still_decides_about_a_program() {
    let mut env = FakeEnvironment::new().with_inputs(&["1", "d", "n"]);
    env.firewall.outbound_allows_without_rule = true;
    env.service_answers_answer = ReadAnswer::Value(answers(vec![AnswerView {
        rule: adobe_folder_rule(),
        remaining: Remaining::Forever,
        folder_program_count: Some(2),
        folder_new_today: 0,
        decided_by: wfwc_service_messages::DecidedBy::Person,
    }]));
    let mut win_block = FakeEnvironment::other_rule("trial-win-block", Action::Block, "");
    win_block.direction = wfwc_rule_core::Direction::Outgoing;
    win_block.application_name = r"C:\Program Files\Adobe\Acrobat.exe".to_string();
    env.all_other_rules = Ok(vec![win_block]);
    let (code, output) = run_words(&mut env, &["rules"]);
    assert_eq!(code, 1);
    let flat: String = flat_text(&output);
    assert!(
        flat.contains(
            "The rule \"trial-win-block\" keeps Acrobat.exe off the internet. The remaining program can use the internet, like any program you did not decide on."
        ),
        "output: {flat}"
    );
}

#[test]
fn delete_own_folder_with_no_other_rule_keeps_the_windows_default_sentence() {
    let mut env = FakeEnvironment::new().with_inputs(&["1", "d", "n"]);
    env.firewall.outbound_allows_without_rule = true;
    env.service_answers_answer = ReadAnswer::Value(answers(vec![AnswerView {
        rule: adobe_folder_rule(),
        remaining: Remaining::Forever,
        folder_program_count: Some(2),
        folder_new_today: 0,
        decided_by: wfwc_service_messages::DecidedBy::Person,
    }]));
    let (code, output) = run_words(&mut env, &["rules"]);
    assert_eq!(code, 1);
    assert!(
        flat_text(&output).contains(
            "This forgets what you decided about C:\\Program Files\\Adobe and the 2 programs in it. They can use the internet, like any program you did not decide on."
        ),
        "output: {output}"
    );
}

/// Deleting a rule names another rule that still lets the same visitors in or the program out.
#[test]
fn other_rule_deletion_names_another_rule_that_still_lets_traffic_through() {
    let mut public = FakeEnvironment::other_rule("File sharing", Action::Allow, "445");
    public.networks = Networks {
        domain: false,
        private: false,
        public: true,
    };
    let mut backup = FakeEnvironment::other_rule("File sharing", Action::Allow, "445");
    backup.networks = Networks {
        domain: false,
        private: false,
        public: true,
    };
    let mut env = FakeEnvironment::new()
        .with_inputs(&["1", "d", "n"])
        .with_change(ChangeAnswer::Changed {
            undo_remaining_seconds: 60,
            conflicts: Vec::new(),
        });
    env.all_other_rules = Ok(vec![public, backup]);
    let (code, output) = run_words(&mut env, &["rules", "file", "sharing"]);
    assert_eq!(code, 1);
    let flat: String = flat_text(&output);
    assert!(flat.contains(
        "People on public networks will still reach port 445: the rule \"File sharing\" lets them in."
    ), "output: {flat}");

    let mut first = FakeEnvironment::other_rule("Ace allow", Action::Allow, "");
    first.direction = wfwc_rule_core::Direction::Outgoing;
    first.application_name = r"C:\Apps\ace.exe".to_string();
    let mut second = FakeEnvironment::other_rule("Ace allow", Action::Allow, "");
    second.direction = wfwc_rule_core::Direction::Outgoing;
    second.application_name = r"C:\Apps\ace.exe".to_string();
    let mut outgoing = FakeEnvironment::new()
        .with_inputs(&["1", "d", "n"])
        .with_change(ChangeAnswer::Changed {
            undo_remaining_seconds: 60,
            conflicts: Vec::new(),
        });
    outgoing.all_other_rules = Ok(vec![first, second]);
    let (code2, output2) = run_words(&mut outgoing, &["rules", "ace"]);
    assert_eq!(code2, 1);
    assert!(
        flat_text(&output2).contains(
            "ace.exe can still use the internet: the rule \"Ace allow\" still lets it out."
        )
    );
}

/// What:
///     A stopped service with recording already on offers only starting the service and reports only that.
/// Why:
///     The trial offered recording again and printed the whole first-setup end for a moved program.
#[test]
fn mend_for_stopped_service_offers_and_reports_only_the_start() {
    let mut env = FakeEnvironment::new().with_input("y");
    env.setup_state = Ok(crate::setup_plan::SetupState {
        older_version: false,
        programs_present: true,
        service_installed: true,
        service_running: false,
        recording: true,
        on_path: true,
        firewall_off: false,
        firewall_kept_off_by_policy: false,
        install_entry_present: true,

        marker_taking_over: false,
    });
    let (code, output) = run_words(&mut env, &[]);
    assert_eq!(code, 0, "output: {output}");
    let flat: String = flat_text(&output);
    assert!(
        flat.contains("1 start the background service"),
        "output: {output}"
    );
    assert!(
        !flat.contains("remember what Windows stops"),
        "output: {output}"
    );
    assert!(
        flat.contains("Done. The background service is running."),
        "output: {output}"
    );
    assert!(!flat.contains("wfwc is set up."), "output: {output}");
    assert!(!flat.contains("The programs are in"), "output: {output}");
    assert!(!flat.contains("The word wfwc works"), "output: {output}");
    assert!(
        !flat.contains("Windows Firewall is on."),
        "output: {output}"
    );
    assert_eq!(
        env.setup_steps_seen,
        vec![Vec::from([SetupStep::StartService])]
    );
}

/// What:
///     A stopped service with recording off offers both steps and reports both done lines only.
/// Why:
///     Only the missing items are offered and only what ran is reported.
#[test]
fn mend_for_stopped_service_with_recording_off_reports_both_steps() {
    let mut env = FakeEnvironment::new().with_input("y");
    env.setup_state = Ok(crate::setup_plan::SetupState {
        older_version: false,
        programs_present: true,
        service_installed: true,
        service_running: false,
        recording: false,
        on_path: true,
        firewall_off: false,
        firewall_kept_off_by_policy: false,
        install_entry_present: true,

        marker_taking_over: false,
    });
    let (code, output) = run_words(&mut env, &[]);
    assert_eq!(code, 0, "output: {output}");
    let flat: String = flat_text(&output);
    assert!(
        flat.contains("1 start the background service"),
        "output: {output}"
    );
    assert!(
        flat.contains("2 remember what Windows stops"),
        "output: {output}"
    );
    assert!(
        flat.contains("Done. The background service is running."),
        "output: {output}"
    );
    assert!(
        flat.contains("wfwc remembers what Windows stops."),
        "output: {output}"
    );
    assert!(!flat.contains("wfwc is set up."), "output: {output}");
    assert!(!flat.contains("The programs are in"), "output: {output}");
}

/// What:
///     Switching the firewall on after setup reports only that and not the first-setup end.
/// Why:
///     The trial printed the whole first-setup end again after switching the firewall on.
#[test]
fn mend_after_switching_firewall_on_reports_only_the_firewall() {
    let mut env = FakeEnvironment::new().with_input("y");
    env.setup_state = Ok(crate::setup_plan::SetupState {
        older_version: false,
        programs_present: true,
        service_installed: true,
        service_running: true,
        recording: true,
        on_path: true,
        firewall_off: true,
        firewall_kept_off_by_policy: false,
        install_entry_present: true,

        marker_taking_over: false,
    });
    let (code, output) = run_words(&mut env, &[]);
    assert_eq!(code, 0, "output: {output}");
    let flat: String = flat_text(&output);
    assert!(
        flat.contains("1 switch on Windows Firewall"),
        "output: {output}"
    );
    assert!(
        !flat.contains("start the background service"),
        "output: {output}"
    );
    assert!(
        flat.contains("Done. Windows Firewall is on."),
        "output: {output}"
    );
    assert!(!flat.contains("wfwc is set up."), "output: {output}");
    assert!(!flat.contains("The programs are in"), "output: {output}");
    assert_eq!(
        env.setup_steps_seen,
        vec![Vec::from([SetupStep::SwitchOnFirewall])]
    );
}

/// What:
///     A firewall off for all three profiles names all three networks as off.
/// Why:
///     The warning must cover a network the PC joins later too,
///     not only the active one.
#[test]
fn firewall_off_for_all_three_networks_names_all_three() {
    let mut env = FakeEnvironment::new().with_input("");
    env.firewall.all_networks_off = true;
    env.firewall.active_network_off = true;
    env.setup_state = Ok(crate::setup_plan::SetupState {
        older_version: false,
        programs_present: true,
        service_installed: true,
        service_running: true,
        recording: true,
        on_path: true,
        firewall_off: true,
        firewall_kept_off_by_policy: false,
        install_entry_present: true,

        marker_taking_over: false,
    });
    let (code, output) = run_words(&mut env, &[]);
    assert_eq!(code, 1, "output: {output}");
    let flat: String = flat_text(&output);
    assert!(
        flat.contains("Windows Firewall is off, so nothing decided here has any effect."),
        "output: {output}"
    );
}

/// What:
///     A firewall off for an inactive profile warns about a later network.
/// Why:
///     Another network later would have no firewall and the person must be told.
#[test]
fn firewall_off_for_another_profile_warns_about_later_networks() {
    let mut env = FakeEnvironment::new().with_input("");
    env.firewall.off_networks = vec!["your work and home networks".to_string()];
    env.firewall.active_network_off = false;
    env.setup_state = Ok(crate::setup_plan::SetupState {
        older_version: false,
        programs_present: true,
        service_installed: true,
        service_running: true,
        recording: true,
        on_path: true,
        firewall_off: true,
        firewall_kept_off_by_policy: false,
        install_entry_present: true,

        marker_taking_over: false,
    });
    let (code, output) = run_words(&mut env, &[]);
    assert_eq!(code, 1, "output: {output}");
    let flat: String = flat_text(&output);
    assert!(
        flat.contains(
            "Windows Firewall is off for your work and home networks. If this PC joins one of those networks later, nothing decided here has any effect."
        ),
        "output: {output}"
    );
    assert!(
        flat.contains("switch on Windows Firewall"),
        "output: {output}"
    );
}
