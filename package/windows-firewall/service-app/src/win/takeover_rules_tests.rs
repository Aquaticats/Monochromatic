//! Tests for the rollback rule-name fallback helper.

use crate::data::ServiceData;
use crate::takeover_fingerprint::FileFingerprint;
use crate::takeover_journal::{
    JOURNAL_VERSION,
    TakeoverJournal,
    TakeoverPhase,
};
use crate::takeover_report::TakeoverPlan;
use crate::takeover_service_settings::{
    SERVICE_FAILURE_RESET_SECONDS,
    SERVICE_START_AUTO,
    ServiceConfiguration,
    ServiceFailureActionsSetting,
};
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
        new_service_fingerprint: FileFingerprint::default(),
        new_state: state,
        old_rules_removed: Vec::new(),
        plan: TakeoverPlan::default(),
    };
    let names = managed_names_for_rollback(&journal);
    assert!(names.contains("wfwc new-rule"));
}
