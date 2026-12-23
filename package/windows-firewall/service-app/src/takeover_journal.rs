//! What:
//!     The resumable takeover journal and its atomic file operations.
//! Why:
//!     A killed takeover reads the phase it reached and continues;
//!     rollback reads the exact removed older rules and restores them.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! export function readJournal(path: string): TakeoverJournal
//! export function writeJournal(path: string, journal: TakeoverJournal): void
//! ```

/// What:
///     `OsString` is the standard library's owned file-system string,
///     holding text the platform allows
///     in a file name;
///     its siblings `String` and `&str` require valid Unicode text.
/// Why:
///     The temporary file beside the journal is named by taking the target's `OsString` file name
///     and appending `.new` without losing platform text.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in: a string file name is enough in Node.
/// ```
use std::ffi::OsString;
/// What:
///     `OpenOptions` builds a file open with explicit flags such as write,
///     create and truncate.
/// Why:
///     `write_text_atomically` creates and truncates the temporary journal file through it
///     before writing the text.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in: `fs.openSync(path, 'w')`.
/// ```
use std::fs::OpenOptions;
/// What:
///     `Write` is the standard library's trait for writing bytes to an output;
///     it provides `write_all` and `flush`.
/// Why:
///     `write_text_atomically` writes the journal text into the temporary file and flushes it
///     before the rename puts the journal in place.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in: `fs.writeFileSync` and `fs.fsyncSync`.
/// ```
use std::io::Write;
/// What:
///     `Path` is the standard library's borrowed file-system path and `PathBuf` is its owned sibling,
///     as `&str` and `String` are for text.
/// Why:
///     `read_journal` and `write_journal` take the journal file as a borrowed `&Path`,
///     and `temporary_beside` returns the temporary file's path as an owned `PathBuf`.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in: a string path is enough in Node.
/// ```
use std::path::{
    Path,
    PathBuf,
};

/// What:
///     `Serialize` turns a value into JSON and `Deserialize` builds it back from JSON;
///     both work through the derive attribute `#[derive(..., Serialize, Deserialize)]`.
/// Why:
///     `TakeoverPhase` and `TakeoverJournal` derive both so the journal file is plain JSON
///     the commands and a person can read.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // `JSON.stringify` and `JSON.parse` with a schema such as zod.
/// ```
use serde::{
    Deserialize,
    Serialize,
};

/// What:
///     `ServiceData` is the stored service state record:
///     answers,
///     undo,
///     stopped list,
///     present files,
///     wanted rules and signature cache.
/// Why:
///     The journal carries the newly prepared state whole in `new_state`
///     so the prepared write and rollback use the exact state the takeover planned.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { ServiceData } from './data.ts';
/// ```
use crate::data::ServiceData;
/// What:
///     `FileFingerprint` is the byte length and SHA-256 digest of one program file.
/// Why:
///     The journal records the staged new service program's fingerprint in `new_service_fingerprint`,
///     and the end of takeover compares the active program against it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { FileFingerprint } from './takeover_fingerprint.ts';
/// ```
use crate::takeover_fingerprint::FileFingerprint;
/// What:
///     `TakeoverPlan` is the report record of counts,
///     trust state and kept reasons.
/// Why:
///     The journal stores the confirmed plan in `plan`,
///     so a resumed takeover or rollback carries the values the person agreed to.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { TakeoverPlan } from './takeover_report.ts';
/// ```
use crate::takeover_report::TakeoverPlan;
/// What:
///     `ServiceConfiguration` holds the full service settings:
///     service and start type,
///     binary path,
///     dependencies,
///     display name and failure policy.
/// Why:
///     The journal keeps the settings read before any change in `old_service_configuration`,
///     so rollback restores every one of them.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { ServiceConfiguration } from './takeover_service_settings.ts';
/// ```
use crate::takeover_service_settings::ServiceConfiguration;
/// What:
///     `StoredFirewallRule` is one Windows firewall rule stored as plain serializable fields.
/// Why:
///     The journal keeps the older rules the takeover removed in `old_rules_removed`,
///     so rollback can add each exact rule back.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { StoredFirewallRule } from './takeover_stored_rule.ts';
/// ```
use crate::takeover_stored_rule::StoredFirewallRule;

/// What:
///     `JOURNAL_VERSION` is the only journal format version this build reads.
/// Why:
///     A journal from another format cannot be resumed safely.
pub const JOURNAL_VERSION: u32 = 2;

/// What:
///     `TakeoverPhase` names the last durable takeover step.
/// Why:
///     The next attempt resumes at the phase after the one recorded,
///     and rollback resumes from `RollingBack`.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type TakeoverPhase = 'prepared' | 'staged' | 'stopped' | 'rules_applied'
///   | 'binaries_swapped' | 'service_configured' | 'files_kept' | 'done'
///   | 'rolling_back' | 'rolled_back';
/// ```
#[derive(Clone, Copy, Debug, Deserialize, Eq, PartialEq, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum TakeoverPhase {
    /// New state and report were written;
    /// nothing else changed yet.
    Prepared,
    /// New program files sit beside the old ones with `.new` names.
    Staged,
    /// The old service was stopped.
    Stopped,
    /// New Windows rules were added and covered old rules removed.
    RulesApplied,
    /// New binaries are active and old binaries keep `.older-wfwc` names.
    BinariesSwapped,
    /// The service registration now names the new dependencies.
    ServiceConfigured,
    /// Old data files and logs were renamed and new data permissions applied.
    FilesKept,
    /// The new service is running and takeover finished.
    Done,
    /// Rollback started and must finish before anything else.
    RollingBack,
    /// Rollback finished and the old installation runs again.
    RolledBack,
}

/// What:
///     `TakeoverJournal` holds everything a resumed takeover or rollback needs.
/// Why:
///     It stores the new state,
///     removed old rules,
///     kept report and original service facts in one whole file.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type TakeoverJournal = { version: number; phase: TakeoverPhase;
///   data_folder: string; program_folder: string; source_program_folder: string;
///   old_service_was_running: boolean; old_service_configuration: ServiceConfiguration;
///   installed_command_binary: boolean; new_service_fingerprint: FileFingerprint;
///   new_state: ServiceData; old_rules_removed: StoredFirewallRule[];
///   plan: TakeoverPlan };
/// ```
#[derive(Clone, Debug, Deserialize, Eq, PartialEq, Serialize)]
pub struct TakeoverJournal {
    /// The journal format version.
    pub version: u32,
    /// The last durable phase reached.
    pub phase: TakeoverPhase,
    /// The data folder holding old and new data files.
    pub data_folder: String,
    /// The install folder holding old and new program files.
    pub program_folder: String,
    /// The folder holding the new programs to copy.
    pub source_program_folder: String,
    /// Whether the old service was running when takeover began.
    pub old_service_was_running: bool,
    /// The old service settings to restore on rollback.
    pub old_service_configuration: ServiceConfiguration,
    /// Whether a new `wfwc.exe` was staged beside the new service program.
    pub installed_command_binary: bool,
    /// Whether a new `wfwc-popup.exe` was staged and swapped beside the new service program.
    #[serde(default)]
    pub installed_popup_binary: bool,
    /// Whether an older `wfwc-popup.exe` existed before the take-over started.
    #[serde(default)]
    pub old_popup_binary: bool,
    /// The fingerprint of the staged new service program.
    pub new_service_fingerprint: FileFingerprint,
    /// The new service state written before the switch.
    pub new_state: ServiceData,
    /// The older Windows rules takeover removed,
    /// restored on rollback.
    pub old_rules_removed: Vec<StoredFirewallRule>,
    /// The dry-run report with kept rules and folders.
    pub plan: TakeoverPlan,
}

/// What:
///     `PlanFlagsForPhase` is the two plan states `takeover-plan` gets from the journal phase and marker.
/// Why:
///     The plan says in its own field that the older version is being put back,
///     and a done record with a non-final marker is still unfinished.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type PlanFlagsForPhase = { unfinished: boolean; rolling_back: boolean };
/// ```
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct PlanFlagsForPhase {
    /// Whether a take-over was begun and has not finished.
    pub unfinished: bool,
    /// Whether the older version is being put back.
    pub rolling_back: bool,
}

/// What:
///     `plan_flags_for_phase` gives the plan's unfinished and putting-back fields for one phase and marker.
/// Why:
///     Every phase and marker text maps to one plan state tested together on Linux.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function planFlagsForPhase(phase: TakeoverPhase, marker: InstallMarker): PlanFlagsForPhase {
///   if (phase === 'rolling_back') return { unfinished: false, rolling_back: true };
///   return { unfinished: planUnfinishedForPhase(phase, marker), rolling_back: false };
/// }
/// ```
pub fn plan_flags_for_phase(
    phase: TakeoverPhase,
    marker: wfwc_rule_core::InstallMarker,
) -> PlanFlagsForPhase {
    if phase == TakeoverPhase::RollingBack {
        return PlanFlagsForPhase {
            unfinished: false,
            rolling_back: true,
        };
    }
    return PlanFlagsForPhase {
        unfinished: plan_unfinished_for_phase(phase, marker),
        rolling_back: false,
    };
}

/// What:
///     `plan_unfinished_for_phase` says whether `takeover-plan` must report a take-over as unfinished.
/// Why:
///     A record that says done while the marker still names the take-over in progress must be finished,
///     and a finished marker means no take-over is left to resume.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function planUnfinishedForPhase(phase: TakeoverPhase, marker: InstallMarker): boolean {
///   if (phase === 'done') return marker !== 'final';
///   return phase !== 'rolled_back';
/// }
/// ```
pub fn plan_unfinished_for_phase(
    phase: TakeoverPhase,
    marker: wfwc_rule_core::InstallMarker,
) -> bool {
    if phase == TakeoverPhase::Done {
        // `Final` says the layout marker is finished too;
        // any other marker still needs the take-over finished.
        return marker != wfwc_rule_core::InstallMarker::Final;
    }
    return phase.is_unfinished();
}

/// What:
///     `TakeoverPhase::name` returns the journal word of one phase for messages and options.
/// Why:
///     The command prints the phase it paused at in the same word the journal uses.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// name(): string
/// ```
impl TakeoverPhase {
    /// What:
    ///     `name` returns the snake_case journal word of this phase.
    /// Why:
    ///     Dry-run,
    ///     pause and test output name the same phase the file records.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// name(): string
    /// ```
    pub fn name(self) -> &'static str {
        return match self {
            TakeoverPhase::Prepared => "prepared",
            TakeoverPhase::Staged => "staged",
            TakeoverPhase::Stopped => "stopped",
            TakeoverPhase::RulesApplied => "rules_applied",
            TakeoverPhase::BinariesSwapped => "binaries_swapped",
            TakeoverPhase::ServiceConfigured => "service_configured",
            TakeoverPhase::FilesKept => "files_kept",
            TakeoverPhase::Done => "done",
            TakeoverPhase::RollingBack => "rolling_back",
            TakeoverPhase::RolledBack => "rolled_back",
        };
    }

    /// What:
    ///     `is_unfinished` says whether a take-over was begun and has not reached done,
    ///     a rollback or rolled back.
    /// Why:
    ///     The offer screen and `wfwc doctor` need one plain answer whether going on is needed.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// isUnfinished(): boolean {
    ///   return this === 'prepared' || this === 'staged' || this === 'stopped'
    ///     || this === 'rules_applied' || this === 'binaries_swapped'
    ///     || this === 'service_configured' || this === 'files_kept';
    /// }
    /// ```
    pub fn is_unfinished(self) -> bool {
        // What:
        //     `match` lists every phase and gives each its own true or false branch.
        // Why:
        //     A new phase cannot silently count as finished when this type grows.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // switch (this) { case 'prepared': ... return true; case 'done': ... return false; }
        // ```
        return match self {
            // What:
            //     Each phase from prepared through files kept is after the first write and before done.
            // Why:
            //     Going on continues that take-over from its recorded step.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // return true;
            // ```
            TakeoverPhase::Prepared
            | TakeoverPhase::Staged
            | TakeoverPhase::Stopped
            | TakeoverPhase::RulesApplied
            | TakeoverPhase::BinariesSwapped
            | TakeoverPhase::ServiceConfigured
            | TakeoverPhase::FilesKept => true,
            // What:
            //     Done ended the take-over and the two rollback phases are not a take-over to finish.
            // Why:
            //     Only an unfinished take-over gets the half-done offer.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // return false;
            // ```
            TakeoverPhase::Done | TakeoverPhase::RollingBack | TakeoverPhase::RolledBack => false,
        };
    }
}

/// What:
///     `TakeoverJournal` reads its recorded phase and the flags that resume a kill.
/// Why:
///     A repeated command checks these flags before running any step again.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// class TakeoverJournal { isRollingBack(): boolean; isDone(): boolean; }
/// ```
impl TakeoverJournal {
    /// What:
    ///     `is_rolling_back` says whether a killed rollback must finish before anything else.
    /// Why:
    ///     A resumed command must not run a fresh takeover over a partial rollback.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// isRollingBack(): boolean { return this.phase === 'rolling_back'; }
    /// ```
    pub fn is_rolling_back(&self) -> bool {
        return self.phase == TakeoverPhase::RollingBack;
    }

    /// What:
    ///     `is_done` says whether takeover completed and rollback remains available.
    /// Why:
    ///     A repeated takeover reports success instead of repeating steps.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// isDone(): boolean { return this.phase === 'done'; }
    /// ```
    pub fn is_done(&self) -> bool {
        return self.phase == TakeoverPhase::Done;
    }
}

/// What:
///     `parse_journal` reads journal JSON and refuses unknown versions.
/// Why:
///     The version is checked before the rest of the record is trusted.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function parseJournal(text: string): TakeoverJournal
/// ```
pub fn parse_journal(text: &str) -> Result<TakeoverJournal, String> {
    let journal: TakeoverJournal = match serde_json::from_str(text) {
        Ok(journal) => journal,
        Err(error) => {
            return Err(format!("the takeover journal is not valid JSON: {error}"));
        }
    };
    if journal.version != JOURNAL_VERSION {
        return Err(format!(
            "the takeover journal version {} is not supported; only version {JOURNAL_VERSION} is read",
            journal.version
        ));
    }
    return Ok(journal);
}

/// What:
///     `read_journal` reads one whole journal file from disk.
/// Why:
///     A resumed takeover loads the phase and saved decision values from this file.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function readJournal(path: string): TakeoverJournal
/// ```
pub fn read_journal(path: &Path) -> Result<TakeoverJournal, String> {
    let text: String = match std::fs::read_to_string(path) {
        Ok(text) => text,
        Err(error) => return Err(format!("cannot read {}: {error}", path.display())),
    };
    return parse_journal(text.as_str());
}

/// What:
///     `write_journal` saves the journal atomically through a synced new file and rename.
/// Why:
///     A kill leaves either the previous whole phase or the next whole phase on disk.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function writeJournal(path: string, journal: TakeoverJournal): void
/// ```
pub fn write_journal(
    path: &Path,
    journal: &TakeoverJournal,
) -> Result<(), String> {
    let text: String = match serde_json::to_string_pretty(journal) {
        Ok(text) => text,
        Err(error) => {
            return Err(format!("cannot encode the takeover journal: {error}"));
        }
    };
    return write_text_atomically(path, text.as_str());
}

/// What:
///     `write_text_atomically` writes,
///     flushes and syncs one temporary sibling and renames it over the target.
/// Why:
///     The journal,
///     state and report files must stay whole across a power loss.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function writeTextAtomically(path: string, text: string): void
/// ```
pub fn write_text_atomically(
    path: &Path,
    text: &str,
) -> Result<(), String> {
    let temporary: PathBuf = temporary_beside(path);
    let mut file = match OpenOptions::new()
        .write(true)
        .create(true)
        .truncate(true)
        .open(temporary.as_path())
    {
        Ok(file) => file,
        Err(error) => {
            return Err(format!("cannot open {}: {error}", temporary.display()));
        }
    };
    if let Err(error) = file.write_all(text.as_bytes()) {
        drop(file);
        let _ = std::fs::remove_file(temporary.as_path());
        return Err(format!("cannot write {}: {error}", temporary.display()));
    }
    if let Err(error) = file.flush() {
        drop(file);
        let _ = std::fs::remove_file(temporary.as_path());
        return Err(format!("cannot flush {}: {error}", temporary.display()));
    }
    if let Err(error) = file.sync_all() {
        drop(file);
        let _ = std::fs::remove_file(temporary.as_path());
        return Err(format!("cannot sync {}: {error}", temporary.display()));
    }
    drop(file);
    if let Err(error) = std::fs::rename(temporary.as_path(), path) {
        let _ = std::fs::remove_file(temporary.as_path());
        return Err(format!("cannot replace {}: {error}", path.display()));
    }
    return Ok(());
}

/// What:
///     `temporary_beside` names the temporary file next to one target file.
/// Why:
///     Renaming within one folder replaces the target in one step.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function temporaryBeside(path: string): string { return path + '.new'; }
/// ```
fn temporary_beside(path: &Path) -> PathBuf {
    let mut name: OsString = match path.file_name() {
        Some(name) => name.to_os_string(),
        None => OsString::from("takeover-state.json"),
    };
    name.push(".new");
    return match path.parent() {
        Some(parent) => parent.join(&name),
        None => PathBuf::from(&name),
    };
}

/// What:
///     `mod tests` declares the journal roundtrip controls.
/// Why:
///     The journal values are pure and tested on Linux.
#[cfg(test)]
#[path = "takeover_journal_tests.rs"]
mod tests;
