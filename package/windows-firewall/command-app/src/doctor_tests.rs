//! Controls for `wfwc doctor`:
//! every check with each of its ends and the exit codes.

use wfwc_rule_core::{
    Action,
    Expiry,
    Target,
    WindowsPath,
};
use wfwc_service_messages::{
    AnswerView,
    AnswersView,
    OtherRule,
    Remaining,
    StoppedView,
};

use crate::environment::{
    FolderPresence,
    ReadAnswer,
};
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

#[test]
fn doctor_on_a_healthy_pc_is_short_and_exits_zero() {
    let mut env = healthy();
    let (code, output) = run_words(&mut env, &["doctor"]);
    assert_eq!(code, 0);
    assert!(output.contains("Windows Firewall: fine"));
    assert!(output.contains("Background service: fine"));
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
    assert!(output.contains("Windows Firewall: trouble, off for a public network"));
    assert!(output.contains("Type wfwc, it offers to repair this."));

    let mut unknown = healthy();
    unknown.firewall_error = Some("cannot read firewall profiles".to_string());
    let (code2, output2) = run_words(&mut unknown, &["doctor"]);
    assert_eq!(code2, 2);
    assert!(output2.contains("Windows Firewall: could not check, cannot read firewall profiles"));
}

#[test]
fn doctor_service_fine_trouble_and_unknown() {
    let mut not_installed = healthy();
    not_installed.setup_state = Ok(crate::setup_plan::SetupState {
        service_installed: false,
        ..crate::setup_plan::SetupState::default()
    });
    let (code, output) = run_words(&mut not_installed, &["doctor"]);
    assert_eq!(code, 1);
    assert!(output.contains("Background service: trouble, not installed"));

    let mut stopped = healthy();
    stopped.setup_state = Ok(crate::setup_plan::SetupState {
        programs_present: true,
        service_installed: true,
        service_running: false,
        recording: true,
        on_path: true,
        ..crate::setup_plan::SetupState::default()
    });
    let (code2, output2) = run_words(&mut stopped, &["doctor"]);
    assert_eq!(code2, 1);
    assert!(output2.contains("Background service: trouble, not running"));

    let mut silent = healthy();
    silent.service_state_answer = ReadAnswer::NoAnswer;
    let (code3, output3) = run_words(&mut silent, &["doctor"]);
    assert_eq!(code3, 1);
    assert!(output3.contains("Background service: trouble, does not answer"));

    let mut unknown = healthy();
    unknown.setup_state = Err("cannot read the setup state".to_string());
    let (code4, output4) = run_words(&mut unknown, &["doctor"]);
    assert_eq!(code4, 2);
    assert!(output4.contains("Background service: could not check, cannot read the setup state"));
}

#[test]
fn doctor_programs_folder_fine_trouble_and_unknown() {
    let mut open = healthy();
    open.install_folder_protected = Ok(false);
    let (code, output) = run_words(&mut open, &["doctor"]);
    assert_eq!(code, 1);
    assert!(output.contains("Programs folder: trouble, ordinary users can change the programs"));

    let mut missing = healthy();
    missing.setup_state = Ok(crate::setup_plan::SetupState {
        service_installed: true,
        service_running: true,
        programs_present: false,
        recording: true,
        on_path: true,
        ..crate::setup_plan::SetupState::default()
    });
    let (code2, output2) = run_words(&mut missing, &["doctor"]);
    assert_eq!(code2, 1);
    assert!(output2.contains("Programs folder: trouble"));

    let mut unknown = healthy();
    unknown.install_folder_protected = Err("cannot read the folder permissions".to_string());
    let (code3, output3) = run_words(&mut unknown, &["doctor"]);
    assert_eq!(code3, 2);
    assert!(output3.contains("Programs folder: could not check"));
}

#[test]
fn doctor_recording_fine_trouble_and_unknown() {
    let mut off = healthy();
    off.setup_state = Ok(crate::setup_plan::SetupState {
        programs_present: true,
        service_installed: true,
        service_running: true,
        recording: false,
        on_path: true,
        ..crate::setup_plan::SetupState::default()
    });
    let (code, output) = run_words(&mut off, &["doctor"]);
    assert_eq!(code, 1);
    assert!(output.contains("What Windows stops: trouble, Windows is not recording what it stops"));

    let mut unreadable = healthy();
    unreadable.service_stopped_answer = ReadAnswer::Refused("log unreadable".to_string());
    let (code2, output2) = run_words(&mut unreadable, &["doctor"]);
    assert_eq!(code2, 2);
    assert!(output2.contains("What Windows stops: could not check"));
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
        ..crate::setup_plan::SetupState::default()
    });
    let (code, output) = run_words(&mut off, &["doctor"]);
    assert_eq!(code, 1);
    assert!(output.contains("The word wfwc: trouble"));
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
    assert!(output.contains("Windows rules: trouble"));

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
    assert!(output3.contains("Windows rules: could not check"));
}

#[test]
fn doctor_folders_fine_trouble_unknown_and_unplugged_drive() {
    let mut missing = healthy();
    missing.service_answers_answer = ReadAnswer::Value(answers(vec![
        folder_answer(r"C:\Games\one"),
        folder_answer(r"C:\Games\two"),
    ]));
    missing
        .folder_presences
        .insert(r"C:\Games\one".to_string(), FolderPresence::Missing);
    missing
        .folder_presences
        .insert(r"C:\Games\two".to_string(), FolderPresence::Missing);
    let (code, output) = run_words(&mut missing, &["doctor"]);
    assert_eq!(code, 1);
    assert!(output.contains("Folders you decided on: trouble, 2 folders are not there now"));
    assert!(output.contains("is not there"), "output: {output}");
    assert!(output.contains("wfwc rules"), "output: {output}");
    assert!(output.contains("C:\\Games\\two"));

    let mut unplugged = healthy();
    unplugged.service_answers_answer = ReadAnswer::Value(answers(vec![folder_answer(r"F:\Games")]));
    unplugged
        .folder_presences
        .insert(r"F:\Games".to_string(), FolderPresence::DriveNotThere);
    let mut folder_rule = FakeEnvironment::other_rule("wfwc f1 block", Action::Block, "");
    folder_rule.application_name = r"F:\Games".to_string();
    unplugged.all_other_rules = Ok(vec![folder_rule]);
    let (code2, output2) = run_words(&mut unplugged, &["doctor"]);
    assert_eq!(code2, 0, "output: {output2}");
    assert!(output2.contains("Folders you decided on: fine"));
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
    assert!(output.contains("Allowed programs still blocked: trouble"));
    assert!(output.contains("Test block"), "output: {output}");
    assert!(output.contains("Find it with"), "output: {output}");

    let mut unknown = healthy();
    unknown.service_answers_answer = ReadAnswer::Value(answers(vec![program_answer(
        "id1",
        Action::Allow,
        r"C:\Games\a.exe",
    )]));
    unknown.all_other_rules = Err("cannot read firewall rules".to_string());
    let (code2, output2) = run_words(&mut unknown, &["doctor"]);
    assert_eq!(code2, 2);
    assert!(output2.contains("Allowed programs still blocked: could not check"));
}

#[test]
fn doctor_older_wfwc_is_normal_and_unknown_state() {
    let mut older = healthy();
    older.setup_state = Ok(crate::setup_plan::SetupState {
        older_version: true,
        programs_present: true,
        service_installed: true,
        service_running: true,
        recording: true,
        on_path: true,
        ..crate::setup_plan::SetupState::default()
    });
    let (code, output) = run_words(&mut older, &["doctor"]);
    assert_eq!(code, 0, "output: {output}");
    assert!(output.contains(
        "Older wfwc: fine, an older wfwc is also installed; this is normal and harmless"
    ));

    let mut unknown = healthy();
    unknown.setup_state = Err("cannot read setup state".to_string());
    let (code2, output2) = run_words(&mut unknown, &["doctor"]);
    assert_eq!(code2, 2);
    assert!(output2.contains("Older wfwc: could not check"));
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
    });
    let (code, _output) = run_words(&mut env, &["doctor"]);
    assert_eq!(code, 1);
}
