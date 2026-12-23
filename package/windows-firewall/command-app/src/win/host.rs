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
///     `crate::saved::{ PersonState, SavedLastChange, SavedRulesList }` are the per-person saved values.
/// Why:
///     The Windows host keeps this person's list and last change in memory.
use crate::saved::{
    PersonState,
    SavedLastChange,
    SavedRulesList,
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
    /// Loads the last change this person made.
    fn load_last_change(&mut self) -> Option<SavedLastChange> {
        return self.state.last_change.clone();
    }
    /// Saves the last change this person made.
    fn save_last_change(
        &mut self,
        change: &SavedLastChange,
    ) {
        self.state.last_change = Some(change.clone());
        save_person_state(&self.state);
    }
    /// Forgets the saved last change.
    fn clear_last_change(&mut self) {
        self.state.last_change = None;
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
        let state = wfwc_windows_access::firewall_policy_state()
            .map_err(|error| return error.to_string())?;
        let mut off: Vec<String> = Vec::new();
        if state.active_domain && !state.domain_enabled {
            off.push("your domain network".to_string());
        }
        if state.active_private && !state.private_enabled {
            off.push("your home network".to_string());
        }
        if state.active_public && !state.public_enabled {
            off.push("a public network".to_string());
        }
        return Ok(crate::environment::FirewallReport {
            off_networks: off,
            kept_off_by_policy: state.local_rules_overruled,
            outbound_allows_without_rule: state.outbound_allows_without_rule,
            local_rules_overruled: state.local_rules_overruled,
        });
    }
    /// Finds a program by the word typed in the folder list PATH names.
    fn find_program_on_path(
        &mut self,
        word: &str,
    ) -> Option<ProgramMatch> {
        let path_value: std::ffi::OsString = std::env::var_os("PATH")?;
        let text: String = path_value.to_string_lossy().into_owned();
        for folder in text.split(';') {
            let clean: &str = folder.trim().trim_matches('"');
            if clean.is_empty() {
                continue;
            }
            let candidate: std::path::PathBuf = std::path::Path::new(clean).join(word);
            if candidate.is_file() {
                let path: WindowsPath = WindowsPath::new(candidate.to_string_lossy().as_ref());
                let details = crate::win::host_programs::describe_program(&path);
                return Some(ProgramMatch {
                    path,
                    product_name: details.product_name,
                    signer: details.signer,
                    source: wfwc_rule_core::ProgramSource::GivenPath,
                    refused_count: 0,
                    runs_many_services: false,
                });
            }
            if !word.contains('.') {
                let with_exe: std::path::PathBuf =
                    std::path::Path::new(clean).join(format!("{word}.exe"));
                if with_exe.is_file() {
                    let path: WindowsPath = WindowsPath::new(with_exe.to_string_lossy().as_ref());
                    let details = crate::win::host_programs::describe_program(&path);
                    return Some(ProgramMatch {
                        path,
                        product_name: details.product_name,
                        signer: details.signer,
                        source: wfwc_rule_core::ProgramSource::GivenPath,
                        refused_count: 0,
                        runs_many_services: false,
                    });
                }
            }
        }
        return None;
    }
    /// Shows the still-searching screen with how many programs were found so far.
    fn show_still_searching(
        &mut self,
        found: u32,
    ) {
        if !console::is_terminal() {
            return;
        }
        let screen = wfwc_rule_core::screen::still_searching_found_screen(found);
        let color: bool = console::color_enabled();
        let text: String = wfwc_rule_core::screen::render_screen(
            &screen,
            wfwc_rule_core::screen::RenderOptions::new(console::terminal_width(), color),
        );
        console::write_progress_line(text.trim_end_matches('\n'));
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
        return elevation::launch_for_change(change);
    }
    /// The folder under Program Files the programs belong in.
    fn install_folder(&mut self) -> WindowsPath {
        return windows_setup::install_folder();
    }
    /// Observes the five setup items on this PC.
    fn inspect_setup(&mut self) -> Result<crate::setup_plan::SetupState, String> {
        return windows_setup::inspect_setup();
    }
    /// Runs the confirmed setup steps through the raised part when needed.
    fn perform_setup(
        &mut self,
        steps: &[SetupStep],
    ) -> SetupOutcome {
        if elevation::is_elevated() {
            // `match` maps the direct setup result into the outcome kinds.
            return match windows_setup::perform_setup_steps(steps) {
                Ok(holds) => SetupOutcome::Done(holds),
                Err(message) => SetupOutcome::Failed(message),
            };
        }
        let action = crate::confirmed_check::ElevatedAction::Setup {
            steps: steps.to_vec(),
        };
        // `match` maps the raised setup launch into the outcome kinds.
        return match elevation::launch_elevated(&action) {
            Ok(crate::confirmed_check::ElevatedResult::Setup {
                holds,
                error,
            }) => {
                if let Some(value) = holds {
                    SetupOutcome::Done(value)
                } else {
                    SetupOutcome::Failed(error.unwrap_or_else(|| {
                        return "setup did not report what holds".to_string();
                    }))
                }
            }
            Ok(_) => SetupOutcome::Failed(
                "the raised part gave an answer for another action".to_string(),
            ),
            Err(message) => {
                if message == "cancelled" {
                    SetupOutcome::PermissionDenied
                } else {
                    SetupOutcome::Failed(message)
                }
            }
        };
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
}
