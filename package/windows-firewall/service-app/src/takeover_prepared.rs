//! What:
//!     Building the new service state and writing it and the takeover report before the switch.
//! Why:
//!     State and report exist whole before the old service stops,
//!     and a resumed count uses the same journal values.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! export function stateFromComputation(computation: TakeoverComputation): ServiceData
//! export function oldRemovedRules(journal: TakeoverJournal): FirewallRule[]
//! export function writePreparedFiles(journal: TakeoverJournal): void
//! ```

/// What:
///     `BTreeSet` provide the ordered map and set types this module groups values with.
/// Why:
///     Ordered keys make report and rule output deterministic.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { BTreeSet } from 'std::collections';
/// ```
use std::collections::BTreeSet;
/// What:
///     `PathBuf` name file and folder places as borrowed or owned paths.
/// Why:
///     The takeover steps pass every file and folder place as one standard path value.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { PathBuf } from 'std::path';
/// ```
use std::path::PathBuf;

/// What:
///     `STATE_FILE_VERSION, ServiceData, StoppedState` hold the stored service state records this module reads or writes.
/// Why:
///     The persisted state is the one source of answers and present files after a takeover.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { STATE_FILE_VERSION, ServiceData, StoppedState } from 'crate::data';
/// ```
use crate::data::{
    STATE_FILE_VERSION,
    ServiceData,
    StoppedState,
};
/// What:
///     `write_service_state` read and write the service state file.
/// Why:
///     The prepared takeover state uses the same state file format as the running service.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { write_service_state } from 'crate::state_store';
/// ```
use crate::state_store::write_service_state;
/// What:
///     `NEW_SERVICE_STATE_FILE, TAKEOVER_REPORT_FILE` name the older,
///     new and kept files takeover reads and writes.
/// Why:
///     One set of names keeps the plan,
///     rename and rollback in step.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { NEW_SERVICE_STATE_FILE, TAKEOVER_REPORT_FILE } from 'crate::takeover_files';
/// ```
use crate::takeover_files::{
    NEW_SERVICE_STATE_FILE,
    TAKEOVER_REPORT_FILE,
};
/// What:
///     `TakeoverJournal, write_text_atomically` carry the takeover journal version,
///     phases and file helpers.
/// Why:
///     Every phase is recorded before the next step so a killed takeover can resume.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { TakeoverJournal, write_text_atomically } from 'crate::takeover_journal';
/// ```
use crate::takeover_journal::{
    TakeoverJournal,
    write_text_atomically,
};
/// What:
///     `TakeoverComputation` compute the takeover plan and its folder,
///     program and rule values.
/// Why:
///     Dry-run and apply share one pure computation.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { TakeoverComputation } from 'crate::takeover_plan';
/// ```
use crate::takeover_plan::TakeoverComputation;
/// What:
///     `FirewallRule` read,
///     change and translate Windows firewall rules and program files.
/// Why:
///     Takeover works on the exact Windows rules and plain firewall fields.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { FirewallRule } from 'wfwc_windows_access';
/// ```
use wfwc_windows_access::FirewallRule;

/// What:
///     `state_from_computation` builds the new service state the takeover writes.
/// Why:
///     Stored answers,
///     present files,
///     wanted rules and owned names come from the plan once.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function stateFromComputation(computation: TakeoverComputation): ServiceData
/// ```
pub fn state_from_computation(computation: &TakeoverComputation) -> ServiceData {
    let mut names: BTreeSet<String> = BTreeSet::new();
    for rule in &computation.desired_rules {
        names.insert(rule.name.clone());
    }
    let managed_rule_names: Vec<String> = names.into_iter().collect();
    let older_rule_count: u32 = u32::try_from(computation.old_rules_kept.len()).unwrap_or(u32::MAX);
    return ServiceData {
        version: STATE_FILE_VERSION,
        rules: computation.answers.clone(),
        undo: None,
        stopped: StoppedState::default(),
        present: computation.present.clone(),
        wanted_rules: computation.desired_rules.clone(),
        managed_rule_names,
        signature_cache: Vec::new(),
        recording: false,
        older_rule_count,
        last_folder_checks: Vec::new(),
        last_question_number: 0,
        countdown_rule_ids: Vec::new(),
    };
}

/// What:
///     `old_removed_rules` converts the journal's stored removed rules back to firewall rules.
/// Why:
///     Applying and rollback both hand the Windows access layer plain rules.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function oldRemovedRules(journal: TakeoverJournal): FirewallRule[]
/// ```
pub fn old_removed_rules(journal: &TakeoverJournal) -> Vec<FirewallRule> {
    return journal
        .old_rules_removed
        .iter()
        .map(FirewallRule::from)
        .collect();
}

/// What:
///     `write_prepared_files` writes the new service state and kept-rules report atomically.
/// Why:
///     Both are complete before the old service stops,
///     and a resumed Prepared phase rewrites them if a kill lost one.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function writePreparedFiles(journal: TakeoverJournal): void
/// ```
pub fn write_prepared_files(journal: &TakeoverJournal) -> Result<(), String> {
    let data: PathBuf = PathBuf::from(journal.data_folder.as_str());
    let state_path: PathBuf = data.join(NEW_SERVICE_STATE_FILE);
    if let Err(error) = write_service_state(state_path.as_path(), &journal.new_state) {
        return Err(error.to_string());
    }
    let report_text: String = match serde_json::to_string_pretty(&journal.plan) {
        Ok(text) => text,
        Err(error) => {
            return Err(format!("cannot encode the takeover report: {error}"));
        }
    };
    let mut with_newline: String = report_text;
    with_newline.push('\n');
    write_text_atomically(
        data.join(TAKEOVER_REPORT_FILE).as_path(),
        with_newline.as_str(),
    )?;
    return Ok(());
}
