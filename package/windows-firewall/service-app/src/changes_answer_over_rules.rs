//! What:
//!     Allowing one program while deleting every blocking rule the person saw.
//! Why:
//!     One yes stores the answer and removes the whole-program blocking rules as one undoable change.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // Method on ServiceCore in changes.rs.
//! ```

/// What:
///     `crate::changes_other::rule_in_list` checks whether one exact plain rule exists.
/// Why:
///     Every blocking rule must still be exactly what the person saw before any is removed.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { ruleInList } from './changes_other';
/// ```
use crate::changes_other::rule_in_list;
/// What:
///     `ChangeOutcome` is a change's reply,
///     plan and undo record;
///     `ObservedTarget` is the state
///     the person saw;
///     `not_as_seen` builds the stale-precondition outcome;
///     and `refused` builds
///     a refused change with its message and plan.
/// Why:
///     Allowing over blocking rules returns one `ChangeOutcome`
///     or changes nothing when one seen rule no longer matches.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { ChangeOutcome, ObservedTarget, notAsSeen, refused } from './changes_types.ts';
/// ```
use crate::changes_types::{
    ChangeOutcome,
    ObservedTarget,
    not_as_seen,
    refused,
};
/// What:
///     `ServiceCore` is the service decision state,
///     with `data`,
///     the open question and the queues.
/// Why:
///     The combined method changes `self.data.rules` and `self.data.undo` in one place.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { ServiceCore } from './core.ts';
/// ```
use crate::core::ServiceCore;
/// What:
///     `crate::data::{ UndoAction, UndoRecord }` are the persisted undo record pieces.
/// Why:
///     Allowing over several rules and their restored properties is one undo record.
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
///     `crate::other_rule::firewall_rule_from_other` turns one message rule into a plain Windows rule.
/// Why:
///     Every blocking rule is checked against Windows' current rule list and added to the plan.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { firewallRuleFromOther } from './other_rule';
/// ```
use crate::other_rule::firewall_rule_from_other;
/// What:
///     `wfwc_rule_core::{ Action, Rule, Target }` are the stored answer pieces.
/// Why:
///     Allowing over rules stores one outgoing allow answer for a program.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { Action, Rule, Target } from 'wfwc-rule-core';
/// ```
use wfwc_rule_core::{
    Action,
    Rule,
    Target,
};
/// What:
///     `wfwc_service_messages::{ OtherRule, Reply, SeenTarget }` are the message values.
/// Why:
///     The request names the seen program,
///     the allow answer and every blocking rule.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { OtherRule, Reply, SeenTarget } from 'wfwc-service-messages';
/// ```
use wfwc_service_messages::{
    OtherRule,
    Reply,
    SeenTarget,
};
/// What:
///     `wfwc_windows_access::{ FirewallRule, is_wfwc_rule }` are the plain rule type and ownership test.
/// Why:
///     A rule the service owns changes through answer requests and never as another program's rule.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { FirewallRule, isWfwcRule } from 'wfwc-windows-access';
/// ```
use wfwc_windows_access::{
    FirewallRule,
    is_wfwc_rule,
};

/// The combined allow-over-rules method of `ServiceCore`.
impl ServiceCore {
    /// What:
    ///     `change_put_answer_over_rules` stores a program allow answer and removes every blocking rule
    ///     the person saw as one undoable change.
    /// Why:
    ///     One yes makes one change that either stores the answer and deletes every named rule or does nothing.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// changePutAnswerOverRules(seen, answer, blockingRules, observed, folderScan, existing, now, boot): ChangeOutcome
    /// ```
    #[allow(clippy::too_many_arguments)]
    pub(crate) fn change_put_answer_over_rules(
        &mut self,
        seen: &SeenTarget,
        answer: &Rule,
        blocking_rules: &[OtherRule],
        observed: &ObservedTarget,
        folder_scan: Option<Vec<wfwc_rule_core::PresentFile>>,
        existing: &[FirewallRule],
        now_unix_seconds: i64,
        current_boot_id: u32,
    ) -> ChangeOutcome {
        if answer.action != Action::Allow {
            return refused("allowing over rules needs an allow answer");
        }
        if !matches!(answer.target, Target::Program { .. }) {
            return refused("allowing over rules needs a program answer");
        }
        if blocking_rules.is_empty() {
            return refused("allowing over rules needs at least one blocking rule");
        }
        // What: `Vec::new()` starts the empty owned list of plain Windows rules to delete.
        // Why: Each checked blocking rule joins the one plan without duplicates.
        let mut plain_rules: Vec<FirewallRule> = Vec::new();
        // Every blocking rule is checked before any state or Windows rule changes.
        for blocking_rule in blocking_rules {
            if blocking_rule.managed {
                return refused("a rule set by whoever manages this PC cannot be changed here");
            }
            let plain_blocking: FirewallRule = firewall_rule_from_other(blocking_rule);
            if is_wfwc_rule(&plain_blocking) {
                return refused("a rule the service owns changes through the answer requests");
            }
            if !rule_in_list(existing, &plain_blocking) {
                return not_as_seen("a blocking rule is no longer as the person saw");
            }
            if !plain_rules.contains(&plain_blocking) {
                plain_rules.push(plain_blocking);
            }
        }
        // What: `data_before` keeps the whole service state before the answer put changes it.
        // Why: Any refused or unexpected outcome must leave the decision, undo and known files
        // exactly as they were, so a refusal can never store a decision while saying nothing changed.
        let data_before = self.data.clone();
        let mut outcome: ChangeOutcome = self.change_put_answer(
            seen,
            answer,
            observed,
            folder_scan,
            existing,
            now_unix_seconds,
            current_boot_id,
        );
        if !matches!(outcome.reply, Reply::Changed { .. }) {
            self.data = data_before;
            return outcome;
        }
        let previous: Option<UndoRecord> = self.data.undo.take();
        let Some(UndoRecord {
            action:
                UndoAction::RulesEdit {
                    added: Some(added),
                    removed,
                    after,
                },
            ..
        }) = previous
        else {
            // What: Restore the whole state when the answer put produced a record this change cannot extend.
            // Why: The reply then cannot promise an undo that would leave the new rules out,
            // and restoring only undo would still leave the new answer stored.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // self.data = dataBefore;
            // return refused('the program answer produced no undo record');
            // ```
            self.data = data_before;
            return refused("the program answer produced no undo record");
        };
        let Some(plan) = outcome.plan.as_mut() else {
            self.data = data_before;
            return refused("allowing the program produced no Windows plan");
        };
        // What: `.push(...)` adds every blocking rule removal to the same Windows plan.
        // Why: Applying one plan removes all blockers and adds the allow together.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // for (const rule of plainRules) plan.removals.push(rule);
        // ```
        for plain in plain_rules {
            plan.removals.push(plain);
        }
        self.data.undo = Some(UndoRecord {
            made_at_unix_seconds: now_unix_seconds,
            action: UndoAction::AnswerWithRestoredOtherRules {
                added,
                removed,
                after,
                restored_other_rules: blocking_rules.to_vec(),
            },
        });
        return outcome;
    }
}
