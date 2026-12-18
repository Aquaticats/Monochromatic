//! What:
//!  Choose whether a ZFS history event needs a clone sweep.
//! Why:
//!  ZED invokes the same hook for every pool.
//!  A known unrelated delivery must finish before the device check.
//!  An incomplete delivery still needs all the normal checks.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! const outcome = forHistoryEvent(configuration, event, () => runBehindGate());
//! ```

use crate::making_and_mounting_a_worktree_clone::reading_the_datasets_zfs_mounts::mounted_dataset_instance::LiveMountedDatasets;
use crate::the_parts_that_run_as_root_and_the_scans_they_make::the_root_modes_that_attach_and_unmount_zfs_clones::sweep_configuration::read_configuration;
use crate::the_parts_that_run_as_root_and_the_scans_they_make::the_root_modes_that_attach_and_unmount_zfs_clones::{
    EventIdentity,
    FilterDecision,
    ParentScope,
    decide_about_the_event,
};
use crate::waits_logs_names_and_checksums_used_everywhere::keeping_a_line_the_wrapper_printed_in_the_journal::client_journal::record_entry;
use crate::waits_logs_names_and_checksums_used_everywhere::sending_log_entries_to_the_system_journal::journald_native_the_words_of_one_entry::Priority;
use std::path::Path;

/// What:
///  The sweep a passing history event runs behind the gate.
/// Why:
///  The filter owns the journal lines around the sweep,
///  and a named value carries the places and the event into it without a closure.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// interface AHistoryEventRun { run(): string; }
/// ```
pub(super) trait AHistoryEventRun {
    /// Run the sweep this event needs.
    fn run(&self) -> Result<String, String>;
}

/// What:
///  Read the configured parent using only the configuration and the mount table.
/// Why:
///  A missing or untrusted setting cannot justify skipping the device check.
///  The sweep reads the current settings again after that check.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const parent = readConfiguration(file, mounts)?.parentDataset;
/// ```
fn configured_parent(file: &Path) -> Option<ParentScope> {
    let configuration = read_configuration(file, &LiveMountedDatasets).ok()?;
    return ParentScope::of_dataset(configuration.parent_dataset.as_str());
}

/// What:
///  Filter a delivery and keep the decision and any sweep report in the system journal.
/// Why:
///  ZED redirects standard error.
///  The caller still prints this answer when a journal socket is unavailable.
///  A successful drop means that the filter settled the event without attempting a mount.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const decision = decideAboutTheEvent(event, configuredParent(file));
/// journal(decision.line);
/// return decision.passes ? run.run() : decision.line;
/// ```
///
/// # Errors
/// The compatibility check or the sweep refused the request.
pub(super) fn for_history_event(
    file: &Path,
    event: &EventIdentity,
    run: &impl AHistoryEventRun,
) -> Result<String, String> {
    let parent: Option<ParentScope> = configured_parent(file);
    let decision: FilterDecision = decide_about_the_event(event, parent.as_ref());
    let line: String = decision.line();
    let _decision_sent = record_entry(Priority::Info, line.as_str(), &[]);
    if !decision.passes() {
        return Ok(line);
    }
    // Keep the compatibility verdict first in the answer a person reads.
    return match run.run() {
        Ok(report) => {
            let _report_sent = record_entry(Priority::Info, report.as_str(), &[]);
            Ok(format!("{report}\n{line}"))
        }
        Err(refusal) => {
            let _refusal_sent = record_entry(Priority::Warning, refusal.as_str(), &[]);
            Err(format!("{refusal}\n{line}"))
        }
    };
}
