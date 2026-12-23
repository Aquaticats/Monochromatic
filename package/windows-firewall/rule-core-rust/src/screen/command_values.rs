//! What:
//!     The plain values the command screens take:
//!     the setup steps and what holds after setup,
//!     and one change to how long a stored answer lasts.
//! Why:
//!     Values in and words out keeps these screens free of files,
//!     Windows and clocks.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! export type { OwnDurationChange, SetupHolds, SetupPlan, SetupStep } from './command_values.ts';
//! ```

/// What:
///     `crate::file_fingerprint::FileFingerprint` is the checked bytes of the service program.
/// Why:
///     The raised part checks the wfwc-svc.exe it starts has the fingerprint the console saw.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { FileFingerprint } from '../file_fingerprint.ts';
/// ```
use crate::file_fingerprint::FileFingerprint;
/// What:
///     `crate::rule::{ Expiry, Rule }` are the stored answer and its expiry a duration change shows.
/// Why:
///     The duration confirmation names the rule and both its old and new expiry.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { Expiry, Rule } from '../rule.ts';
/// ```
use crate::rule::{
    Expiry,
    Rule,
};
/// What:
///     `crate::windows_path::WindowsPath` is one Windows path stored as text whose equality ignores letter case.
/// Why:
///     `SetupStep::PutPrograms`,
///     `ReplacePrograms` and `PutOnPath` carry the folder path setup names,
///     and `SetupHolds` carries the folder path it later checks.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { WindowsPath } from '../windows_path.ts';
/// ```
use crate::windows_path::WindowsPath;
/// What:
///     `serde::{ Deserialize, Serialize }` turn setup values into saved data and build them back.
/// Why:
///     Setup steps and what holds cross to the raised part as JSON data.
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
///     `SetupStep` is one thing `wfwc setup` will do or repair.
///     Its sibling is a bare string,
///     which could hold a path from outside and would need escaping at every use.
/// Why:
///     The setup screen lists only the steps that are wrong,
///     and the same values tell the Windows side what to do.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type SetupStep =
///   | { kind: 'put_programs'; folder: WindowsPath }
///   | { kind: 'replace_programs'; folder: WindowsPath }
///   | { kind: 'install_service' }
///   | { kind: 'start_service' }
///   | { kind: 'switch_on_recording' }
///   | { kind: 'put_on_path'; folder: WindowsPath }
///   | { kind: 'switch_on_firewall' }
///   | { kind: 'take_over_older'; plan: OlderTakeover }
///   | { kind: 'register_installed_app' };
/// ```
#[derive(Clone, Debug, Eq, PartialEq, Serialize, Deserialize)]
pub enum SetupStep {
    /// Copy the programs into the folder ordinary users cannot write to.
    PutPrograms {
        /// The install folder the programs go into.
        folder: WindowsPath,
    },
    /// Replace the programs in the folder ordinary users cannot write to,
    /// keeping every decision.
    ReplacePrograms {
        /// The install folder holding the older programs.
        folder: WindowsPath,
    },
    /// Install or repair the background service.
    InstallService,
    /// Start the background service.
    StartService,
    /// Switch on Windows' recording of refused connections.
    SwitchOnRecording,
    /// Put the install folder on the machine PATH.
    PutOnPath {
        /// The install folder added to PATH.
        folder: WindowsPath,
    },
    /// Switch Windows Firewall on for every network.
    SwitchOnFirewall,
    /// Take over the folders and programs of an older wfwc,
    /// carrying what the person saw so a changed plan can be refused.
    TakeOverOlder {
        /// The numbers and kept counts the person confirmed.
        plan: OlderTakeover,
        /// The bytes of the wfwc-svc.exe the console checked beside wfwc.
        service_fingerprint: FileFingerprint,
    },
    /// Finish putting the older version back after a cut-off take-over,
    /// carrying what the person saw so a changed plan can be refused.
    PutOlderBack {
        /// The numbers and putting-back field the person confirmed.
        plan: OlderTakeover,
        /// The bytes of the wfwc-svc.exe the console checked beside wfwc.
        service_fingerprint: FileFingerprint,
    },
    /// Put or repair wfwc's entry in Installed apps in Windows settings.
    RegisterInstalledApp,
}

/// What:
///     `OlderTakeover` is what takeover-plan reported and the offer screen showed:
///     the plan's counts,
///     whether it is trusted,
///     whether an older version was found,
///     and whether a take-over was begun and is half done.
/// Why:
///     The offer screen,
///     the setup step and the raised part all speak about the same plan.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type OlderTakeover = {
///   trusted: boolean; older: boolean; half_done: boolean; rolling_back: boolean;
///   problems: string[]; unreadable: string[];
///   folders: number; folder_answers: number; folders_kept: number;
///   single_programs: number; programs: number; old_rules: number; rules_kept: number;
/// };
/// ```
#[derive(Clone, Debug, Default, Eq, PartialEq, Serialize, Deserialize)]
pub struct OlderTakeover {
    /// Whether the older watch list and record passed the owner and rights check.
    pub trusted: bool,
    /// Whether an older wfwc installation was found.
    pub older: bool,
    /// Whether a recorded take-over was begun and has not finished.
    pub half_done: bool,
    /// Whether the older version is being put back after a take-over was cut off.
    pub rolling_back: bool,
    /// Whether the plan could not be read and its numbers are unknown.
    #[serde(default)]
    pub plan_unknown: bool,
    /// Why the plan was refused;
    /// empty when it is trusted.
    pub problems: Vec<String>,
    /// What could not be read while planning;
    /// empty when everything needed was read.
    pub unreadable: Vec<String>,
    /// How many folder rules the older watch list holds.
    pub folders: usize,
    /// How many folder rules become kept folder decisions.
    pub folder_answers: usize,
    /// How many older folder rules stay as they are because this build has no answer for them.
    pub folders_kept: usize,
    /// How many single-program decisions become kept program decisions.
    pub single_programs: usize,
    /// How many distinct program files the kept decisions cover.
    pub programs: usize,
    /// How many older Windows rules were found.
    pub old_rules: usize,
    /// How many older Windows rules stay as they are.
    pub rules_kept: usize,
}

/// What:
///     `Alert` is one problem a screen tells the person about,
///     either a refusal reason or something that could not be read.
///     Its sibling is one plain string,
///     which could carry internal words from the service into the screen.
/// Why:
///     The screen writes the words and advice itself,
///     and tests can name the alert a raw reason became.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type Alert =
///   | { kind: 'other_accounts_can_change' } | { kind: 'not_ordinary_file' }
///   | { kind: 'damaged_watch_list' } | { kind: 'untrusted_record' }
///   | { kind: 'another_service_program'; path: string }
///   | { kind: 'needs_administrator' } | { kind: 'cannot_read' }
///   | { kind: 'unknown' };
/// ```
#[derive(Clone, Debug, Eq, PartialEq)]
pub enum Alert {
    /// An ordinary account can change the older watch list.
    OtherAccountsCanChangeWatchList,
    /// An ordinary account can change the folder holding the older version's files.
    OtherAccountsCanChangeFolder,
    /// The older watch list is a link,
    /// junction or not an ordinary file.
    NotOrdinaryFileWatchList,
    /// The folder holding the older version's files is a link,
    /// junction or not an ordinary folder.
    NotOrdinaryFileFolder,
    /// The older folder list is damaged or from a version this build cannot read.
    DamagedWatchList,
    /// The record of an unfinished take-over failed its owner or rights check.
    UntrustedRecord,
    /// The record of an unfinished take-over is a link or not an ordinary file.
    NotOrdinaryFileRecord,
    /// The wfwc service runs a program that is not wfwc.
    AnotherServiceProgram {
        /// The program path the service runs.
        path: String,
    },
    /// Reading needs an administrator,
    /// with the path that was refused when one was named.
    NeedsAdministrator {
        /// The file or folder Windows refused to read,
        /// or empty when none was named.
        path: String,
    },
    /// A part of what the older version keeps could not be read,
    /// with its path when one was named.
    CannotRead {
        /// The file or folder that could not be read,
        /// or empty when none was named.
        path: String,
    },
    /// A problem that matches none of the named kinds,
    /// still reported in plain words.
    Unknown,
}

/// What:
///     `SetupPlan` is the ordered list of setup steps that are still needed.
/// Why:
///     An empty plan means everything already holds,
///     and a non-empty one is shown and confirmed once.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type SetupPlan = { steps: SetupStep[] };
/// ```
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct SetupPlan {
    /// The steps to do or repair,
    /// in the order they run.
    pub steps: Vec<SetupStep>,
}

/// What:
///     `SetupHolds` is what is true after setup ran.
/// Why:
///     The last lines of `wfwc setup` say what holds and what does not.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type SetupHolds = {
///   folder: WindowsPath; programs_present: boolean; service_installed: boolean;
///   service_running: boolean; recording: boolean; on_path: boolean;
///   firewall_on: boolean; firewall_kept_off_by_policy: boolean;
///   firewall_on_networks: string; firewall_kept_off_networks: string;
///   adopted_decisions: number;
/// };
/// ```
#[derive(Clone, Debug, Eq, PartialEq, Serialize, Deserialize)]
pub struct SetupHolds {
    /// The install folder the programs belong in.
    pub folder: WindowsPath,
    /// Whether both programs sit in the install folder.
    pub programs_present: bool,
    /// Whether the background service is installed.
    pub service_installed: bool,
    /// Whether the background service is running.
    pub service_running: bool,
    /// Whether Windows records refused connections.
    pub recording: bool,
    /// Whether the install folder is on the machine PATH.
    pub on_path: bool,
    /// Whether Windows Firewall is on for all three network profiles.
    pub firewall_on: bool,
    /// Whether a policy of whoever manages this PC keeps any firewall profile off.
    pub firewall_kept_off_by_policy: bool,
    /// The network profiles whose firewall is on,
    /// as one plain phrase.
    #[serde(default)]
    pub firewall_on_networks: String,
    /// The network profiles whose firewall owner policy keeps off,
    /// as one plain phrase.
    #[serde(default)]
    pub firewall_kept_off_networks: String,
    /// How many decisions kept from a removal setup gave back to the service.
    #[serde(default)]
    pub adopted_decisions: usize,
}

/// What:
///     `OwnDurationChange` is one of the person's own stored answers with a new duration.
/// Why:
///     Changing how long an answer lasts asks once,
///     naming the rule and both its old and its new duration.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type OwnDurationChange = { rule: Rule; new_expiry: Expiry };
/// ```
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct OwnDurationChange {
    /// The stored answer whose duration changes.
    pub rule: Rule,
    /// The duration the answer will have after the change.
    pub new_expiry: Expiry,
}
/// What:
///     `DoctorResult` is one of the three ends of a doctor check.
/// Why:
///     Could not check is never shown as fine,
///     and each result decides the exit code.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type DoctorResult = 'fine' | 'trouble' | 'could_not_check';
/// ```
#[derive(Clone, Copy, Debug, Eq, PartialEq, Serialize, Deserialize)]
pub enum DoctorResult {
    /// The check passed.
    Fine,
    /// The check found trouble.
    Trouble,
    /// The check could not be made,
    /// with the reason in the same line.
    CouldNotCheck,
}

/// What:
///     `DoctorCheck` is one check line with its reason and any lines under it.
/// Why:
///     Doctor always prints every check in the same order with its name and result.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type DoctorCheck = { name: string; result: DoctorResult; reason: string; details: string[] };
/// ```
#[derive(Clone, Debug, Eq, PartialEq, Serialize, Deserialize)]
pub struct DoctorCheck {
    /// The check's plain name.
    pub name: String,
    /// Fine,
    /// trouble,
    /// or could not check.
    pub result: DoctorResult,
    /// What was found,
    /// in one plain sentence fragment after the result.
    pub reason: String,
    /// What trouble means and which command mends it,
    /// or further names.
    pub details: Vec<String>,
    /// The exact command that mends it,
    /// when one exists.
    pub mend_command: Option<String>,
}

/// What:
///     `DoctorReport` is every check and the closing sentence.
/// Why:
///     The doctor screen takes this one value.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type DoctorReport = { checks: DoctorCheck[]; last_line: string };
/// ```
#[derive(Clone, Debug, Default, Eq, PartialEq)]
pub struct DoctorReport {
    /// Every check in the fixed order.
    pub checks: Vec<DoctorCheck>,
    /// One sentence on how the PC stands.
    pub last_line: String,
}
