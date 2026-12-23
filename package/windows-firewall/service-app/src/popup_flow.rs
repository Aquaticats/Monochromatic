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
///     `crate::change_reply::changed_reply` builds the changed reply from one plan.
/// Why:
///     Countdown answers use the same changed reply with no undo time.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { changed_reply } from './change_reply';
/// ```
use crate::change_reply::changed_reply;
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
    PopupDecision,
    answer_matches_question,
    rule_for_answer,
    seen_target_for_question,
};
/// What:
///     `crate::popup_types::{ PendingPermission, PopupApplyOutcome, PopupFileStamp, QuestionKey, QuietQuestion, question_key }`
///     are the transient pop-up values.
/// Why:
///     The flow records the pending permission and quiet destinations as these plain values.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { PendingPermission, PopupApplyOutcome, PopupFileStamp, QuietQuestion } from './popup_types';
/// ```
use crate::popup_types::{
    PendingPermission,
    PopupApplyOutcome,
    PopupFileStamp,
    QuestionKey,
    QuietQuestion,
    question_key,
};
/// What:
///     `wfwc_rule_core::put_answer` stores a new answer in place of the answer for the same thing.
/// Why:
///     Countdown answers replace an ending answer for the same target exactly like commands do.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { put_answer } from 'wfwc_rule_core';
/// ```
use wfwc_rule_core::put_answer;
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
///     Chosen by the build: the thirty-second countdown plus time for a person to choose
///     never exceeds five minutes, after which the service ends the window without an answer.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const POPUP_WINDOW_LIMIT_SECONDS = 300;
/// ```
pub const POPUP_WINDOW_LIMIT_SECONDS: i64 = 300;
/// What:
///     `POPUP_FAILURE_BACKOFF_SECONDS` is how long a failed destination asks nothing again.
/// Why:
///     Chosen by the build: one minute stops an endless row of windows while a retrying program
///     still asks soon after the cause is fixed.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const POPUP_FAILURE_BACKOFF_SECONDS = 60;
/// ```
pub const POPUP_FAILURE_BACKOFF_SECONDS: i64 = 60;
/// What:
///     `PENDING_PERMISSION_LIFETIME_SECONDS` is how long an answer waits for Windows' permission window.
/// Why:
///     Chosen by the build: the same five minutes as one window, long enough for a person
///     to answer Windows' prompt and short enough not to block later questions all day.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const PENDING_PERMISSION_LIFETIME_SECONDS = 300;
/// ```
pub const PENDING_PERMISSION_LIFETIME_SECONDS: i64 = 300;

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

/// What:
///     `refused_change` builds a change outcome with a refusal reply and no Windows plan.
/// Why:
///     Permission confirmation failures use the same change outcome shape as other changes.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function refusedChange(reason: string): ChangeOutcome
/// ```
fn refused_change(reason: &str) -> ChangeOutcome {
    return ChangeOutcome {
        reply: Reply::Refused {
            reason: reason.to_string(),
        },
        plan: None,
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

    /// What:
    ///     `apply_countdown_answer` applies the countdown's block without touching the person's undo.
    /// Why:
    ///     Only a person's change is undoable,
    ///     and the answers list must show this block as decided because nobody answered.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// applyCountdownAnswer(number, event, answer, signer, existing, now, boot): PopupApplyOutcome
    /// ```
    #[allow(clippy::too_many_arguments)]
    fn apply_countdown_answer(
        &mut self,
        number: u64,
        event: &wfwc_service_messages::UndecidedEvent,
        answer: &PopupAnswer,
        signer: Option<String>,
        existing: &[FirewallRule],
        now_unix_seconds: i64,
        current_boot_id: u32,
    ) -> PopupApplyOutcome {
        if answer.decision != PopupDecision::Block {
            return refused_popup("the countdown only answers with block");
        }
        let rule = rule_for_answer(
            answer,
            number,
            event,
            signer,
            now_unix_seconds,
            current_boot_id,
        );
        let mut recorded: bool = false;
        for existing_id in &self.data.countdown_rule_ids {
            if existing_id == &rule.id {
                recorded = true;
                break;
            }
        }
        if !recorded {
            self.data.countdown_rule_ids.push(rule.id.clone());
        }
        let _ = put_answer(&mut self.data.rules, rule);
        self.open_question = None;
        self.open_question_number = 0;
        self.pending_permission = None;
        self.prune_explained(now_unix_seconds, current_boot_id);
        let plan: crate::reconcile::FirewallPlan =
            self.reconcile_plan(existing, now_unix_seconds, current_boot_id);
        let mut reply: Reply = changed_reply(&plan);
        // `match` patches the countdown reply to say no undo is offered for it.
        if let Reply::Changed {
            undo_remaining_seconds,
            ..
        } = &mut reply
        {
            *undo_remaining_seconds = 0;
        }
        return PopupApplyOutcome {
            change: ChangeOutcome {
                reply,
                plan: Some(plan),
            },
            needs_permission: false,
        };
    }

    /// What:
    ///     `confirm_pending_permission` applies a held answer after Windows' permission window said yes.
    /// Why:
    ///     The elevated command confirms only the question number,
    ///     and the service checks the file again before making the person's change.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// confirmPendingPermission(number, rechecked, existing, now, boot): ChangeOutcome
    /// ```
    pub fn confirm_pending_permission(
        &mut self,
        number: u64,
        rechecked: &PopupFileStamp,
        existing: &[FirewallRule],
        now_unix_seconds: i64,
        current_boot_id: u32,
    ) -> ChangeOutcome {
        let Some(pending) = self.pending_permission.clone() else {
            return refused_change("no pop-up question waits for Windows' permission window");
        };
        if pending.number != number {
            return refused_change("no pop-up question with that number waits for permission");
        }
        if now_unix_seconds >= pending.expires_at_unix_seconds {
            self.finish_pending_permission_without_answer(now_unix_seconds);
            return refused_change("the permission question ended without an answer");
        }
        if rechecked != &pending.stamp || rechecked.signer != pending.signer {
            self.finish_pending_permission_without_answer(now_unix_seconds);
            return refused_change("the program file changed while the window was open");
        }
        let rule = rule_for_answer(
            &pending.answer,
            number,
            &pending.event,
            pending.signer.clone(),
            now_unix_seconds,
            current_boot_id,
        );
        let seen = seen_target_for_question(&pending.event, pending.signer);
        let observed: ObservedTarget = ObservedTarget::File {
            real_path: pending.stamp.real_path.clone(),
            signer: pending.stamp.signer.clone(),
            size: pending.stamp.size,
            modified_seconds: pending.stamp.modified_seconds,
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
            self.pending_permission = None;
            self.open_question = None;
            self.open_question_number = 0;
        } else {
            self.finish_pending_permission_without_answer(now_unix_seconds);
        }
        return change;
    }

    /// What:
    ///     `finish_pending_permission_without_answer` ends a permission waiting that got no yes.
    /// Why:
    ///     A closed or refused permission window decides nothing and starts the quiet minute.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// finishPendingPermissionWithoutAnswer(now): void
    /// ```
    pub fn finish_pending_permission_without_answer(
        &mut self,
        now_unix_seconds: i64,
    ) {
        self.pending_permission = None;
        self.finish_question_without_answer(now_unix_seconds);
    }

    /// What:
    ///     `finish_question_without_answer` drops the open question and quietens its destination.
    /// Why:
    ///     A window that failed,
    ///     was not shown or ended with an error is no answer and must not ask again at once.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// finishQuestionWithoutAnswer(now): void
    /// ```
    pub fn finish_question_without_answer(
        &mut self,
        now_unix_seconds: i64,
    ) {
        self.pending_permission = None;
        self.open_question_number = 0;
        let Some(event) = self.open_question.take() else {
            return;
        };
        self.record_quiet(
            question_key(&event),
            now_unix_seconds.saturating_add(POPUP_FAILURE_BACKOFF_SECONDS),
            now_unix_seconds,
        );
    }

    /// What:
    ///     `record_quiet` adds or replaces one quiet destination and drops expired rows.
    /// Why:
    ///     Quiet rows stay bounded while a failed destination waits its minute.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// recordQuiet(key: QuestionKey, until: number, now: number): void
    /// ```
    fn record_quiet(
        &mut self,
        key: QuestionKey,
        until_unix_seconds: i64,
        now_unix_seconds: i64,
    ) {
        let mut kept: Vec<QuietQuestion> = Vec::new();
        for quiet in self.quiet_questions.drain(..) {
            if quiet.until_unix_seconds > now_unix_seconds && quiet.key != key {
                kept.push(quiet);
            }
        }
        if until_unix_seconds > now_unix_seconds {
            kept.push(QuietQuestion {
                key,
                until_unix_seconds,
            });
        }
        self.quiet_questions = kept;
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
