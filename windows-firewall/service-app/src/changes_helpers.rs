//! What:
//!     Small lookups over stored answers used by the changing requests.
//! Why:
//!     Delete and change find the exact answer the person saw and restore replaced rules in order.

/// What:
///     `replaced_rule_index` returns the saved list index of one replaced rule.
/// Why:
///     Restoring replaced rules puts them back in their original order.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function replacedRuleIndex(placed: ReplacedRule): number { return placed.index; }
/// ```
pub(crate) fn replaced_rule_index(placed: &wfwc_rule_core::ReplacedRule) -> usize {
    return placed.index;
}

/// What:
///     `rule_position` returns the index of the stored answer equal to `seen`,
///     or `None`.
/// Why:
///     Delete and change act only on the exact answer the person saw.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function rulePosition(rules: Rule[], seen: Rule): number | undefined
/// ```
pub(crate) fn rule_position(
    rules: &[wfwc_rule_core::Rule],
    seen: &wfwc_rule_core::Rule,
) -> Option<usize> {
    for (index, rule) in rules.iter().enumerate() {
        if rule == seen {
            return Some(index);
        }
    }
    return None;
}
