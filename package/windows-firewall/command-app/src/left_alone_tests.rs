//! Controls for showing why the take-over left older rules and folders alone.

use wfwc_rule_core::Action;
use wfwc_rule_core::Direction;
use wfwc_rule_core::Networks;
use wfwc_rule_core::left_alone::LeftAloneReason;
use wfwc_service_messages::KeptFolderView;
use wfwc_service_messages::KeptRuleView;
use wfwc_service_messages::OtherRule;
use wfwc_service_messages::TakeoverKeptView;

use crate::environment::ReadAnswer;
use crate::fake_environment_tests::FakeEnvironment;
use crate::fake_environment_tests::run_words;

fn program_rule(
    name: &str,
    program: &str,
    action: Action,
) -> OtherRule {
    return OtherRule {
        name: name.to_string(),
        description: r#"{"v":1,"k":"manual","t":1}"#.to_string(),
        grouping: "wfwc".to_string(),
        application_name: program.to_string(),
        service_name: String::new(),
        protocol: 256,
        local_ports: String::new(),
        remote_ports: String::new(),
        local_addresses: String::new(),
        remote_addresses: String::new(),
        icmp_types_and_codes: String::new(),
        interface_types: "All".to_string(),
        interfaces: Vec::new(),
        direction: Direction::Outgoing,
        action,
        networks: Networks::ALL,
        enabled: true,
        edge_traversal: false,
        edge_traversal_options: 0,
        package_id: String::new(),
        user_owner: String::new(),
        user_authorized: String::new(),
        remote_users_authorized: String::new(),
        remote_machines_authorized: String::new(),
        secure_flags: 0,
    };
}

fn kept_report(
    rule: Option<OtherRule>,
    name: &str,
    program: &str,
    reason: LeftAloneReason,
) -> TakeoverKeptView {
    return TakeoverKeptView {
        rules: vec![KeptRuleView {
            name: name.to_string(),
            program: program.to_string(),
            reason,
            rule,
        }],
        folders: Vec::new(),
    };
}

#[test]
fn rules_list_shows_how_many_were_left_alone_and_what_to_type() {
    let old = program_rule("wfwc bbbb old.exe", r"C:\Tools\old.exe", Action::Block);
    let mut env = FakeEnvironment::new();
    env.all_other_rules = Ok(vec![old.clone()]);
    env.service_takeover_kept_answer = ReadAnswer::Value(kept_report(
        Some(old),
        "wfwc bbbb old.exe",
        r"C:\Tools\old.exe",
        LeftAloneReason::ServiceTied,
    ));
    let (code, output) = run_words(&mut env, &["rules"]);
    assert_eq!(code, 0);
    assert!(
        output.contains("This wfwc left 1 rule or folder from the older wfwc as it was."),
        "output: {output}"
    );
    assert!(output.contains("wfwc rules left alone"), "output: {output}");
}

#[test]
fn search_shows_the_translated_reason_for_an_unchanged_kept_rule() {
    let old = program_rule("wfwc bbbb old.exe", r"C:\Tools\old.exe", Action::Block);
    let mut env = FakeEnvironment::new().with_input("");
    env.all_other_rules = Ok(vec![old.clone()]);
    env.service_takeover_kept_answer = ReadAnswer::Value(kept_report(
        Some(old),
        "wfwc bbbb old.exe",
        r"C:\Tools\old.exe",
        LeftAloneReason::ServiceTied,
    ));
    let (code, output) = run_words(&mut env, &["rules", "old.exe"]);
    assert_eq!(code, 1);
    assert!(
        output.contains("Left alone: The older wfwc tied it to a Windows service."),
        "output: {output}"
    );
    assert!(
        output.contains("old.exe is kept off the internet"),
        "output: {output}"
    );
    assert!(output.contains(r"C:\Tools\old.exe"), "output: {output}");
    assert!(!output.contains("wfwc bbbb old.exe"), "output: {output}");
    assert!(!output.contains("service-tied"), "output: {output}");
}

#[test]
fn a_changed_deleted_or_other_program_rule_shows_no_reason() {
    let old = program_rule("wfwc bbbb old.exe", r"C:\Tools\old.exe", Action::Block);
    let changed = program_rule("wfwc bbbb old.exe", r"C:\Tools\old.exe", Action::Allow);
    let same_name_other_program =
        program_rule("wfwc bbbb old.exe", r"C:\Other\other.exe", Action::Block);
    let kept = kept_report(
        Some(old.clone()),
        "wfwc bbbb old.exe",
        r"C:\Tools\old.exe",
        LeftAloneReason::ServiceTied,
    );
    for current in [changed, same_name_other_program] {
        let mut env = FakeEnvironment::new().with_input("");
        env.all_other_rules = Ok(vec![current]);
        env.service_takeover_kept_answer = ReadAnswer::Value(kept.clone());
        let (code, output) = run_words(&mut env, &["rules", "old.exe"]);
        assert_eq!(code, 1);
        assert!(!output.contains("Left alone:"), "output: {output}");
    }
    let deleted = kept_report(
        Some(old),
        "wfwc bbbb old.exe",
        r"C:\Tools\old.exe",
        LeftAloneReason::ServiceTied,
    );
    let mut env = FakeEnvironment::new();
    env.all_other_rules = Ok(Vec::new());
    env.service_takeover_kept_answer = ReadAnswer::Value(deleted);
    let (code, output) = run_words(&mut env, &["rules", "old.exe"]);
    assert_eq!(code, 0);
    assert!(!output.contains("Left alone:"), "output: {output}");
}

#[test]
fn legacy_reason_still_requires_the_same_name_and_program() {
    let same_name_other_program =
        program_rule("wfwc bbbb old.exe", r"C:\Other\other.exe", Action::Block);
    let mut env = FakeEnvironment::new().with_input("");
    env.all_other_rules = Ok(vec![same_name_other_program]);
    env.service_takeover_kept_answer = ReadAnswer::Value(kept_report(
        None,
        "wfwc bbbb old.exe",
        r"C:\Tools\old.exe",
        LeftAloneReason::ServiceTied,
    ));
    let (code, output) = run_words(&mut env, &["rules", "old.exe"]);
    assert_eq!(code, 1);
    assert!(!output.contains("Left alone:"), "output: {output}");
    let same = program_rule("wfwc bbbb old.exe", r"C:\Tools\old.exe", Action::Block);
    let mut legacy = FakeEnvironment::new().with_input("");
    legacy.all_other_rules = Ok(vec![same]);
    legacy.service_takeover_kept_answer = ReadAnswer::Value(kept_report(
        None,
        "wfwc bbbb old.exe",
        r"C:\Tools\old.exe",
        LeftAloneReason::ServiceTied,
    ));
    let (code2, output2) = run_words(&mut legacy, &["rules", "old.exe"]);
    assert_eq!(code2, 1);
    assert!(output2.contains("Left alone:"), "output: {output2}");
}

#[test]
fn searching_a_folder_left_alone_finds_it_with_its_reason() {
    let mut env = FakeEnvironment::new();
    env.service_takeover_kept_answer = ReadAnswer::Value(TakeoverKeptView {
        rules: Vec::new(),
        folders: vec![KeptFolderView {
            id: "aaaaaaaaaaaa".to_string(),
            root: r"C:\Old\Folder".to_string(),
            reason: LeftAloneReason::FolderExceptions,
        }],
    });
    let (code, output) = run_words(&mut env, &["rules", "Old", "Folder"]);
    assert_eq!(code, 0);
    assert!(output.contains(r"C:\Old\Folder"), "output: {output}");
    assert!(
        output.contains("The older wfwc skipped some files in the folder."),
        "output: {output}"
    );
    assert!(
        output.contains(r#"wfwc allow "C:\Old\Folder""#),
        "output: {output}"
    );
    assert!(
        output.contains(r#"wfwc block "C:\Old\Folder""#),
        "output: {output}"
    );
}

#[test]
fn searching_left_alone_lists_every_kept_rule_and_folder_at_once() {
    let old = program_rule("wfwc bbbb old.exe", r"C:\Tools\old.exe", Action::Block);
    let mut env = FakeEnvironment::new().with_input("");
    env.all_other_rules = Ok(vec![old.clone()]);
    env.service_takeover_kept_answer = ReadAnswer::Value(TakeoverKeptView {
        rules: vec![KeptRuleView {
            name: "wfwc bbbb old.exe".to_string(),
            program: r"C:\Tools\old.exe".to_string(),
            reason: LeftAloneReason::ServiceTied,
            rule: Some(old),
        }],
        folders: vec![KeptFolderView {
            id: "aaaaaaaaaaaa".to_string(),
            root: r"C:\Old\Folder".to_string(),
            reason: LeftAloneReason::FolderExceptions,
        }],
    });
    let (code, output) = run_words(&mut env, &["rules", "left", "alone"]);
    assert_eq!(code, 1);
    assert!(!output.contains("wfwc bbbb old.exe"), "output: {output}");
    assert!(
        output.contains("old.exe is kept off the internet"),
        "output: {output}"
    );
    assert!(output.contains(r"C:\Old\Folder"), "output: {output}");
    assert!(
        output.contains("The older wfwc tied it to a Windows service."),
        "output: {output}"
    );
    assert!(
        output.contains("The older wfwc skipped some files in the folder."),
        "output: {output}"
    );
    assert!(
        output.contains("Type a number to change or delete one"),
        "output: {output}"
    );
}

#[test]
fn a_kept_rule_in_the_left_alone_list_can_be_deleted_by_number() {
    let old = program_rule("wfwc bbbb old.exe", r"C:\Tools\old.exe", Action::Block);
    let mut env = FakeEnvironment::new()
        .with_inputs(&["1", "d", "y"])
        .with_change(crate::environment::ChangeAnswer::Changed {
            undo_remaining_seconds: 60,
            conflicts: Vec::new(),
        });
    env.all_other_rules = Ok(vec![old.clone()]);
    env.service_takeover_kept_answer = ReadAnswer::Value(kept_report(
        Some(old),
        "wfwc bbbb old.exe",
        r"C:\Tools\old.exe",
        LeftAloneReason::ServiceTied,
    ));
    let (code, output) = run_words(&mut env, &["rules", "left", "alone"]);
    assert_eq!(code, 0, "output: {output}");
    assert!(
        output.contains("old.exe is kept off the internet"),
        "output: {output}"
    );
    assert!(!output.contains("wfwc bbbb old.exe"), "output: {output}");
    assert_eq!(env.change_requests.len(), 1);
}

#[test]
fn left_alone_with_nothing_kept_says_so() {
    let mut env = FakeEnvironment::new();
    env.service_takeover_kept_answer = ReadAnswer::Value(TakeoverKeptView::default());
    let (code, output) = run_words(&mut env, &["rules", "left", "alone"]);
    assert_eq!(code, 0);
    assert!(
        output.contains("This wfwc left no rule or folder as it was."),
        "output: {output}"
    );
    assert!(!output.contains("No rule on this PC"), "output: {output}");
}

#[test]
fn without_a_takeover_or_with_bad_reply_nothing_about_it_shows() {
    for reply in [
        ReadAnswer::Value(TakeoverKeptView::default()),
        ReadAnswer::NoAnswer,
        ReadAnswer::Refused("report failed".to_string()),
    ] {
        let mut env = FakeEnvironment::new();
        env.service_takeover_kept_answer = reply;
        let (code, output) = run_words(&mut env, &["rules"]);
        assert_eq!(code, 0);
        assert!(!output.contains("left alone"), "output: {output}");
        let (code2, output2) = run_words(&mut env, &["rules", "left", "alone"]);
        assert_eq!(code2, 0);
        assert!(!output2.contains("older wfwc"), "output: {output2}");
    }
    let old = program_rule("wfwc bbbb old.exe", r"C:\Tools\old.exe", Action::Block);
    let mut search = FakeEnvironment::new().with_input("");
    search.all_other_rules = Ok(vec![old]);
    search.service_takeover_kept_answer = ReadAnswer::Refused("report failed".to_string());
    let (code, output) = run_words(&mut search, &["rules", "old.exe"]);
    assert_eq!(code, 1);
    assert!(
        output.contains("old.exe is kept off the internet"),
        "output: {output}"
    );
    assert!(!output.contains("Left alone:"), "output: {output}");
}
