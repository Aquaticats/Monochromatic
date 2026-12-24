//! What:
//!     The one stored state of the wfwc service:
//!     the stored answers,
//!     the last change's undo,
//!     today's stopped list,
//!     known present files,
//!     the wanted Windows rules and the names the service owns,
//!     and the signature cache.
//! Why:
//!     The service alone owns these values and persists them in one versioned JSON file.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! export type ServiceData = {
//!   version: number; rules: Rule[]; undo: UndoRecord | null; stopped: StoppedState;
//!   present: PresentFile[]; wanted_rules: WindowsRule[]; managed_rule_names: string[];
//!   signature_cache: SignatureCacheEntry[]; recording: boolean;
//!   older_rule_count: number; last_folder_checks: FolderCheckTime[];
//! };
//! ```

/// What:
///     `serde::{ Deserialize, Serialize }` turn the stored state into JSON and build it back.
/// Why:
///     The one state file is versioned JSON.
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
///     `wfwc_rule_core::{ Action, Expiry, PresentFile, Rule, WindowsPath, WindowsRule }` are the stored answer,
///     present file and wanted Windows rule values.
/// Why:
///     The service state keeps these rule-core values directly,
///     and the undo record names the earlier decision's action and end.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { Action, Expiry, PresentFile, Rule, WindowsPath, WindowsRule } from 'wfwc_rule_core';
/// ```
use wfwc_rule_core::{
    Action,
    Expiry,
    PresentFile,
    ReplacedRule,
    Rule,
    Signature,
    WindowsPath,
    WindowsRule,
};
/// What:
///     `wfwc_service_messages::{OtherRule, StoppedEntry}` are the other program's rule
///     and one stopped-list row from the message protocol.
/// Why:
///     The state persists the stopped list and remembers a changed other rule for undo.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { OtherRule, StoppedEntry } from 'wfwc_service_messages';
/// ```
use wfwc_service_messages::{
    OtherRule,
    StoppedEntry,
};

/// What:
///     `STATE_FILE_VERSION` is the format version this build reads and writes.
///     `u32` holds a small version without a sign.
/// Why:
///     A state file from a newer or unknown build is refused before the service changes anything.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const STATE_FILE_VERSION = 1;
/// ```
pub const STATE_FILE_VERSION: u32 = 3;
/// What:
///     `UNDO_WINDOW_SECONDS` is how long a person's last change may be taken back.
///     `i64` matches Unix seconds used by the stored answers.
/// Why:
///     The owner asked for one minute of undo.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const UNDO_WINDOW_SECONDS = 60;
/// ```
pub const UNDO_WINDOW_SECONDS: i64 = 60;
/// What:
///     `UNDO_ASKED_MAX_AGE_SECONDS` is how old a typed undo request may be when it reaches the service.
/// Why:
///     A permission window can take minutes after `wfwc undo` was typed;
///     the owner set five minutes as the longest wait for confirmation.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const UNDO_ASKED_MAX_AGE_SECONDS = 300;
/// ```
pub const UNDO_ASKED_MAX_AGE_SECONDS: i64 = 300;
/// What:
///     `UNDO_RECORD_LIFETIME_SECONDS` is how long the undo record is kept after a change.
/// Why:
///     The record stays until any valid typed moment plus its five-minute age could no longer pass.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const UNDO_RECORD_LIFETIME_SECONDS = UNDO_WINDOW_SECONDS + UNDO_ASKED_MAX_AGE_SECONDS;
/// ```
pub const UNDO_RECORD_LIFETIME_SECONDS: i64 = UNDO_WINDOW_SECONDS + UNDO_ASKED_MAX_AGE_SECONDS;
/// What:
///     `FULL_FOLDER_CHECK_SECONDS` is the shortest gap between two full checks of one watched folder.
///     `i64` matches Unix seconds.
/// Why:
///     Design G names a five-minute check,
///     so a notice that Windows dropped delays a new program by minutes,
///     not forever.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const FULL_FOLDER_CHECK_SECONDS = 300;
/// ```
pub const FULL_FOLDER_CHECK_SECONDS: i64 = 300;
/// What:
///     `REST_FOR_EACH_SECOND_OF_SEARCHING` is how many seconds a folder rests
///     for each second its full check took.
/// Why:
///     So one folder uses at most one percent of one processor core.
///     A folder that is searched within three seconds keeps the five minutes.
///     On a PC with 49 decided folders the service used 23 percent of one core before
///     (73 s in 324 s,
///     2026-12-23).
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const REST_FOR_EACH_SECOND_OF_SEARCHING = 100;
/// ```
pub const REST_FOR_EACH_SECOND_OF_SEARCHING: u64 = 100;
/// What:
///     `REST_AFTER_NEW_RULES_SECONDS` is how long notices are gathered after a look that changed the rules.
/// Why:
///     Each change reads all rules of Windows,
///     which took a tenth of a second on a test machine with 970 of them.
///     An installer brings many programs one after the other,
///     and one change for all that came in two seconds is enough.
///     A single new program does not wait,
///     because nothing changed before it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const REST_AFTER_NEW_RULES_SECONDS = 2;
/// ```
pub const REST_AFTER_NEW_RULES_SECONDS: i64 = 2;

/// What:
///     `UndoEarlier` records what a stored-answer edit brings back about its program or folder.
///     Its sibling is `UndoAction::RulesEdit`,
///     which holds the rules to put back and this outcome beside them.
/// Why:
///     Undo must tell the command whether an earlier decision returns,
///     what it was and how long it lasts,
///     or that nobody has decided,
///     without the command guessing from the change kind.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type UndoEarlier =
///   | { kind: 'not_recorded' }
///   | { kind: 'nobody_decided' }
///   | { kind: 'earlier_decision'; action: Action; expiry: Expiry };
/// ```
#[derive(Clone, Debug, Default, Eq, PartialEq, Serialize, Deserialize)]
#[serde(tag = "kind", rename_all = "snake_case")]
pub enum UndoEarlier {
    /// What:
    ///     `NotRecorded` stands for an older stored last change without this new part.
    /// Why:
    ///     An older record still undoes and answers with a sentence true in every case.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// { kind: 'not_recorded' }
    /// ```
    #[default]
    NotRecorded,
    /// What:
    ///     `NobodyDecided` says no decision covered the changed program or folder before the change.
    /// Why:
    ///     After undo the person needs to hear who decides then and what Windows does by default.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// { kind: 'nobody_decided' }
    /// ```
    NobodyDecided,
    /// What:
    ///     `EarlierDecision` says which decision applied before the change and how long it lasted.
    /// Why:
    ///     After undo that decision comes back and the person reads what it was and its length again.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// { kind: 'earlier_decision'; action: Action; expiry: Expiry }
    /// ```
    EarlierDecision {
        /// What:
        ///     `action` is the allow or block decision that applies again after undo.
        /// Why:
        ///     The undo sentence says whether the program or folder is allowed or blocked again.
        ///
        /// In TS you'd write (pseudocode):
        /// ```ts
        /// action: Action
        /// ```
        action: Action,
        /// What:
        ///     `expiry` is the stored end of that restored answer.
        /// Why:
        ///     Undo of a changed duration tells the person how long the restored decision holds again.
        ///
        /// In TS you'd write (pseudocode):
        /// ```ts
        /// expiry: Expiry
        /// ```
        expiry: Expiry,
    },
}

/// What:
///     `UndoAction` is what `Undo` reverses:
///     the rules one answer change added and removed,
///     one removed other rule,
///     or two sides of one changed other rule.
/// Why:
///     Every person's change puts its own reverse here,
///     and service work never writes it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type UndoAction =
///   | { kind: 'rules_edit'; added: Rule | null; removed: ReplacedRule[]; after: UndoEarlier }
///   | { kind: 'open_port'; added: Rule; removed: ReplacedRule[]; restored_other_rule: OtherRule | null }
///   | { kind: 'answer_with_restored_other_rules'; added: Rule; removed: ReplacedRule[];
///       after: UndoEarlier; restored_other_rules: OtherRule[] }
///   | { kind: 'restore_other_rule'; rule: OtherRule }
///   | { kind: 'revert_other_rule'; before: OtherRule; after: OtherRule };
/// ```
#[derive(Clone, Debug, Eq, PartialEq, Serialize, Deserialize)]
#[serde(tag = "kind", rename_all = "snake_case")]
pub enum UndoAction {
    /// Remove the rule this change added and put its replaced rules back at their old places.
    RulesEdit {
        /// The rule the change inserted,
        /// or `None` for a deletion.
        added: Option<Rule>,
        /// The rules the change removed or replaced,
        /// each with its position before the change.
        removed: Vec<ReplacedRule>,
        /// What the program or folder is after undo,
        /// left at the default for older stored records.
        #[serde(default)]
        after: UndoEarlier,
    },
    /// Remove the added visitors answer and put back one removed blocking rule.
    OpenPort {
        /// The visitors answer the change added.
        added: Rule,
        /// The rules the visitors change removed or replaced,
        /// each with its position before the change.
        removed: Vec<ReplacedRule>,
        /// The blocking rule the same change removed,
        /// when one was shown and agreed to.
        restored_other_rule: Option<Box<OtherRule>>,
    },
    /// What:
    ///     Remove the added answer and put its replaced answers and every deleted other rule back.
    /// Why:
    ///     Allowing a program over blocking rules is one change,
    ///     so undo brings back both the earlier answers and every rule it deleted.
    AnswerWithRestoredOtherRules {
        /// The answer the change added.
        added: Rule,
        /// The answers the change removed or replaced,
        /// each with its position before the change.
        removed: Vec<ReplacedRule>,
        /// What the program or folder is after undo,
        /// used to explain the restored earlier decision.
        after: UndoEarlier,
        /// Every blocking rule the change deleted,
        /// with all its properties.
        restored_other_rules: Vec<OtherRule>,
    },
    /// Put back one other rule that was deleted.
    RestoreOtherRule {
        /// Every property of the deleted rule.
        rule: Box<OtherRule>,
    },
    /// Turn one changed other rule back to its earlier properties.
    RevertOtherRule {
        /// Every property before the change.
        before: Box<OtherRule>,
        /// Every property after the change.
        after: Box<OtherRule>,
    },
}

/// What:
///     `UndoRecord` is the one undoable change and when it was made.
/// Why:
///     Undo works only for a person's last change within one minute.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type UndoRecord = { made_at_unix_seconds: number; action: UndoAction };
/// ```
#[derive(Clone, Debug, Eq, PartialEq, Serialize, Deserialize)]
pub struct UndoRecord {
    /// When the change was made,
    /// in Unix seconds.
    pub made_at_unix_seconds: i64,
    /// What taking the change back restores.
    pub action: UndoAction,
}

/// What:
///     `StoppedState` is today's refused programs for one local date.
///     Its sibling is one list per day,
///     which would grow without bound.
/// Why:
///     The stopped list covers today only and resets when the date changes.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type StoppedState = { day: string; entries: StoppedEntry[] };
/// ```
#[derive(Clone, Debug, Default, Eq, PartialEq, Serialize, Deserialize)]
pub struct StoppedState {
    /// The local date text `YYYY-MM-DD` these entries cover.
    pub day: String,
    /// One row per program,
    /// direction and port.
    pub entries: Vec<StoppedEntry>,
    /// How many further entries the limit left out that day.
    #[serde(default)]
    pub left_out_count: u32,
}

/// What:
///     `SignatureCacheEntry` remembers one file's valid signer and the file stamp it was read at.
/// Why:
///     Reading a signature reads the whole file,
///     so it is repeated only when path,
///     size or change time differs.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type SignatureCacheEntry = { path: WindowsPath; size: number; modified_seconds: number; signer: string | null };
/// ```
#[derive(Clone, Debug, Eq, PartialEq, Serialize, Deserialize)]
pub struct SignatureCacheEntry {
    /// The exact file path.
    pub path: WindowsPath,
    /// The file's byte size when the signer was read;
    /// `u64` matches file lengths.
    pub size: u64,
    /// The file's modification time in Unix seconds;
    /// `i64` can name times before 1970.
    pub modified_seconds: i64,
    /// The signature state when the file stamp was read.
    pub signer: Signature,
}

/// What:
///     `FolderCheckTime` remembers when one watched folder was last fully checked.
/// Why:
///     Full folder checks run gently one at a time and now and then.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type FolderCheckTime = { folder: WindowsPath; checked_at_unix_seconds: number };
/// ```
#[derive(Clone, Debug, Eq, PartialEq, Serialize, Deserialize)]
pub struct FolderCheckTime {
    /// The watched folder path.
    pub folder: WindowsPath,
    /// When its last full check finished,
    /// in Unix seconds.
    pub checked_at_unix_seconds: i64,
    /// How long that check took in milliseconds.
    #[serde(default)]
    pub took_milliseconds: u64,
}

/// What:
///     `ServiceData` is the whole persistent state of the wfwc service.
/// Why:
///     One file holds the answers,
///     undo,
///     stopped list,
///     known files and wanted Windows rules.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type ServiceData = {
///   version: number; rules: Rule[]; undo: UndoRecord | null; stopped: StoppedState;
///   present: PresentFile[]; wanted_rules: WindowsRule[]; managed_rule_names: string[];
///   signature_cache: SignatureCacheEntry[]; recording: boolean;
///   older_rule_count: number; last_folder_checks: FolderCheckTime[];
/// };
/// ```
#[derive(Clone, Debug, Eq, PartialEq, Serialize, Deserialize)]
pub struct ServiceData {
    /// The JSON format version;
    /// this build writes `STATE_FILE_VERSION`.
    pub version: u32,
    /// Every stored answer in list order.
    pub rules: Vec<Rule>,
    /// The last person's change while it may still be undone.
    pub undo: Option<UndoRecord>,
    /// Today's refused programs.
    pub stopped: StoppedState,
    /// Program files known to exist,
    /// by path as found.
    pub present: Vec<PresentFile>,
    /// The exact Windows rules that must exist after the last reconcile.
    pub wanted_rules: Vec<WindowsRule>,
    /// Every Windows rule name the service owns or must still remove.
    pub managed_rule_names: Vec<String>,
    /// Remembered signature companies by path,
    /// size and change time.
    pub signature_cache: Vec<SignatureCacheEntry>,
    /// Whether Windows records refused connections.
    pub recording: bool,
    /// How many older `wfwc` rules without an answer id were left alone.
    pub older_rule_count: u32,
    /// When each watched folder was last fully checked.
    pub last_folder_checks: Vec<FolderCheckTime>,
    /// The number given to the newest pop-up question;
    /// `u64` holds it without a sign because it only grows.
    #[serde(default)]
    pub last_question_number: u64,
    /// The ids of stored answers the pop-up countdown applied;
    /// `String` matches the stored answer id.
    #[serde(default)]
    pub countdown_rule_ids: Vec<String>,
    /// The programs that appeared today in a folder with a decision.
    /// The list starts empty every day,
    /// together with the stopped programs.
    #[serde(default)]
    pub new_programs_today: Vec<WindowsPath>,
}

/// Building an empty state for a fresh service.
impl ServiceData {
    /// What:
    ///     `ServiceData::new` makes the state a first start uses,
    ///     with no answers or history.
    /// Why:
    ///     A fresh data folder starts clean and versioned.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// static new(): ServiceData
    /// ```
    pub fn new() -> Self {
        // `Self { ... }` builds the record with every field at its empty value.
        return Self {
            version: STATE_FILE_VERSION,
            rules: Vec::new(),
            undo: None,
            stopped: StoppedState::default(),
            present: Vec::new(),
            wanted_rules: Vec::new(),
            managed_rule_names: Vec::new(),
            signature_cache: Vec::new(),
            recording: false,
            older_rule_count: 0,
            last_folder_checks: Vec::new(),
            last_question_number: 0,
            countdown_rule_ids: Vec::new(),
            new_programs_today: Vec::new(),
        };
    }
}

/// What:
///     `impl Default for ServiceData` builds the same empty state as `ServiceData::new`.
/// Why:
///     Default lets generic code and tests start from an empty persisted record.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in: a default constructor.
/// ```
impl Default for ServiceData {
    /// What:
    ///     `default` returns an empty versioned service state.
    /// Why:
    ///     The service starts from `new` and tests may use `default`.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// function default(): ServiceData
    /// ```
    fn default() -> Self {
        return Self::new();
    }
}

/// What:
///     `mod tests` declares the sidecar test file `data_tests.rs` beside `data.rs`,
///     where the state value controls live.
/// Why:
///     The state value checks run on Linux against plain values without Windows,
///     and repository rule `rust/tests-in-sidecars` keeps each file's tests in a sidecar.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // `data_tests.rs` beside `data.rs`.
/// ```
#[cfg(test)]
#[path = "data_tests.rs"]
mod tests;
