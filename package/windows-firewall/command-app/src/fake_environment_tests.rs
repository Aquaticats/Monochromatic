//! What:
//!     A scripted fake environment for every command and service reply test.
//! Why:
//!     The commands are tested on Linux without Windows or a running service.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! export class FakeEnvironment implements Environment { ... }
//! ```

/// What:
///     `std::collections::{ BTreeMap, VecDeque }` are the ordered map and the double-ended queue.
///     Their siblings are the hash map and the plain growable `Vec`.
/// Why:
///     The fake stores scripted program descriptions in the ordered map and queued answers in the deque.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // A plain `Map` and `Array.shift()` do the same job.
/// ```
use std::collections::{
    BTreeMap,
    VecDeque,
};

/// What:
///     `wfwc_rule_core::screen::{ SetupHolds, SetupStep }` are what holds after setup and one
///     confirmed setup step.
/// Why:
///     The fake scripts setup outputs and records the steps passed to `perform_setup`.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { SetupHolds, SetupStep } from 'wfwc_rule_core';
/// ```
use wfwc_rule_core::screen::{
    SetupHolds,
    SetupStep,
};
/// What:
///     `wfwc_rule_core::{ FileFingerprint, ProgramMatch, RefusedProgram, ResolvedWord, WindowsPath }`
///     are the file fingerprint,
///     matched program,
///     refused line,
///     resolved word and Windows path values.
/// Why:
///     The fake returns these plain command values for setup,
///     lookup and stopped-list scripts.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { FileFingerprint, ProgramMatch, RefusedProgram, ResolvedWord, WindowsPath } from 'wfwc_rule_core';
/// ```
use wfwc_rule_core::{
    FileFingerprint,
    ProgramMatch,
    RefusedProgram,
    ResolvedWord,
    WindowsPath,
};
/// What:
///     `wfwc_service_messages::{ AnswersView, OtherRule, ServiceStateView, StoppedView, TakeoverKeptView }`
///     are the service replies for answers,
///     rules,
///     state,
///     stopped list and kept report.
/// Why:
///     The fake scripts each service reply field with these values.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { AnswersView, OtherRule, ServiceStateView, StoppedView, TakeoverKeptView } from 'wfwc_service_messages';
/// ```
use wfwc_service_messages::{
    AnswersView,
    OtherRule,
    ServiceStateView,
    StoppedView,
    TakeoverKeptView,
};

/// What:
///     `crate::environment::{ ChangeAnswer, ConfirmedChange, Environment, ProgramDescription, ReadAnswer, SetupOutcome }`
///     are the environment trait,
///     its change and setup outcomes and its read and change reply kinds.
/// Why:
///     The fake implements every trait method and records the change it was asked to apply.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { ChangeAnswer, ConfirmedChange, Environment, ProgramDescription, ReadAnswer, SetupOutcome } from './environment.ts';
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
///     `crate::saved::SavedRulesList` is the rules list saved per person.
/// Why:
///     The fake stores the saved list the same way the Windows host does.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { SavedRulesList } from './saved.ts';
/// ```
use crate::saved::SavedRulesList;
/// What:
///     `crate::setup_plan::SetupState` is what setup found on this PC.
/// Why:
///     Each control scripts the state `inspect_setup` returns.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { SetupState } from './setup_plan.ts';
/// ```
use crate::setup_plan::SetupState;
/// What:
///     `crate::takeover_plan::TakeoverPlan` is the report the fake returns for an older wfwc.
/// Why:
///     Command tests script the plan the Windows host would read from the service program.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { TakeoverPlan } from './takeover_plan.ts';
/// ```
use crate::takeover_plan::TakeoverPlan;
/// What:
///     `crate::uninstall_types::{ UninstallInventory, UninstallOutcome }` are what removal found
///     and what removal reported.
/// Why:
///     The fake returns scripted inventory values and removal outcomes for the uninstall controls.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { UninstallInventory, UninstallOutcome } from './uninstall_types.ts';
/// ```
use crate::uninstall_types::{
    UninstallInventory,
    UninstallOutcome,
};

/// A scripted environment that records output and replays scripted answers.
pub struct FakeEnvironment {
    pub output: String,
    pub inputs: VecDeque<String>,
    pub terminal: bool,
    pub width: usize,
    pub color: bool,
    pub elevated: bool,
    pub now: i64,
    pub boot_id: u32,
    pub last_shown: Vec<RefusedProgram>,
    /// The stopped list the last word lookup received.
    pub resolved_last_shown: Vec<RefusedProgram>,
    pub rules_list: Option<SavedRulesList>,
    pub descriptions: BTreeMap<String, ProgramDescription>,
    pub real_paths: BTreeMap<String, WindowsPath>,
    pub folder_count: Result<usize, String>,
    /// Where a folder really is,
    /// or nothing for a folder that is no link.
    pub folder_leads_to: Option<WindowsPath>,
    pub programs_in_folder: Option<Result<Vec<crate::environment::FolderProgram>, String>>,
    pub listening: ReadAnswer<wfwc_rule_core::screen::WaitingProgram>,
    pub all_other_rules: Result<Vec<OtherRule>, String>,
    pub change_answers: VecDeque<ChangeAnswer>,
    pub service_state_answer: ReadAnswer<ServiceStateView>,
    pub service_stopped_answer: ReadAnswer<StoppedView>,
    /// The firewall report this fake returns.
    pub firewall: crate::environment::FirewallReport,
    /// Programs this fake finds on PATH by word.
    pub path_programs: BTreeMap<String, ProgramMatch>,
    /// When set,
    /// reading the firewall state fails with this message.
    pub firewall_error: Option<String>,
    /// Folder presence answers by path text.
    pub place_presences: BTreeMap<String, crate::environment::PlacePresence>,
    /// Answer of the install folder protection check.
    pub install_folder_protected: Result<bool, String>,
    pub service_answers_answer: ReadAnswer<AnswersView>,
    pub service_resolve_answer: ReadAnswer<ResolvedWord>,
    pub service_takeover_kept_answer: ReadAnswer<TakeoverKeptView>,
    pub setup_state: Result<SetupState, String>,
    /// What the fake returns for the takeover plan report.
    pub takeover_plan: Result<TakeoverPlan, String>,
    /// Later takeover plans the fake returns before falling back to the first one.
    pub takeover_plans: VecDeque<Result<TakeoverPlan, String>>,
    /// The fingerprint returned for the wfwc-svc.exe beside wfwc.
    pub takeover_service_fingerprint: Result<FileFingerprint, String>,
    pub setup_outcome: SetupOutcome,
    /// Later setup outcomes the fake returns before falling back to the first one.
    pub setup_outcomes: VecDeque<SetupOutcome>,
    pub setup_steps_seen: Vec<Vec<SetupStep>>,
    pub new_ids: u64,
    /// How many Windows permission windows a non-raised run opened.
    pub permission_windows: usize,
    /// Whether a raised setup part is waiting for the next confirmed change.
    pub setup_session_open: bool,
    /// How many times a command asked the environment to perform a change.
    pub change_calls: usize,
    /// Every confirmed change the command asked the environment to perform.
    pub change_requests: Vec<ConfirmedChange>,
    /// The removal inventory this fake answers with.
    pub uninstall_inventory_answer: Result<UninstallInventory, String>,
    /// The outcome of a removal this fake answers with.
    pub uninstall_outcome: UninstallOutcome,
    /// Whether an earlier removal is marked as unfinished.
    pub uninstall_pending: bool,
    /// The decisions choices removal was called with.
    pub uninstall_calls: Vec<bool>,
    /// Whether wfwc is listed in Installed apps.
    pub install_entry: Result<bool, String>,
    /// The full path of the running wfwc program the fake reports to screens.
    pub program_path: String,
    /// Whether the person's state folder was removed.
    pub person_state_removed: bool,
}

impl FakeEnvironment {
    /// Builds a healthy fake with an empty stopped list and no other rules.
    pub fn new() -> Self {
        let state = ServiceStateView {
            service_running: true,
            protocol_version: wfwc_service_messages::PROTOCOL_VERSION,
            recording: true,
            boot_id: 7,
            now_unix_seconds: 1_000_000,
            answer_count: 0,
            folder_count: 0,
            older_rule_count: 0,
            wanted_rule_count: 0,
            watched_folder_count: 0,
            last_change: None,
        };
        let stopped = StoppedView {
            recording: true,
            today: "2026-12-22".to_string(),
            entries: Vec::new(),
            left_out_count: 0,
        };
        let answers = AnswersView {
            now_unix_seconds: 1_000_000,
            current_boot_id: 7,
            answers: Vec::new(),
        };
        return Self {
            firewall: crate::environment::FirewallReport {
                off_networks: Vec::new(),
                all_networks_off: false,
                active_network_off: false,
                kept_off_by_policy: false,
                outbound_allows_without_rule: false,
                local_rules_overruled: false,
                this_network: wfwc_rule_core::screen::ThisNetwork::Home,
            },
            path_programs: BTreeMap::new(),
            firewall_error: None,
            place_presences: BTreeMap::new(),
            install_folder_protected: Ok(true),
            program_path: r"C:\wfwc-new\wfwc.exe".to_string(),
            output: String::new(),
            inputs: VecDeque::new(),
            terminal: true,
            width: 80,
            color: false,
            elevated: false,
            now: 1_000_000,
            boot_id: 7,
            last_shown: Vec::new(),
            resolved_last_shown: Vec::new(),
            rules_list: None,
            descriptions: BTreeMap::new(),
            real_paths: BTreeMap::new(),
            folder_count: Ok(0),
            folder_leads_to: None,
            programs_in_folder: None,
            listening: ReadAnswer::Value(wfwc_rule_core::screen::WaitingProgram::Nothing),
            all_other_rules: Ok(Vec::new()),
            change_answers: VecDeque::new(),
            service_state_answer: ReadAnswer::Value(state),
            service_stopped_answer: ReadAnswer::Value(stopped),
            service_answers_answer: ReadAnswer::Value(answers),
            service_resolve_answer: ReadAnswer::Value(ResolvedWord::NoMatch),
            takeover_plan: Ok(TakeoverPlan::default()),
            takeover_plans: VecDeque::new(),
            takeover_service_fingerprint: Ok(FileFingerprint {
                length: 3,
                hash: [9u8; 32],
            }),
            service_takeover_kept_answer: ReadAnswer::Value(TakeoverKeptView::default()),
            setup_state: Ok(SetupState {
                older_version: false,
                programs_present: true,
                service_installed: true,
                service_running: true,
                recording: true,
                on_path: true,
                firewall_off: false,
                firewall_kept_off_by_policy: false,
                install_entry_present: true,

                marker_taking_over: false,
            }),
            setup_outcomes: VecDeque::new(),
            setup_outcome: SetupOutcome::Done(SetupHolds {
                folder: WindowsPath::new(r"C:\Program Files\wfwc"),
                programs_present: true,
                service_installed: true,
                service_running: true,
                recording: true,
                on_path: true,
                firewall_on: true,
                firewall_kept_off_by_policy: false,
                adopted_decisions: 0,
                firewall_on_networks: String::new(),
                firewall_kept_off_networks: String::new(),
            }),
            setup_steps_seen: Vec::new(),
            new_ids: 0,
            permission_windows: 0,
            setup_session_open: false,
            change_calls: 0,
            change_requests: Vec::new(),
            uninstall_inventory_answer: Ok(UninstallInventory {
                decisions: 0,
                ending: 0,
                outbound_blocked: false,
                ..UninstallInventory::default()
            }),
            uninstall_outcome: UninstallOutcome::Done(
                wfwc_rule_core::screen::UninstallSummary::default(),
            ),
            uninstall_pending: false,
            uninstall_calls: Vec::new(),
            install_entry: Ok(true),
            person_state_removed: false,
        };
    }

    /// Adds one scripted answer line.
    pub fn with_input(
        mut self,
        line: &str,
    ) -> Self {
        self.inputs.push_back(line.to_string());
        return self;
    }

    /// Adds several scripted answer lines in order.
    pub fn with_inputs(
        mut self,
        lines: &[&str],
    ) -> Self {
        for line in lines {
            self.inputs.push_back((*line).to_string());
        }
        return self;
    }

    /// Adds one scripted change answer.
    pub fn with_change(
        mut self,
        answer: ChangeAnswer,
    ) -> Self {
        self.change_answers.push_back(answer);
        return self;
    }

    /// Builds a healthy state view with chosen values.
    pub fn state(
        recording: bool,
        now: i64,
    ) -> ServiceStateView {
        return ServiceStateView {
            service_running: true,
            protocol_version: wfwc_service_messages::PROTOCOL_VERSION,
            recording,
            boot_id: 7,
            now_unix_seconds: now,
            answer_count: 0,
            folder_count: 0,
            older_rule_count: 0,
            wanted_rule_count: 0,
            watched_folder_count: 0,
            last_change: None,
        };
    }

    /// Builds a program match for tests.
    pub fn program(
        path: &str,
        product: Option<&str>,
        signer: Option<&str>,
        count: u32,
    ) -> ProgramMatch {
        return ProgramMatch {
            path: WindowsPath::new(path),
            product_name: product.map(|text| return text.to_string()),
            signer: signer.map(|text| return text.to_string()),
            source: wfwc_rule_core::ProgramSource::Refused,
            refused_count: count,
            runs_many_services: wfwc_rule_core::is_shared_service_host(&WindowsPath::new(path)),
        };
    }

    /// Builds one refusal row for a stopped view.
    pub fn stopped_row(
        path: &str,
        count: u32,
        last_time: &str,
    ) -> wfwc_service_messages::StoppedEntry {
        return wfwc_service_messages::StoppedEntry {
            program: WindowsPath::new(path),
            direction: wfwc_rule_core::Direction::Outgoing,
            port: 443,
            protocol: wfwc_service_messages::RefusalProtocol::Tcp,
            ports: Vec::from([443]),
            ports_truncated: false,
            refused_count: count,
            last_time: last_time.to_string(),
            remote_address: "203.0.113.7".to_string(),
            blocked_by_rule: None,
            nobody_answered: false,
        };
    }

    /// Builds one other rule of Windows with a name,
    /// action and port.
    pub fn other_rule(
        name: &str,
        action: wfwc_rule_core::Action,
        port: &str,
    ) -> OtherRule {
        return OtherRule {
            name: name.to_string(),
            description: String::new(),
            grouping: "@FirewallAPI.dll,-28752".to_string(),
            managed: false,
            application_name: String::new(),
            service_name: String::new(),
            protocol: 6,
            local_ports: port.to_string(),
            remote_ports: String::new(),
            local_addresses: "*".to_string(),
            remote_addresses: "*".to_string(),
            icmp_types_and_codes: String::new(),
            interface_types: "All".to_string(),
            interfaces: Vec::new(),
            direction: wfwc_rule_core::Direction::Incoming,
            action,
            networks: wfwc_rule_core::Networks::HOME,
            enabled: true,
            edge_traversal: false,
            edge_traversal_options: 0,
            package_id: String::new(),
            user_owner: String::new(),
            user_authorized: String::new(),
            remote_users_authorized: String::new(),
            remote_machines_authorized: String::new(),
            secure_flags: 0,
        };
    }
}

impl Environment for FakeEnvironment {
    fn is_terminal(&self) -> bool {
        return self.terminal;
    }
    fn width(&self) -> usize {
        return self.width;
    }
    fn color(&self) -> bool {
        return self.color;
    }
    fn is_elevated(&self) -> bool {
        return self.elevated;
    }
    fn now_unix_seconds(&mut self) -> i64 {
        return self.now;
    }
    fn write_text(
        &mut self,
        text: &str,
    ) {
        self.output.push_str(text);
    }
    fn read_answer(&mut self) -> Option<String> {
        return self.inputs.pop_front();
    }
    fn load_last_shown(&mut self) -> Vec<RefusedProgram> {
        return self.last_shown.clone();
    }
    fn save_last_shown(
        &mut self,
        list: &[RefusedProgram],
    ) {
        self.last_shown = list.to_vec();
    }
    fn load_rules_list(&mut self) -> Option<SavedRulesList> {
        return self.rules_list.clone();
    }
    fn save_rules_list(
        &mut self,
        list: &SavedRulesList,
    ) {
        self.rules_list = Some(list.clone());
    }
    fn describe_program(
        &mut self,
        path: &WindowsPath,
    ) -> ProgramDescription {
        return self
            .descriptions
            .get(path.as_str())
            .cloned()
            .unwrap_or_default();
    }
    fn program_real_path(
        &mut self,
        path: &WindowsPath,
    ) -> WindowsPath {
        return self
            .real_paths
            .get(path.as_str())
            .cloned()
            .unwrap_or_else(|| return path.clone());
    }
    fn folder_programs(
        &mut self,
        path: &WindowsPath,
    ) -> Result<Vec<crate::environment::FolderProgram>, String> {
        if let Some(programs) = &self.programs_in_folder {
            return programs.clone();
        }
        match &self.folder_count {
            Ok(count) => {
                let mut programs: Vec<crate::environment::FolderProgram> = Vec::new();
                for index in 0..*count {
                    let text = format!(r"{}\fake-p{}.exe", path.as_str(), index);
                    programs.push(crate::environment::FolderProgram {
                        path: WindowsPath::new(text.as_str()),
                        real_path: WindowsPath::new(text.as_str()),
                    });
                }
                return Ok(programs);
            }
            Err(message) => return Err(message.clone()),
        }
    }
    fn what_a_folder_is(
        &mut self,
        path: &WindowsPath,
    ) -> wfwc_rule_core::screen::WhatAFolderIs {
        return wfwc_rule_core::screen::what_a_folder_is(
            path,
            self.folder_leads_to.clone(),
            Some(&WindowsPath::new(r"C:\Windows")),
        );
    }
    fn waiting_program(
        &mut self,
        _port: u16,
        _protocol: wfwc_rule_core::PortProtocol,
    ) -> ReadAnswer<wfwc_rule_core::screen::WaitingProgram> {
        return self.listening.clone();
    }
    fn all_other_rules(&mut self) -> Result<Vec<OtherRule>, String> {
        return self.all_other_rules.clone();
    }
    fn new_rule_id(&mut self) -> String {
        self.new_ids += 1;
        return format!("r{}", self.new_ids);
    }
    fn current_boot_id(&mut self) -> u32 {
        return self.boot_id;
    }
    fn firewall_report(&mut self) -> Result<crate::environment::FirewallReport, String> {
        if let Some(message) = &self.firewall_error {
            return Err(message.clone());
        }
        return Ok(self.firewall.clone());
    }
    fn find_program_on_path(
        &mut self,
        word: &str,
    ) -> Option<ProgramMatch> {
        return self.path_programs.get(word).cloned();
    }
    fn place_presence(
        &mut self,
        path: &WindowsPath,
    ) -> crate::environment::PlacePresence {
        return self
            .place_presences
            .get(path.as_str())
            .copied()
            .unwrap_or(crate::environment::PlacePresence::Present);
    }
    fn install_folder_protected(&mut self) -> Result<bool, String> {
        return self.install_folder_protected.clone();
    }
    fn show_still_searching(
        &mut self,
        found: u32,
    ) {
        let screen = wfwc_rule_core::screen::still_searching_found_screen(found);
        crate::output::show_screen(self, &screen);
    }
    fn perform_change(
        &mut self,
        change: &ConfirmedChange,
    ) -> ChangeAnswer {
        self.change_calls += 1;
        self.change_requests.push(change.clone());
        if !self.elevated && !self.setup_session_open {
            self.permission_windows += 1;
        }
        self.setup_session_open = false;
        let answer: ChangeAnswer = self
            .change_answers
            .pop_front()
            .unwrap_or(ChangeAnswer::NoAnswer);
        // A changed allow over rules deletes those rules from the host's rule list.
        if matches!(answer, ChangeAnswer::Changed { .. })
            && let ConfirmedChange::PutAnswerOverRules {
                blocking_rules,
                ..
            } = change
            && let Ok(rules) = &mut self.all_other_rules
        {
            rules.retain(|rule| {
                return !blocking_rules
                    .iter()
                    .any(|removed| return removed.name == rule.name);
            });
        }
        return answer;
    }
    fn install_folder(&mut self) -> WindowsPath {
        return WindowsPath::new(r"C:\Program Files\wfwc");
    }
    fn program_path(&self) -> String {
        return self.program_path.clone();
    }
    fn inspect_setup(&mut self) -> Result<SetupState, String> {
        return self.setup_state.clone();
    }
    fn takeover_plan(&mut self) -> Result<TakeoverPlan, String> {
        return match self.takeover_plans.pop_front() {
            Some(next) => next,
            None => self.takeover_plan.clone(),
        };
    }
    fn takeover_service_fingerprint(&mut self) -> Result<FileFingerprint, String> {
        return self.takeover_service_fingerprint.clone();
    }
    fn perform_setup(
        &mut self,
        steps: &[SetupStep],
    ) -> SetupOutcome {
        self.setup_steps_seen.push(steps.to_vec());
        // `next` is the scripted outcome for this call or the fallback outcome.
        let next: SetupOutcome = match self.setup_outcomes.pop_front() {
            Some(outcome) => outcome,
            None => self.setup_outcome.clone(),
        };
        if !self.elevated && !steps.is_empty() {
            self.permission_windows += 1;
            if matches!(
                next,
                SetupOutcome::Done(_) | SetupOutcome::TakeoverDone { .. }
            ) {
                self.setup_session_open = true;
            }
        }
        // A successful put-back makes the next plan read the ordinary offer.
        if matches!(next, SetupOutcome::TakeoverPutBack { .. })
            && let Ok(plan) = &mut self.takeover_plan
        {
            plan.rolling_back = false;
            plan.unfinished = false;
        }
        return next;
    }
    fn service_state(&mut self) -> ReadAnswer<ServiceStateView> {
        return self.service_state_answer.clone();
    }
    fn service_stopped(&mut self) -> ReadAnswer<StoppedView> {
        return self.service_stopped_answer.clone();
    }
    fn service_answers(&mut self) -> ReadAnswer<AnswersView> {
        return self.service_answers_answer.clone();
    }
    fn service_resolve(
        &mut self,
        _word: &str,
        last_shown: Vec<RefusedProgram>,
    ) -> ReadAnswer<ResolvedWord> {
        self.resolved_last_shown = last_shown;
        return self.service_resolve_answer.clone();
    }
    fn service_takeover_kept(&mut self) -> ReadAnswer<TakeoverKeptView> {
        return self.service_takeover_kept_answer.clone();
    }
    fn finish_setup(&mut self) {
        self.setup_session_open = false;
    }
    fn raised_change_ready(&self) -> bool {
        return !self.elevated && self.setup_session_open;
    }
    fn uninstall_inventory(&mut self) -> Result<UninstallInventory, String> {
        return self.uninstall_inventory_answer.clone();
    }
    fn perform_uninstall(
        &mut self,
        keep_decisions: bool,
    ) -> UninstallOutcome {
        self.uninstall_calls.push(keep_decisions);
        if !self.elevated {
            self.permission_windows += 1;
        }
        return self.uninstall_outcome.clone();
    }
    fn uninstall_in_progress(&mut self) -> bool {
        return self.uninstall_pending;
    }
    fn install_entry_present(&mut self) -> Result<bool, String> {
        return self.install_entry.clone();
    }
    fn remove_person_state(&mut self) {
        self.person_state_removed = true;
    }
}

/// Runs one command line against a fake and returns its exit code and output.
pub fn run_words(
    env: &mut FakeEnvironment,
    words: &[&str],
) -> (i32, String) {
    let mut args: Vec<String> = Vec::from(["wfwc".to_string()]);
    for word in words {
        args.push((*word).to_string());
    }
    let color: bool = env.color;
    let code: i32 = crate::run_command_line(args.as_slice(), color, env);
    return (code, env.output.clone());
}
