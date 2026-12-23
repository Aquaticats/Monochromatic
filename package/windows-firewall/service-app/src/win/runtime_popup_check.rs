//! What:
//!     Rechecking the pop-up program's file stamp on a worker before showing the window and before applying its answer.
//! Why:
//!     A first signature read of a large program can take seconds and must not stop the service answering other clients.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! function spawnPopupFileCheck(runtime: Runtime, number: number, path: WindowsPath): void
//! class Runtime { handlePopupFileChecked(number: number, result: ...): void }
//! ```

/// What:
///     `crate::core::ServiceCore` is the decision state the worker clones and the completion handlers update.
/// Why:
///     The worker caches signature rows and the runtime merges them back before deciding.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { ServiceCore } from '../core';
/// ```
use crate::core::ServiceCore;
/// What:
///     `crate::data::SignatureCacheEntry` is one cached signature row keyed by path,
///     size and modification time.
/// Why:
///     The worker hands its new rows back so the answer-time check hits the cache.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { SignatureCacheEntry } from '../data';
/// ```
use crate::data::SignatureCacheEntry;
/// What:
///     `crate::popup_question::{ build_question, to_json_line }` build the question line once the file stamp is known.
/// Why:
///     The signer shown in the window comes from the service's own check.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { buildQuestion, toJsonLine } from '../popup_question';
/// ```
use crate::popup_question::{
    build_question,
    to_json_line,
};
/// What:
///     `crate::popup_session::SessionChoice` is the pure choice of the session at the screen.
/// Why:
///     The session must still be eligible when the slow check finishes.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { SessionChoice } from '../popup_session';
/// ```
use crate::popup_session::SessionChoice;
/// What:
///     `crate::popup_types::PopupFileStamp` records the file's size,
///     time and signer for comparison.
/// Why:
///     Question time and answer time compare the same plain stamp.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { PopupFileStamp } from '../popup_types';
/// ```
use crate::popup_types::PopupFileStamp;
/// What:
///     `crate::win::acl::check_program_folder_safe` checks the service program folder.
/// Why:
///     The window starts only from a folder ordinary users cannot write to.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import * as acl from './acl';
/// ```
use crate::win::acl;
/// What:
///     `crate::win::eventlog::error` logs a failure while taking back an applied pop-up answer.
/// Why:
///     A failed rollback must be visible in Event Viewer.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import * as eventlog from './eventlog';
/// ```
use crate::win::eventlog;
/// What:
///     `crate::win::popup_process::{ StartPopupRequest, start_popup_window }` start the window.
/// Why:
///     The start handler runs after the worker has checked the file.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { StartPopupRequest, startPopupWindow } from './popup_process';
/// ```
use crate::win::popup_process::{
    StartPopupRequest,
    start_popup_window,
};
/// What:
///     `crate::win::popup_session_windows::choose_session_from_windows` reads Windows session facts.
/// Why:
///     The start handler confirms the session is still eligible after the slow check.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { chooseSessionFromWindows } from './popup_session_windows';
/// ```
use crate::win::popup_session_windows::choose_session_from_windows;
/// What:
///     `crate::win::runtime::{ PendingPopupAnswer, PendingPopupStart, Runtime, RuntimeEvent }`
///     are the runtime types these handlers update.
/// Why:
///     The worker sends its checked stamp back on the runtime's event queue.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { PendingPopupAnswer, PendingPopupStart, Runtime, RuntimeEvent } from './runtime';
/// ```
use crate::win::runtime::{
    PendingPopupAnswer,
    PendingPopupStart,
    Runtime,
    RuntimeEvent,
};
/// What:
///     `crate::win::runtime_files::{ modified_seconds, real_path_text, signer_with_cache }`
///     read the file facts the service uses for the stamp.
/// Why:
///     The worker uses the same tested filesystem helpers as other change paths.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { modifiedSeconds, realPathText, signerWithCache } from './runtime_files';
/// ```
use crate::win::runtime_files;
/// What:
///     `crate::win::runtime_popup::program_paths` finds the service's sibling program paths.
/// Why:
///     The window starts by full path from the service folder.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { programPaths } from './runtime_popup';
/// ```
use crate::win::runtime_popup::program_paths;
/// What:
///     `crate::win::runtime_popup_apply::reply_reason` extracts the refusal reason from a change reply.
/// Why:
///     A pop-up answer that decides nothing reports its reason as trouble.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { replyReason } from './runtime_popup_apply';
/// ```
use crate::win::runtime_popup_apply::reply_reason;
/// What:
///     `std::sync::mpsc::Sender` sends the worker's result to the runtime thread.
/// Why:
///     The check runs off the thread that owns state and Windows rules.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Message channel sender to the main event loop.
/// ```
use std::sync::mpsc::Sender;
/// What:
///     `std::thread` spawns the file check worker.
/// Why:
///     A slow signature read must not block the runtime loop.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { Worker } from 'node:worker_threads';
/// ```
use std::thread;
/// What:
///     `wfwc_rule_core::WindowsPath` is the case-insensitive program path type.
/// Why:
///     The stamp and question use the same path type.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { WindowsPath } from 'wfwc-rule-core';
/// ```
use wfwc_rule_core::WindowsPath;
/// What:
///     `wfwc_windows_access::{ firewall_rules, now_unix_seconds }` read Windows rules and the clock.
/// Why:
///     The answer handler plans against today's rules and stamps the answer with the current time.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { firewallRules, nowUnixSeconds } from 'wfwc-windows-access';
/// ```
use wfwc_windows_access::{
    firewall_rules,
    now_unix_seconds,
};

/// What:
///     `observe_popup_file` reads the asked program's path,
///     size,
///     time and service-checked signer from one worker's core clone.
/// Why:
///     The file is looked at again before an answer is applied and its signer never comes from the window.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function observePopupFile(core: ServiceCore, path: WindowsPath): PopupFileStamp
/// ```
fn observe_popup_file(
    core: &mut ServiceCore,
    path: &WindowsPath,
) -> Result<PopupFileStamp, String> {
    let metadata: std::fs::Metadata = std::fs::metadata(path.as_str()).map_err(|error| {
        return format!("cannot read the program file {}: {error}", path.as_str());
    })?;
    if !metadata.is_file() {
        return Err(format!("the program {} is no longer a file", path.as_str()));
    }
    let real_text: String = runtime_files::real_path_text(path.as_str())?;
    let signature = runtime_files::signer_with_cache(core, path)?;
    let signer: Option<String> = signature
        .company()
        .map(|company| return company.to_string());
    return Ok(PopupFileStamp {
        real_path: WindowsPath::new(real_text.as_str()),
        size: metadata.len(),
        modified_seconds: runtime_files::modified_seconds(&metadata),
        signer,
    });
}

/// What:
///     `spawn_popup_file_check` runs the pop-up file stamp read on a worker and reports it as `PopupFileChecked`.
/// Why:
///     A first signature read of a large program must not stop the service answering nobody.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function spawnPopupFileCheck(runtime: Runtime, number: number, path: WindowsPath): void
/// ```
pub(crate) fn spawn_popup_file_check(
    runtime: &Runtime,
    number: u64,
    path: WindowsPath,
) {
    let mut worker_core: ServiceCore = runtime.core.clone();
    let sender: Sender<RuntimeEvent> = runtime.sender.clone();
    let _worker = thread::spawn(move || {
        let result = observe_popup_file(&mut worker_core, &path).map(|stamp| {
            return (stamp, worker_core.data.signature_cache);
        });
        let _ = sender.send(RuntimeEvent::PopupFileChecked {
            number,
            result,
        });
    });
}

/// What:
///     `merge_popup_signature_cache` adds the worker's new signature rows to the runtime's cache.
/// Why:
///     The answer-time check then finds the row the start check just read.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function mergePopupSignatureCache(core: ServiceCore, entries: SignatureCacheEntry[]): void
/// ```
fn merge_popup_signature_cache(
    core: &mut ServiceCore,
    entries: Vec<SignatureCacheEntry>,
) {
    for entry in entries {
        let known: bool = core.data.signature_cache.iter().any(|existing| {
            return existing.path == entry.path
                && existing.size == entry.size
                && existing.modified_seconds == entry.modified_seconds;
        });
        if !known {
            core.data.signature_cache.push(entry);
        }
    }
}

/// The worker-result methods of `Runtime`.
impl Runtime {
    /// What:
    ///     `handle_popup_file_checked` routes one finished worker check to the start or answer handler.
    /// Why:
    ///     One event carries the checked stamp for whichever question was waiting.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// handlePopupFileChecked(number: number, result: Result<[PopupFileStamp, SignatureCacheEntry[]], string>): void
    /// ```
    pub(crate) fn handle_popup_file_checked(
        &mut self,
        number: u64,
        result: Result<(PopupFileStamp, Vec<SignatureCacheEntry>), String>,
    ) {
        let start_number: Option<u64> = self
            .pending_popup_start
            .as_ref()
            .map(|pending| return pending.number);
        if start_number == Some(number)
            && let Some(started) = self.pending_popup_start.take()
        {
            self.handle_popup_file_started(started, result);
            return;
        }
        let answer_number: Option<u64> = self
            .pending_popup_answer
            .as_ref()
            .map(|pending| return pending.number);
        if answer_number == Some(number)
            && let Some(answered) = self.pending_popup_answer.take()
        {
            self.handle_popup_answer_checked(answered, result);
        }
    }

    /// What:
    ///     `handle_popup_file_started` builds and starts the window once the question file was checked.
    /// Why:
    ///     The window shows the service-checked signer and still requires an eligible session.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// handlePopupFileStarted(pending: PendingPopupStart, result: Result<[PopupFileStamp, SignatureCacheEntry[]], string>): void
    /// ```
    fn handle_popup_file_started(
        &mut self,
        pending: PendingPopupStart,
        result: Result<(PopupFileStamp, Vec<SignatureCacheEntry>), String>,
    ) {
        let question_still_open: bool = self.core.open_question_number == pending.number
            && self.core.open_question.as_ref() == Some(&pending.event);
        if !question_still_open {
            return;
        }
        let now: i64 = now_unix_seconds().unwrap_or(0);
        let stamp: PopupFileStamp = match result {
            Ok((stamp, signature_cache)) => {
                merge_popup_signature_cache(&mut self.core, signature_cache);
                stamp
            }
            Err(message) => {
                self.core.finish_question_without_answer(now);
                self.report_trouble("popup", Some(message.as_str()));
                return;
            }
        };
        let session_id: u32 = match choose_session_from_windows() {
            Ok(SessionChoice::Eligible {
                session_id,
            }) if session_id == pending.session_id => session_id,
            Ok(_) => {
                self.core.finish_question_without_answer(now);
                return;
            }
            Err(message) => {
                self.core.finish_question_without_answer(now);
                self.report_trouble("popup", Some(message.as_str()));
                return;
            }
        };
        let signer: Option<String> = stamp.signer.clone();
        let question = match build_question(&pending.event, signer.clone()) {
            Ok(question) => question,
            Err(message) => {
                self.core.finish_question_without_answer(now);
                self.report_trouble("popup", Some(message.as_str()));
                return;
            }
        };
        let question_line: String = match to_json_line(&question) {
            Ok(line) => line,
            Err(message) => {
                self.core.finish_question_without_answer(now);
                self.report_trouble("popup", Some(message.as_str()));
                return;
            }
        };
        let (folder, popup_path, _wfwc_path) = match program_paths() {
            Ok(paths) => paths,
            Err(message) => {
                self.core.finish_question_without_answer(now);
                self.report_trouble("popup", Some(message.as_str()));
                return;
            }
        };
        if !popup_path.is_file() {
            self.core.finish_question_without_answer(now);
            let message: String = format!(
                "the pop-up window program {} is missing from the service folder",
                popup_path.display()
            );
            self.report_trouble("popup", Some(message.as_str()));
            return;
        }
        if let Err(message) = acl::check_program_folder_safe(popup_path.as_path()) {
            self.core.finish_question_without_answer(now);
            self.report_trouble("popup", Some(message.as_str()));
            return;
        }
        let request = StartPopupRequest {
            number: pending.number,
            event: pending.event,
            signer,
            stamp,
            session_id,
            question_line,
            popup_path: popup_path.to_string_lossy().into_owned(),
            working_directory: folder.to_string_lossy().into_owned(),
            deadline_unix_seconds: now
                .saturating_add(crate::popup_flow::POPUP_WINDOW_LIMIT_SECONDS),
        };
        match start_popup_window(request, self.sender.clone()) {
            Ok(active) => {
                self.active_popup = Some(active);
                self.report_trouble("popup", None);
            }
            Err(message) => {
                self.core.finish_question_without_answer(now);
                let text: String = format!("cannot start the pop-up window: {message}");
                self.report_trouble("popup", Some(text.as_str()));
            }
        }
    }

    /// What:
    ///     `handle_popup_answer_checked` applies the parsed answer after the worker rechecked the file.
    /// Why:
    ///     The answer is applied only when the file still matches what the person was shown.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// handlePopupAnswerChecked(pending: PendingPopupAnswer, result: Result<[PopupFileStamp, SignatureCacheEntry[]], string>): void
    /// ```
    fn handle_popup_answer_checked(
        &mut self,
        pending: PendingPopupAnswer,
        result: Result<(PopupFileStamp, Vec<SignatureCacheEntry>), String>,
    ) {
        let now: i64 = now_unix_seconds().unwrap_or(0);
        let rechecked: PopupFileStamp = match result {
            Ok((stamp, signature_cache)) => {
                merge_popup_signature_cache(&mut self.core, signature_cache);
                stamp
            }
            Err(message) => {
                self.core.finish_question_without_answer(now);
                let text: String =
                    format!("the program changed while the window was open: {message}");
                self.report_trouble("popup", Some(text.as_str()));
                return;
            }
        };
        let existing = match firewall_rules() {
            Ok(existing) => existing,
            Err(error) => {
                let message: String = format!("cannot read the Windows firewall rules: {error}");
                eventlog::error(&message);
                self.core.finish_question_without_answer(now);
                self.report_trouble("popup", Some(message.as_str()));
                return;
            }
        };
        // `refresh_known_rules` rechecks the fresh rules against a question that stood while a rule was added.
        if let Err(error) = crate::win::runtime_refusal_rules::refresh_known_rules(
            &mut self.core,
            existing.as_slice(),
        ) {
            eventlog::error(&format!("cannot read the policy firewall rules: {error}"));
        }
        let before: ServiceCore = self.core.clone();
        let outcome = self.core.apply_popup_answer(
            pending.number,
            &pending.event,
            &pending.answer,
            pending.signer.clone(),
            &pending.stamp,
            &rechecked,
            existing.as_slice(),
            now,
            self.boot_id,
        );
        if outcome.superseded_by_rule {
            self.report_trouble("popup", None);
            return;
        }
        if outcome.needs_permission {
            self.dirty = true;
            if let Err(error_text) = self.save_state_now() {
                self.core = before;
                self.core.finish_pending_permission_without_answer(now);
                let text: String = format!("cannot save the service state: {error_text}");
                self.report_trouble("popup", Some(text.as_str()));
                return;
            }
            match self.start_permission_for_pending(pending.number, pending.session_id, now) {
                Ok(launcher) => {
                    self.permission_launcher = Some(launcher);
                    self.report_trouble("popup", None);
                }
                Err(message) => {
                    self.core.finish_pending_permission_without_answer(now);
                    let text: String = format!("cannot ask Windows for permission: {message}");
                    self.report_trouble("popup", Some(text.as_str()));
                }
            }
            return;
        }
        let Some(plan) = outcome.change.plan else {
            let reason: String = match reply_reason(&outcome.change.reply) {
                Some(text) => text,
                None => "the pop-up answer decided nothing".to_string(),
            };
            self.core.finish_question_without_answer(now);
            self.report_trouble("popup", Some(reason.as_str()));
            return;
        };
        match self.apply_popup_plan(before, &plan, now) {
            Ok(()) => self.report_trouble("popup", None),
            Err(message) => self.report_trouble("popup", Some(message.as_str())),
        }
    }
}
