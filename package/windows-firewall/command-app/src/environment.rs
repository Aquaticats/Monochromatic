//! What:
//!     The trait every command uses to reach the machine and the wfwc service.
//! Why:
//!     The commands decide and write screens against this trait,
//!     while the real Windows host and the Linux test fake both implement it.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! export interface Environment { ... }
//! export type ChangeAnswer = ...;
//! ```

/// What:
///     `serde::{ Deserialize, Serialize }` turn change requests and answers into JSON.
/// Why:
///     The raised part receives a confirmed change as data and returns its answer as data.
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
///     `crate::saved::SavedRulesList` is the rules list last shown to this person.
/// Why:
///     A typed number after `wfwc rules` picks the line this person last saw.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { SavedRulesList } from './saved.ts';
/// ```
use crate::saved::SavedRulesList;
/// What:
///     `crate::setup_plan::SetupState` is what setup found wrong before it planned.
/// Why:
///     The environment observes the machine and the pure planner decides the steps.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { SetupState } from './setup_plan.ts';
/// ```
use crate::setup_plan::SetupState;
/// What:
///     `crate::takeover_plan::TakeoverPlan` is the report of what taking an older wfwc over would do.
/// Why:
///     The commands read it before offering to take the older version's place.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { TakeoverPlan } from './takeover_plan.ts';
/// ```
use crate::takeover_plan::TakeoverPlan;
/// What:
///     `crate::uninstall_types::{ UninstallInventory, UninstallOutcome }` are the removal values.
/// Why:
///     The trait carries removal observation and outcome through the same boundary as every command.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { UninstallInventory, UninstallOutcome } from './uninstall_types.ts';
/// ```
use crate::uninstall_types::{
    UninstallInventory,
    UninstallOutcome,
};
/// What:
///     `wfwc_rule_core::PortProtocol` is the TCP or UDP protocol of a port the command asks about.
/// Why:
///     The waiting-program read asks the service for the exact port and protocol.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { PortProtocol } from 'wfwc_rule_core';
/// ```
use wfwc_rule_core::PortProtocol;
/// What:
///     `wfwc_rule_core::RefusedProgram` is one refused program line the person last saw.
/// Why:
///     The last shown list saved per person and the stopped list carry these refused programs.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { RefusedProgram } from 'wfwc_rule_core';
/// ```
use wfwc_rule_core::RefusedProgram;
/// What:
///     `wfwc_rule_core::ResolvedWord` is the result of resolving one typed word:
///     a program,
///     a folder,
///     choices,
///     suggestions,
///     or one reason it matched nothing.
/// Why:
///     The service's word lookup returns this value and the trait passes it to the commands.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { ResolvedWord } from 'wfwc_rule_core';
/// ```
use wfwc_rule_core::ResolvedWord;
/// What:
///     `wfwc_rule_core::screen::WaitingProgram` is what waits for visitors on a port:
///     a named program with its services,
///     or an unnamed listener.
/// Why:
///     The trait returns it from the waiting-program read so the command can tell a named program from an unnamed one.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { WaitingProgram } from 'wfwc_rule_core';
/// ```
use wfwc_rule_core::screen::WaitingProgram;
/// What:
///     `wfwc_rule_core::screen::{ SetupHolds, SetupStep, TakeoverFailureReport }` are what holds after setup,
///     one confirmed setup step and the failure report of a take-over.
/// Why:
///     The setup outcome and the raised setup call carry these plain values.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { SetupHolds, SetupStep, TakeoverFailureReport } from 'wfwc_rule_core';
/// ```
use wfwc_rule_core::screen::{
    OlderTakeover,
    SetupHolds,
    SetupStep,
    TakeoverFailureReport,
};
/// What:
///     `wfwc_rule_core::{ FileFingerprint, Rule, WindowsPath }` are the fingerprint,
///     stored answer and path values the commands exchange.
/// Why:
///     Commands build answers and take-over plans through the rule core's own types.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { FileFingerprint, Rule, WindowsPath } from 'wfwc_rule_core';
/// ```
use wfwc_rule_core::{
    FileFingerprint,
    Rule,
    WindowsPath,
};
/// What:
///     `wfwc_service_messages::{ AnswersView, OtherRule, SeenTarget, ServiceStateView, StoppedView, TakeoverKeptView }`
///     are the service's answer list,
///     one other rule,
///     the fact a change was shown as,
///     the service state,
///     the stopped list and what a take-over left alone.
/// Why:
///     The environment trait passes these plain service values between the service and the commands.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { AnswersView, OtherRule, SeenTarget, ServiceStateView, StoppedView, TakeoverKeptView } from 'wfwc_service_messages';
/// ```
use wfwc_service_messages::{
    AnswersView,
    OtherRule,
    SeenTarget,
    ServiceStateView,
    StoppedView,
    TakeoverKeptView,
};

/// What:
///     `ReadAnswer<T>` is a read reply from the service:
///     a value,
///     a plain refusal,
///     or no answer at all.
///     Its sibling is a bare `Option<T>`,
///     which would not keep what the service said.
/// Why:
///     The commands show a rejection's message and a missing service differently.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type ReadAnswer<T> = { kind: 'value'; value: T } | { kind: 'refused'; reason: string }
///   | { kind: 'still_working' } | { kind: 'no_answer' };
/// ```
#[derive(Clone, Debug, Eq, PartialEq)]
pub enum ReadAnswer<T> {
    /// The service answered with the requested value.
    Value(
        /// The answer value the service sent.
        T,
    ),
    /// The service refused the request with a plain reason.
    Refused(
        /// What the service said.
        String,
    ),
    /// The service took the request and is still working on it.
    StillWorking,
    /// The service could not be reached or did not answer.
    NoAnswer,
}

/// What:
///     `ChangeAnswer` is every result of a confirmed change after the raised part ran.
///     Its sibling is `reply::Reply`,
///     which also carries read replies the commands never expect here.
/// Why:
///     The command loop shows one screen for each outcome,
///     including Windows' permission window being answered No.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type ChangeAnswer =
///   | { kind: 'changed'; undo_remaining_seconds: number; conflicts: RuleConflictNotice[] }
///   | { kind: 'not_as_seen'; detail: string }
///   | { kind: 'refused'; reason: string } | { kind: 'still_working' }
///   | { kind: 'outcome_unknown'; message: string }
///   | { kind: 'undone' } | { kind: 'nothing_to_undo' } | { kind: 'undo_too_late' }
///   | { kind: 'no_answer' } | { kind: 'permission_denied' };
/// ```
#[derive(Clone, Debug, Eq, PartialEq, Serialize, Deserialize)]
#[serde(tag = "kind", rename_all = "snake_case")]
pub enum ChangeAnswer {
    /// The change was made.
    Changed {
        /// Seconds left to take the change back.
        undo_remaining_seconds: u64,
        /// Blocks that win over an allow made or kept by this change.
        conflicts: Vec<wfwc_service_messages::RuleConflictNotice>,
    },
    /// The thing the person saw is no longer so and nothing changed.
    NotAsSeen {
        /// What differed.
        detail: String,
    },
    /// The service or Windows refused the change.
    Refused {
        /// What was refused.
        reason: String,
    },
    /// The service took the change and is still working on it.
    StillWorking,
    /// The change was sent and its outcome is not known.
    OutcomeUnknown {
        /// What may have happened and where to look.
        message: String,
    },
    /// The last change was taken back.
    Undone,
    /// There was no change to take back.
    NothingToUndo,
    /// The last change is older than its one-minute window.
    UndoTooLate,
    /// The service could not be reached or did not answer.
    NoAnswer,
    /// Windows' permission window was answered No.
    PermissionDenied,
}

/// What:
///     `ConfirmedChange` is a change the person confirmed with `y` or `--yes`,
///     ready to hand to the service as data.
///     Its sibling is a command line built from text,
///     which could be altered between confirmation and applying.
/// Why:
///     The raised part receives exactly the confirmed change as structured data.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type ConfirmedChange =
///   | { kind: 'put_answer'; seen: SeenTarget; answer: Rule }
///   | { kind: 'put_answer_over_rules'; seen: SeenTarget; answer: Rule; blocking_rules: OtherRule[] }
///   | { kind: 'delete_answer'; seen: Rule }
///   | { kind: 'change_answer'; seen: Rule; replacement: Rule }
///   | { kind: 'open_port'; seen: SeenTarget; answer: Rule; blocking_rule: OtherRule | null }
///   | { kind: 'delete_other_rule'; seen: OtherRule }
///   | { kind: 'change_other_rule'; seen: OtherRule; replacement: OtherRule }
///   | { kind: 'undo' };
/// ```
#[derive(Clone, Debug, Eq, PartialEq, Serialize, Deserialize)]
#[serde(tag = "kind", rename_all = "snake_case")]
pub enum ConfirmedChange {
    /// Store a program,
    /// folder or port answer.
    PutAnswer {
        /// The fact the person saw before choosing.
        seen: SeenTarget,
        /// The answer to store.
        answer: Rule,
    },
    /// Put a program answer and delete every named blocking rule as one change.
    PutAnswerOverRules {
        /// The program fact the person saw before choosing.
        seen: SeenTarget,
        /// The answer to store.
        answer: Rule,
        /// Every blocking rule the confirmation named,
        /// with all its properties.
        blocking_rules: Vec<OtherRule>,
    },
    /// Delete one stored answer.
    DeleteAnswer {
        /// The exact stored answer the person saw.
        seen: Rule,
    },
    /// Change one stored answer.
    ChangeAnswer {
        /// The exact stored answer the person saw.
        seen: Rule,
        /// The answer that replaces it.
        replacement: Rule,
    },
    /// Open a visitors port,
    /// deleting a blocking rule of Windows or another program when one was named.
    OpenPort {
        /// The port the person saw.
        seen: SeenTarget,
        /// The visitors answer to store.
        answer: Rule,
        /// The blocking rule the confirmation named,
        /// when one turns visitors away.
        blocking_rule: Option<Box<OtherRule>>,
    },
    /// Delete one rule made by Windows or another program.
    DeleteOtherRule {
        /// Every property of the rule the person saw.
        seen: OtherRule,
    },
    /// Change one rule made by Windows or another program.
    ChangeOtherRule {
        /// Every property of the rule the person saw.
        seen: OtherRule,
        /// Every property of the replacement rule.
        replacement: Box<OtherRule>,
    },
    /// Take back the last person's change,
    /// naming when the person typed `wfwc undo` and which change was shown.
    Undo {
        /// The Unix second when the person typed `wfwc undo`.
        asked_at_unix_seconds: i64,
        /// The service's moment of the change shown to the person.
        seen_made_at_unix_seconds: i64,
    },
}

/// What:
///     `PlacePresence` says whether a decided program or folder is there,
///     gone,
///     or on a drive that is not plugged in.
/// Why:
///     Doctor tells what was uninstalled or moved from an unplugged drive whose rules are harmless.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type PlacePresence = 'present' | 'missing' | 'drive_not_there';
/// ```
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum PlacePresence {
    /// It is there now.
    Present,
    /// It is not there and its drive is.
    Missing,
    /// Its drive is not plugged in.
    DriveNotThere,
}

/// What:
///     `FirewallReport` is what the PC's Windows Firewall says about the network it is on.
/// Why:
///     Every command must say plainly when nothing decided in wfwc has any effect,
///     and answers must say what happens to programs no rule speaks about.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type FirewallReport = { off_networks: string[]; all_networks_off: boolean; active_network_off: boolean; kept_off_by_policy: boolean; outbound_allows_without_rule: boolean; local_rules_overruled: boolean; this_network: ThisNetwork };
/// ```
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct FirewallReport {
    /// Every network profile whose firewall is off,
    /// active or not.
    pub off_networks: Vec<String>,
    /// Whether all three network profiles have their firewall off.
    /// A plain sentence names no profile when all three are off.
    pub all_networks_off: bool,
    /// Whether a network this PC is on now has its firewall off.
    pub active_network_off: bool,
    /// Whether a policy of whoever manages this PC keeps the firewall off.
    pub kept_off_by_policy: bool,
    /// Whether Windows lets a program out when no rule speaks against it.
    pub outbound_allows_without_rule: bool,
    /// Whether a policy of whoever manages this PC overrules local rules.
    pub local_rules_overruled: bool,
    /// What Windows takes the network for that this PC is on now.
    pub this_network: wfwc_rule_core::screen::ThisNetwork,
}

/// Building the healthy default report used by tests and before reading.
impl Default for FirewallReport {
    /// Returns a report with the firewall on and outgoing traffic allowed without a rule.
    fn default() -> Self {
        return Self {
            off_networks: Vec::new(),
            all_networks_off: false,
            active_network_off: false,
            kept_off_by_policy: false,
            outbound_allows_without_rule: true,
            local_rules_overruled: false,
            this_network: wfwc_rule_core::screen::ThisNetwork::Home,
        };
    }
}

/// What:
///     `SetupOutcome` is what setup reported after the raised part ran:
///     what holds,
///     permission refused,
///     a plain failure,
///     or how the take-over ended.
///     Its sibling is a bare `SetupHolds`,
///     which would lose a failed or refused take-over.
/// Why:
///     A cancelled permission window and each take-over ending get their own screen.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type SetupOutcome =
///   | { kind: 'done'; holds: SetupHolds }
///   | { kind: 'permission_denied' }
///   | { kind: 'failed'; message: string }
///   | { kind: 'takeover_plan_changed' }
///   | { kind: 'takeover_service_changed' }
///   | { kind: 'takeover_interrupted' }
///   | { kind: 'takeover_put_back'; older: OlderVersionState }
///   | { kind: 'takeover_put_back_failed'; older: OlderVersionState; old_was_running: boolean }
///   | { kind: 'takeover_failed'; report: TakeoverFailureReport };
/// ```
#[derive(Clone, Debug, Eq, PartialEq)]
pub enum SetupOutcome {
    /// Setup ran and reported what holds.
    Done(
        /// What is true after setup ran.
        SetupHolds,
    ),
    /// Setup ran,
    /// including a take-over whose plan was learned after it finished.
    TakeoverDone {
        /// What is true after setup ran.
        holds: SetupHolds,
        /// The real plan the raised part read when the offer knew no numbers.
        plan: OlderTakeover,
    },
    /// Windows' permission window was answered No.
    PermissionDenied,
    /// A step failed before setup could report holds.
    Failed(
        /// What failed.
        String,
    ),
    /// The raised part read a take-over plan that is not the one the person saw.
    TakeoverPlanChanged,
    /// The raised part found the service program is not the one the console checked.
    TakeoverServiceChanged,
    /// The raised part or the service stopped before saying whether the take-over finished.
    TakeoverInterrupted,
    /// Putting the older version back finished,
    /// with what looking up the older version found.
    TakeoverPutBack {
        /// What looking up the older version found.
        older: wfwc_rule_core::screen::OlderVersionState,
    },
    /// Putting the older version back finished but it is not as it was before the take-over.
    TakeoverPutBackFailed {
        /// What looking up the older version found.
        older: wfwc_rule_core::screen::OlderVersionState,
        /// Whether the old service ran before the take-over.
        old_was_running: bool,
    },
    /// The service declined confirmation and changed nothing.
    TakeoverDeclined,
    /// The service ended without saying how the take-over ended.
    TakeoverUnknownEnding {
        /// What looking up the older version found.
        older: wfwc_rule_core::screen::OlderVersionState,
    },
    /// The take-over failed and reported what failed and how the older version stands.
    TakeoverFailed {
        /// What failed and what the older-version lookup found.
        report: TakeoverFailureReport,
    },
}

/// What:
///     `ProgramDescription` is the product name and signer read from one program file.
/// Why:
///     The stopped list and confirmation screens show the product name and signer.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type ProgramDescription = { product_name: string | null; signer: string | null };
/// ```
#[derive(Clone, Debug, Default, Eq, PartialEq)]
pub struct ProgramDescription {
    /// The product name the file has,
    /// or `None` when it has none.
    pub product_name: Option<String>,
    /// The valid signing company,
    /// or `None` when unsigned.
    pub signer: Option<String>,
}

/// What:
///     `FolderProgram` is one program file found under a folder:
///     the path as found and the real path links resolve to.
/// Why:
///     Windows rules name a program by its real path,
///     while a folder decision and its screens name the path as found.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type FolderProgram = { path: WindowsPath; realPath: WindowsPath };
/// ```
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct FolderProgram {
    /// The path as found under the folder.
    pub path: WindowsPath,
    /// The real path links resolve to,
    /// which Windows firewall rules name.
    pub real_path: WindowsPath,
}

/// What:
///     `Environment` is everything a command needs from the machine:
///     the terminal,
///     saved per-person files,
///     Windows facts,
///     the wfwc service and the raised change path.
/// Why:
///     Commands take one trait so every command is tested on Linux with a fake.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// interface Environment { isTerminal(): boolean; ... performChange(change: ConfirmedChange): ChangeAnswer; }
/// ```
pub trait Environment {
    /// Whether standard input and output are an interactive terminal.
    fn is_terminal(&self) -> bool;
    /// The terminal width in columns.
    fn width(&self) -> usize;
    /// Whether colour should be written.
    fn color(&self) -> bool;
    /// Whether this process already has raised administrator rights.
    fn is_elevated(&self) -> bool;
    /// The current Unix time in seconds.
    fn now_unix_seconds(&mut self) -> i64;
    /// Writes exact text to the person's output.
    fn write_text(
        &mut self,
        text: &str,
    );
    /// Reads one answer line,
    /// or `None` at end of input.
    fn read_answer(&mut self) -> Option<String>;
    /// Loads the refused list last shown to this person.
    fn load_last_shown(&mut self) -> Vec<RefusedProgram>;
    /// Saves the refused list last shown to this person.
    fn save_last_shown(
        &mut self,
        list: &[RefusedProgram],
    );
    /// Loads the rules list last shown to this person.
    fn load_rules_list(&mut self) -> Option<SavedRulesList>;
    /// Saves the rules list last shown to this person.
    fn save_rules_list(
        &mut self,
        list: &SavedRulesList,
    );
    /// Reads the product name and valid signer of one program file.
    fn describe_program(
        &mut self,
        path: &WindowsPath,
    ) -> ProgramDescription;
    /// Resolves the links of one program path to the real path Windows firewall rules name,
    /// falling back to the same path when it cannot be resolved.
    fn program_real_path(
        &mut self,
        path: &WindowsPath,
    ) -> WindowsPath;
    /// Lists the `.exe` programs under one folder with their real paths,
    /// saying it is still searching when the walk takes long.
    fn folder_programs(
        &mut self,
        path: &WindowsPath,
    ) -> Result<Vec<FolderProgram>, String>;
    /// Finds out whether a folder is a link and whether Windows itself is in it.
    fn what_a_folder_is(
        &mut self,
        path: &WindowsPath,
    ) -> wfwc_rule_core::screen::WhatAFolderIs;
    /// Reads what waits for visitors on one local port and protocol,
    /// or with no answer when the service reply did not arrive.
    fn waiting_program(
        &mut self,
        port: u16,
        protocol: PortProtocol,
    ) -> ReadAnswer<WaitingProgram>;
    /// Reads every rule of Windows and other programs.
    fn all_other_rules(&mut self) -> Result<Vec<OtherRule>, String>;
    /// Makes a fresh answer id for a new stored answer.
    fn new_rule_id(&mut self) -> String;
    /// The current Windows BootId for answers that last until restart.
    fn current_boot_id(&mut self) -> u32;
    /// Shows the still-searching screen with how many programs were found so far.
    fn show_still_searching(
        &mut self,
        found: u32,
    );
    /// Reads the firewall state for the networks this PC is on.
    fn firewall_report(&mut self) -> Result<FirewallReport, String>;
    /// Finds a program by the word typed in the folder list PATH names,
    /// the way a terminal does.
    fn find_program_on_path(
        &mut self,
        word: &str,
    ) -> Option<wfwc_rule_core::ProgramMatch>;
    /// Says whether one decided program or folder is there,
    /// missing,
    /// or on a drive that is not plugged in.
    fn place_presence(
        &mut self,
        path: &WindowsPath,
    ) -> PlacePresence;
    /// Says whether ordinary users cannot change the programs in the install folder.
    fn install_folder_protected(&mut self) -> Result<bool, String>;

    /// Applies one confirmed change through the raised part and the service.
    fn perform_change(
        &mut self,
        change: &ConfirmedChange,
    ) -> ChangeAnswer;
    /// The folder the programs belong in under Program Files.
    fn install_folder(&mut self) -> WindowsPath;
    /// The full path of the running wfwc program the person started.
    fn program_path(&self) -> String;
    /// Reads what is wrong with the setup on this PC.
    fn inspect_setup(&mut self) -> Result<SetupState, String>;
    /// Reads what taking over an older wfwc would keep and leave alone.
    fn takeover_plan(&mut self) -> Result<TakeoverPlan, String>;
    /// Reads the fingerprint of the wfwc-svc.exe beside wfwc that the raised part will start.
    fn takeover_service_fingerprint(&mut self) -> Result<FileFingerprint, String>;
    /// Runs the confirmed setup steps,
    /// through the raised part when needed,
    /// and returns what holds after or how the take-over ended.
    fn perform_setup(
        &mut self,
        steps: &[SetupStep],
    ) -> SetupOutcome;
    /// Closes a raised part left waiting after setup,
    /// with no further change.
    fn finish_setup(&mut self);
    /// Says whether a raised part from setup is waiting,
    /// so the next change opens no window.
    fn raised_change_ready(&self) -> bool;
    /// Reads the service state and recording state.
    fn service_state(&mut self) -> ReadAnswer<ServiceStateView>;
    /// Reads today's stopped list.
    fn service_stopped(&mut self) -> ReadAnswer<StoppedView>;
    /// Reads the stored answers with remaining times and folder counts.
    fn service_answers(&mut self) -> ReadAnswer<AnswersView>;
    /// Resolves one typed word using the service's sources and the given last shown list.
    fn service_resolve(
        &mut self,
        word: &str,
        last_shown: Vec<RefusedProgram>,
    ) -> ReadAnswer<ResolvedWord>;
    /// Reads the older rules and folders the take-over left alone from the service.
    fn service_takeover_kept(&mut self) -> ReadAnswer<TakeoverKeptView>;
    /// Counts stored decisions and sees whether anything of wfwc is on this PC.
    fn uninstall_inventory(&mut self) -> Result<UninstallInventory, String>;
    /// Removes wfwc and its service through the raised part and reports what stayed and went.
    fn perform_uninstall(
        &mut self,
        keep_decisions: bool,
    ) -> UninstallOutcome;
    /// Says whether an earlier removal stopped before finishing.
    fn uninstall_in_progress(&mut self) -> bool;
    /// Says whether wfwc is listed in Installed apps in Windows settings.
    fn install_entry_present(&mut self) -> Result<bool, String>;
    /// Forgets the state wfwc kept in this person's own folder.
    fn remove_person_state(&mut self);
}
