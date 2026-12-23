//! What:
//!     The Windows implementation of the commands' `Environment` trait.
//! Why:
//!     The same command dispatcher runs on Windows against this host and on Linux against a fake.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! export class WindowsHost implements Environment { ... }
//! ```

/// What:
///     `crate::environment::{ ChangeAnswer, ConfirmedChange, Environment, ProgramDescription, ReadAnswer, SetupOutcome }`
///     are the host trait and plain answer kinds.
/// Why:
///     This struct implements that one trait.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { ... } from '../environment.ts';
/// ```
use crate::environment::{
    ChangeAnswer,
    ConfirmedChange,
    Environment,
    ProgramDescription,
    ReadAnswer,
    SetupOutcome,
};
/// What:
///     `crate::saved::{ PersonState, SavedRulesList }` are the per-person saved values.
/// Why:
///     The Windows host keeps this person's shown lists in memory.
use crate::saved::{
    PersonState,
    SavedRulesList,
};
/// What:
///     `crate::uninstall_types::{ UninstallInventory, UninstallOutcome }` are the removal values.
/// Why:
///     The host fills and returns these values for `wfwc uninstall`.
use crate::uninstall_types::{
    UninstallInventory,
    UninstallOutcome,
};
/// What:
///     `crate::win::host_state::{ load_person_state, other_rule_from_firewall, save_person_state }`
///     read and write this person's state and copy other rules.
/// Why:
///     The host stores state in one small file and copies rules into the message shape.
use crate::win::host_state::{
    load_person_state,
    other_rule_from_firewall,
    save_person_state,
};
/// What:
///     `crate::win::{ console, elevation, pipe_client, setup }` are the Windows helpers this host drives.
/// Why:
///     Terminal,
///     pipes,
///     elevation and setup each live in their own Windows file.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { console, elevation, pipeClient, setup } from './index.ts';
/// ```
use crate::win::{
    console,
    elevation,
    pipe_client,
    setup as windows_setup,
};
/// What:
///     This import brings the names below into this file.
/// Why:
///     The file uses those names directly.
use wfwc_rule_core::screen::SetupStep;
/// What:
///     `wfwc_rule_core::{ LookupInput, ProgramMatch, ProgramSource, RefusedProgram, ResolvedWord, SetupStep, WindowsPath }`
///     are the lookup and setup values the host passes on.
/// Why:
///     The host fills these shared values from the Windows side.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { ... } from 'wfwc_rule_core';
/// ```
use wfwc_rule_core::{
    ProgramMatch,
    RefusedProgram,
    ResolvedWord,
    WindowsPath,
};
/// What:
///     `wfwc_service_messages::{ AnswersView, OtherRule, Reply, Request, SeenTarget, ServiceStateView, StoppedView }`
///     are the service values the host reads and sends.
/// Why:
///     The host maps service replies into the commands' answer kinds.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { ... } from 'wfwc_service_messages';
/// ```
use wfwc_service_messages::{
    AnswersView,
    OtherRule,
    Reply,
    Request,
    ServiceStateView,
    StoppedView,
    TakeoverKeptView,
};
/// What:
///     `wfwc_windows_access::{ FirewallRule, boot_id, firewall_rules, now_unix_seconds }`
///     read Windows firewall rules and the clock.
/// Why:
///     Windows access lives in its own crate with its own Linux and Windows tests.
use wfwc_windows_access::{
    FirewallRule,
    boot_id,
    firewall_rules,
    now_unix_seconds,
};

/// What:
///     `WindowsHost` holds this person's saved state and answers Windows calls for the commands.
/// Why:
///     One value implements the environment trait for the whole Windows program.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// class WindowsHost implements Environment { state: PersonState; ruleCounter: number; }
/// ```
pub struct WindowsHost {
    /// The saved per-person state loaded at start.
    state: PersonState,
    /// A counter that keeps fresh answer ids unique within this process.
    rule_counter: u64,
    /// The raised part still running after setup,
    /// waiting for the change confirmed next.
    setup_session: Option<elevation::RaisedSetup>,
}

/// What:
///     `new_host` loads this person's saved state.
/// Why:
///     Every command starts from the list and last change this person saved.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// static new(): WindowsHost
/// ```
impl WindowsHost {
    /// What:
    ///     `new` builds the Windows host with this person's saved state.
    /// Why:
    ///     The program entry point needs one value implementing the environment trait.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// static new(): WindowsHost { return new WindowsHost(loadPersonState()); }
    /// ```
    pub fn new() -> Self {
        return Self {
            state: load_person_state(),
            rule_counter: 0,
            setup_session: None,
        };
    }
}

/// What:
///     `Default for WindowsHost` builds the host with this person's saved state.
/// Why:
///     Callers that need a fresh host can use the standard default.
impl Default for WindowsHost {
    /// What:
    ///     `default` calls `new`.
    /// Why:
    ///     There is one way to build the host.
    fn default() -> Self {
        return Self::new();
    }
}

/// What:
///     `impl Environment for WindowsHost` connects every command decision to Windows.
/// Why:
///     The commands call only these methods on Windows.
impl Environment for WindowsHost {
    /// Whether both input and output are a terminal.
    fn is_terminal(&self) -> bool {
        return console::is_terminal();
    }
    /// the terminal window width in columns.
    fn width(&self) -> usize {
        return console::terminal_width();
    }
    /// Whether colour works in this console.
    fn color(&self) -> bool {
        return console::color_enabled();
    }
    /// Whether this process already has raised administrator rights.
    fn is_elevated(&self) -> bool {
        return elevation::is_elevated();
    }
    /// The current Unix time in seconds.
    fn now_unix_seconds(&mut self) -> i64 {
        // `unwrap_or(0)` gives a plain fallback when Windows clock access fails.
        return now_unix_seconds().unwrap_or(0);
    }
    /// Writes exact text to the console.
    fn write_text(
        &mut self,
        text: &str,
    ) {
        console::write_text(text);
    }
    /// Reads one answer line from the console.
    fn read_answer(&mut self) -> Option<String> {
        return console::read_answer();
    }
    /// Loads the refused list last shown to this person.
    fn load_last_shown(&mut self) -> Vec<RefusedProgram> {
        return self.state.stopped_last_shown.clone();
    }
    /// Saves the refused list last shown to this person.
    fn save_last_shown(
        &mut self,
        list: &[RefusedProgram],
    ) {
        self.state.stopped_last_shown = list.to_vec();
        save_person_state(&self.state);
    }
    /// Loads the rules list last shown to this person.
    fn load_rules_list(&mut self) -> Option<SavedRulesList> {
        return self.state.rules_list.clone();
    }
    /// Saves the rules list last shown to this person.
    fn save_rules_list(
        &mut self,
        list: &SavedRulesList,
    ) {
        self.state.rules_list = Some(list.clone());
        save_person_state(&self.state);
    }
    /// Reads one program file's product name and valid signer.
    fn describe_program(
        &mut self,
        path: &WindowsPath,
    ) -> ProgramDescription {
        return crate::win::host_programs::describe_program(path);
    }
    /// Counts the `.exe` programs under one folder and shows still searching if the walk is slow.
    fn folder_program_count(
        &mut self,
        path: &WindowsPath,
    ) -> Result<usize, String> {
        return crate::win::host_programs::folder_program_count(self, path);
    }
    /// Finds the program waiting on one local TCP port.
    fn listening_program(
        &mut self,
        port: u16,
    ) -> Option<ProgramMatch> {
        return crate::win::host_programs::listening_program(port);
    }
    /// Reads every rule of Windows and other programs.
    fn all_other_rules(&mut self) -> Result<Vec<OtherRule>, String> {
        let rules: Vec<FirewallRule> =
            firewall_rules().map_err(|error| return error.to_string())?;
        let mut converted: Vec<OtherRule> = Vec::new();
        for rule in &rules {
            converted.push(other_rule_from_firewall(rule));
        }
        return Ok(converted);
    }
    /// Makes a fresh answer id for one new stored answer.
    fn new_rule_id(&mut self) -> String {
        self.rule_counter = self.rule_counter.saturating_add(1);
        let millis: u128 = std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .map(|duration| return duration.as_millis())
            .unwrap_or(0);
        let process_id: u32 = std::process::id();
        return format!("{millis:x}{process_id:x}{:x}", self.rule_counter);
    }
    /// The current Windows BootId.
    fn current_boot_id(&mut self) -> u32 {
        return boot_id().unwrap_or(0);
    }
    /// Reads the firewall state for the networks this PC is on.
    fn firewall_report(&mut self) -> Result<crate::environment::FirewallReport, String> {
        return crate::win::host_programs::firewall_report();
    }
    /// Finds a program by the word typed in the folder list PATH names.
    fn find_program_on_path(
        &mut self,
        word: &str,
    ) -> Option<ProgramMatch> {
        return crate::win::host_programs::find_program_on_path(word);
    }
    /// Says whether one decided folder is there,
    /// missing,
    /// or on a drive that is not plugged in.
    fn folder_presence(
        &mut self,
        path: &WindowsPath,
    ) -> crate::environment::FolderPresence {
        return crate::win::host_programs::folder_presence(path);
    }
    /// Says whether ordinary users cannot change the programs in the install folder.
    fn install_folder_protected(&mut self) -> Result<bool, String> {
        return crate::win::host_programs::install_folder_protected();
    }
    /// Shows the still-searching screen with how many programs were found so far.
    fn show_still_searching(
        &mut self,
        found: u32,
    ) {
        crate::win::host_programs::show_still_searching(found);
    }
    /// Applies one confirmed change through the raised part and the service.
    fn perform_change(
        &mut self,
        change: &ConfirmedChange,
    ) -> ChangeAnswer {
        if elevation::is_elevated() {
            return elevation::apply_confirmed_change(change, &mut |found| {
                self.show_still_searching(found)
            });
        }
        let (answer, session) =
            crate::win::host_setup::perform_raised_change(change, self.setup_session.take());
        self.setup_session = session;
        return answer;
    }
    /// The folder under Program Files the programs belong in.
    fn install_folder(&mut self) -> WindowsPath {
        return windows_setup::install_folder();
    }
    /// Observes the five setup items on this PC.
    fn inspect_setup(&mut self) -> Result<crate::setup_plan::SetupState, String> {
        return windows_setup::inspect_setup();
    }
    /// Reads what taking over an older wfwc would keep and leave alone.
    fn takeover_plan(&mut self) -> Result<crate::takeover_plan::TakeoverPlan, String> {
        return crate::win::takeover_plan_command::read_takeover_plan();
    }
    /// Runs the confirmed setup steps through the raised part when needed.
    fn perform_setup(
        &mut self,
        steps: &[SetupStep],
    ) -> SetupOutcome {
        if elevation::is_elevated() || steps.is_empty() {
            // `match` maps the direct setup result into the outcome kinds.
            return match windows_setup::perform_setup_steps(steps) {
                Ok(holds) => SetupOutcome::Done(holds),
                Err(message) => SetupOutcome::Failed(message),
            };
        }
        let (outcome, session) =
            crate::win::host_setup::perform_raised_setup(steps, self.setup_session.take());
        self.setup_session = session;
        return outcome;
    }
    /// Closes a raised part left waiting after setup.
    fn finish_setup(&mut self) {
        crate::win::host_setup::finish_raised_setup(self.setup_session.take());
    }
    /// Says whether a raised part from setup is waiting.
    fn raised_change_ready(&self) -> bool {
        return self.setup_session.is_some();
    }
    /// Reads the service and recording state.
    fn service_state(&mut self) -> ReadAnswer<ServiceStateView> {
        let answer = pipe_client::send_read(&Request::ReadState);
        // `match` maps the service reply to the state view or its failure.
        return match answer {
            ReadAnswer::Value(Reply::ServiceState {
                state,
            }) => ReadAnswer::Value(state),
            ReadAnswer::Value(Reply::Refused {
                reason,
            }) => ReadAnswer::Refused(reason),
            ReadAnswer::Refused(reason) => ReadAnswer::Refused(reason),
            _ => ReadAnswer::NoAnswer,
        };
    }
    /// Reads today's stopped list.
    fn service_stopped(&mut self) -> ReadAnswer<StoppedView> {
        let answer = pipe_client::send_read(&Request::ReadStopped);
        // `match` maps the service reply to the stopped list or its failure.
        return match answer {
            ReadAnswer::Value(Reply::Stopped {
                list,
            }) => ReadAnswer::Value(list),
            ReadAnswer::Value(Reply::Refused {
                reason,
            }) => ReadAnswer::Refused(reason),
            ReadAnswer::Refused(reason) => ReadAnswer::Refused(reason),
            _ => ReadAnswer::NoAnswer,
        };
    }
    /// Reads the stored answers.
    fn service_answers(&mut self) -> ReadAnswer<AnswersView> {
        let answer = pipe_client::send_read(&Request::ReadAnswers);
        // `match` maps the service reply to the answers view or its failure.
        return match answer {
            ReadAnswer::Value(Reply::Answers {
                list,
            }) => ReadAnswer::Value(list),
            ReadAnswer::Value(Reply::Refused {
                reason,
            }) => ReadAnswer::Refused(reason),
            ReadAnswer::Refused(reason) => ReadAnswer::Refused(reason),
            _ => ReadAnswer::NoAnswer,
        };
    }
    /// Reads the older rules and folders the take-over left alone from the service.
    fn service_takeover_kept(&mut self) -> ReadAnswer<TakeoverKeptView> {
        let answer = pipe_client::send_read(&Request::ReadTakeoverKept);
        // `match` maps the service reply to the kept view or its failure.
        return match answer {
            ReadAnswer::Value(Reply::TakeoverKept {
                list,
            }) => ReadAnswer::Value(list),
            ReadAnswer::Value(Reply::Refused {
                reason,
            }) => ReadAnswer::Refused(reason),
            ReadAnswer::Refused(reason) => ReadAnswer::Refused(reason),
            _ => ReadAnswer::NoAnswer,
        };
    }
    /// Resolves one typed word through the service.
    fn service_resolve(
        &mut self,
        word: &str,
        last_shown: Vec<RefusedProgram>,
    ) -> ReadAnswer<ResolvedWord> {
        let request: Request = Request::ResolveWord {
            word: word.to_string(),
            last_shown,
        };
        let answer = pipe_client::send_read(&request);
        // `match` maps the service reply to the resolved word or its failure.
        return match answer {
            ReadAnswer::Value(Reply::Resolved {
                resolved,
            }) => ReadAnswer::Value(resolved),
            ReadAnswer::Value(Reply::Refused {
                reason,
            }) => ReadAnswer::Refused(reason),
            ReadAnswer::Refused(reason) => ReadAnswer::Refused(reason),
            _ => ReadAnswer::NoAnswer,
        };
    }
    /// Counts stored decisions and sees whether anything of wfwc is on this PC.
    fn uninstall_inventory(&mut self) -> Result<UninstallInventory, String> {
        return Ok(crate::win::uninstall::inventory());
    }
    /// Removes wfwc through the raised part when needed and returns what stayed and went.
    fn perform_uninstall(
        &mut self,
        keep_decisions: bool,
    ) -> UninstallOutcome {
        if elevation::is_elevated() {
            return crate::win::uninstall::perform_uninstall(keep_decisions);
        }
        return crate::win::host_setup::perform_raised_uninstall(keep_decisions);
    }
    /// Says whether an earlier removal stopped before finishing.
    fn uninstall_in_progress(&mut self) -> bool {
        return crate::win::uninstall_marker::is_removal_pending();
    }
    /// Says whether wfwc is listed in Installed apps in Windows settings.
    fn install_entry_present(&mut self) -> Result<bool, String> {
        return Ok(crate::win::installed_apps::install_entry_is_current());
    }
    /// Forgets the state wfwc kept in this person's own folder.
    fn remove_person_state(&mut self) {
        crate::win::uninstall_files::remove_person_folder();
    }
}
