//! What:
//!     Changing one visitors port while removing the blocking rule the person saw.
//! Why:
//!     Undo must take both parts back as one person's change.

/// What:
///     `crate::changes_other::rule_in_list` checks whether one exact plain rule exists.
/// Why:
///     The blocking rule must still be exactly what the person saw before it is removed.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { ruleInList } from './changes_other';
/// ```
use crate::changes_other::rule_in_list;
/// What:
///     `crate::changes::ServiceCore::change_put_answer` is made crate-visible for this method.
/// Why:
///     Opening a port already validates and stores the visitors answer;
///     this method adds the blocking rule removal to the same change.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Method on ServiceCore in changes.ts.
/// ```
/// What:
///     `ChangeOutcome` is a change's reply,
///     plan and undo record;
///     `ObservedTarget` is the state
///     the person saw;
///     `not_as_seen` builds the stale-precondition outcome;
///     and `refused` builds
///     a refused change with its message and plan.
/// Why:
///     Opening a port over a blocking rule checks the seen target,
///     refuses when the blocking rule no longer matches,
///     and returns one `ChangeOutcome`.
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
///     The combined port opening method is an inherent method that reads and changes
///     `self.data.rules` and `self.data.undo` in one change.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { ServiceCore } from './core.ts';
/// ```
use crate::core::ServiceCore;
/// What:
///     `crate::data::{ UndoAction, UndoRecord }` are the persisted undo record pieces.
/// Why:
///     The combined port opening and rule removal is one undo record.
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
///     The blocking rule is checked against Windows' current rule list and added to the plan.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { firewallRuleFromOther } from './other_rule';
/// ```
use crate::other_rule::firewall_rule_from_other;
/// What:
///     `wfwc_rule_core::{ Action, Rule, Target }` are the stored answer pieces.
/// Why:
///     Opening a port stores one visitors answer with a port target.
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
///     The request names the seen port,
///     the visitors answer and the blocking rule.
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

/// The combined open-port method of `ServiceCore`.
impl ServiceCore {
    /// What:
    ///     `change_open_port_over_rule` opens a visitors port and removes one blocking rule as one undoable change.
    /// Why:
    ///     A person confirms both effects together and undo restores both.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// changeOpenPortOverRule(seen, answer, blockingRule, observed, folderScan, existing, now, boot): ChangeOutcome
    /// ```
    #[allow(clippy::too_many_arguments)]
    pub(crate) fn change_open_port_over_rule(
        &mut self,
        seen: &SeenTarget,
        answer: &Rule,
        blocking_rule: &OtherRule,
        observed: &ObservedTarget,
        folder_scan: Option<Vec<wfwc_rule_core::PresentFile>>,
        existing: &[FirewallRule],
        now_unix_seconds: i64,
        current_boot_id: u32,
    ) -> ChangeOutcome {
        if answer.action != Action::Allow {
            return refused("opening a port needs an allow answer");
        }
        if !matches!(answer.target, Target::Port { .. }) {
            return refused("opening a port needs a port answer");
        }
        let plain_blocking: FirewallRule = firewall_rule_from_other(blocking_rule);
        if is_wfwc_rule(&plain_blocking) {
            return refused("a rule the service owns changes through the answer requests");
        }
        if !rule_in_list(existing, &plain_blocking) {
            return not_as_seen("the blocking rule is no longer as the person saw");
        }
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
            // What: `None` leaves no undo when the answer put produced an unexpected record.
            // Why: The change reply then cannot promise an undo it cannot describe.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // self.data.undo = previous;
            // return refused('the port answer produced no undo record');
            // ```
            self.data.undo = previous;
            return refused("the port answer produced no undo record");
        };
        let Some(plan) = outcome.plan.as_mut() else {
            self.data.undo = Some(UndoRecord {
                made_at_unix_seconds: now_unix_seconds,
                action: UndoAction::RulesEdit {
                    added: {
                        // `Some(...)` keeps the added visitors answer when no plan exists.
                        Some(added)
                    },
                    removed,
                    after,
                },
            });
            return refused("opening the port produced no Windows plan");
        };
        // What: `.push(...)` adds the blocking rule removal to the same Windows plan.
        // Why: Applying one plan adds the port rule and removes the blocker together.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // plan.removals.push(plainBlocking);
        // ```
        plan.removals.push(plain_blocking);
        self.data.undo = Some(UndoRecord {
            made_at_unix_seconds: now_unix_seconds,
            action: UndoAction::OpenPort {
                added,
                removed,
                restored_other_rule: {
                    // What: `Some(...)` boxes the blocking rule undo puts back.
                    // Why: Undo restores the rule the same change removed.
                    //
                    // In TS you'd write (pseudocode):
                    // ```ts
                    // restoredOtherRule = blockingRule;
                    // ```
                    Some(Box::new(blocking_rule.clone()))
                },
            },
        });
        return outcome;
    }
}
