//! Controls for isolated pure decisions:
//! saved state,
//! time text,
//! elevated data and filters.

/// What:
///     `wfwc_rule_core::screen::{ OlderTakeover, SetupStep, TakeoverFailureReport, TakeoverResult }`
///     are the take-over plan,
///     one setup step,
///     its failure report and its result.
/// Why:
///     The pure controls build and map these take-over values without a Windows host.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { OlderTakeover, SetupStep, TakeoverFailureReport, TakeoverResult } from 'wfwc_rule_core';
/// ```
use wfwc_rule_core::screen::{
    OlderTakeover,
    SetupStep,
    TakeoverFailureReport,
    TakeoverResult,
};
/// What:
///     `wfwc_rule_core::{ Action, Expiry, FileFingerprint, Rule, TakeoverProgressLine, Target, WindowsPath }`
///     are the rule action,
///     expiry,
///     file fingerprint,
///     stored answer,
///     progress line,
///     target and Windows path values.
/// Why:
///     The pure controls build rules and fingerprints and map progress lines with these values.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { Action, Expiry, FileFingerprint, Rule, TakeoverProgressLine, Target, WindowsPath } from 'wfwc_rule_core';
/// ```
use wfwc_rule_core::{
    Action,
    Expiry,
    FileFingerprint,
    Rule,
    TakeoverProgressLine,
    Target,
    WindowsPath,
};
/// What:
///     `wfwc_service_messages::{ OtherRule, SeenTarget }` are one Windows or program rule and
///     the fact a person saw before confirming a change.
/// Why:
///     The filters read other rules and the elevated rechecks compare a target with the seen fact.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { OtherRule, SeenTarget } from 'wfwc_service_messages';
/// ```
use wfwc_service_messages::{
    OtherRule,
    SeenTarget,
};

/// What:
///     `crate::confirmed_check::{ ElevatedAction, ElevatedResult, SetupResource, decode_elevated_action,
///     decode_elevated_result, encode_elevated_action, encode_elevated_result, target_matches_seen,
///     validate_elevated_action }` are the raised action and result values,
///     their encoders and the rechecks that refuse anything not confirmed.
/// Why:
///     These controls prove the elevated data round trips and rejects mismatched targets.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { ElevatedAction, ElevatedResult, SetupResource, decodeElevatedAction, decodeElevatedResult, encodeElevatedAction, encodeElevatedResult, targetMatchesSeen, validateElevatedAction } from './confirmed_check.ts';
/// ```
use crate::confirmed_check::{
    ElevatedAction,
    ElevatedResult,
    SetupResource,
    decode_elevated_action,
    decode_elevated_result,
    encode_elevated_action,
    encode_elevated_result,
    target_matches_seen,
    validate_elevated_action,
};
/// What:
///     `crate::environment::{ ChangeAnswer, ConfirmedChange }` are a change outcome and the
///     confirmed change request.
/// Why:
///     The saved-state controls round trip confirmed changes and their answers.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { ChangeAnswer, ConfirmedChange } from './environment.ts';
/// ```
use crate::environment::{
    ChangeAnswer,
    ConfirmedChange,
};
/// What:
///     `crate::iso_time::parse_iso8601_to_unix_seconds` reads Windows ISO time text as Unix seconds.
/// Why:
///     The time controls check valid,
///     offset and malformed event times.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { parseIso8601ToUnixSeconds } from './iso_time.ts';
/// ```
use crate::iso_time::parse_iso8601_to_unix_seconds;
/// What:
///     `crate::other_rules::{ blocking_incoming_rule_on_port, whole_program_blocking_rules, matching_other_rules }`
///     find blocking rules and matching rules by words.
/// Why:
///     The pure controls check search order and blocking rule detection.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { blockingIncomingRuleOnPort, wholeProgramBlockingRules, matchingOtherRules } from './other_rules.ts';
/// ```
use crate::other_rules::{
    blocking_incoming_rule_on_port,
    matching_other_rules,
    whole_program_blocking_rules,
};
/// What:
///     `crate::rule_shapes::{ action_flipped, audience_networks, is_windows_builtin_other, protocol_for_rule }`
///     flip the action,
///     map audiences,
///     recognize Windows rules and map protocol numbers.
/// Why:
///     The pure controls check these conversions from other rules to screen values.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { actionFlipped, audienceNetworks, isWindowsBuiltinOther, protocolForRule } from './rule_shapes.ts';
/// ```
use crate::rule_shapes::{
    action_flipped,
    audience_networks,
    is_windows_builtin_other,
    protocol_for_rule,
};
/// What:
///     `crate::saved::{ PERSON_STATE_VERSION, PersonState, RulesListKind, SavedRulesList, decode_person_state,
///     encode_person_state }` are the saved version,
///     the saved person state and list and the functions that encode and decode them.
/// Why:
///     The saved-state controls prove the JSON round trip and ignore bad or other-version files.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { PERSON_STATE_VERSION, PersonState, RulesListKind, SavedRulesList, decodePersonState, encodePersonState } from './saved.ts';
/// ```
use crate::saved::{
    PERSON_STATE_VERSION,
    PersonState,
    RulesListKind,
    SavedRulesList,
    decode_person_state,
    encode_person_state,
};

#[test]
fn person_state_round_trips_and_ignores_bad_or_other_version_files() {
    let rule = Rule::new(
        "id1",
        Action::Allow,
        Target::Folder {
            path: WindowsPath::new(r"C:\Games"),
        },
        Expiry::Forever,
    );
    let state = PersonState {
        version: PERSON_STATE_VERSION,
        stopped_last_shown: vec![wfwc_rule_core::RefusedProgram {
            path: WindowsPath::new(r"C:\Games\a.exe"),
            product_name: None,
            signer: None,
            refused_count: 3,
        }],
        rules_list: Some(SavedRulesList {
            kind: RulesListKind::Own,
            own_rules: vec![rule.clone()],
            other_rules: Vec::new(),
        }),
    };
    let text = encode_person_state(&state).expect("state encodes");
    let parsed = decode_person_state(text.as_str());
    assert_eq!(parsed, state);
    assert_eq!(decode_person_state("not json"), PersonState::default());
    let wrong = format!(
        "{{\"version\":{},\"stopped_last_shown\":[],\"rules_list\":null,\"last_change\":null}}",
        PERSON_STATE_VERSION + 1
    );
    assert_eq!(decode_person_state(wrong.as_str()), PersonState::default());
}

#[test]
fn iso_time_reads_windows_event_times_with_fractions_and_zones() {
    assert_eq!(
        parse_iso8601_to_unix_seconds("1970-01-01T00:00:00Z"),
        Some(0)
    );
    assert_eq!(
        parse_iso8601_to_unix_seconds("1970-01-02T00:00:00.1234567Z"),
        Some(86_400)
    );
    assert_eq!(
        parse_iso8601_to_unix_seconds("1970-01-01T01:00:00+01:00"),
        Some(0)
    );
    assert!(parse_iso8601_to_unix_seconds("2026-12-22T18:15:00Z").is_some());
    assert_eq!(parse_iso8601_to_unix_seconds("short"), None);
    assert_eq!(parse_iso8601_to_unix_seconds("2026-13-01T00:00:00Z"), None);
    assert_eq!(parse_iso8601_to_unix_seconds("2026-01-01X00:00:00Z"), None);
    assert!(!parse_iso8601_to_unix_seconds("2026-01-01T00:00:00+01").is_some());
}

#[test]
fn elevated_change_is_checked_again_before_sending() {
    let folder = WindowsPath::new(r"C:\Program Files\wfwc");
    let path = WindowsPath::new(r"C:\Games\a.exe");
    let seen = SeenTarget::Program {
        path: path.clone(),
        signer: None,
    };
    let good_rule = Rule::new(
        "id1",
        Action::Allow,
        Target::Program {
            path: path.clone(),
            signer: None,
            limit: None,
        },
        Expiry::Forever,
    );
    assert!(target_matches_seen(&good_rule.target, &seen));
    let other_path = WindowsPath::new(r"C:\Games\b.exe");
    let wrong_rule = Rule::new(
        "id1",
        Action::Allow,
        Target::Program {
            path: other_path,
            signer: None,
            limit: None,
        },
        Expiry::Forever,
    );
    assert!(!target_matches_seen(&wrong_rule.target, &seen));

    let cases: Vec<(ConfirmedChange, bool)> = vec![
        (
            ConfirmedChange::PutAnswer {
                seen: seen.clone(),
                answer: good_rule.clone(),
            },
            true,
        ),
        (
            ConfirmedChange::PutAnswer {
                seen: seen.clone(),
                answer: wrong_rule.clone(),
            },
            false,
        ),
        (
            ConfirmedChange::PutAnswer {
                seen: seen.clone(),
                answer: Rule::new("", Action::Allow, good_rule.target.clone(), Expiry::Forever),
            },
            false,
        ),
        (
            ConfirmedChange::PutAnswerOverRules {
                seen: seen.clone(),
                answer: good_rule.clone(),
                blocking_rules: vec![simple_other("Blocking")],
            },
            true,
        ),
        (
            ConfirmedChange::PutAnswerOverRules {
                seen: seen.clone(),
                answer: good_rule.clone(),
                blocking_rules: vec![simple_other("")],
            },
            false,
        ),
        (
            ConfirmedChange::PutAnswerOverRules {
                seen: seen.clone(),
                answer: Rule::new("", Action::Allow, good_rule.target.clone(), Expiry::Forever),
                blocking_rules: vec![simple_other("Blocking")],
            },
            false,
        ),
        (
            ConfirmedChange::DeleteAnswer {
                seen: good_rule.clone(),
            },
            true,
        ),
        (
            ConfirmedChange::ChangeAnswer {
                seen: good_rule.clone(),
                replacement: good_rule.clone(),
            },
            true,
        ),
        (
            ConfirmedChange::OpenPort {
                seen: SeenTarget::Port {
                    port: 25565,
                    protocol: wfwc_rule_core::PortProtocol::Tcp,
                },
                answer: Rule::new(
                    "id2",
                    Action::Allow,
                    Target::Port {
                        port: 25565,
                        protocol: wfwc_rule_core::PortProtocol::Tcp,
                    },
                    Expiry::Forever,
                ),
                blocking_rule: None,
            },
            true,
        ),
        (
            ConfirmedChange::Undo {
                asked_at_unix_seconds: 100,
                seen_made_at_unix_seconds: 90,
            },
            true,
        ),
        (
            ConfirmedChange::DeleteOtherRule {
                seen: simple_other("Rule"),
            },
            true,
        ),
        (
            ConfirmedChange::DeleteOtherRule {
                seen: simple_other(""),
            },
            false,
        ),
        (
            ConfirmedChange::ChangeOtherRule {
                seen: simple_other("Rule"),
                replacement: Box::new(simple_other("Rule")),
            },
            true,
        ),
        (
            ConfirmedChange::ChangeOtherRule {
                seen: simple_other("Rule"),
                replacement: Box::new(simple_other("")),
            },
            false,
        ),
    ];
    for (change, expected_ok) in cases {
        let action = ElevatedAction::Change {
            change: Box::new(change),
        };
        let outcome = validate_elevated_action(&action, &folder);
        assert_eq!(
            outcome.is_none(),
            expected_ok,
            "validation outcome for {action:?}"
        );
    }
}

fn simple_other(name: &str) -> OtherRule {
    return OtherRule {
        name: name.to_string(),
        description: String::new(),
        grouping: String::new(),
        managed: false,
        application_name: String::new(),
        service_name: String::new(),
        protocol: 6,
        local_ports: String::new(),
        remote_ports: String::new(),
        local_addresses: "*".to_string(),
        remote_addresses: "*".to_string(),
        icmp_types_and_codes: String::new(),
        interface_types: "All".to_string(),
        interfaces: Vec::new(),
        direction: wfwc_rule_core::Direction::Incoming,
        action: Action::Block,
        networks: wfwc_rule_core::Networks::HOME,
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

/// What:
///     `elevated_uninstall_refuses_a_path_to_delete` proves the raised removal takes no folder path.
/// Why:
///     A path from the unprivileged side could point at another person's profile and be deleted with raised rights.
#[test]
fn elevated_uninstall_refuses_a_path_to_delete() {
    let folder = WindowsPath::new(r"C:\Program Files\wfwc");
    let with_path = r#"{"kind":"uninstall","keep_decisions":true,"person_folder":"C:\\Users\\someone\\AppData\\Local\\wfwc"}"#;
    assert!(
        decode_elevated_action(with_path).is_none(),
        "an elevated removal carrying a folder path must be refused"
    );
    let plain = r#"{"kind":"uninstall","keep_decisions":true}"#;
    let decoded = decode_elevated_action(plain).expect("plain removal decodes");
    assert!(matches!(
        decoded,
        ElevatedAction::Uninstall {
            keep_decisions: true,
            ..
        }
    ));
    assert_eq!(validate_elevated_action(&decoded, &folder), None);
}

#[test]
fn elevated_setup_checks_its_folder_and_step_count() {
    let folder = WindowsPath::new(r"C:\Program Files\wfwc");
    let good = ElevatedAction::Setup {
        resources: Vec::new(),
        steps: vec![
            SetupStep::PutPrograms {
                folder: folder.clone(),
            },
            SetupStep::InstallService,
            SetupStep::StartService,
            SetupStep::SwitchOnRecording,
            SetupStep::PutOnPath {
                folder: folder.clone(),
            },
            SetupStep::RegisterInstalledApp,
        ],
    };
    assert_eq!(validate_elevated_action(&good, &folder), None);
    let wrong_folder = ElevatedAction::Setup {
        resources: Vec::new(),
        steps: vec![SetupStep::PutPrograms {
            folder: WindowsPath::new(r"C:\Users\me"),
        }],
    };
    assert!(validate_elevated_action(&wrong_folder, &folder).is_some());
    let too_many = ElevatedAction::Setup {
        resources: Vec::new(),
        steps: vec![SetupStep::InstallService; 8],
    };
    assert!(validate_elevated_action(&too_many, &folder).is_some());
    let text = encode_elevated_action(&good).expect("encodes");
    assert_eq!(decode_elevated_action(text.as_str()), Some(good));
    assert_eq!(decode_elevated_action("nope"), None);
    let result = ElevatedResult::Change {
        answer: ChangeAnswer::PermissionDenied,
    };
    let text2 = encode_elevated_result(&result).expect("encodes");
    assert_eq!(decode_elevated_result(text2.as_str()), Some(result));
    assert_eq!(decode_elevated_result("nope"), None);
    assert_eq!(decode_elevated_result("{}"), None);
    let stop = ElevatedAction::Stop;
    assert_eq!(validate_elevated_action(&stop, &folder), None);
    let stop_text = encode_elevated_action(&stop).expect("encodes");
    assert_eq!(decode_elevated_action(stop_text.as_str()), Some(stop));
}

#[test]
fn elevated_setup_refuses_unknown_takeover_resource_fields() {
    let with_path =
        r#"{"kind":"setup","steps":[],"resources":[{"kind":"takeover_plan","path":"C:\\evil"}]}"#;
    assert!(
        decode_elevated_action(with_path).is_none(),
        "a setup resource carrying a path must be refused"
    );
    let with_command = r#"{"kind":"setup","steps":[],"resources":[{"kind":"takeover_service","fingerprint":{"length":1,"hash":2},"program":"C:\\evil.exe"}]}"#;
    assert!(
        decode_elevated_action(with_command).is_none(),
        "a service resource naming a program must be refused"
    );
}

#[test]
fn elevated_takeover_needs_its_plan_and_checked_service_resources() {
    let folder = WindowsPath::new(r"C:\Program Files\wfwc");
    let offer = OlderTakeover {
        trusted: true,
        older: true,
        half_done: false,
        rolling_back: false,
        problems: Vec::new(),
        unreadable: Vec::new(),
        folders: 49,
        folder_answers: 46,
        folders_kept: 3,
        single_programs: 6,
        programs: 1856,
        old_rules: 2009,
        rules_kept: 153,

        plan_unknown: false,
    };
    let fingerprint = FileFingerprint {
        length: 10,
        hash: [7u8; 32],
    };
    let good = ElevatedAction::Setup {
        steps: vec![SetupStep::TakeOverOlder {
            plan: offer.clone(),
            service_fingerprint: fingerprint.clone(),
        }],
        resources: vec![
            SetupResource::TakeoverPlan,
            SetupResource::TakeoverService {
                fingerprint: fingerprint.clone(),
            },
        ],
    };
    assert_eq!(validate_elevated_action(&good, &folder), None);
    let missing_resources = ElevatedAction::Setup {
        steps: vec![SetupStep::TakeOverOlder {
            plan: offer.clone(),
            service_fingerprint: fingerprint.clone(),
        }],
        resources: Vec::new(),
    };
    assert!(validate_elevated_action(&missing_resources, &folder).is_some());
    let empty_fingerprint = ElevatedAction::Setup {
        steps: vec![SetupStep::TakeOverOlder {
            plan: offer.clone(),
            service_fingerprint: FileFingerprint::default(),
        }],
        resources: vec![
            SetupResource::TakeoverPlan,
            SetupResource::TakeoverService {
                fingerprint: FileFingerprint::default(),
            },
        ],
    };
    assert!(validate_elevated_action(&empty_fingerprint, &folder).is_some());
    let two_steps = ElevatedAction::Setup {
        steps: vec![
            SetupStep::TakeOverOlder {
                plan: offer.clone(),
                service_fingerprint: fingerprint.clone(),
            },
            SetupStep::TakeOverOlder {
                plan: offer,
                service_fingerprint: fingerprint,
            },
        ],
        resources: vec![
            SetupResource::TakeoverPlan,
            SetupResource::TakeoverService {
                fingerprint: FileFingerprint {
                    length: 10,
                    hash: [7u8; 32],
                },
            },
        ],
    };
    assert!(validate_elevated_action(&two_steps, &folder).is_some());
    let progress = ElevatedResult::Progress {
        line: TakeoverProgressLine {
            what: "added".to_string(),
            count: 1200,
            of: 1906,
        },
    };
    let text = encode_elevated_result(&progress).expect("encodes");
    assert_eq!(decode_elevated_result(text.as_str()), Some(progress));
    let heartbeat = ElevatedResult::Heartbeat;
    assert_eq!(
        decode_elevated_result(
            encode_elevated_result(&heartbeat)
                .expect("encodes")
                .as_str()
        ),
        Some(heartbeat)
    );
    let failed = ElevatedResult::Setup {
        holds: None,
        error: None,
        done_plan: None,
        takeover: Some(TakeoverResult::Failed {
            report: TakeoverFailureReport {
                detail: "moving your rules".to_string(),
                reason: None,
                going_back_failed: false,
                older: wfwc_rule_core::screen::OlderVersionState::RunningAgain,

                going_back_reason: None,
            },
        }),
    };
    assert_eq!(
        decode_elevated_result(encode_elevated_result(&failed).expect("encodes").as_str()),
        Some(failed)
    );
    let wrong_service = ElevatedAction::Setup {
        steps: vec![SetupStep::TakeOverOlder {
            plan: offer_for_mismatch(),
            service_fingerprint: FileFingerprint {
                length: 10,
                hash: [7u8; 32],
            },
        }],
        resources: vec![
            SetupResource::TakeoverPlan,
            SetupResource::TakeoverService {
                fingerprint: FileFingerprint {
                    length: 10,
                    hash: [8u8; 32],
                },
            },
        ],
    };
    assert!(validate_elevated_action(&wrong_service, &folder).is_some());
}

/// What:
///     `offer_for_mismatch` repeats a valid older take-over offer for resource mismatch tests.
/// Why:
///     The mismatch case reuses the offer while changing only the checked service bytes.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function offerForMismatch(): OlderTakeover
/// ```
fn offer_for_mismatch() -> OlderTakeover {
    return OlderTakeover {
        trusted: true,
        older: true,
        half_done: false,
        rolling_back: false,
        problems: Vec::new(),
        unreadable: Vec::new(),
        folders: 49,
        folder_answers: 46,
        folders_kept: 3,
        single_programs: 6,
        programs: 1856,
        old_rules: 2009,
        rules_kept: 153,

        plan_unknown: false,
    };
}

#[test]
fn other_rule_search_matches_words_in_any_order_and_sorts_other_programs_first() {
    let mut mine = simple_other("File sharing");
    mine.grouping = "My program".to_string();
    let mut public = simple_other("File sharing");
    public.description = "public".to_string();
    let mut other = simple_other("Printer sharing");
    let rules = vec![public, other.clone(), mine.clone()];
    let found = matching_other_rules(rules.as_slice(), "sharing file");
    assert_eq!(found.len(), 2);
    assert_eq!(found[0].grouping, "My program");
    let all = matching_other_rules(rules.as_slice(), "sharing");
    assert_eq!(all.len(), 3);
    assert_eq!(all[0].grouping, "My program");
    other.grouping = "@FirewallAPI.dll,-1".to_string();
    assert!(is_windows_builtin_other(&other));
    other.grouping = "@{guid}".to_string();
    assert!(!is_windows_builtin_other(&other));
    let mut windows_rule = simple_other("Rule");
    windows_rule.grouping = "@FirewallAPI.dll,-1".to_string();
    assert!(is_windows_builtin_other(&windows_rule));
    let program: WindowsPath = WindowsPath::new(r"C:\Games\a.exe");
    let mut block = simple_other("Block A");
    block.direction = wfwc_rule_core::Direction::Outgoing;
    block.application_name = r"C:\Games\A.exe".to_string();
    let while_on = whole_program_blocking_rules(std::slice::from_ref(&block), &program, &program);
    assert_eq!(while_on.len(), 1);
    block.enabled = false;
    let while_off = whole_program_blocking_rules(std::slice::from_ref(&block), &program, &program);
    assert_eq!(while_off.len(), 0);
    let mut port_block = simple_other("Block port");
    port_block.local_ports = "25565".to_string();
    assert!(blocking_incoming_rule_on_port(std::slice::from_ref(&port_block), 25565).is_some());
    assert!(blocking_incoming_rule_on_port(std::slice::from_ref(&port_block), 80).is_none());
}

#[test]
fn other_rule_search_finds_rules_by_program_and_puts_name_matches_first() {
    let mut by_program = simple_other("Trial allow");
    by_program.grouping = "My program".to_string();
    by_program.application_name = r"C:\trial-undo\winprog.exe".to_string();
    let mut by_name = simple_other("winprog");
    by_name.grouping = "@FirewallAPI.dll,-1".to_string();
    let rules = vec![by_program, by_name];
    let found = matching_other_rules(rules.as_slice(), "WINPROG");
    assert_eq!(found.len(), 2);
    assert_eq!(found[0].name, "winprog");
    assert_eq!(found[1].name, "Trial allow");
    let path_only = matching_other_rules(rules.as_slice(), "trial-undo");
    assert_eq!(path_only.len(), 1);
    assert_eq!(path_only[0].name, "Trial allow");
    assert!(matching_other_rules(rules.as_slice(), "not there").is_empty());
}

#[test]
fn rule_shape_helpers_map_choices_and_actions() {
    assert_eq!(action_flipped(Action::Allow), Action::Block);
    assert_eq!(action_flipped(Action::Block), Action::Allow);
    assert_eq!(protocol_for_rule(6), wfwc_rule_core::Protocol::Tcp);
    assert_eq!(protocol_for_rule(17), wfwc_rule_core::Protocol::Udp);
    assert_eq!(protocol_for_rule(1), wfwc_rule_core::Protocol::Any);
    assert_eq!(
        audience_networks(wfwc_rule_core::screen::AudienceChoice::HomeNetwork),
        wfwc_rule_core::Networks::HOME
    );
    assert_eq!(
        audience_networks(wfwc_rule_core::screen::AudienceChoice::Everyone),
        wfwc_rule_core::Networks::ALL
    );
    let mut other = simple_other("Rule");
    other.grouping = "@FirewallAPI.dll,-1".to_string();
    let choice = crate::rule_shapes::rule_choice_from_other(&other);
    assert!(choice.came_with_windows);
}

/// A putting-back step needs the putting-back plan field and its checked resources.
#[test]
fn elevated_put_back_step_matches_its_plan_field() {
    let folder = WindowsPath::new(r"C:\Program Files\wfwc");
    let offer = OlderTakeover {
        trusted: true,
        older: true,
        half_done: false,
        rolling_back: true,
        problems: Vec::new(),
        unreadable: Vec::new(),
        folders: 49,
        folder_answers: 46,
        folders_kept: 3,
        single_programs: 6,
        programs: 1856,
        old_rules: 2009,
        rules_kept: 153,

        plan_unknown: false,
    };
    let fingerprint = FileFingerprint {
        length: 10,
        hash: [7u8; 32],
    };
    let good = ElevatedAction::Setup {
        steps: vec![SetupStep::PutOlderBack {
            plan: offer.clone(),
            service_fingerprint: fingerprint.clone(),
        }],
        resources: vec![
            SetupResource::TakeoverPlan,
            SetupResource::TakeoverService {
                fingerprint: fingerprint.clone(),
            },
        ],
    };
    assert_eq!(validate_elevated_action(&good, &folder), None);
    let wrong_step = ElevatedAction::Setup {
        steps: vec![SetupStep::TakeOverOlder {
            plan: offer,
            service_fingerprint: fingerprint.clone(),
        }],
        resources: vec![
            SetupResource::TakeoverPlan,
            SetupResource::TakeoverService {
                fingerprint,
            },
        ],
    };
    assert!(validate_elevated_action(&wrong_step, &folder).is_some());
}
