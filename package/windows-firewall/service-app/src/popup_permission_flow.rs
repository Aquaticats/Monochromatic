//! What:
//!     Confirming a pop-up answer through Windows' permission window and ending failed questions.
//! Why:
//!     These permission and quiet-wait methods live in a sibling file under the repository code-line limit.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! class ServiceCore {
//!   confirmPendingPermission(number, rechecked, existing, now, boot): ChangeOutcome;
//!   finishPendingPermissionWithoutAnswer(now): void;
//!   finishQuestionWithoutAnswer(now): void;
//! }
//! ```

/// What:
///     `crate::changes_types::{ ChangeOutcome, ObservedTarget }` are the observed target and change outcome.
/// Why:
///     Permission confirmation applies the held answer through the same checked change path.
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
///     `confirm_pending_permission` is an inherent method that takes `self.pending_permission`
///     and stores the confirmed answer in `self.data.rules`.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { ServiceCore } from './core.ts';
/// ```
use crate::core::ServiceCore;
/// What:
///     `crate::popup_answer::{ rule_for_answer, seen_target_for_question }` build the rule and seen fact.
/// Why:
///     The held answer uses the same rule and seen target as any pop-up answer.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { rule_for_answer, seen_target_for_question } from './popup_answer';
/// ```
use crate::popup_answer::{
    rule_for_answer,
    seen_target_for_question,
};
/// What:
///     `crate::popup_flow::POPUP_FAILURE_BACKOFF_SECONDS` sets the quiet wait after a failed question.
/// Why:
///     One failed destination waits the same minute before it may ask again.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { POPUP_FAILURE_BACKOFF_SECONDS } from './popup_flow';
/// ```
use crate::popup_flow::POPUP_FAILURE_BACKOFF_SECONDS;
/// What:
///     `crate::popup_types::{ PopupFileStamp, QuestionKey, QuietQuestion, question_key }` are the transient values.
/// Why:
///     Confirmation and quiet rows are plain values tested on Linux.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { PopupFileStamp, QuestionKey, QuietQuestion, question_key } from './popup_types';
/// ```
use crate::popup_types::{
    PopupFileStamp,
    QuestionKey,
    QuietQuestion,
    question_key,
};
/// What:
///     `wfwc_service_messages::{ Reply, Request }` are the request and reply values.
/// Why:
///     Permission confirmation stores the answer through the PutAnswer request.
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
///     `wfwc_windows_access::FirewallRule` is the plain Windows rule the plan is computed against.
/// Why:
///     Permission confirmation plans against the rules Windows currently holds.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { FirewallRule } from 'wfwc_windows_access';
/// ```
use wfwc_windows_access::FirewallRule;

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

/// The permission and quiet-wait methods of `ServiceCore`.
impl ServiceCore {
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
