//! What:
//!     Why an older `wfwc` rule or folder was left alone after taking over,
//!     as plain kinds the service sends and the screens turn into words.
//! Why:
//!     The service and the commands agree on every reason without carrying display text over the pipe,
//!     and every sentence a person reads stays in the screen place.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! export type LeftAloneReason =
//!   | 'service_tied' | 'switched_off' | 'some_networks' | 'incoming_only'
//!   | 'unexpressible' | 'not_single_program' | 'not_covered' | 'changed_in_windows'
//!   | 'orphan_folder' | 'conflicting_decisions' | 'unreadable_name' | 'unreadable_description'
//!   | 'folder_switched_off' | 'folder_exceptions' | 'folder_depth_limit' | 'folder_top_only'
//!   | 'folder_other_files' | 'folder_some_networks' | 'folder_incoming_only'
//!   | 'folder_no_direction' | 'folder_duplicate' | 'folder_no_id' | 'unknown';
//! ```

/// What:
///     `serde::{ Deserialize, Serialize }` turn a reason kind into JSON and back.
/// Why:
///     The reason crosses the service's read pipe as plain message data.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // JSON serialization of an enum string.
/// ```
use serde::{
    Deserialize,
    Serialize,
};

/// What:
///     `LEFT_ALONE_SEARCH_WORDS` is the pair of words a person types after `wfwc rules`
///     to see every rule and folder the take-over left alone.
/// Why:
///     The sentence at the end of `wfwc rules` and the search handler share one phrase,
///     so the sentence can never name words the search does not understand.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const LEFT_ALONE_SEARCH_WORDS = "left alone";
/// ```
pub const LEFT_ALONE_SEARCH_WORDS: &str = "left alone";
/// What:
///     `LEFT_ALONE_SEARCH_COMMAND` is the whole command the hint line shows for that search.
/// Why:
///     The command is shown in the screens' own words and stays in one place.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const LEFT_ALONE_SEARCH_COMMAND = "wfwc rules left alone";
/// ```
pub const LEFT_ALONE_SEARCH_COMMAND: &str = "wfwc rules left alone";

/// What:
///     `LeftAloneReason` is why the take-over left one older rule or folder untouched.
///     Its sibling is the report's own sentence,
///     which mixes folder and rule wording and would leak inside terms to the person.
/// Why:
///     One plain kind lets the service send the reason and the screens write one clear sentence for it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type LeftAloneReason = 'service_tied' | 'switched_off' | ...;
/// ```
#[derive(Clone, Copy, Debug, Deserialize, Eq, PartialEq, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum LeftAloneReason {
    /// The older rule names one Windows service,
    /// which a new answer cannot cover.
    ServiceTied,
    /// The older rule is switched off in Windows Firewall.
    SwitchedOff,
    /// The older rule applies only to some networks.
    SomeNetworks,
    /// The older rule covers only traffic coming into this PC.
    IncomingOnly,
    /// The older rule holds settings a new rule cannot express.
    Unexpressible,
    /// The older rule names no single program file.
    NotSingleProgram,
    /// No new answer covers this old rule's exact fields.
    NotCovered,
    /// The old rule changed in Windows after the older `wfwc` made it.
    ChangedInWindows,
    /// The rule names a folder that is not in the older watch list.
    OrphanFolder,
    /// The older `wfwc` had more than one decision for one program.
    ConflictingDecisions,
    /// The rule's name does not carry an older `wfwc` id.
    UnreadableName,
    /// The rule's description is not readable older `wfwc` metadata.
    UnreadableDescription,
    /// The older folder rule is switched off.
    FolderSwitchedOff,
    /// The older folder rule skips some files.
    FolderExceptions,
    /// The older folder rule covers only some folder levels.
    FolderDepthLimit,
    /// The older folder rule covers only the top folder.
    FolderTopOnly,
    /// The older folder rule covers files other than programs.
    FolderOtherFiles,
    /// The older folder rule applies only to some networks.
    FolderSomeNetworks,
    /// The older folder rule covers only traffic coming in.
    FolderIncomingOnly,
    /// The older folder rule covers no direction of traffic.
    FolderNoDirection,
    /// The older folder appears more than once in the old watch list.
    FolderDuplicate,
    /// The older folder rule has no usable id.
    FolderNoId,
    /// The report's words are not one this version knows.
    Unknown,
}

/// Default reason for an unknown report wording.
impl Default for LeftAloneReason {
    /// Returns the unknown reason so a made-up report shows only a safe sentence.
    fn default() -> Self {
        return Self::Unknown;
    }
}

/// What:
///     `person_reason` turns one left-alone reason into one sentence a person can act on.
/// Why:
///     The report's inside wording must never reach a person;
///     each sentence says what happened and, where useful, what the person can do now.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function personReason(reason: LeftAloneReason): string {
///   switch (reason) { case 'service_tied': return '...'; ... }
/// }
/// ```
pub fn person_reason(reason: LeftAloneReason) -> &'static str {
    // `match` picks one fixed sentence per reason without allocating text at runtime.
    match reason {
        LeftAloneReason::ServiceTied => {
            return "Older wfwc tied it to a Windows service. Change or delete it here.";
        }
        LeftAloneReason::SwitchedOff => {
            return "It is switched off in Windows. You can delete it here.";
        }
        LeftAloneReason::SomeNetworks => {
            return "It works on some networks only. Change or delete it here.";
        }
        LeftAloneReason::IncomingOnly => {
            return "It only covers visitors. You can change or delete it here.";
        }
        LeftAloneReason::Unexpressible => {
            return "It has settings wfwc cannot copy. You can change or delete it.";
        }
        LeftAloneReason::NotSingleProgram => {
            return "It is not for one program. You can change or delete it.";
        }
        LeftAloneReason::NotCovered => {
            return "Your answers do not cover it. You can change or delete it.";
        }
        LeftAloneReason::ChangedInWindows => {
            return "It was changed after the older wfwc. Change or delete it here.";
        }
        LeftAloneReason::OrphanFolder => {
            return "Its folder is gone from the older watch list. Change or delete it.";
        }
        LeftAloneReason::ConflictingDecisions => {
            return "The older wfwc decided both ways. Change or delete the rules.";
        }
        LeftAloneReason::UnreadableName => {
            return "wfwc could not read its name. You can change or delete it.";
        }
        LeftAloneReason::UnreadableDescription => {
            return "wfwc could not read its details. You can change or delete it.";
        }
        LeftAloneReason::FolderSwitchedOff => {
            return "It was switched off in older wfwc. Use wfwc allow or block.";
        }
        LeftAloneReason::FolderExceptions => {
            return "Older wfwc skipped some files. Use wfwc allow or block.";
        }
        LeftAloneReason::FolderDepthLimit => {
            return "Older wfwc stopped at a depth. Use wfwc allow or block.";
        }
        LeftAloneReason::FolderTopOnly => {
            return "Older wfwc covered only the top folder. Decide it with wfwc.";
        }
        LeftAloneReason::FolderOtherFiles => {
            return "Older wfwc watched more than programs. Decide it with wfwc.";
        }
        LeftAloneReason::FolderSomeNetworks => {
            return "Older wfwc covered some networks. Decide it with wfwc.";
        }
        LeftAloneReason::FolderIncomingOnly => {
            return "Older wfwc covered visitors only. Decide it with wfwc.";
        }
        LeftAloneReason::FolderNoDirection => {
            return "Older wfwc set no direction. Decide it with wfwc.";
        }
        LeftAloneReason::FolderDuplicate => {
            return "It is listed twice in older wfwc. Decide it once with wfwc.";
        }
        LeftAloneReason::FolderNoId => {
            return "Its older wfwc entry had no id. Decide it with wfwc.";
        }
        LeftAloneReason::Unknown => {
            return "Older wfwc left it alone for an unknown reason.";
        }
    }
}
