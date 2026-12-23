//! What:
//!     The countdown answer method of the service core.
//! Why:
//!     This pop-up flow method lives in a sibling file under the repository code-line limit.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! class ServiceCore {
//!   applyCountdownAnswer(number, event, answer, signer, existing, now, boot): PopupApplyOutcome;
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
///     `crate::changes_types::ChangeOutcome` is the reply and plan one change produced.
/// Why:
///     A countdown block returns one change outcome for the runtime to apply.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { ChangeOutcome } from './changes_types';
/// ```
use crate::changes_types::ChangeOutcome;
/// What:
///     `ServiceCore` is the service decision state,
///     with `data`,
///     the open question and the queues.
/// Why:
///     The countdown answer method is an inherent method that records the block's rule id
///     in `self.data.countdown_rule_ids` and stores its rule in `self.data.rules`.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { ServiceCore } from './core.ts';
/// ```
use crate::core::ServiceCore;
/// What:
///     `crate::popup_answer::{ PopupAnswer, PopupDecision, rule_for_answer }` build and check the countdown's rule.
/// Why:
///     Countdown answers use the same rule shape as person answers.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { PopupAnswer, PopupDecision, ruleForAnswer } from './popup_answer';
/// ```
use crate::popup_answer::{
    PopupAnswer,
    PopupDecision,
    rule_for_answer,
};
/// What:
///     `crate::popup_types::PopupApplyOutcome` is the transient outcome a countdown answer returns.
/// Why:
///     Countdown application stays a plain value tested on Linux.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { PopupApplyOutcome } from './popup_types';
/// ```
use crate::popup_types::PopupApplyOutcome;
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
///     `wfwc_service_messages::Reply` is the reply a countdown change returns.
/// Why:
///     The countdown reply patches out the undo time every other change offers.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { Reply } from 'wfwc_service_messages';
/// ```
use wfwc_service_messages::Reply;
/// What:
///     `wfwc_windows_access::FirewallRule` is the plain Windows rule the plan is computed against.
/// Why:
///     The countdown change plans against the rules Windows currently holds.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { FirewallRule } from 'wfwc_windows_access';
/// ```
use wfwc_windows_access::FirewallRule;

/// The countdown and quiet-wait methods of `ServiceCore`.
impl ServiceCore {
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
    pub(crate) fn apply_countdown_answer(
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
            return PopupApplyOutcome {
                change: ChangeOutcome {
                    reply: Reply::Refused {
                        reason: "the countdown only answers with block".to_string(),
                    },
                    plan: None,
                },
                needs_permission: false,
                superseded_by_rule: false,
            };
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
        self.prune_countdown_rule_ids();
        self.open_question = None;
        self.open_question_number = 0;
        self.pending_permission = None;
        self.prune_explained(now_unix_seconds, current_boot_id);
        let plan: crate::reconcile::FirewallPlan =
            self.reconcile_plan(existing, now_unix_seconds, current_boot_id);
        let mut reply: Reply = changed_reply(&plan, now_unix_seconds);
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
            superseded_by_rule: false,
        };
    }
}
