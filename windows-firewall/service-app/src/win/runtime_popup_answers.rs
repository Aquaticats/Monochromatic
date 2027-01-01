//! What:
//!     Applying a finished pop-up answer and ending a permission waiting.
//! Why:
//!     These pop-up answer methods live in a sibling file under the repository code-line limit.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! class Runtime {
//!   handlePopupFinished(number: number, result: Result<string, string>): void;
//!   handlePermissionFinished(number: number, result: Result<void, string>): void;
//! }
//! ```

/// What:
///     `crate::popup_answer::parse_answer_line` checks the answer line from the window.
/// Why:
///     Nothing from outside is applied before its size and form are checked.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { parse_answer_line } from '../popup_answer';
/// ```
use crate::popup_answer::parse_answer_line;
/// What:
///     `crate::popup_flow::PENDING_PERMISSION_LIFETIME_SECONDS` bounds how long a permission waiting lasts.
/// Why:
///     The launcher shares that same deadline.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { PENDING_PERMISSION_LIFETIME_SECONDS } from '../popup_flow';
/// ```
use crate::popup_flow::PENDING_PERMISSION_LIFETIME_SECONDS;
/// What:
///     `crate::popup_session::SessionChoice` is the pure choice of the session at the screen.
/// Why:
///     A window that ended because the screen locked or the person signed out is no trouble.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { SessionChoice } from '../popup_session';
/// ```
use crate::popup_session::SessionChoice;
/// What:
///     `crate::win::acl::check_program_folder_safe` checks the service program folder.
/// Why:
///     The elevated command must start from a folder ordinary users cannot write.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import * as acl from './acl';
/// ```
use crate::win::acl;
/// What:
///     `crate::win::popup_launch::close_process_handle` releases finished child handles.
/// Why:
///     The window and permission launcher handles are closed once when their answer is handled.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { close_process_handle } from './popup_launch';
/// ```
use crate::win::popup_launch::close_process_handle;
/// What:
///     `crate::win::popup_permission::{ StartPermissionRequest, start_permission_launcher }` ask Windows for raised rights.
/// Why:
///     A needs_permission answer starts the launcher instead of changing rules.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { StartPermissionRequest, start_permission_launcher } from './popup_permission';
/// ```
use crate::win::popup_permission::{
    StartPermissionRequest,
    start_permission_launcher as spawn_permission_launcher,
};
/// What:
///     `crate::win::runtime_popup::program_paths` finds the service's sibling program paths.
/// Why:
///     The permission launcher path stays inside the service's own program folder.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { program_paths } from './runtime_popup';
/// ```
use crate::win::popup_session_windows::choose_session_from_windows;
/// What:
///     `crate::win::runtime::{ PendingPopupAnswer, PermissionLauncher, Runtime }` are the runtime state these methods update.
/// Why:
///     Inherent methods live beside the runtime type and use its public fields.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { PendingPopupAnswer, PermissionLauncher, Runtime } from './runtime';
/// ```
use crate::win::runtime::{
    PendingPopupAnswer,
    PermissionLauncher,
    Runtime,
};
/// What:
///     `crate::win::runtime_popup::program_paths` finds the service's sibling program paths.
/// Why:
///     The permission launcher path stays inside the service's own program folder.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { program_paths } from './runtime_popup';
/// ```
use crate::win::runtime_popup::program_paths;
/// What:
///     `crate::win::runtime_popup_check::spawn_popup_file_check` checks the file on a worker.
/// Why:
///     The second look runs off the runtime loop so a large program cannot stall it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { spawnPopupFileCheck } from './runtime_popup_check';
/// ```
use crate::win::runtime_popup_check::spawn_popup_file_check;
/// What:
///     `wfwc_windows_access::now_unix_seconds` reads the service clock.
/// Why:
///     The runtime stamps windows and permission waits with the current time.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { now_unix_seconds } from 'wfwc-windows-access';
/// ```
use wfwc_windows_access::now_unix_seconds;

/// What:
///     `window_session_ended` says whether the session that asked is locked,
///     signed out or no longer the active administrator session.
/// Why:
///     A window that disappears with the screen is not a failure and logs no trouble.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function windowSessionEnded(sessionId: number): boolean
/// ```
fn window_session_ended(session_id: u32) -> bool {
    return match choose_session_from_windows() {
        Ok(SessionChoice::Eligible {
            session_id: current,
        }) => current != session_id,
        Ok(_) => true,
        Err(_) => false,
    };
}

/// The finished-answer methods of `Runtime`.
impl Runtime {
    /// What:
    ///     `start_permission_for_pending` starts the launcher for the held question number.
    /// Why:
    ///     Windows' permission window decides a needs_permission answer.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// startPermissionForPending(number: number, sessionId: number, now: number): Result<PermissionLauncher, string>
    /// ```
    pub(crate) fn start_permission_for_pending(
        &mut self,
        number: u64,
        session_id: u32,
        now_unix_seconds: i64,
    ) -> Result<PermissionLauncher, String> {
        let (folder, _popup_path, wfwc_path) = program_paths()?;
        if !wfwc_path.is_file() {
            return Err(format!(
                "{} is missing from the service folder",
                wfwc_path.display()
            ));
        }
        acl::check_program_folder_safe(wfwc_path.as_path())?;
        let request = StartPermissionRequest {
            number,
            session_id,
            wfwc_path: wfwc_path.to_string_lossy().into_owned(),
            working_directory: folder.to_string_lossy().into_owned(),
            deadline_unix_seconds: now_unix_seconds
                .saturating_add(PENDING_PERMISSION_LIFETIME_SECONDS),
        };
        return spawn_permission_launcher(request, self.sender.clone());
    }

    /// What:
    ///     `handle_popup_finished` checks and applies the window's answer and reports its trouble.
    /// Why:
    ///     The runtime is the one thread that changes answers and Windows rules.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// handlePopupFinished(number: number, result: Result<string, string>): void
    /// ```
    pub(crate) fn handle_popup_finished(
        &mut self,
        number: u64,
        result: Result<String, String>,
    ) {
        let Some(active) = self.active_popup.take() else {
            return;
        };
        if active.number != number {
            self.active_popup = Some(active);
            return;
        }
        let session_id: u32 = active.session_id;
        close_process_handle(active.process);
        let now: i64 = now_unix_seconds().unwrap_or(0);
        let line: String = match result {
            Ok(line) => line,
            Err(message) => {
                self.core.finish_question_without_answer(now);
                if window_session_ended(session_id) {
                    self.report_trouble("popup", None);
                    return;
                }
                let text: String = format!("the pop-up window failed: {message}");
                self.report_trouble("popup", Some(text.as_str()));
                return;
            }
        };
        let answer = match parse_answer_line(line.as_str()) {
            Ok(answer) => answer,
            Err(message) => {
                self.core.finish_question_without_answer(now);
                let text: String = format!("the pop-up window gave an unusable answer: {message}");
                self.report_trouble("popup", Some(text.as_str()));
                return;
            }
        };
        let program = active.event.program.clone();
        self.pending_popup_answer = Some(PendingPopupAnswer {
            number,
            event: active.event,
            signer: active.signer,
            stamp: active.stamp,
            answer,
            session_id,
        });
        spawn_popup_file_check(self, number, program);
    }

    /// What:
    ///     `handle_permission_finished` ends the waiting launcher and decides nothing when no yes came.
    /// Why:
    ///     A closed or refused Windows permission window is no answer.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// handlePermissionFinished(number: number, result: Result<void, string>): void
    /// ```
    pub(crate) fn handle_permission_finished(
        &mut self,
        number: u64,
        result: Result<(), String>,
    ) {
        let mut launcher_session: Option<u32> = None;
        if let Some(launcher) = self.permission_launcher.take() {
            if launcher.number != number {
                self.permission_launcher = Some(launcher);
                return;
            }
            launcher_session = Some(launcher.session_id);
            close_process_handle(launcher.process);
        }
        let matches: bool = match &self.core.pending_permission {
            Some(pending) => pending.number == number,
            None => false,
        };
        if !matches {
            return;
        }
        let now: i64 = now_unix_seconds().unwrap_or(0);
        self.core.finish_pending_permission_without_answer(now);
        match result {
            Ok(()) => self.report_trouble("popup", None),
            Err(message) => {
                let session_gone: bool = match launcher_session {
                    Some(session_id) => window_session_ended(session_id),
                    None => false,
                };
                if session_gone {
                    self.report_trouble("popup", None);
                    return;
                }
                let text: String = format!("Windows' permission window failed: {message}");
                self.report_trouble("popup", Some(text.as_str()));
            }
        }
    }
}
