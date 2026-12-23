//! What:
//!     Applying the Windows rule plan of one pop-up answer with the same save and take-back as commands.
//! Why:
//!     A failed save or a Windows refusal must leave neither half of an answer behind.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! function applyPopupPlan(runtime: Runtime, before: ServiceCore, plan: FirewallPlan, now: number): void // throws Error
//! ```

/// What:
///     `crate::changes_types::ObservedTarget` is what the worker observed on the second file look.
/// Why:
///     A permission confirmation must compare the file now with the stamp from question time.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { ObservedTarget } from '../changes_types';
/// ```
use crate::changes_types::ObservedTarget;
/// What:
///     `crate::core::ServiceCore` is the decision state restored when a plan fails.
/// Why:
///     The snapshot holds the answers and undo from before the pop-up answer was applied.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { ServiceCore } from '../core';
/// ```
use crate::core::ServiceCore;
/// What:
///     `crate::popup_types::PopupFileStamp` is the stamp the pending question recorded.
/// Why:
///     The confirmation passes the fresh observation as this stamp value.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { PopupFileStamp } from '../popup_types';
/// ```
use crate::popup_types::PopupFileStamp;
/// What:
///     `crate::reconcile::FirewallPlan` is the exact Windows rule additions and removals.
/// Why:
///     The pop-up answer produces a plan the runtime applies on Windows.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { FirewallPlan } from '../reconcile';
/// ```
use crate::reconcile::FirewallPlan;
/// What:
///     `crate::win::eventlog::error` logs a failed take-back of the state file.
/// Why:
///     A failed rollback save is the one thing an administrator must find in Event Viewer.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { error } from './eventlog';
/// ```
use crate::win::eventlog::error;
/// What:
///     `crate::win::runtime::{ Runtime, RuntimeEvent }` is the runtime state these methods update.
/// Why:
///     The apply helper lives beside the runtime type and uses its public fields.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { Runtime } from './runtime';
/// ```
use crate::win::runtime::Runtime;
/// What:
///     `wfwc_rule_core::WindowsPath` builds the observed file's real path.
/// Why:
///     The rechecked stamp carries the same Windows path type as the question stamp.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { WindowsPath } from 'wfwc_rule_core';
/// ```
use wfwc_rule_core::WindowsPath;
/// What:
///     `wfwc_service_messages::Reply` is the reply value whose refusal text becomes the trouble line.
/// Why:
///     A rejected pop-up answer names the check that failed.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { Reply } from 'wfwc_service_messages';
/// ```
use wfwc_service_messages::Reply;
/// What:
///     `wfwc_windows_access::apply_firewall_changes` changes Windows firewall rules.
/// Why:
///     The plan's additions and removals are applied and taken back through this one call.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { apply_firewall_changes } from 'wfwc-windows-access';
/// ```
use wfwc_windows_access::{
    FirewallRule,
    apply_firewall_changes,
};

/// What:
///     `reply_reason` returns the plain refusal or not-as-seen sentence for trouble logging.
/// Why:
///     One event log line says why an answer decided nothing.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function replyReason(reply: Reply): string | undefined
/// ```
pub(crate) fn reply_reason(reply: &Reply) -> Option<String> {
    return match reply {
        Reply::Refused {
            reason,
        } => Some(reason.clone()),
        Reply::NotAsSeen {
            detail,
        } => Some(detail.clone()),
        _ => None,
    };
}

/// The pop-up plan rollback methods of `Runtime`.
impl Runtime {
    /// What:
    ///     `apply_popup_plan` saves and applies one answer's Windows plan,
    ///     taking back state and Windows rules on any failure.
    /// Why:
    ///     A pop-up answer changes Windows exactly as safely as a command's change.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// applyPopupPlan(before: ServiceCore, plan: FirewallPlan, now: number): void
    /// ```
    pub(crate) fn apply_popup_plan(
        &mut self,
        before: ServiceCore,
        plan: &FirewallPlan,
        now_unix_seconds: i64,
    ) -> Result<(), String> {
        self.core.prepare_plan(plan);
        self.dirty = true;
        if let Err(error_text) = self.save_state_now() {
            self.restore_popup_failure(before, now_unix_seconds);
            return Err(format!(
                "nothing was changed: cannot save the service state: {error_text}"
            ));
        }
        if let Err(change_error) = apply_firewall_changes(&plan.additions, &plan.removals) {
            self.restore_popup_failure(before, now_unix_seconds);
            return Err(format!(
                "nothing was changed: Windows refused the change: {change_error}"
            ));
        }
        self.core.finish_plan(plan);
        self.dirty = true;
        if let Err(error_text) = self.save_state_now() {
            if let Err(rollback_error) = apply_firewall_changes(&plan.removals, &plan.additions) {
                error(&format!(
                    "taking the pop-up change back after a state save failure failed: {rollback_error}"
                ));
            }
            self.restore_popup_failure(before, now_unix_seconds);
            return Err(format!(
                "nothing was changed: cannot save the service state: {error_text}"
            ));
        }
        self.ensure_watcher();
        return Ok(());
    }

    /// What:
    ///     `restore_popup_failure` returns to the snapshot and quietens the failed question.
    /// Why:
    ///     A failed answer is no answer and must not ask again at once.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// restorePopupFailure(before: ServiceCore, now: number): void
    /// ```
    fn restore_popup_failure(
        &mut self,
        before: ServiceCore,
        now_unix_seconds: i64,
    ) {
        self.core = before;
        self.core.finish_question_without_answer(now_unix_seconds);
        self.dirty = true;
        if let Err(error_text) = self.save_state_now() {
            error(&error_text);
        }
    }

    /// What:
    ///     `confirm_permission` applies the held answer after Windows' permission window said yes.
    /// Why:
    ///     The elevated command confirms only the question number and the service applies the person's change safely.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// confirmPermission(number: number, observed: ObservedTarget, existing: FirewallRule[], now: number): Reply
    /// ```
    pub(crate) fn confirm_permission(
        &mut self,
        number: u64,
        observed: &ObservedTarget,
        existing: &[FirewallRule],
        now_unix_seconds: i64,
    ) -> Reply {
        let rechecked: PopupFileStamp = match observed {
            ObservedTarget::File {
                real_path,
                signer,
                size,
                modified_seconds,
            } => PopupFileStamp {
                real_path: real_path.clone(),
                size: *size,
                modified_seconds: *modified_seconds,
                signer: signer.clone(),
            },
            _ => PopupFileStamp {
                real_path: WindowsPath::new(""),
                size: 0,
                modified_seconds: 0,
                signer: Some(String::new()),
            },
        };
        let before: ServiceCore = self.core.clone();
        let outcome = self.core.confirm_pending_permission(
            number,
            &rechecked,
            existing,
            now_unix_seconds,
            self.boot_id,
        );
        let Some(plan) = outcome.plan else {
            let reason: String = match reply_reason(&outcome.reply) {
                Some(text) => text,
                None => "the permission answer decided nothing".to_string(),
            };
            if before.pending_permission.is_some() {
                self.report_trouble("popup", Some(reason.as_str()));
            }
            return outcome.reply;
        };
        match self.apply_popup_plan(before, &plan, now_unix_seconds) {
            Ok(()) => {
                self.report_trouble("popup", None);
                return outcome.reply;
            }
            Err(message) => {
                self.report_trouble("popup", Some(message.as_str()));
                return Reply::Refused {
                    reason: message,
                };
            }
        }
    }
}
