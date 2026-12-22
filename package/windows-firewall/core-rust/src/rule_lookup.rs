//! Naming any rule,
//! including ones wfwc did not create,
//! by something a person can type.

use crate::identity::{
    Classification,
    classify,
};
use crate::model::Rule;

/// Length of the short code given to rules that carry no wfwc id.
const SHORT_CODE_LENGTH: usize = 8;

/// The id a person types for this rule.
///
/// wfwc's own rules keep their random id.
/// Every other rule gets a code computed from all its properties,
/// which stays the same until the rule changes.
/// Two exact copies of one rule share a code,
/// and then either copy serves.
pub fn short_id(rule: &Rule) -> String {
    if let Classification::Managed(identity) = classify(rule) {
        return identity.id;
    }
    // FNV-1a. A lookup code, not a security measure, so it only has to be stable across runs.
    let text = serde_json::to_string(rule).unwrap_or_default();
    let mut hash: u64 = 0xcbf2_9ce4_8422_2325;
    for byte in text.bytes() {
        hash ^= u64::from(byte);
        hash = hash.wrapping_mul(0x0000_0100_0000_01b3);
    }
    let mut code = format!("{hash:016x}");
    code.truncate(SHORT_CODE_LENGTH);
    return code;
}

/// Whether the rule's name or program contains the text,
/// ignoring case.
pub fn mentions(
    rule: &Rule,
    needle: &str,
) -> bool {
    let lowered = needle.to_lowercase();
    return rule.name.to_lowercase().contains(&lowered)
        || rule
            .program
            .as_deref()
            .is_some_and(|p| return p.to_lowercase().contains(&lowered));
}

/// Rules a person meant by `query`:
/// an id,
/// an exact name,
/// or an exact program path.
pub fn find<'a>(
    rules: &'a [Rule],
    query: &str,
) -> Vec<&'a Rule> {
    let by_id: Vec<&Rule> = rules
        .iter()
        .filter(|r| return short_id(r).eq_ignore_ascii_case(query))
        .collect();
    if !by_id.is_empty() {
        return by_id;
    }
    return rules
        .iter()
        .filter(|r| {
            return r.name.eq_ignore_ascii_case(query)
                || r.program
                    .as_deref()
                    .is_some_and(|p| return p.eq_ignore_ascii_case(query));
        })
        .collect();
}

#[cfg(test)]
#[path = "rule_lookup_tests.rs"]
mod tests;
