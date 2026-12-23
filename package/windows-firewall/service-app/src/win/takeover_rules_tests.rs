//! Tests for the rollback rule-name fallback helper.

/// What:
///     `ServiceData` is the stored service state record with answers,
///     managed rule names and present files.
/// Why:
///     The control puts a `wfwc new-rule` name in a `ServiceData` and stores it as the
///     journal's `new_state` so the rollback name set can include it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { ServiceData } from '../data.ts';
/// ```
use crate::data::ServiceData;
/// What:
///     `FileFingerprint` is the byte length and SHA-256 digest of one program file.
/// Why:
///     The journal fixture fills `new_service_fingerprint` with `FileFingerprint::default()`
///     because the rollback name helper never reads it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { FileFingerprint } from '../takeover_fingerprint.ts';
/// ```
use crate::takeover_fingerprint::FileFingerprint;
/// What:
///     `JOURNAL_VERSION` is the journal format version,
///     `TakeoverJournal` the resumable record,
///     and `TakeoverPhase` the phase names.
/// Why:
///     The control builds a `TakeoverJournal` at `JOURNAL_VERSION` in `TakeoverPhase::Done`
///     for the rollback name lookup.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { JOURNAL_VERSION, TakeoverJournal, TakeoverPhase } from '../takeover_journal.ts';
/// ```
use crate::takeover_journal::{
    JOURNAL_VERSION,
    TakeoverJournal,
    TakeoverPhase,
};
/// What:
///     `TakeoverPlan` is the report record of counts,
///     trust state and kept reasons.
/// Why:
///     The journal fixture fills `plan` with `TakeoverPlan::default()` because the rollback
///     name helper never reads it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { TakeoverPlan } from '../takeover_report.ts';
/// ```
use crate::takeover_report::TakeoverPlan;
/// What:
///     `ServiceConfiguration` holds one service setup and `ServiceFailureActionsSetting`
///     its failure policy;
///     `SERVICE_FAILURE_RESET_SECONDS` is the reset period and
///     `SERVICE_START_AUTO` the automatic start value.
/// Why:
///     The journal fixture fills `old_service_configuration` with automatic start,
///     the reset period and an empty failure action list.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { SERVICE_FAILURE_RESET_SECONDS, SERVICE_START_AUTO, ServiceConfiguration,
///   ServiceFailureActionsSetting } from '../takeover_service_settings.ts';
/// ```
use crate::takeover_service_settings::{
    SERVICE_FAILURE_RESET_SECONDS,
    SERVICE_START_AUTO,
    ServiceConfiguration,
    ServiceFailureActionsSetting,
};
/// What:
///     `managed_names_for_rollback` lists the owned rule names rollback must remove,
///     falling back to the journal's new state when the state file cannot be read.
/// Why:
///     The control points the journal at a missing data folder and checks the name from
///     `journal.new_state.managed_rule_names` is in the returned set.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { managedNamesForRollback } from './takeover_rules.ts';
/// ```
use crate::win::takeover_rules::managed_names_for_rollback;

#[test]
fn rollback_name_set_falls_back_to_journal_when_state_is_missing() {
    let mut state = ServiceData::new();
    state.managed_rule_names = vec!["wfwc new-rule".to_string()];
    let journal = TakeoverJournal {
        version: JOURNAL_VERSION,
        phase: TakeoverPhase::Done,
        data_folder: r"C:\definitely-missing-wfwc-data-folder-for-test".to_string(),
        program_folder: r"C:\Program Files\wfwc".to_string(),
        source_program_folder: r"C:\wfwc-new".to_string(),
        old_service_was_running: true,
        old_service_configuration: ServiceConfiguration {
            service_type: 16,
            start_type: SERVICE_START_AUTO,
            error_control: 1,
            binary_path: r"C:\Program Files\wfwc\wfwc-svc.exe".to_string(),
            dependencies: Vec::new(),
            display_name: "wfwc directory firewall".to_string(),
            failure_actions: ServiceFailureActionsSetting {
                reset_period: SERVICE_FAILURE_RESET_SECONDS,
                reboot_message: None,
                command: None,
                actions: Vec::new(),
            },
            failure_actions_on_non_crash_failures: true,
        },
        installed_command_binary: false,
        installed_popup_binary: false,

        old_popup_binary: false,
        new_service_fingerprint: FileFingerprint::default(),
        new_state: state,
        old_rules_removed: Vec::new(),
        plan: TakeoverPlan::default(),
    };
    let names = managed_names_for_rollback(&journal);
    assert!(names.contains("wfwc new-rule"));
}
