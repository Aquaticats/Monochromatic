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
///     `crate::changes_helpers::{ replaced_rule_index, rule_position }` find stored answers and restore order.
/// Why:
///     Deleting and changing an answer locate the exact stored rule and keep undo list order.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { replacedRuleIndex, rulePosition } from './changes_helpers';
/// ```
use crate::changes_helpers::{
    replaced_rule_index,
    rule_position,
};
/// What:
///     `ChangeOutcome` is the reply,
///     plan and undo record one change returns,
///     and `not_as_seen` builds the outcome saying the stored answer is no longer what the person saw.
/// Why:
///     The answer-edit undo methods return `ChangeOutcome` values
///     and return `not_as_seen` when the answer changed since it was seen.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { ChangeOutcome, notAsSeen } from './changes_types.ts';
/// ```
use crate::changes_types::{
    ChangeOutcome,
    not_as_seen,
};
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
///     `crate::data::{ UndoAction, UndoEarlier, UndoRecord }` hold the last change's undo.
/// Why:
///     Every successful person change replaces the undo record with its reverse
///     and what the answer edit brings back.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { UndoAction, UndoEarlier, UndoRecord } from './data';
/// ```
use crate::data::{
    UndoAction,
    UndoEarlier,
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
///     `wfwc_rule_core::{ Rule, Target, put_answer }` are the stored answer type,
///     what it applies to and the replacement operation.
/// Why:
///     The undo record keeps the added rule and the replaced rules,
///     changing an answer normalizes its target path and uses the rule core's replacement semantics.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { Rule, Target, putAnswer } from 'wfwc-rule-core';
/// ```
use wfwc_rule_core::{
    Rule,
    Target,
    put_answer,
};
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
    ///     `set_undo_rules` records what the person's answer change added and removed,
    ///     and what the changed program or folder is after undo.
    /// Why:
    ///     Undo takes back exactly that change on the list as it is then,
    ///     keeping anything that came in between,
    ///     and the command reads the outcome from this one record.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// setUndoRules(added: Rule | null, removed: ReplacedRule[], after: UndoEarlier, now: number): void
    /// ```
    pub(crate) fn set_undo_rules(
        &mut self,
        added: Option<Rule>,
        removed: Vec<wfwc_rule_core::ReplacedRule>,
        after: UndoEarlier,
        now_unix_seconds: i64,
    ) {
        self.data.undo = Some(UndoRecord {
            made_at_unix_seconds: now_unix_seconds,
            action: UndoAction::RulesEdit {
                added,
                removed,
                after,
            },
        });
        self.prune_countdown_rule_ids();
    }

    /// What:
    ///     `plan_answer_change` takes refusals off today's list that the changed answers explain or `added` allows,
    ///     and computes the reconcile plan.
    ///     `added` is `None` when an answer was deleted.
    /// Why:
    ///     After any answer change the Windows rules are compared again with what must exist,
    ///     and the list under "nothing allows them yet" must stay true.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// planAnswerChange(added: Rule | undefined, existing: FirewallRule[], now: number, boot: number): ChangeOutcome
    /// ```
    pub(crate) fn plan_answer_change(
        &mut self,
        added: Option<&Rule>,
        existing: &[FirewallRule],
        now_unix_seconds: i64,
        current_boot_id: u32,
    ) -> ChangeOutcome {
        self.prune_explained(now_unix_seconds, current_boot_id);
        if let Some(rule) = added {
            self.forget_refusals_from_before(rule, now_unix_seconds, current_boot_id);
        }
        let plan: FirewallPlan = self.reconcile_plan(existing, now_unix_seconds, current_boot_id);
        let reply: Reply = changed_reply(&plan, now_unix_seconds);
        return ChangeOutcome {
            reply,
            plan: Some(plan),
        };
    }

    /// What:
    ///     `change_delete_answer` removes one stored answer that still equals what the person saw.
    /// Why:
    ///     A changed answer is not deleted silently,
    ///     and undo restores the earlier list and its earlier decision.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// changeDeleteAnswer(seen: Rule, existing: FirewallRule[], now: number, boot: number): ChangeOutcome
    /// ```
    pub(crate) fn change_delete_answer(
        &mut self,
        seen: &Rule,
        existing: &[FirewallRule],
        now_unix_seconds: i64,
        current_boot_id: u32,
    ) -> ChangeOutcome {
        let position: Option<usize> = rule_position(self.data.rules.as_slice(), seen);
        let Some(index) = position else {
            return not_as_seen("the stored answer is no longer as the person saw");
        };
        let rules_before: Vec<Rule> = self.data.rules.clone();
        let earlier: UndoEarlier = crate::undo_earlier::earlier_decision(
            rules_before.as_slice(),
            &seen.target,
            now_unix_seconds,
            current_boot_id,
        );
        let removed_rule: Rule = self.data.rules.remove(index);
        self.set_undo_rules(
            None,
            vec![wfwc_rule_core::ReplacedRule {
                index,
                rule: removed_rule,
            }],
            earlier,
            now_unix_seconds,
        );
        return self.plan_answer_change(None, existing, now_unix_seconds, current_boot_id);
    }

    /// What:
    ///     `change_change_answer` replaces one stored answer that still equals what the person saw,
    ///     keeping its id.
    /// Why:
    ///     Changing a rule keeps its identity and undo restores the earlier list exactly,
    ///     including the earlier decision and its duration.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// changeChangeAnswer(seen: Rule, replacement: Rule, existing: FirewallRule[], now: number, boot: number): ChangeOutcome
    /// ```
    pub(crate) fn change_change_answer(
        &mut self,
        seen: &Rule,
        replacement: &Rule,
        existing: &[FirewallRule],
        now_unix_seconds: i64,
        current_boot_id: u32,
    ) -> ChangeOutcome {
        let position: Option<usize> = rule_position(self.data.rules.as_slice(), seen);
        let Some(index) = position else {
            return not_as_seen("the stored answer is no longer as the person saw");
        };
        let rules_before: Vec<Rule> = self.data.rules.clone();
        let earlier: UndoEarlier = crate::undo_earlier::earlier_decision(
            rules_before.as_slice(),
            &seen.target,
            now_unix_seconds,
            current_boot_id,
        );
        let mut adjusted: Rule = replacement.clone();
        adjusted.id = seen.id.clone();
        match &mut adjusted.target {
            Target::Program {
                path,
                ..
            }
            | Target::Folder {
                path,
            } => {
                // `disk_case_path` stores a program or folder path as Windows writes it on disk.
                let disk_text: String = wfwc_windows_access::disk_case_path(path.as_str());
                *path = wfwc_rule_core::WindowsPath::new(disk_text.as_str());
            }
            Target::Port {
                ..
            } => {}
        }
        let old_rule: Rule = self.data.rules.remove(index);
        let added: Rule = adjusted.clone();
        let replacement_result: wfwc_rule_core::AnswerReplacement =
            put_answer(&mut self.data.rules, adjusted);
        let mut removed: Vec<wfwc_rule_core::ReplacedRule> = vec![wfwc_rule_core::ReplacedRule {
            index,
            rule: old_rule,
        }];
        for mut placed in replacement_result.replaced {
            if placed.index >= index {
                placed.index += 1;
            }
            removed.push(placed);
        }
        removed.sort_by_key(replaced_rule_index);
        self.set_undo_rules(Some(added.clone()), removed, earlier, now_unix_seconds);
        // Changing the person's chosen answer makes it their own, not the countdown's.
        self.forget_countdown_rule_id(seen.id.as_str());
        return self.plan_answer_change(Some(&added), existing, now_unix_seconds, current_boot_id);
    }
}
