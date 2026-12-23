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
///     `BTreeSet` is the standard library's sorted set of unique owned keys;
///     its sibling `HashSet` is hashed and unordered,
///     and `BTreeMap` holds values beside keys.
/// Why:
///     `state_from_computation` collects the answers' rule names into a `BTreeSet<String>`
///     to drop duplicates and keep the managed rule names in a stable sorted order.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in: `new Set()`.
/// ```
use std::collections::BTreeSet;
/// What:
///     `PathBuf` is the standard library's owned file-system path;
///     its sibling `Path` is a borrowed view,
///     as `String` and `&str` are for text.
/// Why:
///     `write_prepared_files` builds the state file path and the report path as owned `PathBuf` values
///     joined under the journal's data folder.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in: a string path is enough in Node.
/// ```
use std::path::PathBuf;

/// What:
///     `STATE_FILE_VERSION` is the current state format version;
///     `ServiceData` is the stored service state record;
///     and `StoppedState` is today's stopped-list record.
/// Why:
///     `state_from_computation` builds the new `ServiceData` with the current version,
///     the planned answers,
///     present rows and wanted rules,
///     and an empty `StoppedState::default()`.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { STATE_FILE_VERSION, ServiceData, StoppedState } from './data.ts';
/// ```
use crate::data::{
    STATE_FILE_VERSION,
    ServiceData,
    StoppedState,
};
/// What:
///     `write_service_state` writes one `ServiceData` value as JSON to the given state file path.
/// Why:
///     `write_prepared_files` writes the new takeover state through the same writer
///     the running service uses for its state file.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { writeServiceState } from './state_store.ts';
/// ```
use crate::state_store::write_service_state;
/// What:
///     `NEW_SERVICE_STATE_FILE` is the new state file name `service-state.json`
///     and `TAKEOVER_REPORT_FILE` is the report file name `takeover-report.json`,
///     both from `src/takeover_files.rs`.
/// Why:
///     `write_prepared_files` joins both names onto the journal's data folder
///     to write the state file and the report.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { NEW_SERVICE_STATE_FILE, TAKEOVER_REPORT_FILE } from './takeover_files.ts';
/// ```
use crate::takeover_files::{
    NEW_SERVICE_STATE_FILE,
    TAKEOVER_REPORT_FILE,
};
/// What:
///     `TakeoverJournal` is the resumable record of phases and prepared values,
///     and `write_text_atomically` writes text to a file in one atomic rename.
/// Why:
///     `old_removed_rules` and `write_prepared_files` read the journal's stored old rules,
///     data folder and plan,
///     and `write_prepared_files` writes the report with `write_text_atomically`.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { TakeoverJournal, writeTextAtomically } from './takeover_journal.ts';
/// ```
use crate::takeover_journal::{
    TakeoverJournal,
    write_text_atomically,
};
/// What:
///     `TakeoverComputation` is the planner's result:
///     report plan,
///     answers,
///     present rows,
///     desired rules and the old-rule lists.
/// Why:
///     `state_from_computation` turns its answers,
///     present rows and desired rules
///     into the new `ServiceData` the prepared state file holds.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { TakeoverComputation } from './takeover_plan.ts';
/// ```
use crate::takeover_plan::TakeoverComputation;
/// What:
///     `FirewallRule` is the plain record of one Windows firewall rule.
/// Why:
///     `old_removed_rules` converts each stored journal rule back into a `FirewallRule`
///     for the rule steps that remove and restore it.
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
        new_programs_today: Vec::new(),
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
