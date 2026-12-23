//! What:
//!     The `Environment` trait implementation of `WindowsHost`.
//! Why:
//!     These methods live in a sibling file under the repository line limit.

/// What:
///     `crate::win::host::WindowsHost` is the value this trait implementation belongs to.
/// Why:
///     The implementation updates the host's saved state and setup session.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { WindowsHost } from './host.ts';
/// ```
use super::WindowsHost;
/// What:
///     `crate::environment::{ ChangeAnswer, ConfirmedChange, Environment, ProgramDescription, ReadAnswer, SetupOutcome }`
///     are the host trait and plain answer kinds.
/// Why:
///     This module implements that one trait on the Windows host.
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
///     `crate::saved::SavedRulesList` is the rules list last shown to this person.
/// Why:
///     The host loads and saves the list a typed number picks from.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { SavedRulesList } from './saved.ts';
/// ```
use crate::saved::SavedRulesList;
/// What:
///     `crate::uninstall_types::{ UninstallInventory, UninstallOutcome }` are the removal values.
/// Why:
///     The host fills and returns these values for `wfwc uninstall`.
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
///     `crate::win::host_state::{ other_rule_from_firewall, save_person_state }` copy rules and save state.
/// Why:
///     The host stores this person's state and copies rules into the message shape.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { otherRuleFromFirewall, savePersonState } from './host_state.ts';
/// ```
use crate::win::host_state::{
    other_rule_from_firewall,
    save_person_state,
};
/// What:
///     `crate::win::{ console, elevation, pipe_client, setup as windows_setup }` are the Windows helpers
///     this host drives,
///     with `setup` renamed `windows_setup` here.
/// Why:
///     Terminal,
///     pipes,
///     elevation and setup each live in their own Windows file,
///     and the alias keeps this module's own `setup` helper distinct.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import * as console from './console.ts';
/// import * as elevation from './elevation.ts';
/// import * as pipeClient from './pipe_client.ts';
/// import * as windowsSetup from './setup.ts';
/// ```
use crate::win::{
    console,
    elevation,
    pipe_client,
    setup as windows_setup,
};
/// What:
///     `wfwc_rule_core::screen::SetupStep` names one setup step to run.
/// Why:
///     Setup passes the confirmed steps through the host.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { SetupStep } from 'wfwc_rule_core::screen';
/// ```
use wfwc_rule_core::screen::SetupStep;
/// What:
///     `wfwc_rule_core::{ ProgramMatch, RefusedProgram, ResolvedWord, WindowsPath }`
///     are the lookup and path values the host passes on.
/// Why:
///     The host fills these shared values from the Windows side.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { ProgramMatch, RefusedProgram, ResolvedWord, WindowsPath } from 'wfwc_rule_core';
/// ```
use wfwc_rule_core::{
    ProgramMatch,
    RefusedProgram,
    ResolvedWord,
    WindowsPath,
};
/// What:
///     `wfwc_service_messages::{ AnswersView, OtherRule, Reply, Request, ServiceStateView, StoppedView, TakeoverKeptView }`
///     are the service values the host reads and sends.
/// Why:
///     The host maps service replies into the commands' answer kinds.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { AnswersView, OtherRule, Reply, Request, ServiceStateView, StoppedView, TakeoverKeptView } from 'wfwc_service_messages';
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
///     `wfwc_windows_access::{ FirewallRule, boot_id, firewall_rules_with_policy, now_unix_seconds }`
///     read Windows firewall rules with their policy flag and the clock.
/// Why:
///     Windows access lives in its own crate with its own Linux and Windows tests.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { FirewallRule, bootId, firewallRulesWithPolicy, nowUnixSeconds } from 'wfwc_windows_access';
/// ```
use wfwc_windows_access::{
    FirewallRule,
    boot_id,
    firewall_rules_with_policy,
    now_unix_seconds,
};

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
    /// Lists the `.exe` programs under one folder with their real paths
    /// and shows still searching if the walk is slow.
    fn folder_programs(
        &mut self,
        path: &WindowsPath,
    ) -> Result<Vec<crate::environment::FolderProgram>, String> {
        return crate::win::host_programs::folder_programs(self, path);
    }
    /// Reads what waits for visitors on one local port and protocol.
    fn waiting_program(
        &mut self,
        port: u16,
        protocol: wfwc_rule_core::PortProtocol,
    ) -> ReadAnswer<wfwc_rule_core::screen::WaitingProgram> {
        return crate::win::host_programs::waiting_program(port, protocol);
    }
    /// Reads every rule of Windows and other programs,
    /// including policy rules with their flag.
    fn all_other_rules(&mut self) -> Result<Vec<OtherRule>, String> {
        let rules: Vec<(FirewallRule, bool)> =
            firewall_rules_with_policy().map_err(|error| return error.to_string())?;
        let mut converted: Vec<OtherRule> = Vec::new();
        for (rule, managed) in &rules {
            converted.push(other_rule_from_firewall(rule, *managed));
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
    /// The full path of the running wfwc program the person started.
    fn program_path(&self) -> String {
        // `std::env::current_exe()` names the copy the person started, even outside Program Files.
        return match std::env::current_exe() {
            Ok(path) => path.to_string_lossy().into_owned(),
            Err(_) => "wfwc".to_string(),
        };
    }
    /// Observes the five setup items on this PC.
    fn inspect_setup(&mut self) -> Result<crate::setup_plan::SetupState, String> {
        return windows_setup::inspect_setup();
    }
    /// Reads what taking over an older wfwc would keep and leave alone.
    fn takeover_plan(&mut self) -> Result<crate::takeover_plan::TakeoverPlan, String> {
        return crate::win::takeover_plan_command::read_takeover_plan();
    }
    /// Reads the checked bytes of the service program beside wfwc.
    fn takeover_service_fingerprint(&mut self) -> Result<wfwc_rule_core::FileFingerprint, String> {
        return crate::win::takeover_plan_command::service_program_fingerprint();
    }
    /// Runs the confirmed setup steps through the raised part when needed.
    fn perform_setup(
        &mut self,
        steps: &[SetupStep],
    ) -> SetupOutcome {
        return crate::win::host_setup::run_setup_in_place(
            elevation::is_elevated(),
            steps,
            &mut self.setup_session,
        );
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
