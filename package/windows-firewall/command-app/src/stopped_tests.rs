//! Controls for plain `wfwc` and every service state around the stopped list.

/// What:
///     `wfwc_rule_core::{ Action, Direction, WindowsPath }` are an allow or block action,
///     a traffic direction and Windows path text.
/// Why:
///     The stopped-list controls build rules and paths for refusal rows.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { Action, Direction, WindowsPath } from 'wfwc_rule_core';
/// ```
use wfwc_rule_core::{
    Action,
    Direction,
    WindowsPath,
};
/// What:
///     `wfwc_service_messages::{ RefusalProtocol, ServiceStateView, StoppedEntry, StoppedView }`
///     are one refused row's protocol,
///     the service state,
///     one refused entry and the stopped list.
/// Why:
///     The controls script stopped lists and service states for plain `wfwc`.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { RefusalProtocol, ServiceStateView, StoppedEntry, StoppedView } from 'wfwc_service_messages';
/// ```
use wfwc_service_messages::{
    RefusalProtocol,
    ServiceStateView,
    StoppedEntry,
    StoppedView,
};

/// What:
///     `crate::environment::{ Environment, ReadAnswer }` are the machine boundary and the
///     service's three-way read reply.
/// Why:
///     The controls call the environment and script each stopped-list reply.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { Environment, ReadAnswer } from './environment.ts';
/// ```
use crate::environment::{
    Environment,
    ReadAnswer,
};
/// What:
///     `crate::fake_environment_tests::{ FakeEnvironment, run_words }` are the scripted host and
///     the helper that runs one word list through the real command line.
/// Why:
///     These controls run plain `wfwc` and other commands end to end on Linux.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { FakeEnvironment, runWords } from './fake_environment_tests.ts';
/// ```
use crate::fake_environment_tests::{
    FakeEnvironment,
    run_words,
};

#[test]
fn stopped_list_groups_programs_most_refused_first_and_saves_the_lines() {
    let mut env = FakeEnvironment::new();
    env.descriptions.insert(
        r"C:\Program Files (x86)\Lenovo\VantageService\5.1.2610.78\LenovoVantageService.exe"
            .to_string(),
        crate::environment::ProgramDescription {
            product_name: None,
            signer: Some("Lenovo".to_string()),
        },
    );
    let stopped = StoppedView {
        recording: true,
        today: "2026-12-22".to_string(),
        left_out_count: 0,
        entries: vec![
            FakeEnvironment::stopped_row(
                r"C:\Users\user\.rustup\toolchains\nightly-x86_64-pc-windows-msvc\bin\cargo.exe",
                650,
                "2026-12-22T18:15:00Z",
            ),
            FakeEnvironment::stopped_row(
                r"C:\Users\user\.rustup\toolchains\nightly-x86_64-pc-windows-msvc\bin\cargo.exe",
                5,
                "2026-12-22T18:16:00Z",
            ),
            FakeEnvironment::stopped_row(
                r"C:\Program Files (x86)\Lenovo\VantageService\5.1.2610.78\LenovoVantageService.exe",
                48,
                "2026-12-22T17:15:00Z",
            ),
        ],
    };
    env.service_stopped_answer = ReadAnswer::Value(stopped);
    let (code, output) = run_words(&mut env, &[]);
    assert_eq!(code, 0);
    assert!(output.contains("Stopped today, because nothing allows them yet:"));
    assert!(
        output.contains("655 times"),
        "the two rows are summed: {output}"
    );
    assert_eq!(env.last_shown.len(), 2);
    assert_eq!(env.last_shown[0].refused_count, 655);
    assert!(env.last_shown[0].path.as_str().ends_with("cargo.exe"));
    assert_eq!(env.last_shown[1].refused_count, 48);
}

#[test]
fn stopped_list_warns_when_refusals_are_not_recorded() {
    let mut env = FakeEnvironment::new();
    env.service_state_answer = ReadAnswer::Value(FakeEnvironment::state(false, 1_000_000));
    env.service_stopped_answer = ReadAnswer::Value(StoppedView {
        recording: false,
        today: "2026-12-22".to_string(),
        entries: Vec::new(),
        left_out_count: 0,
    });
    let (code, output) = run_words(&mut env, &[]);
    assert_eq!(code, 0);
    assert!(output.contains("Windows is not recording what it stops"));
    assert!(output.contains("Type wfwc, it offers to repair this."));
    assert!(output.contains("No program you did not decide on was stopped today."));
}

#[test]
fn stopped_list_reports_a_missing_or_silent_service() {
    let mut missing = FakeEnvironment::new();
    missing.service_state_answer = ReadAnswer::NoAnswer;
    let (code, output) = run_words(&mut missing, &[]);
    assert_eq!(code, 1);
    assert!(output.contains("The background part of wfwc is not running."));
    assert!(output.contains("Type wfwc, it offers to repair this."));

    let mut refused = FakeEnvironment::new();
    refused.service_state_answer = ReadAnswer::Refused("no state today".to_string());
    let (code2, output2) = run_words(&mut refused, &[]);
    assert_eq!(code2, 1);
    assert!(output2.contains("did not answer"));

    let mut stopped_refused = FakeEnvironment::new();
    stopped_refused.service_stopped_answer = ReadAnswer::Refused("log unreadable".to_string());
    let (code3, output3) = run_words(&mut stopped_refused, &[]);
    assert_eq!(code3, 1);
    assert!(output3.contains("log unreadable"));

    let mut stopped_silent = FakeEnvironment::new();
    stopped_silent.service_stopped_answer = ReadAnswer::NoAnswer;
    let (code4, output4) = run_words(&mut stopped_silent, &[]);
    assert_eq!(code4, 1);
    assert!(output4.contains("did not answer"));
}

#[test]
fn stopped_list_keeps_direction_and_port_rows_in_one_program_line() {
    let mut env = FakeEnvironment::new();
    let first = StoppedEntry {
        program: WindowsPath::new(r"C:\Windows\System32\svchost.exe"),
        direction: Direction::Outgoing,
        port: 443,
        protocol: RefusalProtocol::Tcp,
        ports: Vec::from([443]),
        ports_truncated: false,
        refused_count: 90,
        last_time: "2026-12-22T18:15:00Z".to_string(),
        remote_address: "203.0.113.7".to_string(),
        blocked_by_rule: None,
        blocked_by_managed_rule: false,
    };
    let second = StoppedEntry {
        program: WindowsPath::new(r"C:\Windows\System32\svchost.exe"),
        direction: Direction::Incoming,
        port: 445,
        protocol: RefusalProtocol::Udp,
        ports: Vec::from([443]),
        ports_truncated: false,
        refused_count: 1,
        last_time: "2026-12-22T18:16:00Z".to_string(),
        remote_address: "203.0.113.8".to_string(),
        blocked_by_rule: None,
        blocked_by_managed_rule: false,
    };
    env.service_stopped_answer = ReadAnswer::Value(StoppedView {
        recording: true,
        today: "2026-12-22".to_string(),
        entries: vec![first, second],
        left_out_count: 0,
    });
    let (code, output) = run_words(&mut env, &[]);
    assert_eq!(code, 0);
    assert!(output.contains("a Windows service"));
    assert!(output.contains("91 times"));
}

#[test]
fn service_state_reply_with_clock_zero_uses_the_host_clock() {
    let mut env = FakeEnvironment::new();
    env.now = 1_000_120;
    env.service_state_answer = ReadAnswer::Value(ServiceStateView {
        service_running: true,
        protocol_version: wfwc_service_messages::PROTOCOL_VERSION,
        recording: true,
        boot_id: 7,
        now_unix_seconds: 0,
        answer_count: 0,
        folder_count: 0,
        older_rule_count: 0,
        wanted_rule_count: 0,
        watched_folder_count: 0,
        last_change: None,
    });
    let (code, _output) = run_words(&mut env, &[]);
    assert_eq!(code, 0);
}

#[test]
fn stopped_list_shows_port_count_and_how_many_were_left_out() {
    let mut env = FakeEnvironment::new();
    let entry = wfwc_service_messages::StoppedEntry {
        program: WindowsPath::new(r"C:\Windows\System32\svchost.exe"),
        direction: Direction::Incoming,
        port: 445,
        protocol: RefusalProtocol::Tcp,
        ports: Vec::from([445, 5353, 5355]),
        ports_truncated: false,
        refused_count: 5,
        last_time: "2026-12-22T18:15:00Z".to_string(),
        remote_address: "203.0.113.7".to_string(),
        blocked_by_rule: None,
        blocked_by_managed_rule: false,
    };
    env.service_stopped_answer = ReadAnswer::Value(StoppedView {
        recording: true,
        today: "2026-12-22".to_string(),
        entries: vec![entry],
        left_out_count: 5,
    });
    let (code, output) = run_words(&mut env, &[]);
    assert_eq!(code, 0);
    assert!(
        output.contains("on ports 445, 5353, 5355"),
        "output: {output}"
    );
    assert!(
        output.contains("5 programs were left out because the list is full."),
        "output: {output}"
    );
}

#[test]
fn still_searching_progress_screen_names_the_found_count() {
    let mut env = FakeEnvironment::new();
    env.show_still_searching(12);
    assert!(
        env.output
            .contains("Still searching ... 12 programs found so far."),
        "output: {}",
        env.output
    );
}

#[test]
fn stopped_list_names_the_rule_that_blocked_it_when_windows_allows_by_default() {
    let mut env = FakeEnvironment::new();
    env.firewall.outbound_allows_without_rule = true;
    let mut entry = FakeEnvironment::stopped_row(
        r"C:\wfwc-test\blocked\refused.exe",
        4,
        "2026-12-22T18:15:00Z",
    );
    entry.blocked_by_rule = Some("Test block refused.exe".to_string());
    env.service_stopped_answer = ReadAnswer::Value(StoppedView {
        recording: true,
        today: "2026-12-22".to_string(),
        entries: vec![entry],
        left_out_count: 0,
    });
    let (code, output) = run_words(&mut env, &[]);
    assert_eq!(code, 0);
    assert!(
        output.contains("Stopped today, because a rule blocks them:"),
        "output: {output}"
    );
    assert!(
        output.contains("blocked by \"Test block refused.exe\""),
        "output: {output}"
    );
}
