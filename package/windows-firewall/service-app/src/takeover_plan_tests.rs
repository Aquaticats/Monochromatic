//! Tests for planning the takeover of older folders,
//! programs and rules.

/// What:
///     `BTreeMap` is the standard library's sorted map of owned keys to values;
///     its siblings `HashMap` (hashed,
///     unordered) and `BTreeSet` (keys only) differ.
/// Why:
///     `empty_scans` and `empty_observations` return empty `BTreeMap` values
///     for the planner's folder-scan and observation arguments.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in: `new Map()`.
/// ```
use std::collections::BTreeMap;

/// What:
///     The `RULE_*_REASON` constants are the notice texts coverage reports for an older rule
///     it leaves untouched:
///     disabled,
///     incoming only,
///     networks scoped,
///     not a program rule,
///     service tied or unexpressible.
/// Why:
///     The controls compare the kept-rule report reasons the planner gives against these constants.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { RULE_DISABLED_REASON, RULE_IN_ONLY_REASON, RULE_NETWORKS_REASON,
///   RULE_NOT_PROGRAM_REASON, RULE_SERVICE_REASON, RULE_UNEXPRESSIBLE_REASON }
///   from './takeover_coverage.ts';
/// ```
use crate::takeover_coverage::{
    RULE_DISABLED_REASON,
    RULE_IN_ONLY_REASON,
    RULE_NETWORKS_REASON,
    RULE_NOT_PROGRAM_REASON,
    RULE_SERVICE_REASON,
    RULE_UNEXPRESSIBLE_REASON,
};
/// What:
///     `ALL_PROFILES_MASK` marks every network profile;
///     `OldAction` and `OldDirection` are the
///     older action and direction values;
///     `OldWatch` is one older folder watch;
///     and `OldWatchConfig` is the whole older watch list.
/// Why:
///     `watch` builds one `OldWatch` with `OldAction`,
///     `OldDirection` values and
///     `ALL_PROFILES_MASK`,
///     and `watches` wraps them in one `OldWatchConfig`.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { ALL_PROFILES_MASK, OldAction, OldDirection, OldWatch, OldWatchConfig }
///   from './takeover_old.ts';
/// ```
use crate::takeover_old::{
    ALL_PROFILES_MASK,
    OldAction,
    OldDirection,
    OldWatch,
    OldWatchConfig,
};
/// What:
///     The `FOLDER_*_REASON` constants are the notice texts for an older folder watch left
///     unchanged (depth,
///     duplicate,
///     exceptions,
///     extension,
///     flat,
///     incoming only,
///     networks,
///     no directions,
///     no id,
///     switched off),
///     and `plan_takeover` computes the takeover plan.
/// Why:
///     The controls call `plan_takeover` and compare each kept-folder reason against its constant.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { FOLDER_DEPTH_REASON, FOLDER_DUPLICATE_REASON, FOLDER_EXCLUDES_REASON,
///   FOLDER_EXT_REASON, FOLDER_FLAT_REASON, FOLDER_IN_ONLY_REASON, FOLDER_NETWORKS_REASON,
///   FOLDER_NO_ID_REASON, FOLDER_OFF_REASON, planTakeover } from './takeover_plan.ts';
/// ```
use crate::takeover_plan::{
    FOLDER_DEPTH_REASON,
    FOLDER_DUPLICATE_REASON,
    FOLDER_EXCLUDES_REASON,
    FOLDER_EXT_REASON,
    FOLDER_FLAT_REASON,
    FOLDER_IN_ONLY_REASON,
    FOLDER_NETWORKS_REASON,
    FOLDER_NO_ID_REASON,
    FOLDER_OFF_REASON,
    plan_takeover,
};
/// What:
///     `PROGRAM_MULTIPLE_REASON` is the notice for a program with conflicting older decisions,
///     and `ProgramObservation` is the looked-up signer and real path of one program.
/// Why:
///     The controls build `ProgramObservation` values for single programs
///     and check the kept reason is `PROGRAM_MULTIPLE_REASON` when decisions conflict.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { PROGRAM_MULTIPLE_REASON, ProgramObservation } from './takeover_programs.ts';
/// ```
use crate::takeover_programs::{
    PROGRAM_MULTIPLE_REASON,
    ProgramObservation,
};
/// What:
///     `Action` is allow or block,
///     `Direction` incoming or outgoing,
///     `Limit` the port or program
///     limit,
///     `Networks` the covered network profiles,
///     `PortLimit` and `PortProtocol` the port
///     restrictions,
///     `PresentFile` one known program,
///     `Protocol` the traffic protocol,
///     `Signature` a signer state,
///     `Target` what an answer covers,
///     `WindowsPath` a normalized
///     path and `WindowsRule` one desired Windows rule.
/// Why:
///     The fixtures build exact `WindowsRule` values and older rules with these types
///     before calling `plan_takeover`.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { Action, Direction, Limit, Networks, PortLimit, PortProtocol, PresentFile,
///   Protocol, Signature, Target, WindowsPath, WindowsRule } from 'wfwc_rule_core';
/// ```
use wfwc_rule_core::{
    Action,
    Direction,
    Limit,
    Networks,
    PortLimit,
    PortProtocol,
    PresentFile,
    Protocol,
    Signature,
    Target,
    WindowsPath,
    WindowsRule,
};
/// What:
///     `FirewallRule` is the plain record of one Windows rule,
///     `firewall_rule_from_windows_rule`
///     builds one from a desired rule,
///     and `windows_rule_from_firewall_rule` translates one back.
/// Why:
///     The controls convert sample rules between the plain Windows form and desired form
///     and hand the plain `FirewallRule` list to `plan_takeover`.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { FirewallRule, firewallRuleFromWindowsRule, windowsRuleFromFirewallRule }
///   from 'wfwc_windows_access';
/// ```
use wfwc_windows_access::{
    FirewallRule,
    firewall_rule_from_windows_rule,
    windows_rule_from_firewall_rule,
};

const NOW: i64 = 1000;
const BOOT: u32 = 7;
const WATCH_ID: &str = "aaaaaaaaaaaa";
const RULE_ID: &str = "bbbbbbbbbbbb";

fn watch(
    id: &str,
    root: &str,
    action: OldAction,
) -> OldWatch {
    return OldWatch {
        id: id.to_string(),
        root: root.to_string(),
        label: None,
        directions: vec![OldDirection::In, OldDirection::Out],
        action,
        profiles: ALL_PROFILES_MASK,
        enabled: true,
        recursive: true,
        max_depth: None,
        exclude: Vec::new(),
        ext: vec![".exe".to_string()],
    };
}

fn watch_desc(id: &str) -> String {
    return format!(r#"{{"v":1,"k":"watch","w":"{id}","t":1}}"#);
}

fn manual_desc() -> String {
    return r#"{"v":1,"k":"manual","t":1}"#.to_string();
}

#[allow(clippy::too_many_arguments)]
fn old_rule(
    id: &str,
    desc: &str,
    program: &str,
    direction: Direction,
    action: Action,
    protocol: Protocol,
    remote_port: Option<u16>,
    networks: Networks,
) -> FirewallRule {
    let exact = WindowsRule {
        name: "old".to_string(),
        direction,
        program: Some(WindowsPath::new(program)),
        action,
        protocol,
        local_port: None,
        remote_port,
        address: None,
        networks,
    };
    let mut rule = firewall_rule_from_windows_rule(&exact, desc);
    rule.name = format!("wfwc {id} old");
    return rule;
}

fn out_rule(
    id: &str,
    desc: &str,
    program: &str,
    action: Action,
) -> FirewallRule {
    return old_rule(
        id,
        desc,
        program,
        Direction::Outgoing,
        action,
        Protocol::Any,
        None,
        Networks::ALL,
    );
}

fn in_rule(
    id: &str,
    desc: &str,
    program: &str,
    action: Action,
) -> FirewallRule {
    return old_rule(
        id,
        desc,
        program,
        Direction::Incoming,
        action,
        Protocol::Any,
        None,
        Networks::ALL,
    );
}

fn present(path: &str) -> PresentFile {
    let value = WindowsPath::new(path);
    return PresentFile {
        path: value.clone(),
        real_path: value,
        signer: Signature::Unchecked,
    };
}

fn empty_scans() -> BTreeMap<WindowsPath, Vec<PresentFile>> {
    return BTreeMap::new();
}

fn empty_observations() -> BTreeMap<WindowsPath, ProgramObservation> {
    return BTreeMap::new();
}

fn watches(list: Vec<OldWatch>) -> OldWatchConfig {
    return OldWatchConfig {
        version: 1,
        watches: list,
    };
}

#[test]
fn folder_allow_becomes_one_answer_and_keeps_incoming_allow() {
    let old = vec![
        out_rule(
            RULE_ID,
            &watch_desc(WATCH_ID),
            r"C:\Apps\one.exe",
            Action::Allow,
        ),
        in_rule(
            RULE_ID,
            &watch_desc(WATCH_ID),
            r"C:\Apps\one.exe",
            Action::Allow,
        ),
        out_rule(
            RULE_ID,
            &watch_desc(WATCH_ID),
            r"C:\Apps\two.exe",
            Action::Allow,
        ),
        in_rule(
            RULE_ID,
            &watch_desc(WATCH_ID),
            r"C:\Apps\two.exe",
            Action::Allow,
        ),
    ];
    let mut scans = empty_scans();
    scans.insert(
        WindowsPath::new(r"C:\Apps"),
        vec![present(r"C:\Apps\one.exe"), present(r"C:\Apps\two.exe")],
    );
    let result = plan_takeover(
        &watches(vec![watch(WATCH_ID, r"C:\Apps", OldAction::Allow)]),
        &old,
        &scans,
        &empty_observations(),
        NOW,
        BOOT,
    );
    assert_eq!(result.plan.folders, 1);
    assert_eq!(result.plan.folder_answers, 1);
    assert_eq!(result.plan.folders_kept, 0);
    assert_eq!(result.plan.answers, 1);
    assert_eq!(result.plan.single_programs, 0);
    assert_eq!(result.plan.programs, 2);
    assert_eq!(result.plan.old_rules, 4);
    assert_eq!(result.plan.new_rules, 2);
    assert_eq!(result.plan.rules_to_remove, 2);
    assert_eq!(result.plan.rules_kept, 2);
    assert_eq!(
        result.plan.kept_by_reason.get(RULE_IN_ONLY_REASON),
        Some(&2)
    );
    assert_eq!(result.plan.answers_detail[0].kind, "folder");
    assert_eq!(result.plan.answers_detail[0].action, "allow");
    assert!(
        result
            .plan
            .old_files_kept
            .iter()
            .any(|name| return name == "watches.json.older-wfwc")
    );
    assert!(
        result
            .desired_rules
            .iter()
            .all(|rule| return rule.direction == Direction::Outgoing)
    );
    assert_eq!(result.old_rules_to_remove.len(), 2);
    assert_eq!(result.old_rules_kept.len(), 2);
}

#[test]
fn folder_block_covers_both_outgoing_and_incoming_old_rules() {
    let old = vec![
        out_rule(
            RULE_ID,
            &watch_desc(WATCH_ID),
            r"C:\Apps\one.exe",
            Action::Block,
        ),
        in_rule(
            RULE_ID,
            &watch_desc(WATCH_ID),
            r"C:\Apps\one.exe",
            Action::Block,
        ),
    ];
    let mut scans = empty_scans();
    scans.insert(
        WindowsPath::new(r"C:\Apps"),
        vec![present(r"C:\Apps\one.exe")],
    );
    let result = plan_takeover(
        &watches(vec![watch(WATCH_ID, r"C:\Apps", OldAction::Block)]),
        &old,
        &scans,
        &empty_observations(),
        NOW,
        BOOT,
    );
    assert_eq!(result.plan.new_rules, 2);
    assert_eq!(result.plan.old_rules, 2);
    assert_eq!(result.plan.rules_to_remove, 2);
    assert_eq!(result.plan.rules_kept, 0);
    assert!(result.old_rules_to_remove.len() == 2);
    assert!(result.old_rules_kept.is_empty());
}

#[test]
fn absent_folder_program_rule_keeps_its_program_without_a_file() {
    let old = vec![
        out_rule(
            RULE_ID,
            &watch_desc(WATCH_ID),
            r"C:\Apps\missing.exe",
            Action::Allow,
        ),
        in_rule(
            RULE_ID,
            &watch_desc(WATCH_ID),
            r"C:\Apps\missing.exe",
            Action::Allow,
        ),
    ];
    let result = plan_takeover(
        &watches(vec![watch(WATCH_ID, r"C:\Apps", OldAction::Allow)]),
        &old,
        &empty_scans(),
        &empty_observations(),
        NOW,
        BOOT,
    );
    assert_eq!(result.plan.programs, 1);
    assert_eq!(result.present.len(), 1);
    assert_eq!(result.present[0].path.as_str(), r"C:\Apps\missing.exe");
    assert_eq!(result.plan.rules_to_remove, 1);
    assert_eq!(result.plan.rules_kept, 1);
}

#[test]
fn unrepresentable_folders_stay_with_their_reasons() {
    let mut off = watch("000000000001", r"C:\off", OldAction::Allow);
    off.enabled = false;
    let mut excluded = watch("000000000002", r"C:\exc", OldAction::Allow);
    excluded.exclude = vec!["*.tmp".to_string()];
    let mut depth = watch("000000000003", r"C:\depth", OldAction::Allow);
    depth.max_depth = Some(2);
    let mut flat = watch("000000000004", r"C:\flat", OldAction::Allow);
    flat.recursive = false;
    let mut ext = watch("000000000005", r"C:\ext", OldAction::Allow);
    ext.ext = vec![".dll".to_string()];
    let mut networks = watch("000000000006", r"C:\net", OldAction::Allow);
    networks.profiles = 3;
    let mut in_only = watch("000000000007", r"C:\in", OldAction::Allow);
    in_only.directions = vec![OldDirection::In];
    let duplicate_one = watch("000000000008", r"C:\dup", OldAction::Allow);
    let duplicate_two = watch("000000000009", r"C:\dup", OldAction::Block);
    let no_id = watch("", r"C:\noid", OldAction::Allow);
    let list = vec![
        off.clone(),
        excluded.clone(),
        depth.clone(),
        flat.clone(),
        ext.clone(),
        networks.clone(),
        in_only.clone(),
        duplicate_one.clone(),
        duplicate_two.clone(),
        no_id,
    ];
    let mut old = Vec::new();
    for item in [
        &off,
        &excluded,
        &depth,
        &flat,
        &ext,
        &networks,
        &in_only,
        &duplicate_one,
        &duplicate_two,
    ] {
        let program = format!("{}\\p.exe", item.root);
        old.push(out_rule(
            RULE_ID,
            &watch_desc(&item.id),
            &program,
            Action::Allow,
        ));
    }
    let result = plan_takeover(
        &watches(list),
        &old,
        &empty_scans(),
        &empty_observations(),
        NOW,
        BOOT,
    );
    assert_eq!(result.plan.folders, 10);
    assert_eq!(result.plan.folder_answers, 0);
    assert_eq!(result.plan.folders_kept, 10);
    assert_eq!(result.plan.answers, 0);
    assert_eq!(result.plan.old_rules, 9);
    assert_eq!(result.plan.rules_to_remove, 0);
    assert_eq!(result.plan.rules_kept, 9);
    let reasons: Vec<&str> = result
        .plan
        .kept_folders
        .iter()
        .map(|entry| return entry.reason.as_str())
        .collect();
    assert_eq!(reasons[0], FOLDER_OFF_REASON);
    assert_eq!(reasons[1], FOLDER_EXCLUDES_REASON);
    assert_eq!(reasons[2], FOLDER_DEPTH_REASON);
    assert_eq!(reasons[3], FOLDER_FLAT_REASON);
    assert_eq!(reasons[4], FOLDER_EXT_REASON);
    assert_eq!(reasons[5], FOLDER_NETWORKS_REASON);
    assert_eq!(reasons[6], FOLDER_IN_ONLY_REASON);
    assert_eq!(reasons[7], FOLDER_DUPLICATE_REASON);
    assert_eq!(reasons[8], FOLDER_DUPLICATE_REASON);
    assert_eq!(reasons[9], FOLDER_NO_ID_REASON);
    assert_eq!(result.plan.kept_by_reason.get(FOLDER_OFF_REASON), Some(&1));
    assert_eq!(
        result.plan.kept_by_reason.get(FOLDER_DUPLICATE_REASON),
        Some(&2)
    );
    assert_eq!(
        result.plan.kept_by_reason.get(FOLDER_IN_ONLY_REASON),
        Some(&1)
    );
}

#[test]
fn single_program_allow_looks_up_signer_and_keeps_incoming_rule() {
    let path = r"C:\Tools\a.exe";
    let old = vec![
        out_rule(RULE_ID, &manual_desc(), path, Action::Allow),
        in_rule(RULE_ID, &manual_desc(), path, Action::Allow),
    ];
    let mut observations = empty_observations();
    observations.insert(
        WindowsPath::new(path),
        ProgramObservation {
            signer: Signature::Signed {
                company: "Acme".to_string(),
            },
            real_path: Some(WindowsPath::new(path)),
        },
    );
    let result = plan_takeover(
        &watches(Vec::new()),
        &old,
        &empty_scans(),
        &observations,
        NOW,
        BOOT,
    );
    assert_eq!(result.plan.single_programs, 1);
    assert_eq!(result.plan.answers, 1);
    assert_eq!(result.plan.programs, 1);
    assert_eq!(result.plan.new_rules, 1);
    assert_eq!(result.plan.old_rules, 2);
    assert_eq!(result.plan.rules_to_remove, 1);
    assert_eq!(result.plan.rules_kept, 1);
    assert_eq!(
        result.plan.kept_by_reason.get(RULE_IN_ONLY_REASON),
        Some(&1)
    );
    assert_eq!(result.answers[0].action, Action::Allow);
    match &result.answers[0].target {
        Target::Program {
            path: target,
            signer,
            limit,
        } => {
            assert_eq!(target.as_str(), path);
            assert_eq!(signer.as_deref(), Some("Acme"));
            assert!(limit.is_none());
        }
        other => panic!("expected program target, got {other:?}"),
    }
    assert_eq!(result.present[0].signer.company(), Some("Acme"));
    assert_eq!(result.present[0].real_path.as_str(), path);
}

#[test]
fn single_program_block_covers_incoming_and_outgoing_rules() {
    let path = r"C:\Tools\b.exe";
    let old = vec![
        out_rule(RULE_ID, &manual_desc(), path, Action::Block),
        in_rule(RULE_ID, &manual_desc(), path, Action::Block),
    ];
    let result = plan_takeover(
        &watches(Vec::new()),
        &old,
        &empty_scans(),
        &empty_observations(),
        NOW,
        BOOT,
    );
    assert_eq!(result.plan.single_programs, 1);
    assert_eq!(result.plan.answers, 1);
    assert_eq!(result.plan.new_rules, 2);
    assert_eq!(result.plan.old_rules, 2);
    assert_eq!(result.plan.rules_to_remove, 2);
    assert_eq!(result.plan.rules_kept, 0);
    assert_eq!(result.present[0].signer, Signature::Unchecked);
}

#[test]
fn conflicting_manual_decisions_for_one_program_stay() {
    let path = r"C:\Tools\c.exe";
    let old = vec![
        out_rule("111111111111", &manual_desc(), path, Action::Allow),
        out_rule("222222222222", &manual_desc(), path, Action::Block),
    ];
    let result = plan_takeover(
        &watches(Vec::new()),
        &old,
        &empty_scans(),
        &empty_observations(),
        NOW,
        BOOT,
    );
    assert_eq!(result.plan.answers, 0);
    assert_eq!(result.plan.new_rules, 0);
    assert_eq!(result.plan.old_rules, 2);
    assert_eq!(result.plan.rules_kept, 2);
    assert_eq!(
        result.plan.kept_by_reason.get(PROGRAM_MULTIPLE_REASON),
        Some(&2)
    );
}

#[test]
fn manual_rules_with_unsupported_properties_stay_with_reasons() {
    let mut service = out_rule(RULE_ID, &manual_desc(), r"C:\Tools\s.exe", Action::Allow);
    service.service_name = "svc".to_string();
    let mut disabled = out_rule(RULE_ID, &manual_desc(), r"C:\Tools\d.exe", Action::Allow);
    disabled.enabled = false;
    let partial = old_rule(
        RULE_ID,
        &manual_desc(),
        r"C:\Tools\n.exe",
        Direction::Outgoing,
        Action::Allow,
        Protocol::Any,
        None,
        Networks {
            domain: true,
            private: true,
            public: false,
        },
    );
    let incoming = in_rule(RULE_ID, &manual_desc(), r"C:\Tools\i.exe", Action::Allow);
    let mut unexpressible = out_rule(RULE_ID, &manual_desc(), r"C:\Tools\u.exe", Action::Allow);
    unexpressible.package_id = "pkg".to_string();
    let old = vec![service, disabled, partial, incoming, unexpressible];
    let result = plan_takeover(
        &watches(Vec::new()),
        &old,
        &empty_scans(),
        &empty_observations(),
        NOW,
        BOOT,
    );
    assert_eq!(result.plan.answers, 0);
    assert_eq!(result.plan.old_rules, 5);
    assert_eq!(result.plan.rules_kept, 5);
    assert_eq!(
        result.plan.kept_by_reason.get(RULE_SERVICE_REASON),
        Some(&1)
    );
    assert_eq!(
        result.plan.kept_by_reason.get(RULE_DISABLED_REASON),
        Some(&1)
    );
    assert_eq!(
        result.plan.kept_by_reason.get(RULE_NETWORKS_REASON),
        Some(&1)
    );
    assert_eq!(
        result.plan.kept_by_reason.get(RULE_IN_ONLY_REASON),
        Some(&1)
    );
    assert_eq!(
        result.plan.kept_by_reason.get(RULE_UNEXPRESSIBLE_REASON),
        Some(&1)
    );
}

#[test]
fn manual_rule_without_program_stays() {
    let old = vec![old_rule(
        RULE_ID,
        &manual_desc(),
        "",
        Direction::Outgoing,
        Action::Allow,
        Protocol::Any,
        None,
        Networks::ALL,
    )];
    let result = plan_takeover(
        &watches(Vec::new()),
        &old,
        &empty_scans(),
        &empty_observations(),
        NOW,
        BOOT,
    );
    assert_eq!(result.plan.rules_kept, 1);
    assert_eq!(
        result.plan.kept_by_reason.get(RULE_NOT_PROGRAM_REASON),
        Some(&1)
    );
}

#[test]
fn manual_port_limit_becomes_program_answer_limit() {
    let path = r"C:\Tools\port.exe";
    let old = vec![old_rule(
        RULE_ID,
        &manual_desc(),
        path,
        Direction::Outgoing,
        Action::Allow,
        Protocol::Tcp,
        Some(443),
        Networks::ALL,
    )];
    let result = plan_takeover(
        &watches(Vec::new()),
        &old,
        &empty_scans(),
        &empty_observations(),
        NOW,
        BOOT,
    );
    assert_eq!(result.plan.single_programs, 1);
    assert_eq!(result.plan.rules_to_remove, 1);
    match &result.answers[0].target {
        Target::Program {
            limit,
            ..
        } => {
            assert_eq!(
                *limit,
                Some(Limit::Port {
                    port: PortLimit {
                        port: 443,
                        protocol: PortProtocol::Tcp
                    },
                })
            );
        }
        other => panic!("expected program target, got {other:?}"),
    }
}

#[test]
fn rules_already_matching_new_answers_are_not_counted_as_old() {
    let old = vec![
        out_rule(
            RULE_ID,
            &watch_desc(WATCH_ID),
            r"C:\Apps\one.exe",
            Action::Allow,
        ),
        in_rule(
            RULE_ID,
            &watch_desc(WATCH_ID),
            r"C:\Apps\one.exe",
            Action::Allow,
        ),
    ];
    let mut scans = empty_scans();
    scans.insert(
        WindowsPath::new(r"C:\Apps"),
        vec![present(r"C:\Apps\one.exe")],
    );
    let first = plan_takeover(
        &watches(vec![watch(WATCH_ID, r"C:\Apps", OldAction::Allow)]),
        &old,
        &scans,
        &empty_observations(),
        NOW,
        BOOT,
    );
    let fresh = firewall_rule_from_windows_rule(&first.desired_rules[0], "");
    let mut resumed = old.clone();
    resumed.push(fresh);
    let second = plan_takeover(
        &watches(vec![watch(WATCH_ID, r"C:\Apps", OldAction::Allow)]),
        &resumed,
        &scans,
        &empty_observations(),
        NOW,
        BOOT,
    );
    assert_eq!(second.plan.old_rules, 2);
    assert_eq!(second.plan.rules_to_remove, 1);
    assert_eq!(second.plan.rules_kept, 1);
    assert_eq!(second.old_rules_to_remove.len(), 1);
    assert_eq!(second.old_rules_to_remove[0].direction, Direction::Outgoing);
}

#[test]
fn unreadable_and_foreign_rules_are_kept_or_ignored() {
    let mut foreign = out_rule(RULE_ID, &manual_desc(), r"C:\Tools\f.exe", Action::Allow);
    foreign.grouping = "other".to_string();
    let mut bad_name = out_rule(RULE_ID, &manual_desc(), r"C:\Tools\bad.exe", Action::Allow);
    bad_name.name = "wfwc nope bad.exe".to_string();
    let mut bad_desc = out_rule(RULE_ID, "notes", r"C:\Tools\desc.exe", Action::Allow);
    bad_desc.name = format!("wfwc {RULE_ID} desc.exe");
    let old = vec![foreign, bad_name, bad_desc];
    let result = plan_takeover(
        &watches(Vec::new()),
        &old,
        &empty_scans(),
        &empty_observations(),
        NOW,
        BOOT,
    );
    assert_eq!(result.plan.old_rules, 2);
    assert_eq!(result.plan.rules_kept, 2);
    assert_eq!(result.plan.rules_to_remove, 0);
    assert!(
        result
            .plan
            .kept
            .iter()
            .any(|entry| return entry.reason.contains("display name"))
    );
    assert!(
        result
            .plan
            .kept
            .iter()
            .any(|entry| return entry.reason.contains("description"))
    );
}

#[test]
fn old_watch_rule_for_missing_watch_stays() {
    let old = vec![out_rule(
        RULE_ID,
        &watch_desc("ffffffffffff"),
        r"C:\Gone\p.exe",
        Action::Allow,
    )];
    let result = plan_takeover(
        &watches(vec![watch(WATCH_ID, r"C:\Apps", OldAction::Allow)]),
        &old,
        &empty_scans(),
        &empty_observations(),
        NOW,
        BOOT,
    );
    assert_eq!(result.plan.rules_kept, 1);
    assert_eq!(
        result
            .plan
            .kept_by_reason
            .get("the rule belongs to a folder that is not in the older watch list"),
        Some(&1)
    );
}

#[test]
fn old_manual_rule_with_new_desired_but_unmatched_program_is_kept() {
    let path = r"C:\Tools\a.exe";
    let old = vec![out_rule(RULE_ID, &manual_desc(), path, Action::Allow)];
    let result = plan_takeover(
        &watches(Vec::new()),
        &old,
        &empty_scans(),
        &empty_observations(),
        NOW,
        BOOT,
    );
    assert_eq!(result.plan.single_programs, 1);
    assert_eq!(result.plan.rules_to_remove, 1);
    assert_eq!(
        windows_rule_from_firewall_rule(&result.old_rules_to_remove[0])
            .expect("exact old rule")
            .name,
        format!("wfwc {RULE_ID} old")
    );
}
