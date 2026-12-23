//! What:
//!     Changing and deleting another program's rule,
//!     and undo of the last person's change.
//! Why:
//!     These changing requests live in a sibling file under the repository line limit.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // Other-rule and undo methods on ServiceCore.
//! ```

/// What:
///     `crate::changes_types::{ ChangeOutcome, not_as_seen, refused }` build refusal and changed outcomes.
/// Why:
///     Other-rule failures and changed replies share the same outcome values.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { ChangeOutcome, notAsSeen, refused } from './changes_types';
/// ```
use crate::changes_types::{
    ChangeOutcome,
    not_as_seen,
    refused,
};
/// What:
///     `ServiceCore` is the service decision state,
///     with `data`,
///     the open question and the queues.
/// Why:
///     These other-rule change and undo methods read and replace `self.data.undo`,
///     edit `self.data.rules` and read `self.data.older_rule_count`.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { ServiceCore } from './core.ts';
/// ```
use crate::core::ServiceCore;
/// What:
///     `UNDO_WINDOW_SECONDS` is the one-minute undo window,
///     `UNDO_ASKED_MAX_AGE_SECONDS` the
///     five-minute oldest accepted typed undo request and `UNDO_RECORD_LIFETIME_SECONDS` the
///     six-minute record lifetime;
///     `UndoAction` is what a change did and `UndoRecord` one undo.
/// Why:
///     The other-rule changes write `UndoRecord` values with an `UndoAction` and check an undo
///     request against the three time limits.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { UNDO_ASKED_MAX_AGE_SECONDS, UNDO_RECORD_LIFETIME_SECONDS, UNDO_WINDOW_SECONDS,
///   UndoAction, UndoRecord } from './data.ts';
/// ```
use crate::data::{
    UNDO_ASKED_MAX_AGE_SECONDS,
    UNDO_RECORD_LIFETIME_SECONDS,
    UNDO_WINDOW_SECONDS,
    UndoAction,
    UndoRecord,
};
/// What:
///     `crate::other_rule::{ firewall_rule_from_other, other_rule_from_firewall }` translate other rules.
/// Why:
///     Message other rules become plain firewall rules and back for undo.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { firewallRuleFromOther, otherRuleFromFirewall } from './other_rule';
/// ```
use crate::other_rule::{
    firewall_rule_from_other,
    other_rule_from_firewall,
};
/// What:
///     `crate::reconcile::{ FirewallPlan, plan_other_change, plan_reconcile }` build plans for other rules and undo.
/// Why:
///     Each other-rule change and answer undo returns one Windows plan.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { FirewallPlan, planOtherChange, planReconcile } from './reconcile';
/// ```
use crate::reconcile::{
    FirewallPlan,
    plan_other_change,
};
/// What:
///     `wfwc_rule_core::{ ReplacedRule, Rule }` are the stored answer pieces undo removes and restores.
/// Why:
///     Undoing an answer change reverses exactly the rules that change added and removed.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { ReplacedRule, Rule } from 'wfwc-rule-core';
/// ```
use wfwc_rule_core::{
    ReplacedRule,
    Rule,
};
/// What:
///     `wfwc_service_messages::{ OtherRule, Reply, Request }` are the other-rule message and reply values.
/// Why:
///     Other-rule changes compare full message rules and answer with plain values.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { OtherRule, Reply, Request } from 'wfwc-service-messages';
/// ```
use wfwc_service_messages::Reply;
/// What:
///     `wfwc_windows_access::{ FirewallRule, is_wfwc_rule }` are the plain rule and ownership test.
/// Why:
///     Changing another rule refuses a rule the service owns.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { FirewallRule, isWfwcRule } from 'wfwc-windows-access';
/// ```
use wfwc_windows_access::{
    FirewallRule,
    is_wfwc_rule,
};

/// What:
///     `rule_in_list` says whether one exact plain firewall rule appears in the list.
/// Why:
///     Changing another rule requires that exact rule still to be in Windows.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function ruleInList(rules: FirewallRule[], wanted: FirewallRule): boolean
/// ```
pub(crate) fn rule_in_list(
    rules: &[FirewallRule],
    wanted: &FirewallRule,
) -> bool {
    for rule in rules {
        if rule == wanted {
            return true;
        }
    }
    return false;
}

/// What:
///     `apply_rules_edit` reverses one answer change on the rule list as it is now.
/// Why:
///     Undo removes only the rule that change added and restores only the rules it removed,
///     leaving answers that came in between.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function applyRulesEdit(rules: Rule[], added: Rule | null, removed: ReplacedRule[]): void
/// ```
fn apply_rules_edit(
    rules: &mut Vec<Rule>,
    added: Option<&Rule>,
    removed: &[ReplacedRule],
) {
    if let Some(added_rule) = added {
        let mut position: Option<usize> = None;
        for (index, rule) in rules.iter().enumerate() {
            if rule == added_rule {
                position = Some(index);
                break;
            }
        }
        let Some(index) = position else {
            return;
        };
        rules.remove(index);
    }
    for placed in removed {
        let mut present: bool = false;
        for rule in rules.iter() {
            if rule == &placed.rule {
                present = true;
                break;
            }
        }
        if present {
            continue;
        }
        let index: usize = placed.index.min(rules.len());
        rules.insert(index, placed.rule.clone());
    }
}

/// The other-rule and undo methods of `ServiceCore`.
impl ServiceCore {
    /// What:
    ///     `change_delete_other` removes one rule of another program that still has every property seen.
    /// Why:
    ///     Another program's rule changes only on request and undo puts it back exactly.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// changeDeleteOther(seen: OtherRule, existing: FirewallRule[], now: number): ChangeOutcome
    /// ```
    pub(crate) fn change_delete_other(
        &mut self,
        seen: &wfwc_service_messages::OtherRule,
        existing: &[FirewallRule],
        now_unix_seconds: i64,
    ) -> ChangeOutcome {
        let plain: FirewallRule = firewall_rule_from_other(seen);
        if seen.managed {
            return refused("a rule set by whoever manages this PC cannot be changed here");
        }
        if is_wfwc_rule(&plain) {
            return refused("a rule the service owns changes through the answer requests");
        }
        if !rule_in_list(existing, &plain) {
            return not_as_seen("the rule is no longer as the person saw");
        }
        self.data.undo = Some(UndoRecord {
            made_at_unix_seconds: now_unix_seconds,
            action: UndoAction::RestoreOtherRule {
                rule: Box::new(seen.clone()),
            },
        });
        let plan: FirewallPlan =
            plan_other_change(Vec::new(), vec![plain], self.data.older_rule_count);
        return ChangeOutcome {
            reply: Reply::Changed {
                undo_remaining_seconds: UNDO_WINDOW_SECONDS as u64,
                undo_made_at_unix_seconds: now_unix_seconds,
                conflicts: Vec::new(),
            },
            plan: Some(plan),
        };
    }
    /// What:
    ///     `change_change_other` replaces one other program's rule that still has every property seen.
    /// Why:
    ///     Changing another rule is one addition and one removal,
    ///     with undo restoring both sides.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// changeChangeOther(seen: OtherRule, replacement: OtherRule, existing: FirewallRule[], now: number): ChangeOutcome
    /// ```
    pub(crate) fn change_change_other(
        &mut self,
        seen: &wfwc_service_messages::OtherRule,
        replacement: &wfwc_service_messages::OtherRule,
        existing: &[FirewallRule],
        now_unix_seconds: i64,
    ) -> ChangeOutcome {
        let plain_seen: FirewallRule = firewall_rule_from_other(seen);
        let plain_replacement: FirewallRule = firewall_rule_from_other(replacement);
        if seen.managed || replacement.managed {
            return refused("a rule set by whoever manages this PC cannot be changed here");
        }
        if is_wfwc_rule(&plain_seen) || is_wfwc_rule(&plain_replacement) {
            return refused("a rule the service owns changes through the answer requests");
        }
        if !rule_in_list(existing, &plain_seen) {
            return not_as_seen("the rule is no longer as the person saw");
        }
        self.data.undo = Some(UndoRecord {
            made_at_unix_seconds: now_unix_seconds,
            action: UndoAction::RevertOtherRule {
                before: Box::new(seen.clone()),
                after: Box::new(replacement.clone()),
            },
        });
        let plan: FirewallPlan = plan_other_change(
            vec![plain_replacement],
            vec![plain_seen],
            self.data.older_rule_count,
        );
        return ChangeOutcome {
            reply: Reply::Changed {
                undo_remaining_seconds: UNDO_WINDOW_SECONDS as u64,
                undo_made_at_unix_seconds: now_unix_seconds,
                conflicts: Vec::new(),
            },
            plan: Some(plan),
        };
    }
    /// What:
    ///     `change_undo` takes back the last person's change while its minute lasts.
    /// Why:
    ///     Undo restores the earlier answers or other rule and is used up by the one undo.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// changeUndo(existing: FirewallRule[], now: number, boot: number): ChangeOutcome
    /// ```
    pub(crate) fn change_undo(
        &mut self,
        existing: &[FirewallRule],
        now_unix_seconds: i64,
        current_boot_id: u32,
        asked_at_unix_seconds: i64,
        seen_made_at_unix_seconds: i64,
    ) -> ChangeOutcome {
        let Some(record) = self.data.undo.clone() else {
            return ChangeOutcome {
                reply: Reply::NothingToUndo,
                plan: None,
            };
        };
        if record.made_at_unix_seconds != seen_made_at_unix_seconds {
            return not_as_seen("the last change is no longer the change shown for undo");
        }
        let asked_in_future: bool = asked_at_unix_seconds > now_unix_seconds;
        let asked_before_change: bool = asked_at_unix_seconds < record.made_at_unix_seconds;
        let asked_after_minute: bool =
            asked_at_unix_seconds.saturating_sub(record.made_at_unix_seconds) > UNDO_WINDOW_SECONDS;
        let asked_too_old: bool =
            now_unix_seconds.saturating_sub(asked_at_unix_seconds) > UNDO_ASKED_MAX_AGE_SECONDS;
        if asked_in_future || asked_before_change || asked_after_minute || asked_too_old {
            if now_unix_seconds.saturating_sub(record.made_at_unix_seconds)
                > UNDO_RECORD_LIFETIME_SECONDS
            {
                self.data.undo = None;
            }
            return ChangeOutcome {
                reply: Reply::UndoTooLate,
                plan: None,
            };
        }
        self.data.undo = None;
        match record.action {
            UndoAction::RulesEdit {
                added,
                removed,
                after: _,
            } => {
                apply_rules_edit(&mut self.data.rules, added.as_ref(), removed.as_slice());
                self.prune_countdown_rule_ids();
                let plan: FirewallPlan =
                    self.reconcile_plan(existing, now_unix_seconds, current_boot_id);
                return ChangeOutcome {
                    reply: Reply::Undone,
                    plan: Some(plan),
                };
            }
            UndoAction::OpenPort {
                added,
                removed,
                restored_other_rule,
            } => {
                apply_rules_edit(
                    &mut self.data.rules,
                    {
                        // `Some(...)` lends the added visitors answer for removal.
                        Some(&added)
                    },
                    removed.as_slice(),
                );
                self.prune_countdown_rule_ids();
                let mut plan: FirewallPlan =
                    self.reconcile_plan(existing, now_unix_seconds, current_boot_id);
                if let Some(other) = restored_other_rule {
                    let plain: FirewallRule = firewall_rule_from_other(&other);
                    if !rule_in_list(existing, &plain) {
                        // `.push(...)` adds the restored blocking rule to the reconcile plan.
                        plan.additions.push(plain);
                    }
                }
                return ChangeOutcome {
                    reply: Reply::Undone,
                    plan: Some(plan),
                };
            }
            UndoAction::AnswerWithRestoredOtherRules {
                added,
                removed,
                after: _,
                restored_other_rules,
            } => {
                apply_rules_edit(
                    &mut self.data.rules,
                    {
                        // `Some(...)` lends the added allow answer for removal on undo.
                        Some(&added)
                    },
                    removed.as_slice(),
                );
                self.prune_countdown_rule_ids();
                let mut plan: FirewallPlan =
                    self.reconcile_plan(existing, now_unix_seconds, current_boot_id);
                // What: Each deleted blocking rule is added back unless Windows already has it again.
                // Why: Undo restores every rule with all its properties in the same change.
                for other in restored_other_rules {
                    let plain: FirewallRule = firewall_rule_from_other(&other);
                    if !rule_in_list(existing, &plain) {
                        plan.additions.push(plain);
                    }
                }
                return ChangeOutcome {
                    reply: Reply::Undone,
                    plan: Some(plan),
                };
            }
            UndoAction::RestoreOtherRule {
                rule,
            } => {
                let plain: FirewallRule = firewall_rule_from_other(&rule);
                let plan: FirewallPlan =
                    plan_other_change(vec![plain], Vec::new(), self.data.older_rule_count);
                return ChangeOutcome {
                    reply: Reply::Undone,
                    plan: Some(plan),
                };
            }
            UndoAction::RevertOtherRule {
                before,
                after,
            } => {
                let before_plain: FirewallRule = firewall_rule_from_other(&before);
                let after_plain: FirewallRule = firewall_rule_from_other(&after);
                let plan: FirewallPlan = plan_other_change(
                    vec![before_plain],
                    vec![after_plain],
                    self.data.older_rule_count,
                );
                return ChangeOutcome {
                    reply: Reply::Undone,
                    plan: Some(plan),
                };
            }
        }
    }
    /// What:
    ///     `other_rule_for_undo` is a small helper kept for callers that store changed other rules.
    /// Why:
    ///     The undo record stores message rules and callers read one from a plain firewall rule.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// otherRuleForUndo(rule: FirewallRule): OtherRule
    /// ```
    pub fn other_rule_for_undo(rule: &FirewallRule) -> wfwc_service_messages::OtherRule {
        return other_rule_from_firewall(rule);
    }
}
