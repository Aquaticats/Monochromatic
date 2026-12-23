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
        // `Self::Unknown` names the variant of this enum without repeating its name.
        return Self::Unknown;
    }
}

/// What:
///     `person_reason` turns one left-alone reason into words a person understands:
///     a phrase for a rule and a sentence for a folder.
/// Why:
///     The report's inside wording must never reach a person.
///     The phrase for a rule stands as the heading over one rule or over a hundred,
///     so it names no "it".
///     A folder stands alone with its reason.
///     None ends with a full stop:
///     a heading has none,
///     and whoever writes a line of its own adds it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function personReason(reason: LeftAloneReason): string {
///   switch (reason) { case 'service_tied': return '...'; ... }
/// }
/// ```
pub fn person_reason(reason: LeftAloneReason) -> &'static str {
    // What: `match` picks one arm per enum variant; each arm returns a `&'static str` literal
    //       that lives as long as the program.
    // Why: Every reason has one fixed sentence a person can read, with no runtime allocation.
    match reason {
        LeftAloneReason::ServiceTied => {
            return "Tied to a Windows service";
        }
        LeftAloneReason::SwitchedOff => {
            return "Switched off in Windows Firewall";
        }
        LeftAloneReason::SomeNetworks => {
            return "For some networks only";
        }
        LeftAloneReason::IncomingOnly => {
            return "Only about visitors";
        }
        LeftAloneReason::Unexpressible => {
            return "With settings wfwc cannot copy";
        }
        LeftAloneReason::NotSingleProgram => {
            return "Not about one program";
        }
        LeftAloneReason::NotCovered => {
            return "Not covered by what you decided";
        }
        LeftAloneReason::ChangedInWindows => {
            return "Changed in Windows since the older wfwc";
        }
        LeftAloneReason::OrphanFolder => {
            return "From a folder the older wfwc no longer watched";
        }
        LeftAloneReason::ConflictingDecisions => {
            return "At odds with another rule of the older wfwc";
        }
        LeftAloneReason::UnreadableName => {
            return "With a name the older wfwc does not use";
        }
        LeftAloneReason::UnreadableDescription => {
            return "With details the older wfwc did not write";
        }
        LeftAloneReason::FolderSwitchedOff => {
            return "The older wfwc had the folder switched off";
        }
        LeftAloneReason::FolderExceptions => {
            return "The older wfwc skipped some files in the folder";
        }
        LeftAloneReason::FolderDepthLimit => {
            return "The older wfwc did not look through every subfolder";
        }
        LeftAloneReason::FolderTopOnly => {
            return "The older wfwc covered only the top folder";
        }
        LeftAloneReason::FolderOtherFiles => {
            return "The older wfwc watched more than programs in the folder";
        }
        LeftAloneReason::FolderSomeNetworks => {
            return "The older wfwc covered some networks only";
        }
        LeftAloneReason::FolderIncomingOnly => {
            return "The older wfwc covered visitors only";
        }
        LeftAloneReason::FolderNoDirection => {
            return "The older wfwc set no direction";
        }
        LeftAloneReason::FolderDuplicate => {
            return "The older wfwc listed the folder twice";
        }
        LeftAloneReason::FolderNoId => {
            return "The older wfwc kept no record of making the folder rule";
        }
        LeftAloneReason::Unknown => {
            return "For a reason this version does not know";
        }
    }
}
