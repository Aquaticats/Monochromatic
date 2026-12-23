//! Tests for the rollback rule-name fallback helper.

use crate::data::ServiceData;
use crate::takeover_journal::{
    JOURNAL_VERSION,
    TakeoverJournal,
    TakeoverPhase,
};
use crate::takeover_report::TakeoverPlan;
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
        old_service_binary: r"C:\Program Files\wfwc\wfwc-svc.exe".to_string(),
        old_dependencies: Vec::new(),
        installed_command_binary: false,
        new_state: state,
        old_rules_removed: Vec::new(),
        plan: TakeoverPlan::default(),
    };
    let names = managed_names_for_rollback(&journal);
    assert!(names.contains("wfwc new-rule"));
}
