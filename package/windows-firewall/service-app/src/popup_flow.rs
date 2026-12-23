//! What:
//!     Joining the checked pop-up answer to the service state:
//!     applying a person's answer with undo,
//!     applying the countdown's block without undo,
//!     holding an answer for Windows' permission window,
//!     and quietening a destination after a failed window.
//! Why:
//!     Every pop-up decision changes stored answers through one pure module tested on Linux.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! class ServiceCore {
//!   applyPopupAnswer(number, event, answer, signer, stamp, rechecked, existing, now, boot): PopupApplyOutcome;
//!   confirmPendingPermission(number, rechecked, existing, now, boot): ChangeOutcome;
//! }
//! ```

/// What:
///     `crate::changes_types::{ ChangeOutcome, ObservedTarget }` are the observed change target and outcome.
/// Why:
///     Person answers apply through the same checked change path as commands.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { ChangeOutcome, ObservedTarget } from './changes_types';
/// ```
use crate::changes_types::{
    ChangeOutcome,
    ObservedTarget,
};
/// What:
///     `crate::core::ServiceCore` is the decision state these methods update.
/// Why:
///     The methods live beside the core type and use its public fields.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { ServiceCore } from './core';
/// ```
use crate::core::ServiceCore;
/// What:
///     `crate::popup_answer::{ ... }` build the rule and check the answer against its question.
/// Why:
///     Both the immediate and permission paths use the same rule and seen target.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { answerMatchesQuestion, ruleForAnswer, seenTargetForQuestion } from './popup_answer';
/// ```
use crate::popup_answer::{
    AnsweredBy,
    PopupAnswer,
    answer_matches_question,
    rule_for_answer,
    seen_target_for_question,
};
/// What:
///     `crate::popup_types::{ PendingPermission, PopupApplyOutcome, PopupFileStamp }` are the transient pop-up values.
/// Why:
///     The flow records the pending permission and question stamps as these plain values.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { PendingPermission, PopupApplyOutcome, PopupFileStamp } from './popup_types';
/// ```
use crate::popup_types::{
    PendingPermission,
    PopupApplyOutcome,
    PopupFileStamp,
};
/// What:
///     `wfwc_service_messages::{ Reply, Request }` are the change request and reply values.
/// Why:
///     Person answers and permission confirmations use the existing PutAnswer request path.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { Reply, Request } from 'wfwc_service_messages';
/// ```
use wfwc_service_messages::{
    Reply,
    Request,
};
/// What:
///     `wfwc_windows_access::FirewallRule` is the plain Windows rule the change path plans against.
/// Why:
///     Every applied answer returns the Windows rule plan through one reconcile call.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { FirewallRule } from 'wfwc-windows-access';
/// ```
use wfwc_windows_access::FirewallRule;

/// What:
///     `POPUP_WINDOW_LIMIT_SECONDS` is the longest one pop-up window may stand.
/// Why:
///     Chosen by the build:
///     the thirty-second countdown plus time for a person to choose never exceeds five minutes,
///     after which the service ends the window without an answer.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const POPUP_WINDOW_LIMIT_SECONDS = 300;
/// ```
pub const POPUP_WINDOW_LIMIT_SECONDS: i64 = 300;
/// What:
///     `POPUP_FAILURE_BACKOFF_SECONDS` is how long a failed destination asks nothing again.
/// Why:
///     Chosen by the build:
///     one minute stops an endless row of windows while a retrying program still asks soon after the cause is fixed.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const POPUP_FAILURE_BACKOFF_SECONDS = 60;
/// ```
pub const POPUP_FAILURE_BACKOFF_SECONDS: i64 = 60;
/// What:
///     `PENDING_PERMISSION_LIFETIME_SECONDS` is how long an answer waits for Windows' permission window.
/// Why:
///     Chosen by the build:
///     the same five minutes as one window,
///     long enough for a person to answer Windows' prompt and short enough not to block later questions all day.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const PENDING_PERMISSION_LIFETIME_SECONDS = 300;
/// ```
pub const PENDING_PERMISSION_LIFETIME_SECONDS: i64 = 300;
/// What:
///     `CONFIRM_POPUP_QUESTION_FLAG` is the hidden word the service passes `wfwc.exe` with the question number.
/// Why:
///     One hidden entry lets `wfwc.exe` raise itself through Windows' permission window and confirm the number.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const CONFIRM_POPUP_QUESTION_FLAG = '--confirm-popup-question';
/// ```
pub const CONFIRM_POPUP_QUESTION_FLAG: &str = "--confirm-popup-question";
/// What:
///     `PERMISSION_EXIT_ANSWERED` is the exit code of `wfwc.exe` after it applied the confirmed answer.
/// Why:
///     The service treats exit code zero as an answer and expects the changing request already made.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const PERMISSION_EXIT_ANSWERED = 0;
/// ```
pub const PERMISSION_EXIT_ANSWERED: u32 = 0;
/// What:
///     `PERMISSION_EXIT_DECLINED` is the exit code when the person said no or closed the permission window.
/// Why:
///     A declined permission window decides nothing and is not a trouble.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const PERMISSION_EXIT_DECLINED = 2;
/// ```
pub const PERMISSION_EXIT_DECLINED: u32 = 2;
/// What:
///     `PERMISSION_EXIT_FAILED` is the exit code when `wfwc.exe` could not ask or could not apply the answer.
/// Why:
///     Only a real failure is reported as a trouble.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const PERMISSION_EXIT_FAILED = 3;
/// ```
pub const PERMISSION_EXIT_FAILED: u32 = 3;

/// What:
///     `PermissionLauncherEnd` is what one permission launcher exit code means to the service.
/// Why:
///     Answered and declined end quietly while a failed launch logs trouble once.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type PermissionLauncherEnd = 'answered' | 'declined' | { failed: string };
/// ```
#[derive(Clone, Debug, Eq, PartialEq)]
pub enum PermissionLauncherEnd {
    /// The raised `wfwc.exe` confirmed the question through the changing channel.
    Answered,
    /// The person said no or closed Windows' permission window.
    Declined,
    /// The launcher could not ask or could not do the change.
    Failed {
        /// The plain failure sentence for the event log.
        message: String,
    },
}

/// What:
///     `permission_launcher_end` maps `wfwc.exe`'s exit code to what the service reports.
/// Why:
///     Codes zero and two end without trouble and every other code is a real failure.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function permissionLauncherEnd(exitCode: number): PermissionLauncherEnd
/// ```
pub fn permission_launcher_end(exit_code: u32) -> PermissionLauncherEnd {
    return match exit_code {
        PERMISSION_EXIT_ANSWERED => PermissionLauncherEnd::Answered,
        PERMISSION_EXIT_DECLINED => PermissionLauncherEnd::Declined,
        PERMISSION_EXIT_FAILED => PermissionLauncherEnd::Failed {
            message: "wfwc.exe could not do the permission change".to_string(),
        },
        other => PermissionLauncherEnd::Failed {
            message: format!("wfwc.exe ended with exit code {other}"),
        },
    };
}

/// What:
///     `refused_popup` builds an outcome with a refusal reply and no Windows plan.
/// Why:
///     Every rejected pop-up answer changes nothing and says why.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function refusedPopup(reason: string): PopupApplyOutcome
/// ```
fn refused_popup(reason: &str) -> PopupApplyOutcome {
    return PopupApplyOutcome {
        change: ChangeOutcome {
            reply: Reply::Refused {
                reason: reason.to_string(),
            },
            plan: None,
        },
        needs_permission: false,
    };
}

/// The pop-up flow methods of `ServiceCore`.
impl ServiceCore {
    /// What:
    ///     `question_is_valid` checks that this answer answers exactly the open question.
    /// Why:
    ///     A stale number,
    ///     another question's event or a scope for another port decides nothing.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// questionIsValid(number, event, answer, signer, stamp, rechecked): string | undefined
    /// ```
    fn question_is_valid(
        &self,
        number: u64,
        event: &wfwc_service_messages::UndecidedEvent,
        answer: &PopupAnswer,
        signer: &Option<String>,
        stamp: &PopupFileStamp,
        rechecked: &PopupFileStamp,
    ) -> Option<&'static str> {
        match &self.open_question {
            Some(open) if open == event && self.open_question_number == number => {}
            _ => return Some("the answer does not answer the open question"),
        }
        if !answer_matches_question(answer, event) {
            return Some("the answer does not answer the connection that was asked about");
        }
        if stamp.signer != *signer || rechecked != stamp {
            return Some("the program file changed while the window was open");
        }
        return None;
    }

    /// What:
    ///     `apply_popup_answer` checks and applies one pop-up answer by who produced it.
    /// Why:
    ///     One entry point decides the person,
    ///     countdown and permission cases and returns the plan or "nothing applied".
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// applyPopupAnswer(number, event, answer, signer, stamp, rechecked, existing, now, boot): PopupApplyOutcome
    /// ```
    #[allow(clippy::too_many_arguments)]
    pub fn apply_popup_answer(
        &mut self,
        number: u64,
        event: &wfwc_service_messages::UndecidedEvent,
        answer: &PopupAnswer,
        signer: Option<String>,
        stamp: &PopupFileStamp,
        rechecked: &PopupFileStamp,
        existing: &[FirewallRule],
        now_unix_seconds: i64,
        current_boot_id: u32,
    ) -> PopupApplyOutcome {
        if let Some(reason) =
            self.question_is_valid(number, event, answer, &signer, stamp, rechecked)
        {
            return refused_popup(reason);
        }
        return match answer.answered_by {
            AnsweredBy::NeedsPermission => {
                self.hold_for_permission(number, event, answer, signer, stamp, now_unix_seconds)
            }
            AnsweredBy::Person => self.apply_person_answer(
                number,
                event,
                answer,
                signer,
                stamp,
                existing,
                now_unix_seconds,
                current_boot_id,
            ),
            AnsweredBy::Countdown => self.apply_countdown_answer(
                number,
                event,
                answer,
                signer,
                existing,
                now_unix_seconds,
                current_boot_id,
            ),
        };
    }

    /// What:
    ///     `hold_for_permission` records the checked answer and applies nothing yet.
    /// Why:
    ///     Windows' permission window decides before anything changes.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// holdForPermission(number, event, answer, signer, stamp, now): PopupApplyOutcome
    /// ```
    fn hold_for_permission(
        &mut self,
        number: u64,
        event: &wfwc_service_messages::UndecidedEvent,
        answer: &PopupAnswer,
        signer: Option<String>,
        stamp: &PopupFileStamp,
        now_unix_seconds: i64,
    ) -> PopupApplyOutcome {
        self.pending_permission = Some(PendingPermission {
            number,
            event: event.clone(),
            signer,
            stamp: stamp.clone(),
            answer: answer.clone(),
            expires_at_unix_seconds: now_unix_seconds
                .saturating_add(PENDING_PERMISSION_LIFETIME_SECONDS),
        });
        return PopupApplyOutcome {
            change: ChangeOutcome {
                reply: Reply::Refused {
                    reason: "the answer waits for Windows' permission window".to_string(),
                },
                plan: None,
            },
            needs_permission: true,
        };
    }

    /// What:
    ///     `apply_person_answer` applies a person's answer at once through the command change path.
    /// Why:
    ///     A pop-up answer from a person is undoable for one minute exactly like a command's.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// applyPersonAnswer(number, event, answer, signer, stamp, existing, now, boot): PopupApplyOutcome
    /// ```
    #[allow(clippy::too_many_arguments)]
    fn apply_person_answer(
        &mut self,
        number: u64,
        event: &wfwc_service_messages::UndecidedEvent,
        answer: &PopupAnswer,
        signer: Option<String>,
        stamp: &PopupFileStamp,
        existing: &[FirewallRule],
        now_unix_seconds: i64,
        current_boot_id: u32,
    ) -> PopupApplyOutcome {
        let rule = rule_for_answer(
            answer,
            number,
            event,
            signer.clone(),
            now_unix_seconds,
            current_boot_id,
        );
        let seen = seen_target_for_question(event, signer);
        let observed: ObservedTarget = ObservedTarget::File {
            real_path: stamp.real_path.clone(),
            signer: stamp.signer.clone(),
            size: stamp.size,
            modified_seconds: stamp.modified_seconds,
        };
        let change: ChangeOutcome = self.apply_change(
            &Request::PutAnswer {
                seen,
                answer: rule,
            },
            &observed,
            None,
            existing,
            now_unix_seconds,
            current_boot_id,
        );
        if matches!(change.reply, Reply::Changed { .. }) {
            self.open_question = None;
            self.open_question_number = 0;
            self.pending_permission = None;
        }
        return PopupApplyOutcome {
            change,
            needs_permission: false,
        };
    }
}

/// What:
///     `mod tests` declares the sidecar test module for this file.
/// Why:
///     It keeps the pop-up flow controls in a separate file.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // `popup_flow_tests.rs` beside `popup_flow.rs`.
/// ```
#[cfg(test)]
#[path = "popup_flow_tests.rs"]
mod tests;
