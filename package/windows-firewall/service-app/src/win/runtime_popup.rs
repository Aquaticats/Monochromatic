//! What:
//!     Starting one pop-up window for an open question,
//!     applying its checked answer,
//!     watching its session and limit,
//!     and ending it when the question or service ends.
//! Why:
//!     The runtime thread owns every window and permission launcher and keeps one question at a time.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! class Runtime {
//!   maybeStartPopup(now: number): void;
//!   handlePopupFinished(number: number, result: Result<string, string>): void;
//!   handlePermissionFinished(number: number, result: Result<void, string>): void;
//!   checkPopupTimers(now: number): void;
//!   syncPopupWithQuestion(): void;
//! }
//! ```

/// What:
///     `std::path::PathBuf` owns the service's program folder and sibling program paths.
/// Why:
///     The window and the permission command start by full path from that one folder.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import path from 'node:path';
/// ```
use std::path::PathBuf;

/// What:
///     `crate::popup_session::SessionChoice` is the pure session decision.
/// Why:
///     The runtime opens a window only for Eligible and watches the same session id.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { SessionChoice } from '../popup_session';
/// ```
use crate::popup_session::SessionChoice;
/// What:
///     `crate::win::acl` checks the service program folder.
/// Why:
///     The window starts only from a folder ordinary users cannot write to.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import * as acl from './acl';
/// ```
use crate::win::acl;
/// What:
///     `crate::win::popup_launch::end_process_handle` ends a started child.
/// Why:
///     A window outliving its question is ended.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { end_process_handle } from './popup_launch';
/// ```
use crate::win::popup_launch::end_process_handle;
/// What:
///     `crate::win::popup_session_windows::choose_session_from_windows` reads Windows session facts.
/// Why:
///     The runtime asks it before and while a window stands.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { choose_session_from_windows } from './popup_session_windows';
/// ```
use crate::win::popup_session_windows::choose_session_from_windows;
/// What:
///     `crate::win::runtime::Runtime` is the runtime state these methods update.
/// Why:
///     The pop-up flow lives beside the runtime type and uses its public fields.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { Runtime } from './runtime';
/// ```
use crate::win::runtime::Runtime;
/// What:
///     `crate::win::runtime_popup_check::spawn_popup_file_check` checks the file on a worker.
/// Why:
///     A first signature read of a large program must not block the runtime loop.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { spawnPopupFileCheck } from './runtime_popup_check';
/// ```
use crate::win::runtime_popup_check::spawn_popup_file_check;
/// What:
///     `wfwc_windows_access::now_unix_seconds` reads the service clock.
/// Why:
///     Timers and saved state compare against the same clock.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { now_unix_seconds } from 'wfwc-windows-access';
/// ```
use wfwc_windows_access::now_unix_seconds;

/// What:
///     `program_paths` returns the service's program folder and its two sibling program paths.
/// Why:
///     The window and permission command start by full path from the folder ordinary users cannot write.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function programPaths(): { folder: string; popup: string; wfwc: string }
/// ```
pub(crate) fn program_paths() -> Result<(PathBuf, PathBuf, PathBuf), String> {
    let exe: PathBuf = std::env::current_exe()
        .map_err(|error| return format!("cannot find the program path: {error}"))?;
    let Some(folder) = exe.parent() else {
        return Err("the program path has no folder".to_string());
    };
    return Ok((
        folder.to_path_buf(),
        folder.join("wfwc-popup.exe"),
        folder.join("wfwc.exe"),
    ));
}

/// The pop-up lifecycle methods of `Runtime`.
impl Runtime {
    /// What:
    ///     `shutdown_popups` ends any window and launcher when the service stops.
    /// Why:
    ///     No window outlives the service that asked the question.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// shutdownPopups(): void
    /// ```
    pub(crate) fn shutdown_popups(&mut self) {
        if let Some(active) = self.active_popup.take() {
            end_process_handle(active.process);
        }
        if let Some(launcher) = self.permission_launcher.take() {
            end_process_handle(launcher.process);
        }
        self.pending_popup_start = None;
        self.pending_popup_answer = None;
        let now: i64 = now_unix_seconds().unwrap_or(0);
        self.core.finish_question_without_answer(now);
    }

    /// What:
    ///     `maybe_start_popup` starts one window when a question is open and the right person is at the screen.
    /// Why:
    ///     The service asks at once for an administrator at the screen and stays quiet otherwise.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// maybeStartPopup(now: number): void
    /// ```
    pub(crate) fn maybe_start_popup(
        &mut self,
        now_unix_seconds: i64,
    ) {
        if self.active_popup.is_some()
            || self.permission_launcher.is_some()
            || self.core.pending_permission.is_some()
            || self.pending_popup_start.is_some()
            || self.pending_popup_answer.is_some()
        {
            return;
        }
        let Some(event) = self.core.question().cloned() else {
            return;
        };
        let number: u64 = self.core.open_question_number;
        if number == 0 {
            return;
        }
        let session_id: u32 = match choose_session_from_windows() {
            Ok(SessionChoice::Eligible {
                session_id,
            }) => session_id,
            Ok(_) => {
                self.core.finish_question_without_answer(now_unix_seconds);
                return;
            }
            Err(message) => {
                self.core.finish_question_without_answer(now_unix_seconds);
                self.report_trouble("popup", Some(message.as_str()));
                return;
            }
        };
        let (_folder, popup_path, _wfwc_path) = match program_paths() {
            Ok(paths) => paths,
            Err(message) => {
                self.core.finish_question_without_answer(now_unix_seconds);
                self.report_trouble("popup", Some(message.as_str()));
                return;
            }
        };
        if !popup_path.is_file() {
            self.core.finish_question_without_answer(now_unix_seconds);
            let message: String = format!(
                "the pop-up window program {} is missing from the service folder",
                popup_path.display()
            );
            self.report_trouble("popup", Some(message.as_str()));
            return;
        }
        if let Err(message) = acl::check_program_folder_safe(popup_path.as_path()) {
            self.core.finish_question_without_answer(now_unix_seconds);
            self.report_trouble("popup", Some(message.as_str()));
            return;
        }
        self.pending_popup_start = Some(crate::win::runtime_types::PendingPopupStart {
            number,
            event: event.clone(),
            session_id,
        });
        spawn_popup_file_check(self, number, event.program);
    }

    /// What:
    ///     `check_popup_timers` ends a window or launcher whose limit passed or whose session is gone.
    /// Why:
    ///     The window ends when the service stops,
    ///     the person signs out or the screen locks and never stands past its limit.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// checkPopupTimers(now: number): void
    /// ```
    pub(crate) fn check_popup_timers(
        &mut self,
        now_unix_seconds: i64,
    ) {
        let mut popup_expired: bool = false;
        let mut popup_session_gone: bool = false;
        let mut popup_session_error: Option<String> = None;
        if let Some(active) = &self.active_popup {
            if now_unix_seconds >= active.deadline_unix_seconds {
                popup_expired = true;
            } else {
                match choose_session_from_windows() {
                    Ok(SessionChoice::Eligible {
                        session_id,
                    }) if session_id == active.session_id => {}
                    Ok(_) => popup_session_gone = true,
                    Err(message) => popup_session_error = Some(message),
                }
            }
        }
        if let Some(active) = self.active_popup.take() {
            if popup_expired || popup_session_gone || popup_session_error.is_some() {
                end_process_handle(active.process);
                self.core.finish_question_without_answer(now_unix_seconds);
                if popup_expired {
                    self.report_trouble(
                        "popup",
                        Some("the pop-up window stood for its five-minute limit"),
                    );
                } else if let Some(message) = popup_session_error {
                    self.report_trouble("popup", Some(message.as_str()));
                } else {
                    self.report_trouble("popup", None);
                }
            } else {
                self.active_popup = Some(active);
            }
        }
        let mut launcher_expired: bool = false;
        let mut launcher_session_gone: bool = false;
        if let Some(launcher) = &self.permission_launcher {
            if now_unix_seconds >= launcher.deadline_unix_seconds {
                launcher_expired = true;
            } else if self.core.pending_permission.is_some()
                && let Ok(choice) = choose_session_from_windows()
                && !matches!(choice, SessionChoice::Eligible { .. })
            {
                launcher_session_gone = true;
            }
        }
        if let Some(launcher) = self.permission_launcher.take() {
            if launcher_expired || launcher_session_gone {
                end_process_handle(launcher.process);
                self.core
                    .finish_pending_permission_without_answer(now_unix_seconds);
                if launcher_expired {
                    self.report_trouble(
                        "popup",
                        Some("Windows' permission window did not answer within five minutes"),
                    );
                }
            } else {
                self.permission_launcher = Some(launcher);
            }
        }
        if self.permission_launcher.is_none()
            && let Some(pending) = &self.core.pending_permission
            && now_unix_seconds >= pending.expires_at_unix_seconds
        {
            self.core
                .finish_pending_permission_without_answer(now_unix_seconds);
        }
        self.sync_popup_with_question();
    }

    /// What:
    ///     `sync_popup_with_question` ends a window or launcher whose question ended another way.
    /// Why:
    ///     A terminal command's answer,
    ///     an expiry or a stop closes the window without changing the answer again.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// syncPopupWithQuestion(): void
    /// ```
    pub(crate) fn sync_popup_with_question(&mut self) {
        let popup_stale: bool = match &self.active_popup {
            Some(active) => match &self.core.open_question {
                Some(open) => {
                    *open != active.event || self.core.open_question_number != active.number
                }
                None => true,
            },
            None => false,
        };
        if popup_stale && let Some(active) = self.active_popup.take() {
            end_process_handle(active.process);
        }
        let launcher_stale: bool = match &self.permission_launcher {
            Some(launcher) => match &self.core.pending_permission {
                Some(pending) => pending.number != launcher.number,
                None => true,
            },
            None => false,
        };
        if launcher_stale && let Some(launcher) = self.permission_launcher.take() {
            end_process_handle(launcher.process);
        }
        if let Some(pending) = &self.pending_popup_start {
            let matches: bool = self.core.open_question_number == pending.number
                && self.core.open_question.as_ref() == Some(&pending.event);
            if !matches {
                self.pending_popup_start = None;
            }
        }
        if let Some(pending) = &self.pending_popup_answer {
            let matches: bool = self.core.open_question_number == pending.number
                && self.core.open_question.as_ref() == Some(&pending.event);
            if !matches {
                self.pending_popup_answer = None;
            }
        }
    }
}
