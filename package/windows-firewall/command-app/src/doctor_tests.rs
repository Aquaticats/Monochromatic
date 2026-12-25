//! Controls for `wfwc doctor`:
//! every check with each of its ends and the exit codes.

/// What:
///     `wfwc_rule_core::{ Action, Expiry, Target, WindowsPath }` are the action,
///     time limit,
///     target and Windows path values of a stored answer.
/// Why:
///     The helper functions build stored program and folder answers for the doctor checks.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { Action, Expiry, Target, WindowsPath } from 'wfwc_rule_core';
/// ```
use wfwc_rule_core::{
    Action,
    Expiry,
    Target,
    WindowsPath,
};
/// What:
///     `wfwc_service_messages::{ AnswerView, AnswersView, OtherRule, Remaining, StoppedView }`
///     are stored answers,
///     Windows rules and the stopped list the service returns.
/// Why:
///     The controls script every check's answers,
///     rules and stopped list.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { AnswerView, AnswersView, OtherRule, Remaining, StoppedView } from 'wfwc_service_messages';
/// ```
use wfwc_service_messages::{
    AnswerView,
    AnswersView,
    OtherRule,
    Remaining,
    StoppedView,
};

/// What:
///     `crate::environment::{ PlacePresence, ReadAnswer }` are the three folder answers and the
///     service's three-way read reply.
/// Why:
///     The controls script missing,
///     unplugged and refused service replies for each check.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { PlacePresence, ReadAnswer } from './environment.ts';
/// ```
use crate::environment::{
    PlacePresence,
    ReadAnswer,
};
/// What:
///     `crate::fake_environment_tests::{ FakeEnvironment, run_words }` are the scripted host and
///     the helper that runs one word list through the real command line.
/// Why:
///     These controls run `wfwc doctor` and read its printed report on Linux.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { FakeEnvironment, runWords } from './fake_environment_tests.ts';
/// ```
use crate::fake_environment_tests::{
    FakeEnvironment,
    run_words,
};

fn healthy() -> FakeEnvironment {
    let mut env = FakeEnvironment::new();
    env.service_state_answer = ReadAnswer::Value(FakeEnvironment::state(true, 1_000_000));
    env.service_stopped_answer = ReadAnswer::Value(StoppedView {
        recording: true,
        today: "2026-12-22".to_string(),
        entries: Vec::new(),
        left_out_count: 0,
    });
    return env;
}

fn program_answer(
    id: &str,
    action: Action,
    path: &str,
) -> AnswerView {
    return AnswerView {
        rule: wfwc_rule_core::Rule::new(
            id,
            action,
            Target::Program {
                path: WindowsPath::new(path),
                signer: None,
                limit: None,
            },
            Expiry::Forever,
        ),
        remaining: Remaining::Forever,
        folder_program_count: None,
        folder_new_today: 0,
        decided_by: wfwc_service_messages::DecidedBy::Person,
    };
}

fn folder_answer(path: &str) -> AnswerView {
    return AnswerView {
        rule: wfwc_rule_core::Rule::new(
            "f1",
            Action::Block,
            Target::Folder {
                path: WindowsPath::new(path),
            },
            Expiry::Forever,
        ),
        remaining: Remaining::Forever,
        folder_program_count: None,
        folder_new_today: 0,
        decided_by: wfwc_service_messages::DecidedBy::Person,
    };
}

fn answers(views: Vec<AnswerView>) -> AnswersView {
    return AnswersView {
        now_unix_seconds: 1_000_000,
        current_boot_id: 7,
        answers: views,
    };
}

fn block_rule(
    name: &str,
    program: &str,
) -> OtherRule {
    let mut rule = FakeEnvironment::other_rule(name, Action::Block, "");
    rule.application_name = program.to_string();
    rule.direction = wfwc_rule_core::Direction::Outgoing;
    return rule;
}

fn has(
    output: &str,
    result: &str,
    name: &str,
    fragment: &str,
) -> bool {
    let padding: String = " ".repeat(12usize.saturating_sub(result.len()));
    let start: String = format!("  {result}{padding}  {name}: ");
    return output.lines().any(|line| {
        return line.starts_with(start.as_str()) && line[start.len()..].contains(fragment);
    });
}

#[test]
fn doctor_on_a_healthy_pc_is_short_and_exits_zero() {
    let mut env = healthy();
    let (code, output) = run_words(&mut env, &["doctor"]);
    assert_eq!(code, 0);
    assert!(has(&output, "fine", "Windows Firewall", ""));
    assert!(has(&output, "fine", "Background service", ""));
    assert!(output.contains("Nothing is wrong."));
    assert!(
        output.lines().count() <= 24,
        "short on a healthy PC: {output}"
    );
    assert!(!output.contains("wfwc will:"));
}

#[test]
fn doctor_firewall_trouble_and_unknown() {
    let mut off = healthy();
    off.firewall.off_networks = vec!["a public network".to_string()];
    let (code, output) = run_words(&mut off, &["doctor"]);
    assert_eq!(code, 1);
    assert!(has(
        &output,
        "trouble",
        "Windows Firewall",
        "off for a public network"
    ));
    assert!(output.contains("Type: wfwc"));
    assert!(!output.contains("Type wfwc, it offers"));

    let mut unknown = healthy();
    unknown.firewall_error = Some("cannot read firewall profiles".to_string());
    let (code2, output2) = run_words(&mut unknown, &["doctor"]);
    assert_eq!(code2, 2);
    assert!(has(
        &output2,
        "not checked",
        "Windows Firewall",
        "cannot read firewall profiles"
    ));
}

#[test]
fn doctor_service_fine_trouble_and_unknown() {
    let mut not_installed = healthy();
    not_installed.setup_state = Ok(crate::setup_plan::SetupState {
        service_installed: false,
        marker_taking_over: false,
        ..crate::setup_plan::SetupState::default()
    });
    let (code, output) = run_words(&mut not_installed, &["doctor"]);
    assert_eq!(code, 1);
    assert!(has(
        &output,
        "trouble",
        "Background service",
        "not installed"
    ));

    let mut stopped = healthy();
    stopped.setup_state = Ok(crate::setup_plan::SetupState {
        programs_present: true,
        service_installed: true,
        service_running: false,
        recording: true,
        on_path: true,
        marker_taking_over: false,
        ..crate::setup_plan::SetupState::default()
    });
    let (code2, output2) = run_words(&mut stopped, &["doctor"]);
    assert_eq!(code2, 1);
    assert!(has(
        &output2,
        "trouble",
        "Background service",
        "not running"
    ));

    let mut silent = healthy();
    silent.service_state_answer = ReadAnswer::NoAnswer;
    let (code3, output3) = run_words(&mut silent, &["doctor"]);
    assert_eq!(code3, 1);
    assert!(has(
        &output3,
        "trouble",
        "Background service",
        "does not answer"
    ));

    let mut unknown = healthy();
    unknown.setup_state = Err("cannot read the setup state".to_string());
    let (code4, output4) = run_words(&mut unknown, &["doctor"]);
    assert_eq!(code4, 2);
    assert!(has(
        &output4,
        "not checked",
        "Background service",
        "cannot read the setup state"
    ));
}

#[test]
fn doctor_programs_folder_fine_trouble_and_unknown() {
    let mut open = healthy();
    open.install_folder_protected = Ok(false);
    let (code, output) = run_words(&mut open, &["doctor"]);
    assert_eq!(code, 1);
    assert!(has(
        &output,
        "trouble",
        "Programs folder",
        "ordinary users can change the programs"
    ));

    let mut missing = healthy();
    missing.setup_state = Ok(crate::setup_plan::SetupState {
        service_installed: true,
        service_running: true,
        programs_present: false,
        recording: true,
        on_path: true,
        marker_taking_over: false,
        ..crate::setup_plan::SetupState::default()
    });
    let (code2, output2) = run_words(&mut missing, &["doctor"]);
    assert_eq!(code2, 1);
    assert!(has(&output2, "trouble", "Programs folder", ""));

    let mut unknown = healthy();
    unknown.install_folder_protected = Err("cannot read the folder permissions".to_string());
    let (code3, output3) = run_words(&mut unknown, &["doctor"]);
    assert_eq!(code3, 2);
    assert!(has(&output3, "not checked", "Programs folder", ""));
}

#[test]
fn doctor_recording_fine_trouble_and_unknown() {
    let mut off = healthy();
    off.service_state_answer = ReadAnswer::Value(FakeEnvironment::state(false, 1_000_000));
    off.setup_state = Ok(crate::setup_plan::SetupState {
        programs_present: true,
        service_installed: true,
        service_running: true,
        recording: false,
        on_path: true,
        marker_taking_over: false,
        ..crate::setup_plan::SetupState::default()
    });
    let (code, output) = run_words(&mut off, &["doctor"]);
    assert_eq!(code, 1);
    assert!(has(
        &output,
        "trouble",
        "What Windows stops",
        "Windows is not recording what it stops"
    ));

    let mut unreadable = healthy();
    unreadable.service_stopped_answer = ReadAnswer::Refused("log unreadable".to_string());
    let (code2, output2) = run_words(&mut unreadable, &["doctor"]);
    assert_eq!(code2, 2);
    assert!(has(&output2, "not checked", "What Windows stops", ""));
}

#[test]
fn doctor_recording_trusts_service_when_audit_read_fails() {
    let mut env = healthy();
    env.setup_state = Ok(crate::setup_plan::SetupState {
        programs_present: true,
        service_installed: true,
        service_running: true,
        recording: false,
        on_path: true,
        marker_taking_over: false,
        ..crate::setup_plan::SetupState::default()
    });
    let (code, output) = run_words(&mut env, &["doctor"]);
    assert_eq!(code, 0, "output: {output}");
    assert!(has(&output, "fine", "What Windows stops", ""));
}

#[test]
fn doctor_recording_not_checked_when_service_is_stopped_and_audit_unreadable() {
    let mut env = healthy();
    env.setup_state = Ok(crate::setup_plan::SetupState {
        programs_present: true,
        service_installed: true,
        service_running: false,
        recording: false,
        on_path: true,
        marker_taking_over: false,
        ..crate::setup_plan::SetupState::default()
    });
    env.service_state_answer = ReadAnswer::NoAnswer;
    let (_code, output) = run_words(&mut env, &["doctor"]);
    assert!(has(
        &output,
        "not checked",
        "What Windows stops",
        "needs the service"
    ));
}

#[test]
fn doctor_path_fine_trouble_and_unknown() {
    let mut off = healthy();
    off.setup_state = Ok(crate::setup_plan::SetupState {
        programs_present: true,
        service_installed: true,
        service_running: true,
        recording: true,
        on_path: false,
        marker_taking_over: false,
        ..crate::setup_plan::SetupState::default()
    });
    let (code, output) = run_words(&mut off, &["doctor"]);
    assert_eq!(code, 1);
    assert!(has(&output, "trouble", "The word wfwc", ""));
}

#[test]
fn doctor_windows_rules_fine_trouble_and_unknown() {
    let mut missing = healthy();
    missing.service_answers_answer = ReadAnswer::Value(answers(vec![program_answer(
        "id1",
        Action::Allow,
        r"C:\Games\a.exe",
    )]));
    missing.all_other_rules = Ok(Vec::new());
    let (code, output) = run_words(&mut missing, &["doctor"]);
    assert_eq!(code, 1);
    assert!(has(&output, "trouble", "Windows rules", ""));
    assert!(
        output.contains("puts its rules back by itself") && output.contains("within five"),
        "output: {output}"
    );

    let mut present = healthy();
    present.service_answers_answer = ReadAnswer::Value(answers(vec![program_answer(
        "id1",
        Action::Allow,
        r"C:\Games\a.exe",
    )]));
    let mut rule = FakeEnvironment::other_rule("wfwc id1 allow a.exe", Action::Allow, "");
    rule.application_name = r"C:\Games\a.exe".to_string();
    present.all_other_rules = Ok(vec![rule]);
    let (code2, output2) = run_words(&mut present, &["doctor"]);
    assert_eq!(code2, 0, "output: {output2}");

    let mut unknown = healthy();
    unknown.service_answers_answer = ReadAnswer::NoAnswer;
    let (code3, output3) = run_words(&mut unknown, &["doctor"]);
    assert_eq!(code3, 2);
    assert!(has(&output3, "not checked", "Windows rules", ""));
}

/// A decided folder without programs needs no Windows rule,
/// so doctor promises no repair that never comes.
/// The same folder with a program and no rule is a trouble.
#[test]
fn doctor_expects_no_windows_rule_for_a_folder_without_programs() {
    for (count, expected_code) in [(0, 0), (1, 1)] {
        let mut env = healthy();
        let mut folder: AnswerView = folder_answer(r"C:\Games");
        folder.folder_program_count = Some(count);
        env.service_answers_answer = ReadAnswer::Value(answers(vec![folder]));
        env.all_other_rules = Ok(Vec::new());
        let (code, output) = run_words(&mut env, &["doctor"]);
        assert_eq!(code, expected_code, "{count} programs, output: {output}");
        assert_eq!(
            output.contains("puts its rules back by itself"),
            count > 0,
            "{count} programs, output: {output}"
        );
    }
}

#[test]
fn doctor_folders_fine_trouble_unknown_and_unplugged_drive() {
    let mut missing = healthy();
    missing.service_answers_answer = ReadAnswer::Value(answers(vec![
        folder_answer(r"C:\Games\one"),
        folder_answer(r"C:\Games\two"),
    ]));
    missing
        .place_presences
        .insert(r"C:\Games\one".to_string(), PlacePresence::Missing);
    missing
        .place_presences
        .insert(r"C:\Games\two".to_string(), PlacePresence::Missing);
    let (code, output) = run_words(&mut missing, &["doctor"]);
    assert_eq!(code, 1);
    assert!(has(
        &output,
        "trouble",
        "What you decided on",
        "2 folders are not there now"
    ));
    assert!(output.contains("is not there"), "output: {output}");
    assert!(output.contains("wfwc rules"), "output: {output}");
    assert!(output.contains("C:\\Games\\two"));

    let mut unplugged = healthy();
    unplugged.service_answers_answer = ReadAnswer::Value(answers(vec![folder_answer(r"F:\Games")]));
    unplugged
        .place_presences
        .insert(r"F:\Games".to_string(), PlacePresence::DriveNotThere);
    let mut folder_rule = FakeEnvironment::other_rule("wfwc f1 block", Action::Block, "");
    folder_rule.application_name = r"F:\Games".to_string();
    unplugged.all_other_rules = Ok(vec![folder_rule]);
    let (code2, output2) = run_words(&mut unplugged, &["doctor"]);
    assert_eq!(code2, 0, "output: {output2}");
    assert!(has(&output2, "fine", "What you decided on", ""));
}

/// A program nobody answered about is stopped until the PC restarts.
/// When it has deleted itself by then,
/// as an installer does,
/// there is nothing for a person to look after.
#[test]
fn doctor_passes_over_gone_programs_nobody_answered_about() {
    let mut env = healthy();
    let mut installer = program_answer("popup-1", Action::Block, r"C:\AMD\Setup.exe");
    installer.decided_by = wfwc_service_messages::DecidedBy::Countdown;
    env.service_answers_answer = ReadAnswer::Value(answers(vec![installer]));
    env.place_presences
        .insert(r"C:\AMD\Setup.exe".to_string(), PlacePresence::Missing);
    let (code, output) = run_words(&mut env, &["doctor"]);
    assert_eq!(code, 0, "output: {output}");
    assert!(
        has(&output, "fine", "What you decided on", ""),
        "output: {output}"
    );
}

/// An answer about an uninstalled program has no rule and none is missing.
/// It is named with the folders that are gone,
/// and one that Windows has a rule for under a new path is not.
#[test]
fn doctor_names_uninstalled_programs_and_misses_no_rule_for_them() {
    let mut env = healthy();
    env.service_answers_answer = ReadAnswer::Value(answers(vec![
        folder_answer(r"C:\Games\one"),
        program_answer("gone-1", Action::Allow, r"C:\Tools\SSDToolBox.exe"),
        program_answer("moved-1", Action::Allow, r"C:\Tools\1.0\app.exe"),
        program_answer("system-1", Action::Allow, "System"),
    ]));
    for place in [
        r"C:\Games\one",
        r"C:\Tools\SSDToolBox.exe",
        r"C:\Tools\1.0\app.exe",
        "System",
    ] {
        env.place_presences
            .insert(place.to_string(), PlacePresence::Missing);
    }
    let mut rules: Vec<OtherRule> = Vec::new();
    for name in [
        "wfwc f1 block one",
        "wfwc moved-1 allow app.exe",
        "wfwc system-1 allow System",
    ] {
        rules.push(FakeEnvironment::other_rule(name, Action::Allow, ""));
    }
    env.all_other_rules = Ok(rules);
    let (code, output) = run_words(&mut env, &["doctor"]);
    assert_eq!(code, 1, "output: {output}");
    assert!(
        has(
            &output,
            "trouble",
            "What you decided on",
            "1 folder and 1 program are not there now"
        ),
        "output: {output}"
    );
    assert!(output.contains("SSDToolBox.exe"), "output: {output}");
    assert!(!output.contains("app.exe"), "output: {output}");
    assert!(!output.contains("no Windows rule"), "output: {output}");
}

#[test]
fn doctor_allowed_but_blocked_fine_trouble_and_unknown() {
    let mut blocked = healthy();
    blocked.service_answers_answer = ReadAnswer::Value(answers(vec![program_answer(
        "id1",
        Action::Allow,
        r"C:\Games\refused.exe",
    )]));
    blocked.all_other_rules = Ok(vec![block_rule("Test block", r"C:\Games\refused.exe")]);
    let (code, output) = run_words(&mut blocked, &["doctor"]);
    assert_eq!(code, 1);
    assert!(has(
        &output,
        "trouble",
        "Allowed programs still blocked",
        ""
    ));
    assert!(output.contains("Test block"), "output: {output}");
    assert!(
        output.contains(r"Type: wfwc allow C:\Games\refused.exe"),
        "output: {output}"
    );

    // A rule for one port and one about visitors leave the program working.
    let mut port_rule = block_rule("Only port 25", r"C:\Games\refused.exe");
    port_rule.remote_ports = "25".to_string();
    let mut visitor_rule = block_rule("No visitors", r"C:\Games\refused.exe");
    visitor_rule.direction = wfwc_rule_core::Direction::Incoming;
    blocked.all_other_rules = Ok(vec![port_rule, visitor_rule]);
    blocked.output.clear();
    let (_, output_of_limited) = run_words(&mut blocked, &["doctor"]);
    assert!(has(
        &output_of_limited,
        "fine",
        "Allowed programs still blocked",
        ""
    ));

    // The program is started through a link and the rule names its real place.
    let real = r"C:\Real place\refused.exe";
    blocked.real_paths.insert(
        r"C:\Games\refused.exe".to_string(),
        wfwc_rule_core::WindowsPath::new(real),
    );
    blocked.all_other_rules = Ok(vec![block_rule("Test block", real)]);
    blocked.output.clear();
    let (code_of_link, output_of_link) = run_words(&mut blocked, &["doctor"]);
    assert_eq!(code_of_link, 1, "output: {output_of_link}");
    assert!(output_of_link.contains("Test block"));

    let mut unknown = healthy();
    unknown.service_answers_answer = ReadAnswer::Value(answers(vec![program_answer(
        "id1",
        Action::Allow,
        r"C:\Games\a.exe",
    )]));
    unknown.all_other_rules = Err("cannot read firewall rules".to_string());
    let (code2, output2) = run_words(&mut unknown, &["doctor"]);
    assert_eq!(code2, 2);
    assert!(has(
        &output2,
        "not checked",
        "Allowed programs still blocked",
        ""
    ));
}

#[test]
fn doctor_older_wfwc_unknown_state_is_not_checked() {
    let mut unknown = healthy();
    unknown.setup_state = Err("cannot read setup state".to_string());
    let (code2, output2) = run_words(&mut unknown, &["doctor"]);
    assert_eq!(code2, 2);
    assert!(has(&output2, "not checked", "Older wfwc", ""));
}

#[test]
fn doctor_trouble_outranks_unknown_and_doctor_takes_no_words() {
    let mut env = healthy();
    env.firewall.off_networks = vec!["a public network".to_string()];
    env.setup_state = Err("cannot read setup state".to_string());
    let (code, _output) = run_words(&mut env, &["doctor"]);
    assert_eq!(code, 1);

    let mut args = healthy();
    let (code2, output2) = run_words(&mut args, &["doctor", "extra"]);
    assert_eq!(code2, 2);
    assert!(output2.contains("takes no options and no words"));
}

#[test]
fn setup_to_doctor_finds_none_of_the_missing_items() {
    let mut env = healthy();
    env.setup_state = Ok(crate::setup_plan::SetupState {
        older_version: false,
        programs_present: false,
        service_installed: false,
        service_running: false,
        recording: false,
        on_path: false,
        firewall_off: true,
        firewall_kept_off_by_policy: false,
        install_entry_present: true,

        marker_taking_over: false,
    });
    let (code, _output) = run_words(&mut env, &["doctor"]);
    assert_eq!(code, 1);
}

#[test]
fn doctor_says_once_when_checks_need_the_service() {
    let mut env = healthy();
    env.setup_state = Ok(crate::setup_plan::SetupState {
        programs_present: true,
        service_installed: true,
        service_running: false,
        recording: true,
        on_path: true,
        marker_taking_over: false,
        ..crate::setup_plan::SetupState::default()
    });
    env.service_state_answer = ReadAnswer::NoAnswer;
    env.service_answers_answer = ReadAnswer::NoAnswer;
    env.service_stopped_answer = ReadAnswer::NoAnswer;
    let (code, output) = run_words(&mut env, &["doctor"]);
    assert_eq!(code, 1);
    assert!(
        output.contains("4 checks could not be done because the background service is not")
            && output.contains("running."),
        "output: {output}"
    );
    assert!(has(
        &output,
        "not checked",
        "Windows rules",
        "needs the service"
    ));
}
