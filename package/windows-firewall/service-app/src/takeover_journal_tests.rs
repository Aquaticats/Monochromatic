//! Tests for the takeover journal and stored firewall rule roundtrip.

/// What:
///     `ServiceData` is the stored service state record,
///     and `SignatureCacheEntry` is one
///     remembered program signature in its cache.
/// Why:
///     `sample_journal` stores a `ServiceData` in the journal and then empties its
///     `signature_cache` with an empty `Vec<SignatureCacheEntry>` for the round-trip check.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { ServiceData, SignatureCacheEntry } from './data.ts';
/// ```
use crate::data::{
    ServiceData,
    SignatureCacheEntry,
};
/// What:
///     `FileFingerprint` is the byte length and SHA-256 digest of one program file.
/// Why:
///     `sample_journal` fills the journal's `new_service_fingerprint` with a fixed value
///     so the JSON round trip has it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { FileFingerprint } from './takeover_fingerprint.ts';
/// ```
use crate::takeover_fingerprint::FileFingerprint;
/// What:
///     `JOURNAL_VERSION` is the journal format version,
///     `TakeoverJournal` the record of phases
///     and prepared values,
///     `TakeoverPhase` the phase names,
///     and `parse_journal` reads JSON text
///     into a journal.
/// Why:
///     `sample_journal` builds a `TakeoverJournal` at `JOURNAL_VERSION` for a chosen `TakeoverPhase`,
///     and the controls parse journal text with `parse_journal` and check the error on bad text.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { JOURNAL_VERSION, TakeoverJournal, TakeoverPhase, parseJournal } from './takeover_journal.ts';
/// ```
use crate::takeover_journal::{
    JOURNAL_VERSION,
    TakeoverJournal,
    TakeoverPhase,
    parse_journal,
};
/// What:
///     `TakeoverPlan` is the report record of counts,
///     trust state and kept reasons.
/// Why:
///     `sample_journal` fills the journal's `plan` with `TakeoverPlan::default`
///     so the journal round trip carries one.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { TakeoverPlan } from './takeover_report.ts';
/// ```
use crate::takeover_report::TakeoverPlan;
/// What:
///     `ServiceConfiguration` holds one service setup,
///     `ServiceFailureActionsSetting` its failure policy and `ServiceActionSetting` one failure action;
///     `SERVICE_FAILURE_RESET_SECONDS` and `SERVICE_START_AUTO` are the reset period and
///     automatic start constants.
/// Why:
///     `sample_journal` stores a full `ServiceConfiguration` with automatic start,
///     one `ServiceActionSetting` and its `ServiceFailureActionsSetting` for the round trip.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { SERVICE_FAILURE_RESET_SECONDS, SERVICE_START_AUTO, ServiceActionSetting,
///   ServiceConfiguration, ServiceFailureActionsSetting } from './takeover_service_settings.ts';
/// ```
use crate::takeover_service_settings::{
    SERVICE_FAILURE_RESET_SECONDS,
    SERVICE_START_AUTO,
    ServiceActionSetting,
    ServiceConfiguration,
    ServiceFailureActionsSetting,
};
/// What:
///     `StoredFirewallRule` is one Windows firewall rule as plain JSON fields.
/// Why:
///     The controls convert `sample_rule` into a `StoredFirewallRule`,
///     encode it,
///     and parse it back to check every field survives.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { StoredFirewallRule } from './takeover_stored_rule.ts';
/// ```
use crate::takeover_stored_rule::StoredFirewallRule;
/// What:
///     `Action` is allow or block,
///     `Direction` incoming or outgoing,
///     and `Networks` the set of network profiles a rule covers.
/// Why:
///     `sample_rule` fills those three fields of the sample `FirewallRule`.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { Action, Direction, Networks } from 'wfwc_rule_core';
/// ```
use wfwc_rule_core::{
    Action,
    Direction,
    Networks,
};
/// What:
///     `FirewallRule` is the plain record of one Windows firewall rule.
/// Why:
///     `sample_rule` builds one with every field filled so the stored-rule round trip
///     and the journal sample cover all of them.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { FirewallRule } from 'wfwc_windows_access';
/// ```
use wfwc_windows_access::FirewallRule;

fn sample_rule() -> FirewallRule {
    return FirewallRule {
        name: "wfwc 0123456789ab app.exe".to_string(),
        description: r#"{"v":1,"k":"manual","t":1}"#.to_string(),
        grouping: "wfwc".to_string(),
        application_name: r"C:\Apps\app.exe".to_string(),
        service_name: "svc".to_string(),
        protocol: 6,
        local_ports: "80".to_string(),
        remote_ports: "443".to_string(),
        local_addresses: "127.0.0.1".to_string(),
        remote_addresses: "10.0.0.0/8".to_string(),
        icmp_types_and_codes: "8:0".to_string(),
        interface_types: "All".to_string(),
        interfaces: vec!["Ethernet".to_string()],
        direction: Direction::Incoming,
        action: Action::Block,
        networks: Networks {
            domain: true,
            private: false,
            public: false,
        },
        enabled: false,
        edge_traversal: true,
        edge_traversal_options: 2,
        package_id: "pkg".to_string(),
        user_owner: "owner".to_string(),
        user_authorized: "auth".to_string(),
        remote_users_authorized: "rauth".to_string(),
        remote_machines_authorized: "machines".to_string(),
        secure_flags: 1,
    };
}

fn sample_journal(phase: TakeoverPhase) -> TakeoverJournal {
    let rule = sample_rule();
    return TakeoverJournal {
        version: JOURNAL_VERSION,
        phase,
        data_folder: r"C:\ProgramData\wfwc".to_string(),
        program_folder: r"C:\Program Files\wfwc".to_string(),
        source_program_folder: r"C:\wfwc-new".to_string(),
        old_service_was_running: true,
        old_service_configuration: ServiceConfiguration {
            service_type: 16,
            start_type: SERVICE_START_AUTO,
            error_control: 1,
            binary_path: r"C:\Program Files\wfwc\wfwc-svc.exe".to_string(),
            dependencies: vec!["OldDep".to_string()],
            display_name: "wfwc directory firewall".to_string(),
            failure_actions: ServiceFailureActionsSetting {
                reset_period: SERVICE_FAILURE_RESET_SECONDS,
                reboot_message: None,
                command: None,
                actions: vec![ServiceActionSetting {
                    action_type: 1,
                    delay: 5000,
                }],
            },
            failure_actions_on_non_crash_failures: true,
        },
        installed_command_binary: true,
        installed_popup_binary: true,

        old_popup_binary: false,
        new_service_fingerprint: FileFingerprint {
            length: 10,
            hash: [7u8; 32],
        },
        new_state: ServiceData::new(),
        old_rules_removed: vec![StoredFirewallRule::from(&rule)],
        plan: TakeoverPlan {
            older: true,
            trusted: true,
            ..TakeoverPlan::default()
        },
    };
}

#[test]
fn stored_rule_roundtrips_every_field() {
    let rule = sample_rule();
    let stored = StoredFirewallRule::from(&rule);
    let text = serde_json::to_string(&stored).expect("rule JSON");
    let parsed: StoredFirewallRule = serde_json::from_str(text.as_str()).expect("parsed rule");
    let restored = FirewallRule::from(&parsed);
    assert_eq!(restored, rule);
}

#[test]
fn journal_roundtrips_through_json() {
    let journal = sample_journal(TakeoverPhase::RulesApplied);
    let text = serde_json::to_string(&journal).expect("journal JSON");
    let parsed = parse_journal(text.as_str()).expect("parsed journal");
    assert_eq!(parsed, journal);
    assert!(!parsed.is_done());
    assert!(!parsed.is_rolling_back());
}

#[test]
fn journal_phases_finish() {
    let rolling = sample_journal(TakeoverPhase::RollingBack);
    assert!(rolling.is_rolling_back());
    let done = sample_journal(TakeoverPhase::Done);
    assert!(done.is_done());
}

#[test]
fn journal_refuses_unknown_version() {
    let mut journal = sample_journal(TakeoverPhase::Prepared);
    journal.version = JOURNAL_VERSION + 1;
    let text = serde_json::to_string(&journal).expect("journal JSON");
    let error = parse_journal(text.as_str()).unwrap_err();
    assert!(error.contains("not supported"), "{error}");
}

#[test]
fn new_state_serializes_with_empty_signature_cache() {
    let mut state = ServiceData::new();
    state.signature_cache = Vec::<SignatureCacheEntry>::new();
    let text = serde_json::to_string(&state).expect("state JSON");
    assert!(text.contains("\"version\""));
}

/// Phases after the first durable write and before done are unfinished.
#[test]
fn unfinished_phases_are_recognised() {
    for phase in [
        TakeoverPhase::Prepared,
        TakeoverPhase::Staged,
        TakeoverPhase::Stopped,
        TakeoverPhase::RulesApplied,
        TakeoverPhase::BinariesSwapped,
        TakeoverPhase::ServiceConfigured,
        TakeoverPhase::FilesKept,
    ] {
        assert!(phase.is_unfinished(), "{phase:?} should be unfinished");
    }
    for phase in [
        TakeoverPhase::Done,
        TakeoverPhase::RollingBack,
        TakeoverPhase::RolledBack,
    ] {
        assert!(!phase.is_unfinished(), "{phase:?} should not be unfinished");
    }
}

/// A cut around the record and marker changes leaves the take-over either finishable or finished.
#[test]
fn plan_unfinished_follows_the_record_and_marker_cuts() {
    /// What:
    ///     `plan_unfinished_for_phase` says whether a plan is unfinished given a phase and the
    ///     layout marker;
    ///     `InstallMarker` names that marker:
    ///     missing,
    ///     `TakingOver`,
    ///     final or other.
    /// Why:
    ///     The control walks every phase and marker pair and checks the unfinished answer.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// import { planUnfinishedForPhase } from './takeover_journal.ts';
    /// import { InstallMarker } from 'wfwc_rule_core';
    /// ```
    use crate::takeover_journal::plan_unfinished_for_phase;
    use wfwc_rule_core::InstallMarker;
    for phase in [
        TakeoverPhase::Prepared,
        TakeoverPhase::Staged,
        TakeoverPhase::Stopped,
        TakeoverPhase::RulesApplied,
        TakeoverPhase::BinariesSwapped,
        TakeoverPhase::ServiceConfigured,
        TakeoverPhase::FilesKept,
    ] {
        for marker in [
            InstallMarker::Missing,
            InstallMarker::TakingOver,
            InstallMarker::Final,
            InstallMarker::Other,
        ] {
            assert!(
                plan_unfinished_for_phase(phase, marker),
                "{phase:?} with {marker:?} must stay unfinished"
            );
        }
    }
    assert!(!plan_unfinished_for_phase(
        TakeoverPhase::Done,
        InstallMarker::Final
    ));
    assert!(plan_unfinished_for_phase(
        TakeoverPhase::Done,
        InstallMarker::TakingOver
    ));
    assert!(plan_unfinished_for_phase(
        TakeoverPhase::Done,
        InstallMarker::Missing
    ));
    assert!(plan_unfinished_for_phase(
        TakeoverPhase::Done,
        InstallMarker::Other
    ));
    assert!(!plan_unfinished_for_phase(
        TakeoverPhase::RolledBack,
        InstallMarker::Missing
    ));
}

/// Every journal phase and marker text names its plan fields without reading error words.
#[test]
fn plan_flags_for_phase_cover_every_phase_and_marker() {
    use crate::takeover_journal::{
        PlanFlagsForPhase,
        plan_flags_for_phase,
        plan_unfinished_for_phase,
    };
    use wfwc_rule_core::InstallMarker;
    let phases: [TakeoverPhase; 10] = [
        TakeoverPhase::Prepared,
        TakeoverPhase::Staged,
        TakeoverPhase::Stopped,
        TakeoverPhase::RulesApplied,
        TakeoverPhase::BinariesSwapped,
        TakeoverPhase::ServiceConfigured,
        TakeoverPhase::FilesKept,
        TakeoverPhase::Done,
        TakeoverPhase::RollingBack,
        TakeoverPhase::RolledBack,
    ];
    let markers: [InstallMarker; 4] = [
        InstallMarker::Missing,
        InstallMarker::TakingOver,
        InstallMarker::Final,
        InstallMarker::Other,
    ];
    for phase in phases {
        for marker in markers {
            let flags: PlanFlagsForPhase = plan_flags_for_phase(phase, marker);
            assert_eq!(
                flags.rolling_back,
                phase == TakeoverPhase::RollingBack,
                "{phase:?} with {marker:?} putting-back flag"
            );
            let expected_unfinished: bool = if phase == TakeoverPhase::RollingBack {
                false
            } else {
                plan_unfinished_for_phase(phase, marker)
            };
            assert_eq!(
                flags.unfinished, expected_unfinished,
                "{phase:?} with {marker:?} unfinished flag"
            );
        }
    }
}
