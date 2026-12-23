//! What:
//!     Recording what an answer change added and removed and planning its Windows rule change.
//! Why:
//!     These two methods live in a sibling file under the repository code-line limit.

/// What:
///     `crate::change_reply::changed_reply` builds the Changed reply with its remaining undo time.
/// Why:
///     Every changed answer replies with the same shape.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { changedReply } from './change_reply';
/// ```
use crate::change_reply::changed_reply;
/// What:
///     `crate::changes_types::ChangeOutcome` is the reply and plan returned to the driver.
/// Why:
///     An answer change returns its reply and the plan to apply.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { ChangeOutcome } from './changes_types';
/// ```
use crate::changes_types::ChangeOutcome;
/// What:
///     `crate::core::ServiceCore` is the decision state a change updates and plans against.
/// Why:
///     The two methods update its undo record and reconcile plan.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { ServiceCore } from './core';
/// ```
use crate::core::ServiceCore;
/// What:
///     `crate::data::{ UndoAction, UndoRecord }` hold the last change's undo.
/// Why:
///     Every successful person change replaces the undo record with its reverse.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { UndoAction, UndoRecord } from './data';
/// ```
use crate::data::{
    UndoAction,
    UndoRecord,
};
/// What:
///     `crate::reconcile::FirewallPlan` is the exact Windows rule change plan returned to the driver.
/// Why:
///     Every answer change returns the additions and removals the driver applies.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { FirewallPlan } from './reconcile';
/// ```
use crate::reconcile::FirewallPlan;
/// What:
///     `wfwc_rule_core::Rule` is the stored answer type.
/// Why:
///     The undo record keeps the added rule and the replaced rules.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { Rule } from 'wfwc-rule-core';
/// ```
use wfwc_rule_core::Rule;
/// What:
///     `wfwc_service_messages::Reply` is the reply value built for a change.
/// Why:
///     The plan and current time determine the changed reply.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { Reply } from 'wfwc-service-messages';
/// ```
use wfwc_service_messages::Reply;
/// What:
///     `wfwc_windows_access::FirewallRule` is the plain Windows rule the existing-rule arguments hold.
/// Why:
///     The plan compares the stored answers against Windows' current plain rules.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { FirewallRule } from 'wfwc-windows-access';
/// ```
use wfwc_windows_access::FirewallRule;

/// The answer-change bookkeeping methods of `ServiceCore`.
impl ServiceCore {
    /// What:
    ///     `set_undo_rules` records what the person's answer change added and removed.
    /// Why:
    ///     Undo takes back exactly that change on the list as it is then,
    ///     keeping anything that came in between.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// setUndoRules(added: Rule | null, removed: ReplacedRule[], now: number): void
    /// ```
    pub(crate) fn set_undo_rules(
        &mut self,
        added: Option<Rule>,
        removed: Vec<wfwc_rule_core::ReplacedRule>,
        now_unix_seconds: i64,
    ) {
        self.data.undo = Some(UndoRecord {
            made_at_unix_seconds: now_unix_seconds,
            action: UndoAction::RulesEdit {
                added,
                removed,
            },
        });
        self.prune_countdown_rule_ids();
    }

    /// What:
    ///     `plan_answer_change` prunes explained refusals and computes the reconcile plan for changed answers.
    /// Why:
    ///     After any answer change the Windows rules are compared again with what must exist.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// planAnswerChange(existing: FirewallRule[], now: number, boot: number): ChangeOutcome
    /// ```
    pub(crate) fn plan_answer_change(
        &mut self,
        existing: &[FirewallRule],
        now_unix_seconds: i64,
        current_boot_id: u32,
    ) -> ChangeOutcome {
        self.prune_explained(now_unix_seconds, current_boot_id);
        let plan: FirewallPlan = self.reconcile_plan(existing, now_unix_seconds, current_boot_id);
        let reply: Reply = changed_reply(&plan, now_unix_seconds);
        return ChangeOutcome {
            reply,
            plan: Some(plan),
        };
    }
}
