//! What:
//!     The plain values every screen builder receives,
//!     with no printing,
//!     clocks,
//!     files or Windows calls inside.
//! Why:
//!     Each screen turns one value into text,
//!     so tests and the later command loop pass data in and read wording out.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! export type { AnswerAlreadyHolds, AudienceChoice, BlockConflict, BlockedFolder, BlockingRule,
//!   ExpiryChoice, FolderAllowRequest, FolderBlockRequest, FolderSummary, OpenPortRequest,
//!   OtherRuleChange, OwnAnswerDeletion, OwnRuleChange, ProgramChange, RuleChangeConfirmation,
//!   RuleChoice, RuleChoiceList, RuleDeletion, RuleEntry, RulesList, StatusNotices, StoppedEntry,
//!   StoppedList, UndoConfirmation, UndoneChange, UpdateFollowed } from './values.ts';
//! ```

/// What:
///     `crate::left_alone::LeftAloneReason` names why one older rule or folder stayed unchanged.
/// Why:
///     A screen value carries the plain reason kind instead of the report's inside wording.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { LeftAloneReason } from '../left_alone.ts';
/// ```
use crate::left_alone::LeftAloneReason;
/// What:
///     `crate::rule::{ Action, Direction, Expiry, Networks, Rule }` are the stored rule pieces the screen values describe.
/// Why:
///     Rules shown to a person keep the crate's action,
///     network and expiry values instead of loose strings,
///     and undo needs the expiry to say how long a restored decision lasts.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { Action, Direction, Expiry, Networks, Rule } from '../rule.ts';
/// ```
use crate::rule::{
    Action,
    Direction,
    Expiry,
    Networks,
    Rule,
};
/// What:
///     `crate::windows_path::WindowsPath` is one Windows path stored as text whose equality ignores letter case.
/// Why:
///     A stopped entry,
///     a rule entry,
///     a blocked folder and an undo record each carry the Windows path from the stored or live record
///     so its screen prints the original spelling.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { WindowsPath } from '../windows_path.ts';
/// ```
use crate::windows_path::WindowsPath;
/// What:
///     `crate::word_lookup_types::ProgramMatch` is one program file found by the name lookup,
///     with its product name,
///     signer,
///     refusal count and shared-host flag.
/// Why:
///     Every program screen needs the same facts about one program file.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { ProgramMatch } from '../word_lookup_types.ts';
/// ```
use crate::word_lookup_types::ProgramMatch;
/// What:
///     `serde::{ Deserialize, Serialize }` turn a rule choice and an undone change into saved data.
/// Why:
///     The command keeps the last change per person so undo works in a later command.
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
///     The folder allow value re-exported through `values`.
/// Why:
///     Callers still import every screen value from the values module,
///     while its definition sits in a file that keeps this one under the line limit.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export { FolderAllowRequest } from './folder_allow_values.ts';
/// ```
pub use super::folder_allow_values::FolderAllowRequest;
/// What:
///     The open-port values re-exported through `values`.
/// Why:
///     Callers still import every screen value from the values module.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export { BlockingRule, OpenPortRequest, ThisNetwork, WaitingProgram } from './open_port_values.ts';
/// ```
pub use super::open_port_values::{
    BlockingRule,
    OpenPortRequest,
    ThisNetwork,
    WaitingProgram,
};

/// What:
///     `StatusNotices` says whether the background service is running
///     and whether Windows records refusals.
/// Why:
///     The first lines of a command say so and name `wfwc setup` when either is false.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type StatusNotices = { service_running: boolean; refusals_recorded: boolean };
/// ```
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct StatusNotices {
    /// Whether the background part of `wfwc` is running.
    pub service_running: bool,
    /// Whether Windows records refused connections.
    pub refusals_recorded: bool,
}

/// Building the usual all-good status and the default value.
impl StatusNotices {
    /// What:
    ///     `StatusNotices::all_good` says the service runs and refusals are recorded.
    /// Why:
    ///     Most screens have neither warning line,
    ///     and tests spell that state once.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// static allGood(): StatusNotices { return { service_running: true, refusals_recorded: true }; }
    /// ```
    pub const fn all_good() -> Self {
        // `Self { ... }` builds the same struct type without repeating its name.
        return Self {
            service_running: true,
            refusals_recorded: true,
        };
    }
}

/// Default status has both warnings off,
/// matching a healthy installation.
impl Default for StatusNotices {
    /// Returns the all-good status.
    fn default() -> Self {
        // `Self::all_good()` calls the const constructor of this type.
        return Self::all_good();
    }
}

/// What:
///     `StoppedEntry` is one program in the stopped list:
///     the program facts and when it was last refused.
/// Why:
///     The list shows its name,
///     refusal count,
///     signer or service note,
///     last time and folder.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type StoppedEntry = { program: ProgramMatch; last_refused_at_unix_seconds?: number; ports: number[]; ports_truncated: boolean; blocked_by_rule?: string; blocked_by_managed_rule?: boolean; nobody_answered: boolean };
/// ```
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct StoppedEntry {
    /// The refused program file with its count,
    /// product name and signer.
    pub program: ProgramMatch,
    /// The Unix time of the last refusal in seconds,
    /// or `None` when unknown;
    /// `i64` matches stored rule times and can name times before 1970,
    /// where `u32` could not.
    pub last_refused_at_unix_seconds: Option<i64>,
    /// The distinct ports this entry covers;
    /// one incoming entry names the ports a visitor was refused on.
    pub ports: Vec<u16>,
    /// Whether more distinct ports were refused than `ports` holds.
    pub ports_truncated: bool,
    /// The name of the rule that stopped this program,
    /// when one rule is known.
    pub blocked_by_rule: Option<String>,
    /// Whether whoever manages this PC set that blocking rule in the policy store.
    pub blocked_by_managed_rule: bool,
    /// Whether it is blocked for now because nobody answered a question about it.
    pub nobody_answered: bool,
}

/// What:
///     `StoppedList` is everything the `wfwc` screen needs:
///     its entries and the notices that come first.
/// Why:
///     `wfwc` with no arguments shows this list,
///     or says nothing was stopped.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type StoppedList = { entries: StoppedEntry[]; notices: StatusNotices; left_out_count: number; outbound_allows_by_default: boolean };
/// ```
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct StoppedList {
    /// The refused programs to list,
    /// in the order shown.
    pub entries: Vec<StoppedEntry>,
    /// Notices shown before the list when the service or log is missing.
    pub notices: StatusNotices,
    /// How many refused programs were left out because the list is full.
    pub left_out_count: u32,
    /// Whether Windows lets a program out when no rule speaks against it.
    pub outbound_allows_by_default: bool,
}

/// Default stopped list has no entries and healthy notices.
impl Default for StoppedList {
    /// Returns an empty list with all-good notices.
    fn default() -> Self {
        // `Vec::new()` starts an empty owned list of stopped entries.
        return Self {
            entries: Vec::new(),
            notices: StatusNotices::all_good(),
            left_out_count: 0,
            outbound_allows_by_default: false,
        };
    }
}

/// What:
///     `FolderSummary` counts the programs in a folder with a decision,
///     how many of them have a decision of their own and how many are new today.
/// Why:
///     A folder rule row shows `267 programs, 1 new today` instead of a list of files.
///     Without the middle number a blocked folder would seem to block a program that is allowed on its own.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type FolderSummary = { program_count: number; with_own_decision: number; new_today: number };
/// ```
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct FolderSummary {
    /// How many programs are in the folder now;
    /// `usize` matches list counts,
    /// where `u32` would need casting.
    pub program_count: usize,
    /// How many of them follow a decision of their own,
    /// or one about a folder further in.
    pub with_own_decision: usize,
    /// How many of those programs appeared today.
    pub new_today: usize,
}

/// What:
///     `UpdateFollowed` names the two version folders a program rule followed across an update.
/// Why:
///     A rule that moved with an update shows which versions it followed.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type UpdateFollowed = { from_version: string; to_version: string };
/// ```
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct UpdateFollowed {
    /// The older version folder text the stored rule named.
    pub from_version: String,
    /// The newer version folder text the present file is in.
    pub to_version: String,
}

/// What:
///     `RuleEntry` is one stored rule prepared for the rules list:
///     the rule itself and the facts a row shows beside it.
/// Why:
///     The row needs a product name,
///     folder count,
///     waiting program,
///     update note and expiry note
///     that are not all part of the stored `Rule`.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type RuleEntry = {
///   rule: Rule;
///   product_name?: string;
///   folder_summary?: FolderSummary;
///   visitors_program?: string;
///   update_followed?: UpdateFollowed;
///   nobody_answered: boolean;
/// };
/// ```
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct RuleEntry {
    /// The stored rule this row shows.
    pub rule: Rule,
    /// The program's product name when it has one,
    /// otherwise the file name is used.
    pub product_name: Option<String>,
    /// How many programs a folder rule covers,
    /// when the row is a folder.
    pub folder_summary: Option<FolderSummary>,
    /// The program waiting for visitors on a port rule,
    /// when known.
    pub visitors_program: Option<String>,
    /// The version change this rule followed,
    /// when an update moved the file.
    pub update_followed: Option<UpdateFollowed>,
    /// Whether an answer until restart was made by nobody answering the pop-up.
    pub nobody_answered: bool,
}

/// What:
///     `RulesList` is everything the `wfwc rules` screen needs:
///     its rows and the notices that come first.
/// Why:
///     The screen lists what the person decided or says nothing was decided yet.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type RulesList = { entries: RuleEntry[]; notices: StatusNotices; left_alone_count: number };
/// ```
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct RulesList {
    /// The stored rules to list,
    /// in the order shown.
    pub entries: Vec<RuleEntry>,
    /// Notices shown before the list when the service or log is missing.
    pub notices: StatusNotices,
    /// How many older `wfwc` rules and folders the take-over left alone;
    /// `usize` matches list counts,
    /// where `u32` would need casting at the screen.
    pub left_alone_count: usize,
}

/// Default rules list has no entries and healthy notices.
impl Default for RulesList {
    /// Returns an empty list with all-good notices.
    fn default() -> Self {
        // `Vec::new()` starts an empty owned list of rule entries.
        return Self {
            entries: Vec::new(),
            notices: StatusNotices::all_good(),
            left_alone_count: 0,
        };
    }
}

/// What:
///     `RuleChoice` is one existing firewall rule found by words,
///     described by the fields the choice screen and deletion screen need.
/// Why:
///     Two rules with one name must be told apart before either changes,
///     and deleting one explains what changes.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type RuleChoice = {
///   action: Action;
///   direction: Direction;
///   networks: Networks;
///   address?: string;
///   local_port?: number;
///   remote_port?: number;
///   program_path?: WindowsPath;
///   came_with_windows: boolean;
/// };
/// ```
#[derive(Clone, Debug, Eq, PartialEq, Serialize, Deserialize)]
pub struct RuleChoice {
    /// Whether the rule allows or blocks traffic.
    pub action: Action,
    /// Whether traffic leaves this PC or arrives at it.
    pub direction: Direction,
    /// Which network profiles the rule covers.
    pub networks: Networks,
    /// The other-side address the rule limits,
    /// when it has one.
    pub address: Option<String>,
    /// This PC's incoming port for a visitors rule,
    /// when it has one;
    /// `u16` is the width of a Windows Firewall port,
    /// where `u32` would need narrowing.
    pub local_port: Option<u16>,
    /// The other side's outgoing port for a program rule,
    /// when it has one.
    pub remote_port: Option<u16>,
    /// The exact program file a program rule names.
    pub program_path: Option<WindowsPath>,
    /// Whether Windows itself made this rule.
    pub came_with_windows: bool,
}

/// What:
///     `RuleChoiceList` holds every rule matching some words and the rule name Windows shows.
/// Why:
///     The choice screen says how many rules are named by those words and lists them.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type RuleChoiceList = { name: string; choices: RuleChoice[]; left_alone_reasons: (LeftAloneReason | undefined)[]; folders_left_alone: LeftAloneFolder[] };
/// ```
#[derive(Clone, Debug, Eq, PartialEq, Serialize, Deserialize)]
pub struct RuleChoiceList {
    /// The rule name Windows gives,
    /// such as `File sharing`.
    pub name: String,
    /// The matching rules,
    /// in the order shown.
    pub choices: Vec<RuleChoice>,
    /// One optional left-alone reason per choice in the same order;
    /// a shorter list means those choices have none.
    #[serde(default)]
    pub left_alone_reasons: Vec<Option<LeftAloneReason>>,
    /// Older folders the take-over left alone that the words also matched.
    #[serde(default)]
    pub folders_left_alone: Vec<LeftAloneFolder>,
}

/// What:
///     `LeftAloneFolder` is one older folder rule the take-over left alone,
///     with the reason kind for its sentence.
/// Why:
///     Searching says why the folder stayed,
///     the same way it says why a rule stayed.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type LeftAloneFolder = { path: WindowsPath; reason: LeftAloneReason };
/// ```
#[derive(Clone, Debug, Eq, PartialEq, Serialize, Deserialize)]
pub struct LeftAloneFolder {
    /// The folder path the older rule watched.
    pub path: WindowsPath,
    /// Why the folder stayed as it was.
    pub reason: LeftAloneReason,
}

/// What:
///     `LeftAloneRuleRow` is one rule the take-over left alone,
///     described by what it does and its target.
/// Why:
///     The list shows a rule as everywhere else in wfwc,
///     never by the older program's inside name,
///     with the reason kind kept beside it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type LeftAloneRuleRow = { choice: RuleChoice; reason: LeftAloneReason };
/// ```
#[derive(Clone, Debug, Eq, PartialEq, Serialize, Deserialize)]
pub struct LeftAloneRuleRow {
    /// What the rule does and which program or port it covers.
    pub choice: RuleChoice,
    /// Why this wfwc left the rule as it was.
    pub reason: LeftAloneReason,
}

/// What:
///     `LeftAloneList` holds every rule and folder the take-over left alone.
/// Why:
///     `wfwc rules left alone` lists both in one screen and lets the person change or delete a rule.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type LeftAloneList = { rules: LeftAloneRuleRow[]; folders: LeftAloneFolder[] };
/// ```
#[derive(Clone, Debug, Eq, PartialEq, Serialize, Deserialize, Default)]
pub struct LeftAloneList {
    /// Older rules left alone that still exist in Windows.
    pub rules: Vec<LeftAloneRuleRow>,
    /// Older folders left alone.
    pub folders: Vec<LeftAloneFolder>,
}

/// What:
///     `RuleDeletion` is one rule chosen for deletion and the facts of what remains after it.
/// Why:
///     Deleting a rule names another rule that still lets the same visitors in,
///     whether home still can reach the port,
///     and whether the deleted program rule leaves the program able to use the internet.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type RuleDeletion = {
///   rule: RuleChoice;
///   home_still_reaches: boolean;
///   other_visitors_rule?: string;
///   other_allows_program?: string;
///   other_blocks_program?: string;
///   windows_allows_programs_out?: boolean;
/// };
/// ```
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct RuleDeletion {
    /// The rule that will be deleted.
    pub rule: RuleChoice,
    /// Whether another rule still lets the home network reach the same port.
    pub home_still_reaches: bool,
    /// Another rule that still lets the deleted rule's visitors in on that port,
    /// when one exists.
    pub other_visitors_rule: Option<String>,
    /// Another rule that still lets the deleted program use the internet,
    /// when one exists.
    pub other_allows_program: Option<String>,
    /// Another rule that still stops the deleted program,
    /// when one exists.
    pub other_blocks_program: Option<String>,
    /// Whether Windows lets programs out with no rule,
    /// or `None` when the Windows firewall state could not be read.
    pub windows_allows_programs_out: Option<bool>,
}

/// What:
///     The deciding-rule values re-exported through the values module.
/// Why:
///     Callers still import every screen value from the values module.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export { OtherRuleDecision, OtherRuleProgramDecision } from './other_rule_decisions.ts';
/// ```
pub use super::other_rule_decisions::{
    OtherRuleDecision,
    OtherRuleProgramDecision,
};

/// What:
///     `BlockedFolder` names the blocked folder a program sits in and how many others stay blocked.
/// Why:
///     Allowing one program inside a blocked folder says which folder and how many others stay blocked.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type BlockedFolder = { path: WindowsPath; other_programs_blocked: number };
/// ```
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct BlockedFolder {
    /// The folder rule that blocks this program's folder.
    pub path: WindowsPath,
    /// How many other programs in that folder stay blocked.
    pub other_programs_blocked: usize,
}

/// What:
///     `ProgramChange` is the value for allowing or blocking one program.
/// Why:
///     The confirmation shows the file name and full path,
///     any blocked folder around it,
///     its signer,
///     and the shared-host warning for `svchost.exe`.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type ProgramChange = {
///   action: Action;
///   program: ProgramMatch;
///   blocked_folder?: BlockedFolder;
///   blocking_rules: BlockingRule[];
/// };
/// ```
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct ProgramChange {
    /// Whether the change allows or blocks the program.
    pub action: Action,
    /// The one program file that changes.
    pub program: ProgramMatch,
    /// The blocked folder around the program,
    /// when allowing it inside a blocked folder.
    pub blocked_folder: Option<BlockedFolder>,
    /// What:
    ///     Every whole-program blocking rule the confirmation names and allowing deletes.
    /// Why:
    ///     Allowing a program lets it out when Windows or another program blocks it,
    ///     so the person reads each rule that goes before saying yes.
    pub blocking_rules: Vec<BlockingRule>,
}

/// What:
///     `FolderBlockRequest` is the value for blocking a whole folder.
/// Why:
///     The screen names the folder path and how many programs were found before the folder rule is added.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type FolderBlockRequest = { path: WindowsPath; program_count: number };
/// ```
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct FolderBlockRequest {
    /// The full folder path the change covers.
    pub path: WindowsPath,
    /// How many programs the folder walk found.
    pub program_count: usize,
    /// How many of those programs already have a decision of their own.
    pub programs_with_own_decision: usize,
}

/// What:
///     `OwnRuleChange` is the value for changing one of the person's own stored rules.
/// Why:
///     The change screen shows the rule's action,
///     target and duration before offering allow or block instead and a new duration.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type OwnRuleChange = { rule: Rule };
/// ```
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct OwnRuleChange {
    /// The stored rule the person chose to change.
    pub rule: Rule,
}

/// What:
///     `OtherRuleChange` is the value for changing a rule that came with Windows or another program.
/// Why:
///     The change screen shows the rule name and what it does before offering its changes.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type OtherRuleChange = { name: string; rule: RuleChoice };
/// ```
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct OtherRuleChange {
    /// The rule name Windows shows.
    pub name: String,
    /// The existing rule the person chose to change.
    pub rule: RuleChoice,
}

/// What:
///     `RuleChangeConfirmation` is the value for confirming a change to an existing firewall rule.
/// Why:
///     The question says what the rule will do after the change and what it did until now.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type RuleChangeConfirmation = { name: string; old: RuleChoice; new: RuleChoice };
/// ```
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct RuleChangeConfirmation {
    /// The rule name Windows shows.
    pub name: String,
    /// The rule as it is before the change.
    pub old: RuleChoice,
    /// The rule as it will be after the change.
    pub new: RuleChoice,
}

/// What:
///     `ExpiryChoice` is one duration offered when changing how long a rule lasts.
///     Its sibling is `Expiry`,
///     which also carries the exact Unix time or boot id a choice becomes when applied.
/// Why:
///     The fixed choice list has names of its own,
///     and the command loop maps its line number to one of these variants.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type ExpiryChoice = 'five_minutes' | 'one_hour' | 'twelve_hours'
///   | 'until_restart' | 'forever';
/// ```
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum ExpiryChoice {
    /// Lasts five minutes from now.
    FiveMinutes,
    /// Lasts one hour from now.
    OneHour,
    /// Lasts twelve hours from now.
    TwelveHours,
    /// Lasts until the PC restarts.
    UntilRestart,
    /// Lasts until the person changes it again.
    Forever,
}

/// The choices in the order the change-duration screen lists them.
impl ExpiryChoice {
    /// What:
    ///     `ExpiryChoice::ALL` lists the offered durations in the change-duration screen's order.
    /// Why:
    ///     The change-duration screen rows and the line-number meaning share this one order.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// static readonly ALL = ['five_minutes', 'one_hour', 'twelve_hours',
    ///   'until_restart', 'forever'] as const;
    /// ```
    // What: `&'static [Self]` is a borrowed slice of values living for the whole program,
    //       where `Vec<Self>` would own a growable list.
    // Why: The fixed choices never change, so a static slice needs no allocation.
    pub const ALL: &'static [Self] = &[
        Self::FiveMinutes,
        Self::OneHour,
        Self::TwelveHours,
        Self::UntilRestart,
        Self::Forever,
    ];
}

/// What:
///     `AudienceChoice` is one audience offered when changing who a rule is for.
///     Its sibling is `Networks`,
///     which names Windows profiles and an address without the spoken audience words.
/// Why:
///     The fixed audience list has its own order,
///     and the command loop maps its line number to one of these variants.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type AudienceChoice = 'home_network' | 'any_private_network' | 'everyone';
/// ```
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum AudienceChoice {
    /// People on this PC's home network.
    HomeNetwork,
    /// People on any private network.
    AnyPrivateNetwork,
    /// Everyone on every network.
    Everyone,
}

/// The choices in the order the change-audience screen lists them.
impl AudienceChoice {
    /// What:
    ///     `AudienceChoice::ALL` lists the offered audiences in the change-audience screen's order.
    /// Why:
    ///     The change-audience screen rows and the line-number meaning share this one order.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// static readonly ALL = ['home_network', 'any_private_network', 'everyone'] as const;
    /// ```
    pub const ALL: &'static [Self] = &[Self::HomeNetwork, Self::AnyPrivateNetwork, Self::Everyone];
}

/// What:
///     `UndoneChange` names the last change `wfwc undo` would take back.
///     Its variants are one per kind of change,
///     where a bare string could not say what returns.
/// Why:
///     The undo confirmation says what the earlier command did and what will be true after undoing it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type UndoneChange =
///   | { kind: 'program_allowed'; path: WindowsPath; restored_rule_names: string[] }
///   | { kind: 'program_blocked'; path: WindowsPath }
///   | { kind: 'folder_allowed'; path: WindowsPath }
///   | { kind: 'folder_blocked'; path: WindowsPath }
///   | { kind: 'port_opened'; port: number; restored_rule_name?: string }
///   | { kind: 'rule_deleted'; name?: string; rule: RuleChoice }
///   | { kind: 'rule_changed'; name?: string; rule: RuleChoice };
/// ```
#[derive(Clone, Debug, Eq, PartialEq, Serialize, Deserialize)]
pub enum UndoneChange {
    /// The last change allowed one program.
    ProgramAllowed {
        /// The program file that was allowed.
        path: WindowsPath,
        /// What:
        ///     Names of whole-program blocking rules that allowing deleted and undo brings back.
        /// Why:
        ///     The undo question says both that those rules return and what decision applied before.
        #[serde(default)]
        restored_rule_names: Vec<String>,
    },
    /// The last change blocked one program.
    ProgramBlocked {
        /// The program file that was blocked.
        path: WindowsPath,
    },
    /// The last change allowed a whole folder.
    FolderAllowed {
        /// The folder that was allowed.
        path: WindowsPath,
    },
    /// The last change blocked a whole folder.
    FolderBlocked {
        /// The folder that was blocked.
        path: WindowsPath,
    },
    /// The last change opened visitors on a port.
    PortOpened {
        /// The local port that was opened.
        port: u16,
        /// The rule name that comes back when the opening is undone,
        /// when one was deleted.
        restored_rule_name: Option<String>,
    },
    /// The last change deleted one existing firewall rule.
    RuleDeleted {
        /// The rule's name in Windows,
        /// or `None` for one of the person's own answers.
        #[serde(default)]
        name: Option<String>,
        /// The rule that comes back when the deletion is undone.
        rule: RuleChoice,
    },
    /// The last change changed one existing firewall rule.
    RuleChanged {
        /// The rule's name in Windows,
        /// or `None` for one of the person's own answers.
        #[serde(default)]
        name: Option<String>,
        /// The rule as it was before the change.
        rule: RuleChoice,
    },
}

/// What:
///     `UndoAfter` says what is true about the changed program or folder once undo removed the change.
///     Its siblings are `UndoneChange`,
///     which names the change itself,
///     and `RuleChoice`,
///     which describes a rule's fields without saying what happens after undo.
/// Why:
///     Undo must not guess the outcome from the kind of change alone:
///     an earlier decision may return,
///     nobody may have decided and Windows decides by its default,
///     or an older record may not say which.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type UndoAfter =
///   | { kind: 'earlier_decision'; action: Action; expiry: Expiry | null }
///   | { kind: 'nobody_decided'; windows_allows: boolean }
///   | { kind: 'other_rule_decides'; decisions: OtherRuleProgramDecision[] }
///   | { kind: 'port_visitors'; other_rule_name: string | null; rules_read_failed: boolean }
///   | { kind: 'not_recorded' };
/// ```
#[derive(Clone, Debug, Default, Eq, PartialEq, Serialize, Deserialize)]
#[serde(tag = "kind", rename_all = "snake_case")]
pub enum UndoAfter {
    /// What:
    ///     `EarlierDecision` says that one earlier decision of the person applies again.
    /// Why:
    ///     The sentence can name what came back and how long it lasts.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// { kind: 'earlier_decision'; action: Action; expiry: Expiry | null }
    /// ```
    EarlierDecision {
        /// What:
        ///     `action` is the allow or block decision that applies again.
        /// Why:
        ///     The sentence says whether the program is allowed or blocked again.
        ///
        /// In TS you'd write (pseudocode):
        /// ```ts
        /// action: Action
        /// ```
        action: Action,
        /// What:
        ///     `expiry` is how long that earlier answer lasts,
        ///     or `None` for a rule of Windows or another program that keeps no stored end.
        /// Why:
        ///     A stored answer restored after a changed duration makes the person read its length again,
        ///     while a foreign rule has no length to speak of.
        ///
        /// In TS you'd write (pseudocode):
        /// ```ts
        /// expiry: Expiry | null
        /// ```
        expiry: Option<Expiry>,
    },
    /// What:
    ///     `NobodyDecided` says that no decision covers the changed program or folder after undo,
    ///     and `windows_allows` says whether Windows lets such a program go out on this PC.
    /// Why:
    ///     The sentence must say what Windows does with a program nobody decided about,
    ///     which differs between PCs.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// { kind: 'nobody_decided'; windows_allows: boolean }
    /// ```
    NobodyDecided {
        /// What:
        ///     `windows_allows` is true when Windows lets a program out without a rule on this PC.
        /// Why:
        ///     Windows blocks outgoing programs by default on the PC that showed the untrue undo sentence,
        ///     while other PCs let them out.
        ///
        /// In TS you'd write (pseudocode):
        /// ```ts
        /// windows_allows: boolean
        /// ```
        windows_allows: bool,
    },
    /// What:
    ///     `OtherRuleDecides` says a rule of Windows or another program decides about the changed program
    ///     or about programs in the changed folder after undo.
    /// Why:
    ///     Undo names the rule that still blocks or lets the program out instead of claiming nobody decided or Windows' default.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// { kind: 'other_rule_decides'; decisions: OtherRuleProgramDecision[] }
    /// ```
    OtherRuleDecides {
        /// Each deciding rule with the program file it decides about.
        decisions: Vec<OtherRuleProgramDecision>,
    },
    /// What:
    ///     `PortVisitors` says what the command found about other rules that let visitors in on an undone port.
    /// Why:
    ///     Undoing an opened port turns visitors away only when no other rule still lets them in.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// { kind: 'port_visitors'; other_rule_name: string | null; rules_read_failed: boolean }
    /// ```
    PortVisitors {
        /// Another rule that still lets visitors in on the port,
        /// when one could be read.
        other_rule_name: Option<String>,
        /// Whether reading the other rules failed.
        rules_read_failed: bool,
    },
    /// What:
    ///     `NotRecorded` says that an older record of the last change does not carry what undo brings back.
    /// Why:
    ///     Such a record must still print a sentence true in every case instead of breaking undo.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// { kind: 'not_recorded' }
    /// ```
    #[default]
    NotRecorded,
}

/// What:
///     `UndoConfirmation` is the value for `wfwc undo` when there is a change to take back.
/// Why:
///     The screen says how long ago the change happened and what undoing it will do.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type UndoConfirmation = { changed_at_unix_seconds: number; change: UndoneChange; after: UndoAfter };
/// ```
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct UndoConfirmation {
    /// The Unix time when the last change happened;
    /// `i64` matches stored rule times,
    /// where `u32` could not name earlier times.
    pub changed_at_unix_seconds: i64,
    /// What:
    ///     `change` names the earlier command's kind and subject.
    /// Why:
    ///     The first sentence says what the person did and which program or folder it covered.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// change: UndoneChange
    /// ```
    pub change: UndoneChange,
    /// What:
    ///     `after` says what will be so once undo took the change back.
    /// Why:
    ///     The service knows the earlier decision and Windows' default,
    ///     so the screen never guesses the outcome from the change kind alone.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// after: UndoAfter
    /// ```
    pub after: UndoAfter,
}

/// What:
///     `BlockConflict` is a limited allow that a wider block hides in Windows.
/// Why:
///     The conflict screen says the program stays blocked and which blocked path wins over the allow.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type BlockConflict = { program: ProgramMatch; block: Rule; allow: Rule };
/// ```
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct BlockConflict {
    /// The program file the allowed and blocked rules were for.
    pub program: ProgramMatch,
    /// The wider block rule that wins in Windows.
    pub block: Rule,
    /// The limited allow rule that stays blocked.
    pub allow: Rule,
}

/// What:
///     `AnswerAlreadyHolds` is a change that would make no difference because the answer is already stored.
/// Why:
///     The screen says the program already has that answer and nothing was changed.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type AnswerAlreadyHolds = { action: Action; program: ProgramMatch };
/// ```
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct AnswerAlreadyHolds {
    /// The answer the person asked for.
    pub action: Action,
    /// The program that already has that answer.
    pub program: ProgramMatch,
}

/// What:
///     `OwnAnswerDeletion` is one decision the person made that a delete screen will forget:
///     a program decision,
///     a folder decision or a port decision.
/// Why:
///     Deleting one of the person's decisions says what happens to the program,
///     folder programs or port visitors after that decision is forgotten.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type OwnAnswerDeletion =
///   | { kind: 'program'; path: WindowsPath; programs_without_answer_may_use_internet: boolean | null;
///       wider_folder_action?: Action; deciding_rule?: OtherRuleDecision; other_rules_read_failed: boolean }
///   | { kind: 'folder'; path: WindowsPath; program_count: number;
///       programs_without_answer_may_use_internet: boolean | null; programs_with_own_decision: number;
///       other_rule_decisions: OtherRuleProgramDecision[]; other_rules_read_failed: boolean }
///   | { kind: 'port'; port: number; other_rule_name?: string; other_rules_read_failed: boolean };
/// ```
#[derive(Clone, Debug, Eq, PartialEq)]
pub enum OwnAnswerDeletion {
    /// Forgetting one program's decision.
    Program {
        /// The program file whose decision is forgotten.
        path: WindowsPath,
        /// Whether programs without a decision may use the internet on this PC,
        /// or `None` when that could not be read.
        programs_without_answer_may_use_internet: Option<bool>,
        /// The folder decision that counts again,
        /// when a wider folder decision takes over.
        wider_folder_action: Option<Action>,
        /// The rule of Windows or another program that decides after the deletion,
        /// when one does.
        deciding_rule: Option<OtherRuleDecision>,
        /// Whether reading other rules failed.
        other_rules_read_failed: bool,
    },
    /// Forgetting one folder's decision.
    Folder {
        /// The folder whose decision is forgotten.
        path: WindowsPath,
        /// How many programs the folder decision covers.
        program_count: usize,
        /// Whether programs without a decision may use the internet on this PC,
        /// or `None` when that could not be read.
        programs_without_answer_may_use_internet: Option<bool>,
        /// How many programs in the folder have a decision of their own.
        programs_with_own_decision: usize,
        /// Other rules that decide about programs in the folder without their own decision.
        other_rule_decisions: Vec<OtherRuleProgramDecision>,
        /// Whether reading other rules failed.
        other_rules_read_failed: bool,
    },
    /// Forgetting one port decision.
    Port {
        /// The incoming port the decision opened.
        port: u16,
        /// Another rule that still lets visitors in on this port,
        /// when one exists.
        other_rule_name: Option<String>,
        /// Whether reading the other rules failed.
        other_rules_read_failed: bool,
    },
}
