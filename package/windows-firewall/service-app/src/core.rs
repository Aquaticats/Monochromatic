//! What:
//!     The pure service decision state:
//!     its data,
//!     the undecided queue,
//!     read replies,
//!     signature cache and plan application.
//! Why:
//!     What decides lives here with no Windows call,
//!     so every branch is tested on Linux.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! export class ServiceCore {
//!   constructor(data: ServiceData);
//!   data: ServiceData;
//! }
//! ```

/// What:
///     `std::sync::Arc` shares the cached Windows rules between the runtime and worker clones.
///     Its sibling `Rc` is single-threaded and would not cross to the worker threads.
/// Why:
///     Cloning the core for a folder worker must not copy thousands of rule strings.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Shared immutable reference across threads.
/// ```
use std::sync::Arc;
/// What:
///     `std::collections::BTreeSet` keeps unique names and watched roots in stable order.
/// Why:
///     Managed rule names and watch-root pruning need one stable unique list.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in: `new Set()`.
/// ```
use std::collections::BTreeSet;

/// What:
///     `crate::core_cache::present_file_still_needed` checks whether any rule keeps one present file.
/// Why:
///     Plan finishing keeps only present files that answers still cover.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { presentFileStillNeeded } from './core_cache';
/// ```
use crate::core_cache::present_file_still_needed;
/// What:
///     `crate::data::{ FolderCheckTime, ServiceData }` are the persisted state and check-time records.
/// Why:
///     The core owns one `ServiceData` and prunes its folder check times after a plan.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { FolderCheckTime, ServiceData } from './data.ts';
/// ```
use crate::data::{
    FolderCheckTime,
    ServiceData,
};
/// What:
///     `crate::paths::all_watch_roots` lists the folders a set of rules watches.
/// Why:
///     State and pruning both count or filter watch roots from the stored rules.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { allWatchRoots } from './paths.ts';
/// ```
use crate::paths::all_watch_roots;
/// What:
///     `crate::reconcile::{ FirewallPlan, plan_reconcile }` builds the Windows rule change plan.
/// Why:
///     The core turns answer changes into the same reconcile plan every tick uses.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { FirewallPlan, planReconcile } from './reconcile.ts';
/// ```
use crate::reconcile::{
    FirewallPlan,
    plan_reconcile,
};
/// What:
///     `wfwc_rule_core::{ Expiry, LookupInput, PresentFile, ResolvedWord, Rule, Target, WindowsPath, resolve_word }`
///     are the stored answer values and the word lookup.
/// Why:
///     Read replies report answers,
///     folder counts and resolved words from these values.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { Expiry, LookupInput, PresentFile, ResolvedWord, Rule, Target, WindowsPath, resolveWord } from 'wfwc_rule_core';
/// ```
use wfwc_rule_core::{
    Expiry,
    LookupInput,
    PresentFile,
    ResolvedWord,
    Rule,
    Target,
    WindowsPath,
    resolve_word,
};
/// What:
///     `wfwc_service_messages::{ AnswerView, AnswersView, Remaining, Reply, Request, ServiceStateView, UndecidedEvent }`
///     are the reply values the service sends.
/// Why:
///     Every read request builds one of these replies with plain values.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { AnswerView, AnswersView, Remaining, Reply, Request, ServiceStateView, StoppedView, UndecidedEvent } from 'wfwc_service_messages';
/// ```
use wfwc_service_messages::{
    AnswerView,
    AnswersView,
    DecidedBy,
    Remaining,
    Reply,
    Request,
    ServiceStateView,
    TakeoverKeptView,
    UndecidedEvent,
};
/// What:
///     `crate::refusal_cause::RefusalContext` is Windows' outbound default and active network kinds.
/// Why:
///     The core decides whether a refusal asks a question from this context.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { RefusalContext } from './refusal_cause.ts';
/// ```
use crate::refusal_cause::RefusalContext;
/// What:
///     `wfwc_windows_access::{ BlockingRule, BlockingRuleName, FirewallRule }` are the plain Windows rule,
///     rule name and cached match rule.
/// Why:
///     The core plans against Windows rules and matches refusals against the cached match rules.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { BlockingRule, BlockingRuleName, FirewallRule } from 'wfwc_windows_access';
/// ```
use wfwc_windows_access::{
    BlockingRule,
    BlockingRuleName,
    FirewallRule,
};

/// What:
///     `ServiceCore` holds the persistent service data and the transient undecided and notice queues.
///     Its sibling is `ServiceData` alone,
///     which would drop queued notices and undecided events on restart.
/// Why:
///     One value answers read requests,
///     changes answers and produces reconcile plans for tests and the service.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// class ServiceCore {
///   data: ServiceData;
///   open_question: UndecidedEvent | null;
///   noticeChecks: WindowsPath[];
/// }
/// ```
#[derive(Clone)]
pub struct ServiceCore {
    /// The persistent service state.
    pub data: ServiceData,
    /// The one undecided refusal that may become the open pop-up question.
    pub open_question: Option<UndecidedEvent>,
    /// The number given to the open pop-up question,
    /// or zero when none is open.
    pub open_question_number: u64,
    /// The answer waiting for Windows' permission window,
    /// when one does.
    pub pending_permission: Option<crate::popup_types::PendingPermission>,
    /// Refused destinations that recently failed to show a window and must wait.
    pub quiet_questions: Vec<crate::popup_types::QuietQuestion>,
    /// Watch roots queued by recent Windows folder notices,
    /// waiting for one scan each.
    pub notice_checks: Vec<WindowsPath>,
    /// The rules and folders the take-over left alone,
    /// as the read channel hands their reasons to the signed-in person.
    pub takeover_kept: TakeoverKeptView,
    /// The cached Windows rules converted for refusal matching.
    pub known_blocking_rules: Arc<Vec<BlockingRule>>,
    /// The registry rule-id to display-name map used for the event's filter origin.
    pub known_rule_names: Arc<Vec<BlockingRuleName>>,
    /// Windows' outbound default and active network kinds for refusal decisions.
    pub refusal_context: RefusalContext,
}

/// Building and reading the core's state.
impl ServiceCore {
    /// What:
    ///     `ServiceCore::new` wraps loaded state with empty transient queues.
    /// Why:
    ///     Every service start begins from the persisted state and fresh waiting queues.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// constructor(data: ServiceData)
    /// ```
    pub fn new(data: ServiceData) -> Self {
        // `Self { ... }` builds the core with the loaded data and empty queues.
        return Self {
            data,
            open_question: None,
            open_question_number: 0,
            pending_permission: None,
            quiet_questions: Vec::new(),
            notice_checks: Vec::new(),
            takeover_kept: TakeoverKeptView::default(),
            known_blocking_rules: Arc::new(Vec::new()),
            known_rule_names: Arc::new(Vec::new()),
            refusal_context: RefusalContext::default(),
        };
    }

    /// What:
    ///     `reconcile_plan` computes the desired Windows rules and the plan against `existing`.
    /// Why:
    ///     Start,
    ///     every change and the periodic check all call this one plan.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// reconcilePlan(existing: FirewallRule[], now: number, boot: number): FirewallPlan
    /// ```
    pub fn reconcile_plan(
        &self,
        existing: &[FirewallRule],
        now_unix_seconds: i64,
        current_boot_id: u32,
    ) -> FirewallPlan {
        return plan_reconcile(
            self.data.rules.as_slice(),
            self.data.present.as_slice(),
            self.data.managed_rule_names.as_slice(),
            existing,
            now_unix_seconds,
            current_boot_id,
        );
    }

    /// What:
    ///     `prepare_plan` writes the wanted rules and the union of owned names before Windows is changed.
    /// Why:
    ///     If the service is killed mid-change,
    ///     the next start knows every rule it must repair or remove.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// preparePlan(plan: FirewallPlan): void
    /// ```
    pub fn prepare_plan(
        &mut self,
        plan: &FirewallPlan,
    ) {
        if plan.answer_rules {
            self.data.wanted_rules = plan.desired_rules.clone();
            let mut names: BTreeSet<String> = BTreeSet::new();
            for name in &self.data.managed_rule_names {
                names.insert(name.clone());
            }
            for name in &plan.managed_rule_names_after {
                names.insert(name.clone());
            }
            self.data.managed_rule_names = names.into_iter().collect();
        }
        self.data.older_rule_count = plan.older_rule_count;
    }

    /// What:
    ///     `finish_plan` records the wanted rules and exact owned names after Windows accepted the plan.
    /// Why:
    ///     Old rule names are forgotten only after their rules were removed.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// finishPlan(plan: FirewallPlan): void
    /// ```
    pub fn finish_plan(
        &mut self,
        plan: &FirewallPlan,
    ) {
        if plan.answer_rules {
            self.data.wanted_rules = plan.desired_rules.clone();
            self.data.managed_rule_names = plan.managed_rule_names_after.clone();
        }
        self.data.older_rule_count = plan.older_rule_count;
        let rules: Vec<Rule> = self.data.rules.clone();
        let mut kept_present: Vec<PresentFile> = Vec::new();
        for file in self.data.present.drain(..) {
            if present_file_still_needed(&file, rules.as_slice()) {
                kept_present.push(file);
            }
        }
        self.data.present = kept_present;
        let roots: Vec<WindowsPath> = all_watch_roots(self.data.rules.as_slice());
        let mut kept_checks: Vec<FolderCheckTime> = Vec::new();
        for entry in self.data.last_folder_checks.drain(..) {
            if roots.contains(&entry.folder) {
                kept_checks.push(entry);
            }
        }
        self.data.last_folder_checks = kept_checks;
        let mut kept_notices: Vec<WindowsPath> = Vec::new();
        for root in self.notice_checks.drain(..) {
            if roots.contains(&root) {
                kept_notices.push(root);
            }
        }
        self.notice_checks = kept_notices;
        self.prune_countdown_rule_ids();
    }

    /// What:
    ///     `state_view` builds the service and recording state reply value.
    /// Why:
    ///     A reader sees whether the service runs,
    ///     whether refusals are recorded and older rule counts.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// stateView(now: number, boot: number, windowsLetsProgramsOut: boolean | undefined): ServiceStateView
    /// ```
    pub fn state_view(
        &self,
        now_unix_seconds: i64,
        current_boot_id: u32,
        windows_lets_programs_out: Option<bool>,
    ) -> ServiceStateView {
        let mut folder_count: u32 = 0;
        for rule in &self.data.rules {
            if matches!(rule.target, Target::Folder { .. }) {
                folder_count = folder_count.saturating_add(1);
            }
        }
        let watched: Vec<WindowsPath> = all_watch_roots(self.data.rules.as_slice());
        return ServiceStateView {
            service_running: true,
            protocol_version: wfwc_service_messages::PROTOCOL_VERSION,
            recording: self.data.recording,
            boot_id: current_boot_id,
            now_unix_seconds,
            answer_count: u32::try_from(self.data.rules.len()).unwrap_or(u32::MAX),
            folder_count,
            older_rule_count: self.data.older_rule_count,
            wanted_rule_count: u32::try_from(self.data.wanted_rules.len()).unwrap_or(u32::MAX),
            watched_folder_count: u32::try_from(watched.len()).unwrap_or(u32::MAX),
            // `match` reads the saved undo record without taking it.
            last_change: match self.data.undo.as_ref() {
                Some(saved) => crate::undo_view::last_change_view(
                    saved,
                    now_unix_seconds,
                    current_boot_id,
                    windows_lets_programs_out,
                ),
                None => None,
            },
        };
    }

    /// What:
    ///     `answers_view` lists every stored answer with its remaining life and folder program count.
    /// Why:
    ///     `wfwc rules` shows each answer,
    ///     how long remains and how many programs a folder holds.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// answersView(now: number, boot: number): AnswersView
    /// ```
    pub fn answers_view(
        &self,
        now_unix_seconds: i64,
        current_boot_id: u32,
    ) -> AnswersView {
        // `Vec::new()` starts the answer view list empty.
        let mut answers: Vec<AnswerView> = Vec::new();
        for rule in &self.data.rules {
            let remaining: Remaining = self.remaining_for(rule, now_unix_seconds, current_boot_id);
            let folder_program_count: Option<u32> = match &rule.target {
                Target::Folder {
                    path,
                } => {
                    let mut count: u32 = 0;
                    for file in &self.data.present {
                        if file.path.is_in_folder(path) {
                            count = count.saturating_add(1);
                        }
                    }
                    // `Some(count)` wraps the folder's program count for this folder answer.
                    Some(count)
                }
                _ => None,
            };
            // `DecidedBy::Person` marks ordinary answers while a recorded countdown id marks the others.
            let mut counted_down: bool = false;
            for counted_id in &self.data.countdown_rule_ids {
                if counted_id == &rule.id {
                    counted_down = true;
                    break;
                }
            }
            let decided_by: DecidedBy = if counted_down {
                DecidedBy::Countdown
            } else {
                DecidedBy::Person
            };
            // `Rule` is a copy of the stored answer with its target path spelled as Windows writes it on disk.
            let mut stored_rule: Rule = rule.clone();
            crate::path_as_written_on_disk::write_target_as_on_disk(&mut stored_rule.target);
            answers.push(AnswerView {
                rule: stored_rule,
                remaining,
                folder_program_count,
                decided_by,
            });
        }
        return AnswersView {
            now_unix_seconds,
            current_boot_id,
            answers,
        };
    }

    /// What:
    ///     `remaining_for` turns one stored answer's expiry into remaining time at `now`.
    /// Why:
    ///     A stored time expiry is shown as seconds left,
    ///     while restart and lasting answers name themselves.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// remainingFor(rule: Rule, now: number, boot: number): Remaining
    /// ```
    fn remaining_for(
        &self,
        rule: &Rule,
        now_unix_seconds: i64,
        _current_boot_id: u32,
    ) -> Remaining {
        return match &rule.expiry {
            Expiry::At {
                unix_seconds,
            } => {
                let left: i64 = unix_seconds.saturating_sub(now_unix_seconds).max(0);
                Remaining::Seconds {
                    seconds: u64::try_from(left).unwrap_or(0),
                }
            }
            Expiry::UntilRestart {
                ..
            } => Remaining::UntilRestart,
            Expiry::Forever => Remaining::Forever,
        };
    }

    /// What:
    ///     `resolve_with_input` answers one typed word from the caller's lookup sources and last shown list.
    /// Why:
    ///     Turning a word into programs needs no Windows call once the sources are passed in.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// resolveWithInput(input: LookupInput, word: string, lastShown: RefusedProgram[]): ResolvedWord
    /// ```
    pub fn resolve_with_input(
        &self,
        input: &LookupInput,
        word: &str,
        last_shown: Vec<wfwc_rule_core::RefusedProgram>,
    ) -> ResolvedWord {
        let mut copy: LookupInput = input.clone();
        copy.last_shown = last_shown;
        return resolve_word(&copy, word);
    }

    /// What:
    ///     `read_request` answers every read-channel request that needs no waiting.
    /// Why:
    ///     One pure entry point covers ServiceState,
    ///     Stopped,
    ///     Answers and ResolveWord for Linux tests.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// readRequest(request: Request, input: LookupInput, now: number, boot: number,
    ///   windowsLetsProgramsOut: boolean | undefined): Reply
    /// ```
    pub fn read_request(
        &mut self,
        request: &Request,
        lookup_input: LookupInput,
        now_unix_seconds: i64,
        current_boot_id: u32,
        windows_lets_programs_out: Option<bool>,
    ) -> Reply {
        match request {
            Request::ReadState => {
                return Reply::ServiceState {
                    state: self.state_view(
                        now_unix_seconds,
                        current_boot_id,
                        windows_lets_programs_out,
                    ),
                };
            }
            Request::ReadStopped => {
                self.prune_explained(now_unix_seconds, current_boot_id);
                return Reply::Stopped {
                    list: self.stopped_view(),
                };
            }
            Request::ReadAnswers => {
                return Reply::Answers {
                    list: self.answers_view(now_unix_seconds, current_boot_id),
                };
            }
            Request::ReadTakeoverKept => {
                return Reply::TakeoverKept {
                    list: self.takeover_kept.clone(),
                };
            }
            Request::ReadWaitingProgram {
                ..
            } => {
                return Reply::Refused {
                    reason: "listing waiting programs needs Windows".to_string(),
                };
            }
            Request::ResolveWord {
                word,
                last_shown,
            } => {
                let resolved: ResolvedWord =
                    self.resolve_with_input(&lookup_input, word.as_str(), last_shown.clone());
                return Reply::Resolved {
                    resolved,
                };
            }
            _ => {
                return Reply::Refused {
                    reason: "this request is not a read request".to_string(),
                };
            }
        }
    }
}

/// What:
///     `mod tests` declares the sidecar test file `core_tests.rs` beside `core.rs`,
///     where the core controls live.
/// Why:
///     The core checks run on Linux against plain values without Windows,
///     and repository rule `rust/tests-in-sidecars` keeps each file's tests in a sidecar.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // `core_tests.rs` beside `core.rs`.
/// ```
#[cfg(test)]
#[path = "core_tests.rs"]
mod tests;
