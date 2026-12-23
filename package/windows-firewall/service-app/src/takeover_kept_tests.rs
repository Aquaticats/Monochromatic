//! Controls for turning the trusted takeover report into read-channel reasons.

use wfwc_rule_core::Action;
use wfwc_rule_core::Direction;
use wfwc_rule_core::Networks;
use wfwc_rule_core::WindowsPath;
use wfwc_rule_core::left_alone::LeftAloneReason;
use wfwc_windows_access::FirewallRule;

use crate::other_rule::other_rule_from_firewall;
use crate::takeover_coverage::{
    RULE_DIFFERS_REASON,
    RULE_DISABLED_REASON,
    RULE_IN_ONLY_REASON,
    RULE_NETWORKS_REASON,
    RULE_NOT_COVERED_REASON,
    RULE_NOT_PROGRAM_REASON,
    RULE_ORPHAN_WATCH_REASON,
    RULE_SERVICE_REASON,
    RULE_UNEXPRESSIBLE_REASON,
};
use crate::takeover_kept::{
    left_alone_reason_from_report,
    parse_takeover_kept,
    trusted_takeover_kept,
};
use crate::takeover_origin::{
    RULE_UNREADABLE_DESCRIPTION_REASON,
    RULE_UNREADABLE_NAME_REASON,
};
use crate::takeover_plan_folders::{
    FOLDER_DEPTH_REASON,
    FOLDER_DUPLICATE_REASON,
    FOLDER_EXCLUDES_REASON,
    FOLDER_EXT_REASON,
    FOLDER_FLAT_REASON,
    FOLDER_IN_ONLY_REASON,
    FOLDER_NETWORKS_REASON,
    FOLDER_NO_DIRECTIONS_REASON,
    FOLDER_NO_ID_REASON,
    FOLDER_OFF_REASON,
};
use crate::takeover_programs::PROGRAM_MULTIPLE_REASON;
use crate::takeover_stored_rule::StoredFirewallRule;
use crate::takeover_trust::WatchFileTrust;

fn trusted() -> WatchFileTrust {
    return WatchFileTrust {
        file_is_regular: true,
        folder_is_directory: true,
        file_is_link: false,
        folder_is_link: false,
        folder_protected: true,
        file_owner_trusted: true,
        folder_owner_trusted: true,
        file_foreign_writer: false,
        file_foreign_replacer: false,
        file_foreign_allow: false,
        folder_foreign_writer: false,
        folder_foreign_replacer: false,
        folder_foreign_allow: false,
        file_allowed_count: 3,
        folder_allowed_count: 2,
    };
}

fn sample_rule() -> FirewallRule {
    let exact = wfwc_rule_core::WindowsRule {
        name: "wfwc bbbb old.exe".to_string(),
        direction: Direction::Outgoing,
        program: Some(WindowsPath::new(r"C:\Tools\old.exe")),
        action: Action::Block,
        protocol: wfwc_rule_core::Protocol::Any,
        local_port: None,
        remote_port: None,
        address: None,
        networks: Networks::ALL,
    };
    let mut rule = wfwc_windows_access::firewall_rule_from_windows_rule(
        &exact,
        r#"{"v":1,"k":"manual","t":1}"#,
    );
    rule.name = "wfwc bbbb old.exe".to_string();
    rule.grouping = "wfwc".to_string();
    return rule;
}

#[test]
fn report_with_full_rule_and_folder_parses_for_the_read_channel() {
    let plain: FirewallRule = sample_rule();
    let stored: StoredFirewallRule = StoredFirewallRule::from(&plain);
    let stored_value: serde_json::Value =
        serde_json::to_value(&stored).expect("stored rule encodes");
    let mut kept_map: serde_json::Map<String, serde_json::Value> = serde_json::Map::new();
    kept_map.insert(
        "name".to_string(),
        serde_json::Value::String(plain.name.clone()),
    );
    kept_map.insert(
        "program".to_string(),
        serde_json::Value::String(plain.application_name.clone()),
    );
    kept_map.insert(
        "reason".to_string(),
        serde_json::Value::String(RULE_SERVICE_REASON.to_string()),
    );
    kept_map.insert("rule".to_string(), stored_value);
    let mut folder_map: serde_json::Map<String, serde_json::Value> = serde_json::Map::new();
    folder_map.insert(
        "id".to_string(),
        serde_json::Value::String("aaaaaaaaaaaa".to_string()),
    );
    folder_map.insert(
        "root".to_string(),
        serde_json::Value::String(r"C:\Old\Folder".to_string()),
    );
    folder_map.insert(
        "reason".to_string(),
        serde_json::Value::String(FOLDER_EXCLUDES_REASON.to_string()),
    );
    let mut root_map: serde_json::Map<String, serde_json::Value> = serde_json::Map::new();
    root_map.insert("trusted".to_string(), serde_json::Value::Bool(true));
    root_map.insert("older".to_string(), serde_json::Value::Bool(true));
    root_map.insert(
        "kept".to_string(),
        serde_json::Value::Array(vec![serde_json::Value::Object(kept_map)]),
    );
    root_map.insert(
        "kept_folders".to_string(),
        serde_json::Value::Array(vec![serde_json::Value::Object(folder_map)]),
    );
    let report: serde_json::Value = serde_json::Value::Object(root_map);
    let text: String = serde_json::to_string(&report).expect("report encodes");
    let view = trusted_takeover_kept(&trusted(), Some(text.as_str()));
    assert_eq!(view.rules.len(), 1);
    assert_eq!(view.rules[0].name, "wfwc bbbb old.exe");
    assert_eq!(view.rules[0].program, r"C:\Tools\old.exe");
    assert_eq!(view.rules[0].reason, LeftAloneReason::ServiceTied);
    assert_eq!(view.rules[0].rule, Some(other_rule_from_firewall(&plain)));
    assert_eq!(view.folders.len(), 1);
    assert_eq!(view.folders[0].root, r"C:\Old\Folder");
    assert_eq!(view.folders[0].reason, LeftAloneReason::FolderExceptions);
}

#[test]
fn a_legacy_report_entry_without_the_rule_still_parses() {
    let text = r#"{"kept":[{"name":"old","program":"C:\\Tools\\old.exe","reason":"orphan-watch"}],"kept_folders":[]}"#;
    let view = parse_takeover_kept(text).expect("legacy report parses");
    assert_eq!(view.rules.len(), 1);
    assert!(view.rules[0].rule.is_none());
    assert_eq!(view.rules[0].reason, LeftAloneReason::OrphanFolder);
}

#[test]
fn every_report_reason_and_short_alias_maps_to_a_known_kind() {
    let reasons = [
        RULE_SERVICE_REASON,
        RULE_DISABLED_REASON,
        RULE_NETWORKS_REASON,
        RULE_IN_ONLY_REASON,
        RULE_UNEXPRESSIBLE_REASON,
        RULE_NOT_PROGRAM_REASON,
        RULE_NOT_COVERED_REASON,
        RULE_DIFFERS_REASON,
        RULE_ORPHAN_WATCH_REASON,
        PROGRAM_MULTIPLE_REASON,
        RULE_UNREADABLE_NAME_REASON,
        RULE_UNREADABLE_DESCRIPTION_REASON,
        FOLDER_OFF_REASON,
        FOLDER_EXCLUDES_REASON,
        FOLDER_DEPTH_REASON,
        FOLDER_FLAT_REASON,
        FOLDER_EXT_REASON,
        FOLDER_NETWORKS_REASON,
        FOLDER_IN_ONLY_REASON,
        FOLDER_NO_DIRECTIONS_REASON,
        FOLDER_DUPLICATE_REASON,
        FOLDER_NO_ID_REASON,
        "orphan-watch",
        "incoming-only",
        "unexpressible",
    ];
    for reason in reasons {
        assert_ne!(
            left_alone_reason_from_report(reason),
            LeftAloneReason::Unknown,
            "report reason {reason:?} maps to a plain kind"
        );
    }
    assert_eq!(
        left_alone_reason_from_report("something else"),
        LeftAloneReason::Unknown
    );
}

#[test]
fn untrusted_missing_and_made_up_reports_give_no_reasons() {
    let valid = r#"{"kept":[{"name":"old","program":"C:\\Tools\\old.exe","reason":"incoming-only"}],"kept_folders":[{"id":"aaaaaaaaaaaa","root":"C:\\Old","reason":"folder-exceptions"}]}"#;
    assert_eq!(
        trusted_takeover_kept(&trusted(), Some(valid)).rules.len(),
        1
    );
    assert!(trusted_takeover_kept(&trusted(), None).rules.is_empty());
    assert!(
        trusted_takeover_kept(&trusted(), Some("{not json"))
            .rules
            .is_empty()
    );
    assert!(
        trusted_takeover_kept(&trusted(), Some(r#"{"kept":"nope"}"#))
            .rules
            .is_empty()
    );
    let mut bad_writer = trusted();
    bad_writer.folder_foreign_writer = true;
    assert!(
        trusted_takeover_kept(&bad_writer, Some(valid))
            .rules
            .is_empty()
    );
    let mut bad_owner = trusted();
    bad_owner.file_owner_trusted = false;
    assert!(
        trusted_takeover_kept(&bad_owner, Some(valid))
            .folders
            .is_empty()
    );
    let mut link = trusted();
    link.file_is_link = true;
    assert!(trusted_takeover_kept(&link, Some(valid)).rules.is_empty());
}
