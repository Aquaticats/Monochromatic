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
///     `ServiceCore` is the service decision state,
///     with `data`,
///     the open question and the queues.
/// Why:
///     The pop-up answer methods are inherent methods that read the open question and
///     change `self.data.rules`,
///     `self.data.undo`,
///     `self.data.countdown_rule_ids` and `self.data.quiet_questions`.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { ServiceCore } from './core.ts';
/// ```
use crate::core::ServiceCore;
/// What:
///     `AnsweredBy` says who produced an answer (a person,
///     the countdown or `NeedsPermission`);
///     `PopupAnswer` is one parsed answer;
///     `answer_matches_question` checks an answer against the
///     asked question;
///     `rule_for_answer` builds the stored rule from the answer;
///     and `seen_target_for_question` builds the observed state that rule was checked against.
/// Why:
///     Both the immediate and permission paths call those three helpers
///     and branch on the parsed `PopupAnswer` and its `AnsweredBy` value.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { AnsweredBy, PopupAnswer, answerMatchesQuestion, ruleForAnswer,
///   seenTargetForQuestion } from './popup_answer.ts';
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
///     `crate::refusal_cause::classify_event` decides whether a Windows rule now blocks the asked connection.
/// Why:
///     A rule added while the window stood means the countdown or person stores no decision.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { classifyEvent } from './refusal_cause.ts';
/// ```
use crate::refusal_cause::classify_event;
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
use wfwc_windows_access::{
    BlockCause,
    FirewallRule,
};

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
///     `CONFIRM_POPUP_QUESTION_FLAG` is the hidden command-line word that asks to confirm a
///     pending question,
///     and `PERMISSION_EXIT_ANSWERED`,
///     `PERMISSION_EXIT_DECLINED` and `PERMISSION_EXIT_FAILED` are the exit codes the raised `wfwc.exe` returns.
/// Why:
///     This module re-exports all four and maps the three exit codes to `PermissionLauncherEnd`
///     values,
///     so the service and `wfwc.exe` share one set of names and codes.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export { CONFIRM_POPUP_QUESTION_FLAG, PERMISSION_EXIT_ANSWERED, PERMISSION_EXIT_DECLINED,
///   PERMISSION_EXIT_FAILED } from 'wfwc_service_messages';
/// ```
pub use wfwc_service_messages::{
    CONFIRM_POPUP_QUESTION_FLAG,
    PERMISSION_EXIT_ANSWERED,
    PERMISSION_EXIT_DECLINED,
    PERMISSION_EXIT_FAILED,
};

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
        superseded_by_rule: false,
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
        // `classify_event` checks the cached rules and event origin for a rule blocking this connection.
        let cause: BlockCause = classify_event(
            event,
            &self.refusal.context,
            self.refusal.rules.as_slice(),
            self.refusal.names.as_slice(),
        );
        if matches!(cause, BlockCause::Rule { .. }) {
            self.close_question();
            return PopupApplyOutcome {
                change: ChangeOutcome {
                    reply: Reply::Refused {
                        reason: "a rule of Windows or another program blocks this program"
                            .to_string(),
                    },
                    plan: None,
                },
                needs_permission: false,
                superseded_by_rule: true,
            };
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
            superseded_by_rule: false,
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
            superseded_by_rule: false,
        };
    }
}

/// What:
///     `mod tests` declares the sidecar test file `popup_flow_tests.rs` beside `popup_flow.rs`,
///     where the pop-up flow controls live.
/// Why:
///     The pop-up flow checks run on Linux against plain values without Windows,
///     and repository rule `rust/tests-in-sidecars` keeps each file's tests in a sidecar.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // `popup_flow_tests.rs` beside `popup_flow.rs`.
/// ```
#[cfg(test)]
#[path = "popup_flow_tests.rs"]
mod tests;
